//! The page's acts that a person's key signs: each is signed on a thread
//! of its own, one at a time, so the page answers while the key waits on
//! the person. The page asks for the touch at the place where the act
//! was made, and lets the signature go once the key has waited its
//! bound: no act is written, and the page says so and offers to try
//! again (the-page-asks-for-the-touch-where-the-act-was-made,
//! the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes).
//! Each act signs through `Store::sign`, as a command does
//! (a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs).

use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::escape;
use crate::sign::{Phase, Touch};
use crate::Failure;

/// How often the thread that serves the page looks whether an act it
/// started waits on the key or has ended.
const LOOK: Duration = Duration::from_millis(5);

/// How many seconds a page that asks for the touch waits before it asks
/// the page again.
pub const AGAIN: u64 = 2;

/// Where an act was made on the page, and the form that makes it again.
#[derive(Debug, Clone)]
pub struct Place {
    /// The page that the form is on, its path under the base.
    pub page: String,
    /// The element of that page that holds the form: `p<n>` for a note
    /// on paragraph `n`, a batch's `<shape>-<name>` for its acts.
    pub at: String,
    /// The act, in words: `note`, `accept`, `send back` or `drop`.
    pub act: &'static str,
    /// The path under the base that the form sends `POST` to.
    pub action: String,
    /// The form's fields, which Try again sends again.
    pub fields: Vec<(String, String)>,
    /// The key that signs, as Boom's settings name it.
    pub key: String,
}

impl Place {
    /// The place as a URL under `base`: `<base><page>#<at>`.
    pub fn url(&self, base: &str) -> String {
        format!("{base}{}#{}", self.page, self.at)
    }
}

/// What the page shows at the place of an act that its key signs.
#[derive(Debug, Clone)]
pub struct Asking {
    /// The element of the page that it is shown at, as [`Place::at`].
    pub at: String,
    /// Its HTML.
    pub html: String,
    /// The URL that the page asks again while the key waits; none once
    /// the act has ended.
    pub again: Option<String>,
}

/// How an act stands once the thread that serves the page answers its
/// form.
#[derive(Debug)]
pub enum Started {
    /// It ended before its key waited on the person: written, or not,
    /// with why.
    Ended(Result<(), Failure>),
    /// Its key waits on the person.
    Waiting,
    /// The key waits on the person for another act already.
    Busy,
}

/// One act that the page signs.
struct Job {
    place: Place,
    touch: Touch,
    ended: Mutex<Option<Result<(), Failure>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Job {
    /// How it ended, where it has.
    fn ended(&self) -> Option<Result<(), Failure>> {
        lock(&self.ended).clone()
    }

    /// Whether its thread ended with no answer, as where its work
    /// panicked.
    fn lost(&self) -> bool {
        lock(&self.thread)
            .as_ref()
            .is_some_and(JoinHandle::is_finished)
            && self.ended().is_none()
    }

    /// Whether it holds the key no more at `now`: it has ended, its thread
    /// is gone, or its key waited its bound, which lets its signature go.
    fn over(&self, now: Instant) -> bool {
        if self.ended().is_some() || self.lost() {
            return true;
        }
        if self.touch.abandon_if_due(now) {
            self.say_abandoned();
        }
        self.touch.phase() == Phase::Abandoned
    }

    /// One line of the page's log for a signature let go at its bound.
    fn say_abandoned(&self) {
        eprintln!(
            "boom page: {}: no {} was written on {}",
            self.touch.abandoned_words(),
            self.place.act,
            self.place.page
        );
    }
}

/// The page's act whose key signs, or the last one, until the page shows
/// how it ended; and the count of the threads that still sign.
#[derive(Default)]
pub struct Signing {
    current: Mutex<Option<Arc<Job>>>,
    running: Arc<AtomicUsize>,
}

/// Counts down the threads that still sign once one ends, however it
/// ends.
struct Running(Arc<AtomicUsize>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Signing {
    /// Starts `work`, an act made at `place`, on a thread of its own,
    /// where no other act's key waits on the person, and its signatures
    /// bound to `bound`. Returns once the act has ended, or its key waits
    /// on the person.
    pub fn start(
        &self,
        place: Place,
        bound: Duration,
        work: impl FnOnce(&Touch) -> Result<(), Failure> + Send + 'static,
    ) -> Started {
        let mut current = lock(&self.current);
        if current
            .as_ref()
            .is_some_and(|job| !job.over(Instant::now()))
        {
            return Started::Busy;
        }
        let job = Arc::new(Job {
            place,
            touch: Touch::new(Some(bound)),
            ended: Mutex::new(None),
            thread: Mutex::new(None),
        });
        self.running.fetch_add(1, Ordering::SeqCst);
        let running = Running(Arc::clone(&self.running));
        let worker = Arc::clone(&job);
        let spawned = std::thread::Builder::new()
            .name("boom-page-sign".to_owned())
            .spawn(move || {
                let _running = running;
                let ended = work(&worker.touch);
                *lock(&worker.ended) = Some(ended);
            });
        match spawned {
            Ok(thread) => *lock(&job.thread) = Some(thread),
            Err(error) => {
                return Started::Ended(Err(Failure::not_run(format!(
                    "no thread could sign the act: {error}"
                ))))
            }
        }
        *current = Some(Arc::clone(&job));
        drop(current);
        loop {
            let ended = job.ended().or_else(|| {
                job.lost().then(|| {
                    Err(Failure::not_run(
                        "the thread that signed the act ended with no answer",
                    ))
                })
            });
            if let Some(ended) = ended {
                let mut current = lock(&self.current);
                if current.as_ref().is_some_and(|held| Arc::ptr_eq(held, &job)) {
                    *current = None;
                }
                return Started::Ended(ended);
            }
            if job.touch.phase() != Phase::Before {
                return Started::Waiting;
            }
            std::thread::sleep(LOOK);
        }
    }

    /// What the page at `page`, its path under `base`, shows of the act
    /// made on it at `now`: the words that ask for the touch while its key
    /// waits, or, once, how it ended where nothing was written; nothing
    /// for an act that was written, or that was made on another page.
    pub fn shown(&self, base: &str, page: &str, now: Instant) -> Option<Asking> {
        let mut current = lock(&self.current);
        let job = Arc::clone(current.as_ref()?);
        if job.place.page != page {
            return None;
        }
        let place = &job.place;
        let html = if job.touch.abandon_if_due(now) || job.touch.phase() == Phase::Abandoned {
            if job.ended().is_none() {
                job.say_abandoned();
            }
            ended(
                base,
                place,
                &format!(
                    "<strong>The signature timed out.</strong> {}, and no {} was written.",
                    escape(&capital(&job.touch.abandoned_words())),
                    place.act
                ),
            )
        } else {
            match job.ended() {
                Some(Ok(())) => {
                    *current = None;
                    return None;
                }
                Some(Err(Failure::Refused(why) | Failure::NotRun(why))) => ended(
                    base,
                    place,
                    &format!(
                        "<strong>The {} was not written.</strong> {}",
                        place.act,
                        escape(&why)
                    ),
                ),
                None if job.lost() => ended(
                    base,
                    place,
                    &format!(
                        "<strong>The {} was not written.</strong> The thread that signed it ended with no answer.",
                        place.act
                    ),
                ),
                None => {
                    return Some(Asking {
                        at: place.at.clone(),
                        html: asking(place, &job.touch),
                        again: Some(place.url(base)),
                    })
                }
            }
        };
        *current = None;
        Some(Asking {
            at: place.at.clone(),
            html,
            again: None,
        })
    }

    /// How many threads still sign an act of the page: one whose signature
    /// the page let go runs on until its key's program ends.
    pub fn running(&self) -> usize {
        self.running.load(Ordering::SeqCst)
    }
}

/// The words that ask the person to touch their key, while it waits.
fn asking(place: &Place, touch: &Touch) -> String {
    let bound = touch
        .bound()
        .map(|bound| {
            format!(
                " Boom waits {} for the touch, then writes no {}.",
                weir_bounded::span(bound),
                place.act
            )
        })
        .unwrap_or_default();
    format!(
        "<div class=\"box asking\" id=\"asking\" role=\"status\">\
         <p><strong>Touch your security key to sign the {act}.</strong></p>\
         <p class=\"hint\">The key of Boom's settings, <code>{key}</code>, signs it, \
         and its passphrase program may ask first.{bound}</p></div>\n",
        act = place.act,
        key = escape(&place.key),
    )
}

/// The box of an act that ended with nothing written, with `words`, and
/// its form again with Try again.
fn ended(base: &str, place: &Place, words: &str) -> String {
    let mut html = format!(
        "<div class=\"box asking ended\" id=\"asking\" role=\"alert\"><p>{words}</p>\
         <form method=\"post\" action=\"{}\">",
        escape(&format!("{base}{}", place.action))
    );
    for (name, value) in &place.fields {
        if name == "words" {
            let _ = write!(
                html,
                "<textarea name=\"words\" required>{}</textarea>",
                escape(value)
            );
        } else {
            let _ = write!(
                html,
                "<input type=\"hidden\" name=\"{}\" value=\"{}\">",
                escape(name),
                escape(value)
            );
        }
    }
    html.push_str("<button type=\"submit\">Try again</button></form></div>\n");
    html
}

/// `words` with a capital first letter.
fn capital(words: &str) -> String {
    let mut chars = words.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
