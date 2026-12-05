//! boom import ledger: an old ledger file moved whole into a drive's
//! store (ledger-move). Each file is built with the SQL of the store that
//! boom kept before, one SQLite file chained entry to entry.

use std::path::{Path, PathBuf};

use boom::claim::{Kind, Proposal};
use boom::entry::{Act, Actor, Entry};
use serde_json::json;

use super::support::{self, Place};

/// The tables of the store that boom kept before, which held the truth:
/// the log, chained, and the blobs it named.
const TRUTH: &str = "
CREATE TABLE log (
    seq INTEGER PRIMARY KEY,
    prev TEXT NOT NULL,
    hash TEXT NOT NULL,
    signed TEXT NOT NULL,
    signature TEXT
);
CREATE TABLE blobs (
    fingerprint TEXT PRIMARY KEY,
    bytes BLOB NOT NULL
);
";

/// An old ledger file, built entry by entry as boom wrote it.
struct Ledger {
    path: PathBuf,
    conn: rusqlite::Connection,
}

impl Ledger {
    fn new(place: &Place) -> Ledger {
        let path = place.dir.path().join("old/boom.sqlite");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        conn.execute_batch(TRUTH).unwrap();
        Ledger { path, conn }
    }

    /// Appends `entry`, signed by `key` where one is given, with `blobs`,
    /// chained to the entry before it; its signed part.
    fn append(&self, place: &Place, entry: &Entry, key: Option<&str>, blobs: &[&[u8]]) -> String {
        let signed = entry.signed_part();
        let signature = key.map(|key| {
            place
                .keys
                .sign_with(Path::new(key), "boom", signed.as_bytes())
        });
        let (seq, prev): (i64, String) = self
            .conn
            .query_row(
                "SELECT seq, hash FROM log ORDER BY seq DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap_or((0, boom::entry::GENESIS.to_owned()));
        let hash = boom::entry::hash(&prev, &signed, signature.as_deref());
        self.conn
            .execute(
                "INSERT INTO log (seq, prev, hash, signed, signature) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![seq + 1, prev, hash, signed, signature],
            )
            .unwrap();
        for bytes in blobs {
            self.blob(bytes);
        }
        signed
    }

    fn blob(&self, bytes: &[u8]) {
        self.conn
            .execute(
                "INSERT OR IGNORE INTO blobs (fingerprint, bytes) VALUES (?1, ?2)",
                rusqlite::params![boom::sha256_hex(bytes), bytes],
            )
            .unwrap();
    }

    fn arg(&self) -> String {
        support::path_arg(&self.path)
    }
}

/// An entry of rule set 1, the rule set of the boom that kept the file.
fn old(actor: Actor, act: Act) -> Entry {
    Entry {
        at: 1_763_424_000,
        rules: 1,
        read: None,
        actor,
        act,
    }
}

fn agent() -> Actor {
    Actor::Agent {
        provenance: "run-1".to_owned(),
    }
}

fn ada() -> Actor {
    Actor::Person("ada".to_owned())
}

/// A proposal of an invariant, with `body`.
fn proposal(name: &str, statement: &str, body: Option<&str>) -> Act {
    Act::Proposed {
        claim: Box::new(Proposal::new(
            Kind::Invariant,
            name,
            statement,
            Vec::new(),
            body.map(|body| boom::sha256_hex(body.as_bytes())),
            None,
            None,
        )),
        imported: None,
        attach: None,
    }
}

/// A file of ada's registration, a proposal with a body, and its signed
/// accept; ada's key and the version.
fn three(place: &Place) -> (Ledger, String, String) {
    let ledger = Ledger::new(place);
    let key = place.key("ada", 1);
    let registered = Act::Registered {
        person: "ada".to_owned(),
        key: boom::sign::key_line(&place.keys.public_key(Path::new(&key))),
        owner: true,
    };
    ledger.append(place, &old(ada(), registered), Some(&key), &[]);
    let act = proposal(
        "money-has-currency",
        "Every amount names its currency.",
        Some(support::BODY),
    );
    let version = match &act {
        Act::Proposed { claim, .. } => claim.version.clone(),
        _ => unreachable!(),
    };
    ledger.append(place, &old(agent(), act), None, &[support::BODY.as_bytes()]);
    ledger.append(
        place,
        &old(ada(), Act::accepted("money-has-currency", &version)),
        Some(&key),
        &[],
    );
    (ledger, key, version)
}

/// ledger-move, "A ledger moved" and "Each signature verifies".
#[test]
fn a_ledger_moved() {
    let place = Place::new();
    let (ledger, key, version) = three(&place);
    let file = ledger.arg();
    let rows: Vec<(String, Option<String>)> = {
        let mut statement = ledger
            .conn
            .prepare("SELECT signed, signature FROM log ORDER BY seq")
            .unwrap();
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let answer = place.json(&["import", "ledger", &file]);
    assert_eq!(answer["format"], "boom-import-ledger/1");
    assert_eq!(answer["entries"], 3);
    assert_eq!(answer["moved"], 3);
    assert_eq!(answer["head"], place.head());
    let log = place.log();
    assert_eq!(log.len(), 3);
    for (at, (entry, (signed, signature))) in log.iter().zip(&rows).enumerate() {
        assert_eq!(entry["number"], at + 1);
        assert_eq!(entry["signed"], signed.as_str());
        assert_eq!(entry["signature"], json!(signature));
        assert_eq!(entry["act_hash"], boom::sha256_hex(signed.as_bytes()));
        assert_eq!(entry["counted"], true, "{entry}");
    }
    boom::sign::verify(
        &place.keys.public_key(Path::new(&key)),
        log[2]["signed"].as_str().unwrap().as_bytes(),
        log[2]["signature"].as_str().unwrap(),
    )
    .unwrap();
    assert_eq!(place.status("money-has-currency", &version), "accepted");
    let target = format!("money-has-currency@{version}");
    assert_eq!(place.show(&target)["body"], support::BODY);
}

/// ledger-move, "A store that holds an entry".
#[test]
fn a_store_that_holds_an_entry() {
    let place = Place::new();
    let (ledger, _, _) = three(&place);
    place.made();
    let before = place.rows();
    let refused = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(refused.code, 2, "{refused:?}");
    assert!(
        refused
            .stderr
            .contains("holds an entry that the file does not"),
        "{refused:?}"
    );
    assert_eq!(place.rows(), before);
}

/// ledger-move, "A move that stopped goes on".
#[test]
fn a_move_that_stopped_goes_on() {
    let place = Place::new();
    let (ledger, _, _) = three(&place);
    // The store holds the file's first two entries.
    let first: Vec<boom::entry::Event> = {
        let mut statement = ledger
            .conn
            .prepare("SELECT signed, signature FROM log WHERE seq <= 2 ORDER BY seq")
            .unwrap();
        statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
            })
            .unwrap()
            .map(|row| {
                let (signed, signature) = row.unwrap();
                let blobs = if signed.contains("\"proposed\"") {
                    vec![boom::entry::Blob::of(support::BODY.as_bytes())]
                } else {
                    Vec::new()
                };
                boom::entry::Event::of(&signed, signature.as_deref(), &blobs)
            })
            .collect()
    };
    boom::store::Store::create_or_open(&place.location())
        .unwrap()
        .commit_events(&first)
        .unwrap();
    assert_eq!(place.log().len(), 2);
    let answer = place.json(&["import", "ledger", &ledger.arg()]);
    assert_eq!(answer["moved"], 1);
    let log = place.log();
    assert_eq!(log.len(), 3);
    assert_eq!(log[2]["act"], "accepted");
    assert_eq!(log[2]["counted"], true);
}

/// ledger-move, "Statuses kept".
#[test]
fn statuses_kept() {
    let place = Place::new();
    let (ledger, key, _) = three(&place);
    let act = proposal(
        "refund-within-payment",
        "A refund never exceeds the payment.",
        None,
    );
    let rejected = match &act {
        Act::Proposed { claim, .. } => claim.version.clone(),
        _ => unreachable!(),
    };
    ledger.append(&place, &old(agent(), act), None, &[]);
    ledger.append(
        &place,
        &old(
            ada(),
            Act::Rejected {
                versions: vec![boom::entry::Named {
                    name: "refund-within-payment".to_owned(),
                    version: rejected.clone(),
                }],
                reason: "Partial refunds are out of scope.".to_owned(),
            },
        ),
        Some(&key),
        &[],
    );
    // An accept with no signature, which counts for nothing.
    ledger.append(
        &place,
        &old(ada(), Act::accepted("refund-within-payment", &rejected)),
        None,
        &[],
    );
    place.json(&["import", "ledger", &ledger.arg()]);
    assert_eq!(place.status("refund-within-payment", &rejected), "rejected");
    let last = place.log().pop().unwrap();
    assert_eq!(last["counted"], false);
    assert_eq!(last["reason"], "a person's act needs their signature");
}

/// ledger-move, "An entry changed in the file".
#[test]
fn an_entry_changed_in_the_file() {
    let place = Place::new();
    let (ledger, _, _) = three(&place);
    ledger
        .conn
        .execute(
            "UPDATE log SET signed = replace(signed, 'its currency', 'any currency') WHERE seq = 2",
            [],
        )
        .unwrap();
    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("is altered: entry 2 "),
        "{outcome:?}"
    );
    assert!(!place.store_folder().join("eventlog.db").exists());
}

/// ledger-move, "The file read only" and "A blob that no entry names".
#[test]
fn the_file_read_only_and_a_blob_that_no_entry_names() {
    let place = Place::new();
    let (ledger, _, _) = three(&place);
    ledger.blob(b"A blob that no entry names.");
    let file = ledger.path.clone();
    drop(ledger);
    let before = std::fs::read(&file).unwrap();
    let answer = place.json(&["import", "ledger", &support::path_arg(&file)]);
    assert_eq!(std::fs::read(&file).unwrap(), before);
    assert_eq!(answer["unnamed_blobs"], 1);
    let blobs: i64 = place
        .sqlite()
        .query_row("SELECT count(*) FROM blobs", [], |row| row.get(0))
        .unwrap();
    assert_eq!(blobs, 1, "only the body the proposal names");
    let words = place.run(&["import", "ledger", &support::path_arg(&file)]);
    assert_eq!(words.code, 0, "{words:?}");
}

/// ledger-move, "Each moved entry counts as it did": an entry that names a
/// body the file does not hold counts in the file, and would count for
/// nothing in the store.
#[test]
fn an_entry_that_would_count_differently() {
    let place = Place::new();
    let ledger = Ledger::new(&place);
    let key = place.key("ada", 1);
    let registered = Act::Registered {
        person: "ada".to_owned(),
        key: boom::sign::key_line(&place.keys.public_key(Path::new(&key))),
        owner: true,
    };
    ledger.append(&place, &old(ada(), registered), Some(&key), &[]);
    let act = proposal(
        "money-has-currency",
        "Every amount names its currency.",
        Some("No body."),
    );
    ledger.append(&place, &old(agent(), act), None, &[]);
    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("entry 2 counts in the file"),
        "{outcome:?}"
    );
    let events: Value = place
        .run(&["log", "--json"])
        .stdout
        .parse::<String>()
        .map(|_| Value::Null)
        .unwrap();
    let _ = events;
    assert!(
        !place.store_folder().join("eventlog.db").exists() || place.run(&["log"]).code == 3,
        "the store holds no event"
    );
}
