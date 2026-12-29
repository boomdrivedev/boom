//! The arrival of a drive's Boom on a computer that joins the drive: the
//! drive's log is in the cloud, and `boom host` makes the store here and
//! pulls it, so the store holds no event, and then a part of the log,
//! before it holds the whole
//! (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
//!
//! `boom host` marks such a store with the file [`ARRIVING`] in the store's
//! folder before it opens it, and takes the mark away once the copy holds
//! every event that the cloud held. The mark outlives a `boom host` that
//! ends in the middle of the pull, so no command takes a part of a log for
//! the whole of it.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};
use weir_resident::health::CloudSync;

use crate::store::Location;
use crate::Failure;

/// The mark of a store whose Boom is still arriving, in the store's folder.
pub const ARRIVING: &str = "arriving";

/// How long a command waits for the first pull of a drive's Boom, where no
/// test names another time.
pub const WAIT: Duration = Duration::from_secs(10);

/// How long `boom host` lets one ask wait for an arrival at most, whatever
/// the ask names, so its answer comes before a command gives the socket up.
pub const LONGEST: Duration = Duration::from_secs(20);

/// What a computer holds of a drive's Boom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arrival {
    /// The whole log, as far as the cloud held it.
    Whole,
    /// No entry, and the drive's source holds none either: the cloud, which
    /// says so now, or this computer, for a drive that no account holds.
    Empty,
    /// Less than the cloud holds, or nothing that the cloud answered for:
    /// the sync with the cloud at the address `origin`.
    Arriving {
        /// The sync of the store.
        sync: Box<CloudSync>,
        /// The cloud's address.
        origin: String,
    },
}

/// What `boom host` answers a command that waits for a drive's Boom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arrived {
    /// The store holds the whole log.
    Whole,
    /// The log is empty here and in the cloud, which says so now.
    Empty,
    /// It is neither, and why not.
    Not(Lacks, String),
}

/// Why a drive's Boom is not whole on this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    /// The cloud holds entries, and not all of them came yet.
    Coming,
    /// The cloud refuses the drive to this computer.
    Refused,
    /// The cloud has not said whether it holds an entry.
    Unanswered,
}

impl Lacks {
    /// Why the Boom of a store that syncs as `sync` says is not whole.
    pub fn of(sync: &CloudSync) -> Lacks {
        if sync.token_refusal.is_some() {
            Lacks::Refused
        } else if sync.heads.object.is_some_and(|object| object > 0) || sync.heads.copy > 0 {
            Lacks::Coming
        } else {
            Lacks::Unanswered
        }
    }

    /// The word that names it in an answer of `boom host`.
    pub fn word(self) -> &'static str {
        match self {
            Lacks::Coming => "coming",
            Lacks::Refused => "refused",
            Lacks::Unanswered => "unanswered",
        }
    }

    /// The one that `word` names.
    pub fn named(word: &str) -> Option<Lacks> {
        [Lacks::Coming, Lacks::Refused, Lacks::Unanswered]
            .into_iter()
            .find(|lacks| lacks.word() == word)
    }
}

/// Why no first entry is written for a drive whose cloud does not answer
/// (a-drives-boom-begins-once).
pub const UNREACHED: &str = "Boom can't reach this drive's store in the cloud, so it can't tell whether the drive already has a Boom. Try again once this computer is online.";

/// Marks the store at `location` as arriving, making its folder.
pub fn mark(location: &Location) -> Result<(), Failure> {
    let folder = location.store();
    std::fs::create_dir_all(&folder)
        .and_then(|()| {
            std::fs::write(
                folder.join(ARRIVING),
                "boom host is bringing this drive's Boom from the cloud, and this store does not hold all of it yet.\n",
            )
        })
        .map_err(|error| {
            Failure::not_run(format!(
                "the store at {} could not be marked as arriving: {error}",
                folder.display()
            ))
        })
}

/// Takes the mark of the store at `location` away, where it has one.
pub fn unmark(location: &Location) -> Result<(), Failure> {
    let mark = location.store().join(ARRIVING);
    match std::fs::remove_file(&mark) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(Failure::not_run(
            format!("the mark {} could not be removed: {error}", mark.display()),
        )),
        _ => Ok(()),
    }
}

/// Whether the event log at `log` holds no event: there is no file, or the
/// file has no table of events, as one that a person laid by hand, or no
/// row in it. None where it cannot be read now, as while another process
/// holds it.
pub fn log_is_empty(log: &Path) -> Option<bool> {
    if !log.is_file() {
        return Some(true);
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(log, flags).ok()?;
    conn.busy_timeout(Duration::ZERO).ok()?;
    let any = |sql: &str| conn.query_row(sql, [], |row| row.get::<_, bool>(0)).ok();
    let table = any("SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'eventlog')")?;
    if !table {
        return Some(true);
    }
    any("SELECT NOT EXISTS (SELECT 1 FROM eventlog)")
}

/// Whether the store whose event log is at `log` never synced: the cloud
/// confirmed no event of it. None where it cannot be read now, as while
/// `boom host` holds it.
pub fn never_synced(log: &Path) -> Option<bool> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(log, flags).ok()?;
    conn.busy_timeout(Duration::ZERO).ok()?;
    let sql = "SELECT NOT EXISTS (SELECT 1 FROM __livestore_sync_status WHERE head > 0)";
    conn.query_row(sql, [], |row| row.get(0)).ok()
}

/// The word that names why the cloud refused a call, in weir's words of the
/// refusal: `` `drive` `` of `… was refused 404, `drive`: …`.
fn refused_as(words: &str) -> Option<&str> {
    words
        .rsplit_once(" was refused ")
        .and_then(|(_, after)| after.split('`').nth(1))
}

/// The one line that says why the Boom of `drive` is not whole on this
/// computer, as `sync` with the cloud at `origin` stands, and what to do.
///
/// A sync with no connection and no answer has not reached the cloud,
/// whether or not it names a failure yet: weir tries its ask for a token
/// again for longer than [`WAIT`] before it keeps one.
pub fn words(drive: &str, sync: &CloudSync, origin: &str) -> String {
    let words = if let Some(refusal) = &sync.token_refusal {
        let (why, way_on) = match refused_as(refusal) {
            Some("drive") => (
                "the account that this computer is attached to does not hold the drive any more",
                "attach this computer to the account that holds it with flume host attach, or name another drive with --drive",
            ),
            Some("key" | "removed" | "host" | "statement") => (
                "the cloud refused this computer's key",
                "attach this computer again with flume host attach",
            ),
            _ => (
                "the cloud refused it to this computer",
                "attach this computer again with flume host attach",
            ),
        };
        format!(
            "the Boom of the drive {drive} cannot come to this computer, since {why}: {way_on}, then run the command again. The cloud at {origin} said: {refusal}"
        )
    } else {
        let failed = sync
            .last_error
            .as_ref()
            .filter(|_| !sync.connected)
            .map(|failure| failure.words.as_str());
        let copy = sync.heads.copy;
        match (sync.heads.object, failed) {
            (None, failed) if !sync.connected => format!(
                "the Boom of the drive {drive} is not whole on this computer yet, and this computer has not reached the cloud at {origin}: run the command again once it can. {}",
                failed.unwrap_or_default()
            ),
            (Some(object), Some(failed)) => format!(
                "the Boom of the drive {drive} is still arriving, {copy} of {object} entries so far, and the cloud at {origin} cannot be reached now: run the command again once it can. {failed}"
            ),
            (Some(object), None) => format!(
                "the Boom of the drive {drive} is still arriving, {copy} of {object} entries so far: run the command again in a moment"
            ),
            (None, _) => format!(
                "the Boom of the drive {drive} is still arriving, and the cloud at {origin} has not said yet how many entries it holds: run the command again in a moment"
            ),
        }
    };
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Why a store that holds a part of its log answers nothing once no
/// account's `host.toml` names its drive.
pub fn part_left(location: &Location) -> Failure {
    Failure::not_run(format!(
        "only a part of the Boom of the drive {} came to this computer, and no account's host.toml names the drive now: attach this computer to its account again with flume host attach, or move {} away",
        location.drive,
        location.store().display()
    ))
}
