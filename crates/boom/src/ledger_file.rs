//! `boom import ledger <file>`: the move of a ledger that boom kept in
//! one SQLite file, chained entry to entry, whole into the boom store of
//! one drive
//! (boom-import-ledger-moves-an-old-ledger-whole-into-one-drives-store).
//!
//! The move opens the file only to read it, checks its chain, holds each
//! entry to the check that a commit makes of a new one, but for the text of
//! an old body, refusing the whole file and naming each entry that fails, and
//! judges its entries in memory as the store will judge them, refusing where one
//! would count differently, or where one is of a rule set that this boom
//! does not know. It then commits the entries in order, in
//! batches of 256, each the event of its act with its signed part and its
//! signature as the file stores them, the bodies that it names first and
//! the list of the files that it names first, after the entries of the
//! file that the store already holds. It keeps each such file beside the
//! store, and nothing of the chain.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension};

use crate::db::Db;
use crate::entry::{self, Blob, Entry, Event, File};
use crate::fit::{self, Bodies};
use crate::ledger::{self, Logged};
use crate::store::{self, Location, Store};
use crate::Failure;

/// How many entries the move commits at one time.
pub const BATCH: usize = 256;

/// One entry of an old ledger file, as it stores it.
struct Kept {
    seq: u64,
    prev: String,
    hash: String,
    signed: String,
    signature: Option<String>,
}

/// What a move did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// The entries of the file.
    pub entries: u64,
    /// The entries it committed: those after the ones the store held.
    pub moved: u64,
    /// The blobs of the file that no entry names, which it left.
    pub unnamed: usize,
    /// The store's last entry and the tree's head there.
    pub head: (u64, String),
}

/// A connection that only reads the file at `path`: an ordinary one where
/// SQLite can share its memory file, else one that takes the file as one
/// that does not change, refused while its write-ahead log holds a write.
fn open_to_read(path: &Path) -> Result<Connection, Failure> {
    if !path.is_file() {
        return Err(Failure::refused(format!(
            "no ledger file at {}",
            path.display()
        )));
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let ordinary = Connection::open_with_flags(path, flags).and_then(|conn| {
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))?;
        Ok(conn)
    });
    let error = match ordinary {
        Ok(conn) => return Ok(conn),
        Err(error) => error,
    };
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    if std::fs::metadata(&wal).is_ok_and(|wal| wal.len() > 0) {
        return Err(Failure::not_run(format!(
            "the ledger file {} could not be read: {error}",
            path.display()
        )));
    }
    let mut uri = String::from("file:");
    for byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~".contains(byte) {
            uri.push(char::from(*byte));
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri.push_str("?immutable=1");
    Connection::open_with_flags(uri, flags | OpenFlags::SQLITE_OPEN_URI).map_err(crate::db::sqlite)
}

/// A file's blobs, each by its fingerprint.
type Blobs = BTreeMap<String, Vec<u8>>;

/// The file's entries in order, and its blobs by fingerprint.
fn read(conn: &Connection, path: &Path) -> Result<(Vec<Kept>, Blobs), Failure> {
    let unread = |error: rusqlite::Error| {
        Failure::not_run(format!(
            "{} is not a ledger file of boom: {error}",
            path.display()
        ))
    };
    let mut statement = conn
        .prepare("SELECT seq, prev, hash, signed, signature FROM log ORDER BY seq")
        .map_err(unread)?;
    let entries = statement
        .query_map([], |row| {
            Ok(Kept {
                seq: u64::try_from(row.get::<_, i64>(0)?).unwrap_or(0),
                prev: row.get(1)?,
                hash: row.get(2)?,
                signed: row.get(3)?,
                signature: row.get(4)?,
            })
        })
        .map_err(unread)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(unread)?;
    let mut statement = conn
        .prepare("SELECT fingerprint, bytes FROM blobs")
        .map_err(unread)?;
    let blobs = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
        })
        .map_err(unread)?
        .collect::<Result<BTreeMap<_, _>, _>>()
        .map_err(unread)?;
    Ok((entries, blobs))
}

/// The act hash of the first entry of the ledger file at `path`, reading
/// that entry alone: none where the file holds no entry.
pub fn first_act(path: &Path) -> Result<Option<String>, Failure> {
    let conn = open_to_read(path)?;
    conn.query_row("SELECT signed FROM log WHERE seq = 1", [], |row| {
        row.get::<_, String>(0)
    })
    .optional()
    .map(|signed| signed.map(|signed| entry::act_hash(&signed)))
    .map_err(|error| {
        Failure::not_run(format!(
            "{} is not a ledger file of boom: {error}",
            path.display()
        ))
    })
}

/// Refuses a move into the drive's store where the store of another
/// drive of the folder holds the file's entries, by its first entry: a
/// ledger moves into one drive's store
/// (boom-import-ledger-moves-an-old-ledger-whole-into-one-drives-store).
/// Not run where one of those stores does not read, so no move makes a
/// second copy.
fn held_elsewhere(file: &Path, location: &Location, entries: &[Kept]) -> Result<(), Failure> {
    let Some(first) = entries.first() else {
        return Ok(());
    };
    let unread = |why: String| {
        Failure::not_run(format!(
            "{why}, so boom cannot tell whether it holds the entries of {}",
            file.display()
        ))
    };
    match location.holder(&entry::act_hash(&first.signed)) {
        Ok(None) => Ok(()),
        Ok(Some(holder)) => Err(Failure::refused(format!(
            "the store of the drive {drive} at {store} holds the entries of {file}: a ledger moves into one drive's store, and BOOM_DRIVE={drive} reads that one",
            drive = holder.drive,
            store = holder.store().display(),
            file = file.display()
        ))),
        Err(Failure::Refused(why) | Failure::NotRun(why)) => Err(unread(why)),
    }
}

/// Checks each entry's `prev` against the hash of the one before it, and
/// its `hash` against its words: not run, naming the first entry where
/// either fails, so a file whose chain does not hold moves nothing.
fn check_chain(path: &Path, entries: &[Kept]) -> Result<(), Failure> {
    let mut prev = entry::GENESIS;
    for (at, kept) in entries.iter().enumerate() {
        let altered = |what: &str| {
            Failure::not_run(format!(
                "the ledger file {} is altered: entry {} {what}",
                path.display(),
                kept.seq
            ))
        };
        if kept.prev != prev {
            return Err(altered(
                "does not follow the entry before it: its previous hash does not match",
            ));
        }
        if kept.hash != entry::hash(&kept.prev, &kept.signed, kept.signature.as_deref()) {
            return Err(altered("does not match its hash"));
        }
        if kept.seq != at as u64 + 1 {
            return Err(altered("is numbered out of order"));
        }
        prev = &kept.hash;
    }
    Ok(())
}

/// The event of each entry, each with the bodies of the file that it
/// names and that no entry before it names, and listing the files of the
/// file that it names and that no entry before it names; the
/// fingerprints of the files that some event lists; and how many blobs
/// no entry names. Each entry keeps its place in the file's order.
fn events_of(
    entries: &[Kept],
    blobs: &BTreeMap<String, Vec<u8>>,
) -> (Vec<Event>, BTreeSet<String>, usize) {
    let mut carried: BTreeSet<String> = BTreeSet::new();
    let mut listed: BTreeSet<String> = BTreeSet::new();
    let events = entries
        .iter()
        .map(|kept| {
            let entry = Entry::parse(&kept.signed).ok();
            let bodies = entry.as_ref().map(Entry::bodies_named).unwrap_or_default();
            let files = entry.as_ref().map(Entry::files_named).unwrap_or_default();
            let mut first = Vec::new();
            for fingerprint in bodies {
                if let Some(bytes) = blobs.get(&fingerprint) {
                    if !listed.contains(&fingerprint) && carried.insert(fingerprint.clone()) {
                        first.push(Blob {
                            fingerprint,
                            bytes: bytes.clone(),
                        });
                    }
                }
            }
            let mut first_files = Vec::new();
            for fingerprint in files {
                if let Some(bytes) = blobs.get(&fingerprint) {
                    if !carried.contains(&fingerprint) && listed.insert(fingerprint.clone()) {
                        first_files.push(File::of(bytes));
                    }
                }
            }
            Event::of(&kept.signed, kept.signature.as_deref(), &first).listing(&first_files)
        })
        .collect();
    let unnamed = blobs
        .keys()
        .filter(|key| !carried.contains(*key) && !listed.contains(*key))
        .count();
    (events, listed, unnamed)
}

/// Holds each entry of the file to a rule set that this boom knows: not
/// run, naming the first of a later one, before which the store's tables
/// would stop
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
fn check_rule_sets(file: &Path, entries: &[Kept]) -> Result<(), Failure> {
    let later = entries.iter().find_map(|kept| {
        entry::later_rule_set(&kept.signed, crate::judge::RULES).map(|rules| (kept.seq, rules))
    });
    match later {
        Some((seq, rules)) => Err(Failure::not_run(format!(
            "the ledger file {} holds entry {seq} of rule set {rules}, which this boom does not know: a newer boom moves it",
            file.display()
        ))),
        None => Ok(()),
    }
}

/// How the file judges each entry, by the judge's replay of its entries
/// with the bodies of its narratives: whether it counts, and why not.
fn judged_in_the_file(
    entries: &[Kept],
    blobs: &BTreeMap<String, Vec<u8>>,
) -> Vec<(bool, Option<String>)> {
    let (_, judgments) = crate::judge::replay_with(
        entries
            .iter()
            .map(|kept| (kept.seq, kept.signed.as_str(), kept.signature.as_deref())),
        |state, entry| {
            if let entry::Act::Proposed { claim, .. } = &entry.act {
                if claim.kind == crate::claim::Kind::Narrative {
                    if let Some(text) = claim
                        .body
                        .as_ref()
                        .and_then(|body| blobs.get(body))
                        .and_then(|bytes| String::from_utf8(bytes.clone()).ok())
                    {
                        state.paragraphs.insert(
                            claim.body.clone().unwrap_or_default(),
                            crate::narrative::held(&text),
                        );
                    }
                }
            }
        },
    );
    judgments
        .into_iter()
        .map(|(_, judgment)| (judgment.counted, judgment.reason))
        .collect()
}

/// How the store will judge each event, by the store's materializers
/// replayed in memory.
fn judged_in_the_store(events: &[Event]) -> Result<Vec<(bool, Option<String>)>, Failure> {
    let logged: Vec<Logged> = events
        .iter()
        .enumerate()
        .map(|(at, event)| Logged {
            number: at as u64 + 1,
            parent: at as u64,
            name: event.name.clone(),
            client: "import".to_owned(),
            session: "import".to_owned(),
            args: event.args(),
        })
        .collect();
    let replayed = ledger::replay(&logged)?;
    replayed
        .rows("SELECT counted, reason FROM judgments ORDER BY seq", &[])?
        .into_iter()
        .map(|row| Ok((row.get::<bool>(0)?, row.get::<Option<String>>(1)?)))
        .collect()
}

/// Refuses the ledger file `file` where an event of `events`, one for each of
/// `entries`, does not pass the check of a new entry, naming each such entry
/// by its number, its act and what fails, and no part of a value.
fn each_fits(file: &Path, entries: &[Kept], events: &[Event]) -> Result<(), Failure> {
    let unfit: Vec<String> = entries
        .iter()
        .zip(events)
        .filter_map(|(kept, event)| {
            let why = fit::check(event, Bodies::Moved, crate::checkers::own()).err()?;
            // An act is words like any other, so one that holds a secret is
            // not said.
            let act = serde_json::from_str::<serde_json::Value>(&kept.signed)
                .ok()
                .and_then(|entry| entry["act"].as_str().map(str::to_owned))
                .filter(|act| fit::holds_no_secret(act))
                .unwrap_or_else(|| "its act not given".to_owned());
            Some(format!("entry {}, {act}: {why}", kept.seq))
        })
        .collect();
    if unfit.is_empty() {
        return Ok(());
    }
    Err(Failure::refused(format!(
        "the ledger file {} holds entries that the store does not take, and nothing was moved: {}",
        file.display(),
        unfit.join("; ")
    )))
}

/// Moves the ledger file at `file` into the store at `location`, which
/// holds no entry, or only the file's first entries, each at its number
/// with the same act hash. Each entry of the file is held first to the check
/// of a new entry, but for the bodies, which are old
/// ([`Bodies::Moved`]), so a ledger moves whole or not at all.
pub fn import(file: &Path, location: &Location) -> Result<Moved, Failure> {
    let conn = open_to_read(file)?;
    let (entries, blobs) = read(&conn, file)?;
    drop(conn);
    check_chain(file, &entries)?;
    check_rule_sets(file, &entries)?;
    held_elsewhere(file, location, &entries)?;
    let (events, listed, unnamed) = events_of(&entries, &blobs);
    each_fits(file, &entries, &events)?;
    let before = judged_in_the_file(&entries, &blobs);
    let after = judged_in_the_store(&events)?;
    let differ: Vec<String> = entries
        .iter()
        .zip(before.iter().zip(&after))
        .filter(|(_, (before, after))| before.0 != after.0)
        .map(|(kept, (before, after))| {
            let words = |judged: &(bool, Option<String>)| match judged {
                (true, _) => "counts".to_owned(),
                (false, why) => format!("counts for nothing, {}", why.as_deref().unwrap_or("")),
            };
            format!(
                "entry {} {} in the file and {} in the store",
                kept.seq,
                words(before),
                words(after)
            )
        })
        .collect();
    if !differ.is_empty() {
        return Err(Failure::not_run(format!(
            "the ledger file {} would count differently in the store: {}",
            file.display(),
            differ.join("; ")
        )));
    }
    location.may_begin("boom import ledger")?;
    let mut store = Store::create_or_open(location)?;
    let held: Vec<(u64, String)> = store.read(|db| {
        Ok(store::log_entries(db)?
            .into_iter()
            .map(|logged| (logged.row.seq, entry::act_hash(&logged.row.signed)))
            .collect())
    })?;
    for (seq, act_hash) in &held {
        let same = entries.get(usize::try_from(*seq).unwrap_or(0).wrapping_sub(1));
        if same.is_none_or(|kept| entry::act_hash(&kept.signed) != *act_hash) {
            return Err(Failure::refused(format!(
                "the store at {location} holds an entry that the file does not: entry {seq}"
            )));
        }
    }
    // Each file that an event lists lies beside the store before the
    // first batch.
    store.files().keep(
        listed
            .iter()
            .filter_map(|fingerprint| blobs.get(fingerprint))
            .map(Vec::as_slice),
    )?;
    let from = held.len();
    for (at, batch) in events[from..].chunks(BATCH).enumerate() {
        let base = (from + at * BATCH) as u64;
        store.commit_at(base, batch)?;
    }
    let head = store.read(store::head_entry)?;
    Ok(Moved {
        entries: entries.len() as u64,
        moved: (entries.len() - from) as u64,
        unnamed,
        head,
    })
}
