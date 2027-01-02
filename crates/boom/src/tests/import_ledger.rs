//! boom import ledger: an old ledger file moved whole into a drive's
//! store. Each file is built with the SQL of the store that boom kept
//! before, one SQLite file chained entry to entry.

use std::path::{Path, PathBuf};

use boom::claim::{Kind, Proposal};
use boom::entry::{Act, Actor, Entry};
use serde_json::json;

use super::fit::{refused_naming, run_of_40, token};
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
        Ledger::at(place.dir.path().join("old/boom.sqlite"))
    }

    /// An old ledger file where boom kept it, beside the stores.
    fn beside(place: &Place) -> Ledger {
        Ledger::at(place.store.join(boom::store::OLD_LEDGER))
    }

    fn at(path: PathBuf) -> Ledger {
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
        self.append_signed(place, &signed, key, blobs);
        signed
    }

    /// [`Ledger::append`] of the entry whose signed part is `signed`, as
    /// written.
    fn append_signed(&self, place: &Place, signed: &str, key: Option<&str>, blobs: &[&[u8]]) {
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
        let hash = boom::entry::hash(&prev, signed, signature.as_deref());
        self.conn
            .execute(
                "INSERT INTO log (seq, prev, hash, signed, signature) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![seq + 1, prev, hash, signed, signature],
            )
            .unwrap();
        for bytes in blobs {
            self.blob(bytes);
        }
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
        correlation: None,
    }
}

/// A file of ada's registration, a proposal with a body, and its signed
/// accept; ada's key and the version.
fn three(place: &Place) -> (Ledger, String, String) {
    three_in(place, Ledger::new(place))
}

/// The path of an old ledger file of `place` with the three entries of
/// [`three`].
pub(super) fn file_of_three(place: &Place) -> String {
    three(place).0.arg()
}

/// [`three`] in the file `ledger`.
fn three_in(place: &Place, ledger: Ledger) -> (Ledger, String, String) {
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

/// A ledger moved: each entry lands at its number with its signed part
/// and its signature as the file holds them, and each signature verifies.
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

/// A ledger moves into no store of a drive that an account's `host.toml`
/// names while the cloud cannot say that the drive's log is empty: refused,
/// and no entry is written.
#[test]
fn a_drive_whose_cloud_cannot_be_asked() {
    let mut place = Place::new();
    let (ledger, _, _) = three(&place);
    super::host::attached(&mut place, &[boom::store::LOCAL]);
    place.env.arrival_wait = boom::store::ArrivalWait(std::time::Duration::from_millis(200));
    let refused = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(refused.code, 2, "{refused:?}");
    assert!(
        refused.stderr.contains(boom::arrival::UNREACHED),
        "{refused:?}"
    );
    support::end_host(&place.store);
    let log = place.location().event_log();
    assert_eq!(boom::arrival::log_is_empty(&log), Some(true));
}

/// A move into a store that holds an entry that the file does not is
/// refused, and the store does not change.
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

/// A move that stopped goes on: where the store holds the file's first
/// entries, the move commits the rest.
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

/// The statuses are kept: each moved entry counts, or counts for
/// nothing with the same reason, as the file judges it.
#[test]
fn statuses_kept() {
    let place = Place::new();
    let (ledger, key, version) = three(&place);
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
                round: None,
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
    // How the file judges each entry, before the move.
    let rows: Vec<(u64, String, Option<String>)> = {
        let mut statement = ledger
            .conn
            .prepare("SELECT seq, signed, signature FROM log ORDER BY seq")
            .unwrap();
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let (_, in_the_file) = boom::judge::replay_with(
        rows.iter()
            .map(|(seq, signed, signature)| (*seq, signed.as_str(), signature.as_deref())),
        |_, _| {},
    );
    place.json(&["import", "ledger", &ledger.arg()]);
    assert_eq!(place.status("money-has-currency", &version), "accepted");
    assert_eq!(place.status("refund-within-payment", &rejected), "rejected");
    let log = place.log();
    assert_eq!(log.len(), in_the_file.len());
    for (entry, (seq, judged)) in log.iter().zip(&in_the_file) {
        assert_eq!(entry["number"], *seq);
        assert_eq!(entry["counted"], judged.counted, "{entry}");
        assert_eq!(entry["reason"], json!(judged.reason), "{entry}");
    }
    let last = log.last().unwrap();
    assert_eq!(last["counted"], false);
    assert_eq!(last["reason"], "a person's act needs their signature");
}

/// A file of more entries than a batch moves whole, in order, each at
/// its number.
#[test]
fn a_ledger_of_several_batches_moved() {
    let place = Place::new();
    let ledger = Ledger::new(&place);
    let key = place.key("ada", 1);
    let registered = Act::Registered {
        person: "ada".to_owned(),
        key: boom::sign::key_line(&place.keys.public_key(Path::new(&key))),
        owner: true,
    };
    ledger.append(&place, &old(ada(), registered), Some(&key), &[]);
    let count = 2 * boom::ledger_file::BATCH + 88;
    for at in 1..count {
        ledger.append(
            &place,
            &old(
                agent(),
                proposal(&format!("claim-{at}"), &format!("Claim {at} holds."), None),
            ),
            None,
            &[],
        );
    }
    let answer = place.json(&["import", "ledger", &ledger.arg()]);
    assert_eq!(answer["entries"], count);
    assert_eq!(answer["moved"], count);
    let log = place.log();
    assert_eq!(log.len(), count);
    let signed: Vec<String> = {
        let mut statement = ledger
            .conn
            .prepare("SELECT signed FROM log ORDER BY seq")
            .unwrap();
        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    for (at, (entry, signed)) in log.iter().zip(&signed).enumerate() {
        assert_eq!(entry["number"], at + 1);
        assert_eq!(entry["act_hash"], boom::sha256_hex(signed.as_bytes()));
        assert_eq!(entry["counted"], true, "{entry}");
    }
}

/// Two proposals of one body: the event of the first entry that names
/// the body carries it, and no later event does.
#[test]
fn a_blob_that_two_entries_name() {
    let place = Place::new();
    let (ledger, _, _) = three(&place);
    let act = proposal(
        "refund-within-payment",
        "A refund never exceeds the payment.",
        Some(support::BODY),
    );
    ledger.append(
        &place,
        &old(agent(), act),
        None,
        &[support::BODY.as_bytes()],
    );
    place.json(&["import", "ledger", &ledger.arg()]);
    let fingerprint = boom::sha256_hex(support::BODY.as_bytes());
    let carried: Vec<i64> = {
        let conn = place.eventlog();
        let mut statement = conn
            .prepare(
                "SELECT seqNumGlobal FROM eventlog WHERE argsJson LIKE ?1 ORDER BY seqNumGlobal",
            )
            .unwrap();
        statement
            .query_map([format!("%\"fingerprint\":\"{fingerprint}\"%")], |row| {
                row.get(0)
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert_eq!(
        carried,
        [2],
        "only the first entry that names it carries it"
    );
    let log = place.log();
    assert!(log.iter().all(|entry| entry["counted"] == true), "{log:?}");
    let shown = place.show("refund-within-payment");
    assert_eq!(shown["versions"][0]["status"], "proposed");
    let blobs: i64 = place
        .sqlite()
        .query_row("SELECT count(*) FROM blobs", [], |row| row.get(0))
        .unwrap();
    assert_eq!(blobs, 1);
}

/// A large file moves beside the store: a proposal whose origin names a
/// file of 700 000 bytes moves, its event lists the file and carries no
/// blob of it, and boom writes the file back.
#[test]
fn a_large_file_moved_beside_the_store() {
    let place = Place::new();
    let (ledger, _, _) = three(&place);
    let shot: Vec<u8> = (0..700_000u32).map(|at| (at % 251) as u8).collect();
    let fingerprint = boom::sha256_hex(&shot);
    let mut claim = Proposal::new(
        Kind::Invariant,
        "refund-within-payment",
        "A refund never exceeds the payment.",
        Vec::new(),
        None,
        None,
        None,
    );
    claim.origin = vec![boom::claim::Origin::File {
        name: "shot.png".to_owned(),
        fingerprint: fingerprint.clone(),
    }];
    claim.version = claim.fingerprint(None);
    ledger.append(
        &place,
        &old(
            agent(),
            Act::Proposed {
                claim: Box::new(claim),
                imported: None,
                attach: None,
                correlation: None,
            },
        ),
        None,
        &[&shot],
    );
    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let args: String = place
        .eventlog()
        .query_row(
            "SELECT argsJson FROM eventlog ORDER BY seqNumGlobal DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let args: serde_json::Value = serde_json::from_str(&args).unwrap();
    assert_eq!(args["blobs"], serde_json::json!([]));
    assert_eq!(
        args["files"],
        serde_json::json!([{"fingerprint": fingerprint, "size": 700_000}])
    );
    assert!(place.log().iter().all(|entry| entry["counted"] == true));
    let written = place.run(&["show", "--artifact", &fingerprint]);
    assert_eq!(written.code, 0, "{written:?}");
    assert_eq!(written.bytes.as_deref(), Some(shot.as_slice()));
}

/// Each moved entry counts as it did, so a move refuses an entry that
/// would count in the store and not in the file. A signed accept of rule
/// set 2 names the head of the tree that the store builds; the file has
/// no tree, so it counts for nothing there.
#[test]
fn an_entry_that_would_count_in_the_store_alone() {
    let place = Place::new();
    let (ledger, key, _) = three(&place);
    let act = proposal(
        "refund-within-payment",
        "A refund never exceeds the payment.",
        None,
    );
    let proposed = match &act {
        Act::Proposed { claim, .. } => claim.version.clone(),
        _ => unreachable!(),
    };
    ledger.append(&place, &old(agent(), act), None, &[]);
    // The leaves the store will build over the file's four entries, as
    // the move judges them.
    let signed: Vec<(String, Option<String>)> = {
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
    let leaves: Vec<String> = signed
        .iter()
        .enumerate()
        .map(|(at, (signed, signature))| {
            let event = boom::entry::Event::of(
                signed,
                signature.as_deref(),
                &if signed.contains(&boom::sha256_hex(support::BODY.as_bytes())) {
                    vec![boom::entry::Blob::of(support::BODY.as_bytes())]
                } else {
                    Vec::new()
                },
            );
            boom::tree::leaf(&boom::tree::Placed {
                number: at as u64 + 1,
                parent: at as u64,
                name: &event.name,
                client: "import",
                session: "import",
                args: &event.args(),
            })
        })
        .collect();
    let accept = Entry {
        at: 1_763_424_000,
        rules: boom::judge::READS,
        read: Some(boom::entry::Read {
            read_up_to: boom::entry::ReadUpTo {
                number: 4,
                head: boom::tree::root(&leaves),
            },
            signers_last_act: Some(boom::sha256_hex(signed[2].0.as_bytes())),
        }),
        actor: ada(),
        act: Act::accepted("refund-within-payment", &proposed),
    };
    ledger.append(&place, &accept, Some(&key), &[]);
    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("entry 5 counts for nothing")
            && outcome
                .stderr
                .contains("in the file and counts in the store"),
        "{outcome:?}"
    );
    assert!(!place.store_folder().join("eventlog.db").exists());
}

/// A file with entries that hold a secret's form is not moved: boom names
/// each by its number, its act and its field, repeats no part of a value and
/// makes no store.
#[test]
fn entries_that_hold_a_token_stop_the_move() {
    let place = Place::new();
    let ledger = Ledger::new(&place);
    let key = place.key("ada", 1);
    let registered = Act::Registered {
        person: "ada".to_owned(),
        key: boom::sign::key_line(&place.keys.public_key(Path::new(&key))),
        owner: true,
    };
    ledger.append(&place, &old(ada(), registered), Some(&key), &[]);
    let holding = proposal(
        "money-has-currency",
        &format!("Every amount names {}.", token()),
        None,
    );
    ledger.append(&place, &old(agent(), holding), None, &[]);
    let act = proposal(
        "refund-within-payment",
        "A refund never exceeds the payment.",
        None,
    );
    let version = match &act {
        Act::Proposed { claim, .. } => claim.version.clone(),
        _ => unreachable!(),
    };
    ledger.append(&place, &old(agent(), act), None, &[]);
    let rejected = Act::Rejected {
        versions: vec![boom::entry::Named {
            name: "refund-within-payment".to_owned(),
            version,
        }],
        reason: format!("It names {}.", token()),
        round: None,
    };
    ledger.append(&place, &old(ada(), rejected), Some(&key), &[]);

    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    refused_naming(
        &outcome,
        &[
            "entry 2, proposed: ",
            "statement`",
            "entry 4, rejected: ",
            "`/reason`",
        ],
        &token(),
    );
    assert!(!outcome.stderr.contains("entry 1,"), "{outcome:?}");
    assert!(!outcome.stderr.contains("entry 3,"), "{outcome:?}");
    assert!(!place.store_folder().exists());
}

/// A file whose entry 2 is a proposal with a field that boom does not know
/// is not moved: boom names the entry, its act and the field's place,
/// repeats no part of its value and makes no store.
#[test]
fn an_entry_with_a_field_that_boom_does_not_know_stops_the_move() {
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
        None,
    );
    let written = old(agent(), act).signed_part();
    let signed = written.replace(r#""claim":{"#, r#""colour":"ultramarine","claim":{"#);
    assert_ne!(signed, written);
    ledger.append_signed(&place, &signed, None, &[]);

    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    refused_naming(
        &outcome,
        &["entry 2, proposed: ", "/signed: /colour"],
        "ultramarine",
    );
    assert!(!outcome.stderr.contains("entry 1,"), "{outcome:?}");
    assert!(!place.store_folder().exists());
}

/// An old ledger moves with a path in a statement, a body that holds a long
/// mixed run, and each act on a key, each entry as the file holds it.
#[test]
fn an_old_ledger_with_each_act_on_a_key() {
    let place = Place::new();
    let ledger = Ledger::new(&place);
    let key = place.key("ada", 1);
    let second = place.key("ada-second", 2);
    let line = |key: &str| boom::sign::key_line(&place.keys.public_key(Path::new(key)));
    let registered = Act::Registered {
        person: "ada".to_owned(),
        key: line(&key),
        owner: true,
    };
    ledger.append(&place, &old(ada(), registered), Some(&key), &[]);
    let body = format!("# Money\n\nIt gives {}.\n", run_of_40());
    let act = proposal(
        "money-has-currency",
        "Every amount of /Users/ada/work/shop names its currency.",
        Some(&body),
    );
    ledger.append(&place, &old(agent(), act), None, &[body.as_bytes()]);
    for act in [
        Act::KeyAdded {
            person: "ada".to_owned(),
            key: line(&second),
        },
        Act::KeyRemoved {
            person: "ada".to_owned(),
            key: line(&second),
        },
    ] {
        ledger.append(&place, &old(ada(), act), Some(&key), &[]);
    }
    let held: Vec<(String, Option<String>)> = {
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

    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let moved: Vec<(String, Option<String>)> = place
        .log()
        .iter()
        .map(|entry| {
            (
                entry["signed"].as_str().unwrap().to_owned(),
                entry["signature"].as_str().map(str::to_owned),
            )
        })
        .collect();
    assert_eq!(moved, held);
    assert_eq!(
        place.event_names(),
        [
            "v1.Registered",
            "v1.Proposed",
            "v2.KeyAdded",
            "v2.KeyRemoved"
        ]
    );
    let version = place.show("money-has-currency")["versions"][0]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        place.show(&format!("money-has-currency@{version}"))["body"],
        body
    );
}

/// An entry changed in the file stops the move, exit 3, before any
/// store is made.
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

/// The move only reads the file, which stays as it was, and counts a
/// blob that no entry names without moving it.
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

/// Each moved entry counts as it did, so a move refuses an entry that
/// names a body the file does not hold: it counts in the file, and would
/// count for nothing in the store.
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
    // It judged before it made the store: the store holds no event.
    assert!(!place.store_folder().join("eventlog.db").exists());
}

/// A file with an entry of a rule set that boom does not know is not
/// moved, though entries follow it, and the store holds no event: its
/// tables would stop before that entry.
#[test]
fn an_entry_of_a_later_rule_set() {
    let place = Place::new();
    let (ledger, _, _) = three(&place);
    let later = boom::judge::RULES + 1;
    let refund = proposal(
        "refund-within-payment",
        "A refund never exceeds the payment.",
        None,
    );
    let newer = Entry {
        rules: later,
        ..old(agent(), refund)
    };
    ledger.append(&place, &newer, None, &[]);
    let cents = proposal("amounts-in-cents", "Every amount is kept in cents.", None);
    ledger.append(&place, &old(agent(), cents), None, &[]);
    let outcome = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains(&format!("holds entry 4 of rule set {later}")),
        "{outcome:?}"
    );
    assert!(!place.store_folder().join("eventlog.db").exists());
}

// One ledger, one drive's store

/// The drive whose store the ledger beside the stores is moved into.
const MOVED_INTO: &str = "boomdrive";

/// A drive of the same folder with no store.
const ANOTHER: &str = "afterthought";

/// The store of `drive` in the place's folder.
fn of_drive(place: &Place, drive: &str) -> boom::store::Location {
    place.location().of_drive(drive)
}

/// A three-entry ledger file beside the stores, moved into the store of
/// the drive `boomdrive`, with the store of the drive `local` made by
/// `boom init`, which holds another ledger.
fn moved_beside(place: &Place) -> Ledger {
    let (ledger, _, _) = three_in(place, Ledger::beside(place));
    let moved = place.run(&["import", "ledger", &ledger.arg(), "--drive", MOVED_INTO]);
    assert_eq!(moved.code, 0, "{moved:?}");
    place.made();
    ledger
}

/// A drive with no store is offered no other drive's ledger: the words
/// name the drive and the stores of the folder, by drive, with
/// `BOOM_DRIVE`, and the store that holds the ledger beside them, and
/// offer no move.
#[test]
fn a_drive_with_no_store_is_offered_no_other_drives_ledger() {
    let place = Place::new();
    let ledger = moved_beside(&place);
    let outcome = place.run(&["show", "money-has-currency", "--drive", ANOTHER]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let store = of_drive(&place, ANOTHER).store();
    let words = &outcome.stderr;
    assert!(
        words.contains(&format!(
            "no store at {} for the drive {ANOTHER}: boom init makes one.",
            support::path_arg(&store)
        )),
        "{words}"
    );
    assert!(
        words.contains(&format!(
            "The folder holds the store of each of these drives, which BOOM_DRIVE=<drive> reads: {MOVED_INTO}, local."
        )),
        "{words}"
    );
    assert!(
        words.contains(&format!(
            "The store of the drive {MOVED_INTO} holds the entries of {}.",
            ledger.arg()
        )),
        "{words}"
    );
    assert!(!words.contains("boom import ledger"), "{words}");
    assert!(!store.exists());
}

/// A move of a ledger whose entries the store of another drive holds is
/// refused, naming that store and its drive, and moves nothing.
#[test]
fn a_ledger_that_another_drives_store_holds() {
    let place = Place::new();
    let ledger = moved_beside(&place);
    let moved = of_drive(&place, MOVED_INTO);
    let log = |drive: &str| place.json(&["log", "--drive", drive]);
    let before = log(MOVED_INTO);
    let refused = place.run(&["import", "ledger", &ledger.arg(), "--drive", ANOTHER]);
    assert_eq!(refused.code, 2, "{refused:?}");
    assert!(
        refused.stderr.contains(&format!(
            "the store of the drive {MOVED_INTO} at {} holds the entries of {}: a ledger moves into one drive's store, and BOOM_DRIVE={MOVED_INTO} reads that one",
            support::path_arg(&moved.store()),
            ledger.arg()
        )),
        "{refused:?}"
    );
    assert!(!of_drive(&place, ANOTHER).store().exists());
    assert_eq!(log(MOVED_INTO), before);
}

/// A ledger that no store of the folder holds is offered to a drive with
/// no store, beside a store that holds another ledger, and moves into it.
#[test]
fn a_ledger_that_no_store_holds_is_offered() {
    let place = Place::new();
    let (ledger, _, _) = three_in(&place, Ledger::beside(&place));
    place.made();
    let outcome = place.run(&["show", "money-has-currency", "--drive", ANOTHER]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains(&format!(
            "no store at {} for the drive {ANOTHER}: boom import ledger {} moves that file into the store. The folder holds the store of each of these drives, which BOOM_DRIVE=<drive> reads: local.",
            support::path_arg(&of_drive(&place, ANOTHER).store()),
            ledger.arg()
        )),
        "{outcome:?}"
    );
    let answer = place.json(&["import", "ledger", &ledger.arg(), "--drive", ANOTHER]);
    assert_eq!(answer["moved"], 3);
}

/// Where a store of the folder does not read, no move goes on and no
/// move is offered: boom cannot tell whether that store holds the
/// ledger's entries.
#[test]
fn a_store_that_does_not_read() {
    let mut place = Place::new();
    place.env.store_wait = support::SHORT_WAIT;
    let (ledger, _, _) = three_in(&place, Ledger::beside(&place));
    let moved = place.run(&["import", "ledger", &ledger.arg()]);
    assert_eq!(moved.code, 0, "{moved:?}");
    let held = place.held_raw();
    let unread = format!(
        "the store of the drive local at {} did not read",
        support::path_arg(&place.store_folder())
    );
    let refused = place.run(&["import", "ledger", &ledger.arg(), "--drive", ANOTHER]);
    assert_eq!(refused.code, 3, "{refused:?}");
    assert!(refused.stderr.contains(&unread), "{refused:?}");
    assert!(
        refused.stderr.contains(&format!(
            "so boom cannot tell whether it holds the entries of {}",
            ledger.arg()
        )),
        "{refused:?}"
    );
    assert!(!of_drive(&place, ANOTHER).store().exists());
    let outcome = place.run(&["show", "money-has-currency", "--drive", ANOTHER]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(outcome.stderr.contains(&unread), "{outcome:?}");
    assert!(
        outcome.stderr.contains("boom init makes one"),
        "{outcome:?}"
    );
    assert!(
        !outcome.stderr.contains("boom import ledger"),
        "{outcome:?}"
    );
    drop(held);
}
