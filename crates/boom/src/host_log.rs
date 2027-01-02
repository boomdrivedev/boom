//! What `boom host` says of its work, one line at a time on its standard
//! error, as flume host says its own: each line starts with its time in
//! UTC and `boom host:`. A command that wakes `boom host` gives it the
//! log `host.log` in the folder of boom's stores, and keeps the log of the
//! `boom host` before it as `host.log.1`, as sluice keeps its host's log
//! (each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
//!
//! It says its start and its end, each store it opens with its backend,
//! and each change of the sync of a store with the cloud: its connection
//! made or lost, each failure in the failure's own words with its time,
//! the cloud's refusal of its token, and the cloud's refusal of its push.
//! A failure is said again in the same words only once an hour has passed
//! since it was last said, so a sync that fails each half minute fills no
//! disk.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use tokio::time::Instant;
use weir_resident::health::{CloudSync, SyncHealth};

use crate::db::Stopped;
use crate::elsewhere::Mark;
use crate::Failure;

/// The log of `boom host` in the folder of boom's stores.
pub const LOG: &str = "host.log";

/// The log of the `boom host` before the one that runs.
pub const PREVIOUS_LOG: &str = "host.log.1";

/// How long a failure said once waits before the same words are said
/// again.
pub const SAID_AGAIN_AFTER: Duration = Duration::from_secs(60 * 60);

/// Where `boom host` says each line: the words of the line, which the
/// writer puts after the time and `boom host:`.
pub type Say = Arc<dyn Fn(&str) + Send + Sync>;

/// Says each line on the process's standard error.
pub fn on_stderr() -> Say {
    Arc::new(|words| {
        let line = line(OffsetDateTime::now_utc(), words);
        let _ = std::io::stderr().lock().write_all(line.as_bytes());
    })
}

/// Says nothing.
pub fn nowhere() -> Say {
    Arc::new(|_| {})
}

/// The line that says `words` at `at`: its time in UTC to the second,
/// `boom host:`, the words and a new line.
pub fn line(at: OffsetDateTime, words: &str) -> String {
    format!("{} boom host: {words}\n", utc(at))
}

/// `at` in UTC to the second, as `2026-12-10T05:53:31Z`.
pub fn utc(at: OffsetDateTime) -> String {
    let at = at.to_offset(UtcOffset::UTC);
    at.replace_nanosecond(0)
        .unwrap_or(at)
        .format(&Rfc3339)
        .unwrap_or_else(|_| at.to_string())
}

/// The log of a `boom host` that a command starts for the folder `folder`
/// of boom's stores, opened to append: `host.log` in the folder. Where no
/// `boom host` holds the folder's lock and the log holds a line of a
/// `boom host`, the log is first kept as `host.log.1`, in place of the one
/// before it. A log that a `boom host` still writes is never moved, since
/// that host holds the lock. An empty log is the next host's own, and so is
/// one with the lines of wakes alone, so wakes that a service manager refuses
/// push no host's log out.
pub fn take(folder: &Path) -> Result<std::fs::File, Failure> {
    let log = folder.join(LOG);
    if let Ok(lock) = crate::host::lock(folder) {
        if holds_a_hosts_line(&log) {
            std::fs::rename(&log, folder.join(PREVIOUS_LOG)).map_err(|error| {
                Failure::not_run(format!(
                    "the log {} could not be kept: {error}",
                    log.display()
                ))
            })?;
        }
        let _ = lock.unlock();
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(&log)
        .map_err(|error| {
            Failure::not_run(format!(
                "the log {} could not be opened: {error}",
                log.display()
            ))
        })
}

/// Whether the log `log` holds a line that no wake of weir-resident's wrote
/// before a `boom host` ran.
fn holds_a_hosts_line(log: &Path) -> bool {
    hosts_lines(log).next().is_some()
}

/// The last line that a `boom host` wrote to the log `log`, where one did.
pub(crate) fn last_words(log: &Path) -> Option<String> {
    let last = hosts_lines(log)
        .filter(|line| !line.trim().is_empty())
        .last()?;
    Some(last.trim().to_owned())
}

/// The lines of the log `log` that no wake of weir-resident's wrote before a
/// `boom host` ran.
fn hosts_lines(log: &Path) -> impl Iterator<Item = String> {
    let of_a_wake = |line: &String| {
        [" boom host: woken by ", " boom host: started no resident: "]
            .iter()
            .any(|words| line.contains(words))
    };
    std::fs::File::open(log)
        .into_iter()
        .flat_map(|file| {
            BufReader::new(file)
                .split(b'\n')
                .map_while(Result::ok)
                .map(|line| String::from_utf8_lossy(&line).into_owned())
        })
        .filter(move |line| !of_a_wake(line))
}

/// What `boom host` last said of each drive's sync and of each drive's
/// files, so that it says only what changed, and a failure again in the
/// same words only after [`SAID_AGAIN_AFTER`].
#[derive(Default)]
pub struct Heard {
    marks: HashMap<String, Mark>,
    syncs: HashMap<String, CloudSync>,
    failures: HashMap<(String, &'static str), (String, Instant)>,
    stops: HashMap<String, Stopped>,
}

impl Heard {
    /// The line that says that the tables of `drive`'s store stopped,
    /// where `stopped` is not the stop that it said last: one for each
    /// stop, whatever the sync brings after it.
    pub fn stop(&mut self, drive: &str, stopped: Option<Stopped>) -> Option<String> {
        let Some(stopped) = stopped else {
            self.stops.remove(drive);
            return None;
        };
        if self.stops.get(drive) == Some(&stopped) {
            return None;
        }
        let line = format!("the store of the drive {drive}: {}", stopped.words());
        self.stops.insert(drive.to_owned(), stopped);
        Some(line)
    }

    /// The line that says where the rules of `drive` are signed, where
    /// `mark` is another than the last look's
    /// ([`crate::elsewhere`]). A drive that never had a file has nothing to
    /// say, and one whose file is gone does.
    pub fn mark(&mut self, drive: &str, mark: Mark) -> Option<String> {
        let before = self
            .marks
            .insert(drive.to_owned(), mark.clone())
            .unwrap_or(Mark::Absent);
        if before == mark {
            return None;
        }
        Some(match mark {
            Mark::Stands(place) => format!(
                "the rules of the drive {drive} are signed on {place}: its store takes no entry from this computer"
            ),
            Mark::Unreadable(why) => format!(
                "the file that says where the rules of the drive {drive} are signed does not read, {why}: its store takes no entry from this computer"
            ),
            Mark::Absent => format!(
                "the file that said where the rules of the drive {drive} are signed is gone: its store takes entries from this computer"
            ),
        })
    }

    /// The lines that say what changed in the sync of `drive` since the
    /// last look, its health now `health`, at `now`. A store with no
    /// backend has nothing to say.
    pub fn sync(&mut self, drive: &str, health: &SyncHealth, now: Instant) -> Vec<String> {
        let SyncHealth::Cloud(cloud) = health else {
            return Vec::new();
        };
        let before = self.syncs.insert(drive.to_owned(), cloud.clone());
        let mut lines = Vec::new();
        let was_connected = before.as_ref().is_some_and(|before| before.connected);
        if cloud.connected != was_connected {
            let waiting = waiting(cloud.waiting);
            lines.push(if cloud.connected {
                format!("the sync of the drive {drive} is connected to the cloud; {waiting}")
            } else {
                format!("the sync of the drive {drive} lost its connection to the cloud; {waiting}")
            });
        }
        let new_failure = cloud.last_error.as_ref().filter(|failure| {
            before
                .as_ref()
                .and_then(|before| before.last_error.as_ref())
                != Some(failure)
        });
        if let Some(failure) = new_failure {
            if self.fresh(drive, "sync", &failure.words, now) {
                lines.push(format!(
                    "the sync of the drive {drive} failed at {}: {}; {}",
                    utc(failure.at),
                    failure.words,
                    waiting(cloud.waiting)
                ));
            }
        }
        let refusal_before = before
            .as_ref()
            .and_then(|before| before.token_refusal.clone());
        if cloud.token_refusal != refusal_before {
            lines.push(match &cloud.token_refusal {
                Some(words) => {
                    format!("the sync of the drive {drive} holds its token asks: {words}")
                }
                None => format!("the sync of the drive {drive} asks the cloud for its token again"),
            });
        }
        let push_before = before.and_then(|before| before.push_refusal);
        if cloud.push_refusal != push_before {
            lines.push(match &cloud.push_refusal {
                Some(refusal) => format!(
                    "the cloud refuses the push of the drive {drive} at {} since {}: {}",
                    refusal.event,
                    utc(refusal.since),
                    refusal.reason
                ),
                None => format!("the cloud took the events of the drive {drive} that it refused"),
            });
        }
        lines
    }

    /// The line that says a failure of `what` for `drive` in `words`, at
    /// `now`: none where the same words were said of it within
    /// [`SAID_AGAIN_AFTER`].
    pub fn failed(
        &mut self,
        drive: &str,
        what: &'static str,
        words: &str,
        now: Instant,
    ) -> Option<String> {
        self.fresh(drive, what, words, now)
            .then(|| format!("the {what} of the drive {drive} failed: {words}"))
    }

    /// Whether `words` are to be said of `what` for `drive` at `now`: they
    /// differ from the words last said of it, or those were said at least
    /// [`SAID_AGAIN_AFTER`] before. Where they are, they are kept as said.
    fn fresh(&mut self, drive: &str, what: &'static str, words: &str, now: Instant) -> bool {
        let key = (drive.to_owned(), what);
        let said = self.failures.get(&key).is_some_and(|(said, at)| {
            said == words && now.saturating_duration_since(*at) < SAID_AGAIN_AFTER
        });
        if !said {
            self.failures.insert(key, (words.to_owned(), now));
        }
        !said
    }
}

/// How many events wait to push, in words.
fn waiting(count: usize) -> String {
    match count {
        0 => "no event waits to push".to_owned(),
        1 => "1 event waits to push".to_owned(),
        count => format!("{count} events wait to push"),
    }
}
