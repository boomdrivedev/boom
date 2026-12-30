//! The page's acts that a person's key signs: each is signed on a thread
//! of its own, one at a time, and the form's answer waits for it, while
//! the page answers each other request. While the key waits, the place
//! where the act was made asks for the touch and names the key as the
//! person knows it, and no page reloads itself. Once the key has waited
//! its bound, the page lets the signature go, ends each program that it
//! started for the act, writes no act, and says so at the place, with the
//! act's form again (the-page-asks-for-the-touch-where-the-act-was-made,
//! the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes,
//! no-page-loses-what-a-person-has-typed,
//! a-wait-or-a-failure-shows-where-the-person-acted,
//! an-act-a-page-lets-go-leaves-nothing-running). Each act signs through
//! `Store::sign`, as a command does
//! (a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs).
//! A note takes no key, so it has no thread and no wait: its place says here
//! only why it was not written, and which forms the person had open
//! (a-note-takes-no-touch-and-the-end-of-a-round-takes-one).

use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::escape;
use crate::sign::{Phase, Touch};
use crate::Failure;

/// How often the thread that answers a form looks whether its act has
/// ended or its key has waited its bound.
const LOOK: Duration = Duration::from_millis(5);

/// The most fields of other forms that one form keeps.
const KEPT: usize = 64;

/// The key of Boom's settings, as the person knows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyWords {
    /// Its file, under `~/` where it is in the home.
    pub path: String,
    /// Its kind, as `ssh-keygen` names it when it asks for the touch:
    /// `ECDSA-SK` or `ED25519-SK`; none where its public half cannot be
    /// read.
    pub kind: Option<String>,
    /// Its fingerprint, `SHA256:<base64>`.
    pub fingerprint: Option<String>,
    /// The passphrase program of Boom's settings, where they name one.
    pub askpass: Option<String>,
}

/// The kind of a security key as `ssh-keygen` names it in "Confirm user
/// presence for key ECDSA-SK SHA256:…".
pub fn kind_words(key: &ssh_key::PublicKey) -> String {
    match key.algorithm() {
        ssh_key::Algorithm::SkEcdsaSha2NistP256 => "ECDSA-SK".to_owned(),
        ssh_key::Algorithm::SkEd25519 => "ED25519-SK".to_owned(),
        other => other.as_str().to_uppercase(),
    }
}

/// A form drawn again with the words that the person had given it: a
/// note form, open, or the reason of a batch's form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filled {
    /// The place of the form: `p<n>` for a note form, a batch's
    /// `<shape>-<name>` for its form.
    pub at: String,
    /// The note's words, or the batch's reason.
    pub words: String,
    /// Whether its button says Try again: the form of an act that was not
    /// written.
    pub again: bool,
}

/// The forms that a form keeps, from its fields `keep` and `keep-words`,
/// in their order, which the page script adds: each other note form that
/// the person had open when they sent it, and each other batch's form
/// whose reason holds words (no-page-loses-what-a-person-has-typed).
pub fn kept(fields: &[(String, String)]) -> Vec<Filled> {
    let values = |wanted: &str| {
        fields
            .iter()
            .filter(|(name, _)| name == wanted)
            .map(|(_, value)| value.clone())
            .collect::<Vec<_>>()
    };
    let (ats, words) = (values("keep"), values("keep-words"));
    ats.into_iter()
        .enumerate()
        .filter(|(_, at)| a_place(at))
        .take(KEPT)
        .map(|(i, at)| Filled {
            at,
            words: words.get(i).cloned().unwrap_or_default(),
            again: false,
        })
        .collect()
}

/// Whether `at` names the place of a form on a page: `p<n>`, a
/// paragraph's, or `<shape>-<name>`, a batch's, each in kebab case, or
/// `elaboration-<id>`, whose correlation id is any text of its length.
fn a_place(at: &str) -> bool {
    if let Some(id) = at.strip_prefix("elaboration-") {
        return crate::judge::check_correlation(id).is_ok();
    }
    (1..=256).contains(&at.len())
        && at
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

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
    /// The key that signs, as the person knows it; empty for a note, which
    /// no key signs.
    pub key: KeyWords,
    /// The other forms that the person had written in, which the page of
    /// the answer draws again with their words.
    pub kept: Vec<Filled>,
}

impl Place {
    /// The place as a URL under `base`: `<base><page>#<at>`.
    pub fn url(&self, base: &str) -> String {
        format!("{base}{}#{}", self.page, super::segment(&self.at))
    }

    fn field(&self, wanted: &str) -> String {
        self.fields
            .iter()
            .find(|(name, _)| name == wanted)
            .map(|(_, value)| value.clone())
            .unwrap_or_default()
    }

    /// Whether the act is a note, whose form is the paragraph's.
    fn is_note(&self) -> bool {
        self.act == "note"
    }
}

/// What the page shows of an act or a note made on it.
#[derive(Debug, Clone, Default)]
pub struct Asking {
    /// The element of the page that its box is shown at, as
    /// [`Place::at`].
    pub at: String,
    /// The box's HTML; empty for none.
    pub html: String,
    /// The forms that the page draws again with their words: note forms
    /// open, and batches' reasons.
    pub filled: Vec<Filled>,
}

/// Why an act was not written.
#[derive(Debug, Clone)]
pub enum Unwritten {
    /// It was refused or not run.
    Failed(Failure),
    /// The send back would name a note that its form did not give the
    /// person: no key was asked.
    NotesChanged,
    /// The act would take a version that its form did not give the person:
    /// no key was asked.
    VersionsChanged,
}

impl From<Failure> for Unwritten {
    fn from(failure: Failure) -> Self {
        Unwritten::Failed(failure)
    }
}

/// How an act ended, once its form is answered.
#[derive(Debug)]
pub enum Ended {
    /// It was written.
    Written,
    /// It was refused or not run before its key waited on the person,
    /// with why: the form's answer says it.
    Before(Failure),
    /// It was let go at its bound, its key's program failed, or it failed
    /// once the key had signed, or its batch's notes or versions changed:
    /// its place says so, once, with its form again.
    Told,
    /// The key waits on the person for another act already.
    Busy,
}

/// One act that the page signs.
struct Job {
    place: Place,
    touch: Touch,
    ended: Mutex<Option<Result<(), Unwritten>>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Job {
    /// How it ended, where it has.
    fn ended(&self) -> Option<Result<(), Unwritten>> {
        lock(&self.ended).clone()
    }

    /// Whether its thread has ended.
    fn finished(&self) -> bool {
        lock(&self.thread)
            .as_ref()
            .is_some_and(JoinHandle::is_finished)
    }

    /// Whether its thread ended with no answer, as where its work
    /// panicked.
    fn lost(&self) -> bool {
        self.finished() && self.ended().is_none()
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

/// What the next load of a page shows once of an act or a note made on it.
struct Told {
    /// The page, its path under the base.
    page: String,
    /// Whether it is of a note, whose words another act's news never
    /// takes away.
    note: bool,
    asking: Asking,
}

/// The page's act whose key signs, what the next load of each page shows
/// once of the last act and of each note made there, and the count of the
/// threads that still sign.
#[derive(Default)]
pub struct Signing {
    current: Mutex<Option<Arc<Job>>>,
    told: Mutex<Vec<Told>>,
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
    /// Runs `work`, an act made at `place`, on a thread of its own, where
    /// no other act's key waits on the person, its signatures bound to
    /// `bound`, and returns once it has ended. At the bound it lets the
    /// signature go, which ends the key's program run apart, and waits for
    /// the act's thread to end, at most [`crate::sign::ENDED_FOR`] or the
    /// bound, whichever is less.
    pub fn run(
        &self,
        base: &str,
        place: Place,
        bound: Duration,
        work: impl FnOnce(&Touch) -> Result<(), Unwritten> + Send + 'static,
    ) -> Ended {
        let mut current = lock(&self.current);
        if current
            .as_ref()
            .is_some_and(|job| !job.over(Instant::now()))
        {
            return Ended::Busy;
        }
        // What the page kept to show of the last act is no more its news.
        // A note that was not written stays until its page says so.
        lock(&self.told).retain(|told| told.note);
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
                return Ended::Before(Failure::not_run(format!(
                    "no thread could sign the act: {error}"
                )))
            }
        }
        *current = Some(Arc::clone(&job));
        drop(current);
        let mut let_go: Option<Instant> = None;
        let ended = loop {
            if let Some(ended) = job.ended() {
                break Some(ended);
            }
            if job.lost() {
                break None;
            }
            let now = Instant::now();
            if job.touch.abandon_if_due(now) {
                job.say_abandoned();
            }
            if job.touch.phase() == Phase::Abandoned {
                let since = *let_go.get_or_insert(now);
                if now.saturating_duration_since(since) >= crate::sign::ENDED_FOR.min(bound) {
                    break None;
                }
            }
            std::thread::sleep(LOOK);
        };
        {
            let mut current = lock(&self.current);
            if current.as_ref().is_some_and(|held| Arc::ptr_eq(held, &job)) {
                *current = None;
            }
        }
        let place = &job.place;
        let failed = match (job.touch.phase(), ended) {
            (Phase::Abandoned, _) => timed_out(base, place, &job.touch),
            (_, Some(Ok(()))) => {
                self.tell(place, String::new(), None);
                return Ended::Written;
            }
            // The batch's own form, as it now stands, takes the reason, and
            // no Try again sends the notes or the versions of the form before
            // it.
            (_, Some(Err(changed @ (Unwritten::NotesChanged | Unwritten::VersionsChanged)))) => {
                let form = Filled {
                    at: place.at.clone(),
                    words: place.field("reason"),
                    again: false,
                };
                let html = match changed {
                    Unwritten::VersionsChanged => versions_changed(place),
                    _ => notes_changed(place),
                };
                self.tell(place, html, Some(form));
                return Ended::Told;
            }
            (Phase::Before, Some(Err(Unwritten::Failed(failure)))) => {
                return Ended::Before(failure);
            }
            (
                Phase::Waiting(_),
                Some(Err(Unwritten::Failed(Failure::Refused(why) | Failure::NotRun(why)))),
            ) => unsigned(base, place, &why),
            (_, Some(Err(Unwritten::Failed(Failure::Refused(why) | Failure::NotRun(why))))) => {
                not_written(base, place, &why)
            }
            (_, None) => ended_box(
                    base,
                    place,
                    &format!(
                        "<p><strong>The {} was not written.</strong> The thread that signed it ended with no answer.</p>",
                        place.act
                    ),
                ),
        };
        self.tell(place, failed, None);
        Ended::Told
    }

    /// Keeps, for the next load of `place`'s page, that the act or the note
    /// made there was not written, and `why`, with its form again, a note's
    /// open with its words: for a note, and for an act refused before a
    /// thread signs it.
    pub fn refused(&self, base: &str, place: &Place, why: &str) {
        let form = place.is_note().then(|| Filled {
            at: place.at.clone(),
            words: place.field("words"),
            again: true,
        });
        self.tell(place, not_written(base, place, why), form);
    }

    /// Keeps, for the next load of `place`'s page, the forms that the person
    /// had open when they sent the note written there.
    pub fn noted(&self, place: &Place) {
        self.tell(place, String::new(), None);
    }

    /// Keeps `html` for the next load of `place`'s page, with the forms
    /// that the page kept, and `form`, that of the act or the note, with
    /// its words, in place of what it kept of the same place before.
    fn tell(&self, place: &Place, html: String, form: Option<Filled>) {
        let mut filled = place.kept.clone();
        filled.extend(form);
        let mut told = lock(&self.told);
        told.retain(|told| told.page != place.page || told.asking.at != place.at);
        if html.is_empty() && filled.is_empty() {
            return;
        }
        if told.len() >= KEPT {
            told.remove(0);
        }
        told.push(Told {
            page: place.page.clone(),
            note: place.is_note(),
            asking: Asking {
                at: place.at.clone(),
                html,
                filled,
            },
        });
    }

    /// What the page at `page`, its path under `base`, shows at `now` of
    /// the acts and the notes made on it: the words that ask for the touch
    /// while a key waits there; and, once, how the last act made there and
    /// each note ended where it was not written, and the forms drawn again
    /// with their words; nothing for a page where nothing was made.
    pub fn shown(&self, page: &str, now: Instant) -> Vec<Asking> {
        let mut shown = Vec::new();
        if let Some(job) = lock(&self.current).as_ref() {
            if job.place.page == page && !job.over(now) {
                shown.push(Asking {
                    at: job.place.at.clone(),
                    html: asking(job.place.act, &job.place.key, job.touch.bound()),
                    filled: Vec::new(),
                });
            }
        }
        let mut told = lock(&self.told);
        let (here, elsewhere): (Vec<Told>, Vec<Told>) =
            told.drain(..).partition(|told| told.page == page);
        *told = elsewhere;
        shown.extend(here.into_iter().map(|told| told.asking));
        shown
    }

    /// How many threads still sign an act of the page: one whose signature
    /// the page let go runs on until its key's program ends.
    pub fn running(&self) -> usize {
        self.running.load(Ordering::SeqCst)
    }
}

/// The box that asks the person to touch their key for `act`, while it
/// waits, naming the key as they know it and the bound. The page script
/// shows it at a form that it sends, from a `<template>` that holds it.
pub fn asking(act: &str, key: &KeyWords, bound: Option<Duration>) -> String {
    let named = match (&key.kind, &key.fingerprint) {
        (Some(kind), Some(fingerprint)) => format!(
            "<code>{} {}</code>, the key <code>{}</code> of Boom's settings",
            escape(kind),
            escape(fingerprint),
            escape(&key.path)
        ),
        _ => format!(
            "the key <code>{}</code> of Boom's settings",
            escape(&key.path)
        ),
    };
    let prompt = match &key.askpass {
        Some(askpass) => format!(
            "Its passphrase program, <code>{}</code>, may ask first. Only the touch of the key signs the <span class=\"act\">{act}</span>.",
            escape(askpass)
        ),
        None => "A prompt from another program, such as 1Password, is not Boom's.".to_owned(),
    };
    let bound = bound
        .map(|bound| {
            format!(
                " Boom waits {} for the touch, then writes no <span class=\"act\">{act}</span>.",
                weir_bounded::span(bound)
            )
        })
        .unwrap_or_default();
    format!(
        "<div class=\"box asking\" role=\"status\">\
         <p><strong>Touch your security key to sign the <span class=\"act\">{act}</span>.</strong></p>\
         <p>Touch your security key when it blinks: {named}.</p>\
         <p class=\"hint\">{prompt}{bound}</p></div>\n"
    )
}

/// The box of an act let go at its bound.
fn timed_out(base: &str, place: &Place, touch: &Touch) -> String {
    ended_box(
        base,
        place,
        &format!(
            "<p><strong>The signature timed out.</strong> {}, and no {} was written.</p>",
            escape(&capital(&touch.abandoned_words())),
            place.act
        ),
    )
}

/// The box of an act whose key's program failed, with `why`: what to do,
/// in the person's words, and the program's own words under them.
fn unsigned(base: &str, place: &Place, why: &str) -> String {
    let said = if why.to_lowercase().contains("device not found") {
        "Boom couldn't reach your security key. Check that it's plugged in, then try again."
            .to_owned()
    } else {
        format!("Your security key did not sign the {}.", place.act)
    };
    ended_box(
        base,
        place,
        &format!(
            "<p><strong>{said}</strong> No {} was written.</p>\
             <p class=\"hint\">What the key's program said: <code>{}</code></p>",
            place.act,
            escape(why)
        ),
    )
}

/// The box of a send back that would name a note that its form did not
/// give: the batch's form under it gives each note as it now stands.
fn notes_changed(place: &Place) -> String {
    format!(
        "<div class=\"box asking ended\" role=\"alert\"><p><strong>The batch's open notes changed.</strong> No {} was written, and no key was asked. The form below gives the notes as they now stand: read them, then send it back again.</p></div>\n",
        place.act
    )
}

/// The box of an act that would take a version that its form did not give:
/// the batch's form under it gives each version as they now stand.
fn versions_changed(place: &Place) -> String {
    format!(
        "<div class=\"box asking ended\" role=\"alert\"><p><strong>The batch's versions changed.</strong> No {} was written, and no key was asked. The batch below gives the versions as they now stand: read them, then act on it again.</p></div>\n",
        place.act
    )
}

/// The box that says that the act or the note made at `place` was not
/// written, and `why`.
fn not_written(base: &str, place: &Place, why: &str) -> String {
    ended_box(
        base,
        place,
        &format!(
            "<p><strong>The {} was not written.</strong> {}</p>",
            place.act,
            escape(why)
        ),
    )
}

/// The box of an act that ended with nothing written, with `words`: for
/// a note, the paragraph's form follows it, open with the note's words;
/// for a batch's act, the box holds the act's form again with Try again,
/// a form of the batch's place and act, which the page script holds the
/// page for as it holds it for the batch's own form.
fn ended_box(base: &str, place: &Place, words: &str) -> String {
    let mut html = format!("<div class=\"box asking ended\" role=\"alert\">{words}");
    if !place.is_note() {
        let _ = write!(
            html,
            "<form class=\"round\" method=\"post\" action=\"{}\" data-at=\"{}\" data-act=\"{}\">",
            escape(&format!("{base}{}", place.action)),
            escape(&place.at),
            place.act
        );
        for (name, value) in &place.fields {
            if name == "reason" {
                let _ = write!(
                    html,
                    "<label>Why <textarea name=\"reason\">{}</textarea></label>",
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
        html.push_str("<button type=\"submit\">Try again</button></form>");
    }
    html.push_str("</div>\n");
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
