//! The position that `boom acts`, `boom sends` and `boom intent acts` give
//! a reader is the log's last settled entry, so no entry that comes in
//! before one of this computer's is lost to it
//! (a-reader-keeps-its-own-position,
//! boom-acts-gives-each-act-on-an-origins-versions-after-a-readers-position).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use boom::host;
use boom::store::{Location, Starter};
use serde_json::{json, Value};
use weir_resident::kit;

use super::cloud::{self, Cloud};
use super::sends::{runtime, BRIEF};
use super::support::{copy_folder, end_host, path_arg, Place};

const DRIVE: &str = "d-1";
const ORIGIN: &str = "elaboration:boom/the-talk";

/// An origin of this machine that refuses every connection.
const REFUSING: &str = "http://127.0.0.1:9";

/// Starts `boom host` on a thread of the test, with its keys in memory.
fn start(folder: &Path, accounts: Option<&Path>) -> Result<host::Woken, boom::Failure> {
    let (at, accounts) = (folder.to_path_buf(), accounts.map(cloud::accounts));
    std::thread::spawn(move || host::run_with_waits(&at, accounts, BRIEF));
    host::answers(folder).map(|()| host::Woken::Answers(None))
}

/// The accounts folder of `place`.
fn accounts(place: &Place) -> PathBuf {
    let config = place.env.xdg_config_home.clone().unwrap();
    config.join("flume/accounts")
}

/// The answer of `args` on the drive [`DRIVE`].
fn on_drive(place: &Place, args: &[&str]) -> Value {
    let mut all = args.to_vec();
    all.extend(["--drive", DRIVE]);
    place.json(&all)
}

/// An agent's proposal of the invariant `name` from [`ORIGIN`]: its target.
fn proposed(place: &Place, name: &str) -> String {
    let answer = on_drive(
        place,
        &[
            "propose",
            "invariant",
            name,
            "It holds.",
            "--origin",
            ORIGIN,
            "--provenance",
            "run-1",
        ],
    );
    format!("{name}@{}", answer["version"].as_str().unwrap())
}

/// `boom acts` on [`ORIGIN`] after `after`.
fn acts(place: &Place, after: u64) -> Value {
    let after = after.to_string();
    on_drive(place, &["acts", "--origin", ORIGIN, "--after", &after])
}

/// `boom sends` after `after`.
fn sends(place: &Place, after: u64) -> Value {
    on_drive(place, &["sends", "--after", &after.to_string()])
}

/// The act and the entry of each act of an answer.
fn acted(answer: &Value) -> Vec<(&str, u64)> {
    answer["acts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|act| (act["act"].as_str().unwrap(), act["entry"].as_u64().unwrap()))
        .collect()
}

/// The entry of each send of an answer.
fn sent(answer: &Value) -> Vec<u64> {
    answer["sends"]
        .as_array()
        .unwrap()
        .iter()
        .map(|send| send["entry"].as_u64().unwrap())
        .collect()
}

/// Waits until `boom sends` gives `head` as the position.
fn settles_at(place: &Place, head: u64) {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        let answer = sends(place, 0);
        if answer["head"] == head {
            return;
        }
        assert!(Instant::now() < until, "not settled at {head}: {answer}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The events that the commands `acts` write on a copy of the drive's
/// store, as another computer with the same log writes them.
fn written_elsewhere(place: &Place, acts: &[&[&str]]) -> Vec<(String, Value)> {
    let folder = place.dir.path().join("elsewhere");
    let store = Location::new(&folder, DRIVE).store();
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    copy_folder(&Location::new(&place.store, DRIVE).store(), &store);
    let mut env = place.env.clone();
    env.xdg_config_home = Some(folder.join("config"));
    let events = || -> Vec<(String, Value)> {
        let log = rusqlite::Connection::open(store.join("eventlog.db")).unwrap();
        let mut statement = log
            .prepare("SELECT name, argsJson FROM eventlog ORDER BY seqNumGlobal")
            .unwrap();
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get::<_, String>(1)?)))
            .unwrap()
            .map(|row| {
                let (name, args) = row.unwrap();
                (name, serde_json::from_str(&args).unwrap())
            })
            .collect()
    };
    let before = events().len();
    let at = path_arg(&folder);
    for act in acts {
        let mut all = act.to_vec();
        all.extend(["--drive", DRIVE, "--store", &at]);
        let outcome = boom::cli::run_with_input(all, &place.keys, &env, &mut std::io::empty());
        assert_eq!(outcome.code, 0, "{act:?}: {outcome:?}");
    }
    events().split_off(before)
}

/// A withdrawal of this computer waits for the cloud, and a send back and a
/// send from the page come in before it: a reader that read meanwhile gets
/// both, and the withdrawal once the cloud holds it.
#[test]
fn an_entry_that_comes_in_before_one_that_waits() {
    let runtime = runtime();
    let object = runtime.block_on(kit::Cloud::serve());
    let cloud = Cloud::start();
    cloud.sync_with(&object.origin);
    let mut place = Place::new();
    let accounts = accounts(&place);
    cloud.attach(&accounts, "acc-1", &[DRIVE]);
    place.env.start_host = Starter(start);
    let ada = place.key("ada", 1);
    on_drive(&place, &["init", "--person", "ada", "--key", &ada]);
    let answered = proposed(&place, "sent-back");
    let withdrawn = proposed(&place, "withdrawn-here");
    let accepted = proposed(&place, "accepted-before");
    on_drive(&place, &["accept", &accepted, "--key", &ada]);
    for target in [&answered, &accepted] {
        let note = [
            "note",
            target,
            "--paragraph",
            "0",
            "Say when.",
            "--person",
            "ada",
        ];
        on_drive(&place, &note);
    }
    // The registration, three proposals, the accept and two notes.
    let settled = 7;
    settles_at(&place, settled);
    end_host(&place.store);
    let page = written_elsewhere(
        &place,
        &[
            &["reject", &answered, "--send-back", "--key", &ada],
            &["send"],
        ],
    );
    assert_eq!(page.len(), 2, "{page:?}");

    // This computer withdraws a version, and the cloud does not take it.
    object.hold_pushes_of(cloud::CLIENT);
    let withdraw = [
        "withdraw",
        &withdrawn,
        "--reason",
        "A duplicate.",
        "--provenance",
        "run-1",
    ];
    on_drive(&place, &withdraw);
    let waiting = settled + 1;
    let held_back = |when: &str| {
        let answer = acts(&place, 5);
        assert_eq!(answer["head"], settled, "{when}: {answer}");
        assert_eq!(answer["acts"], json!([]), "{when}");
        assert_eq!(answer["waits"], json!([answered]), "{when}");
        // A position that an unsettled entry gave moves back to one that
        // holds.
        let answer = sends(&place, waiting);
        assert_eq!(answer["head"], settled, "{when}: {answer}");
        let intents = on_drive(&place, &["intent", "acts"]);
        assert_eq!(intents["head"], settled, "{when}: {intents}");
        let after = waiting.to_string();
        let refused = place.run(&[
            "acts", "--origin", ORIGIN, "--after", &after, "--drive", DRIVE,
        ]);
        assert_eq!(refused.code, 2, "{when}: {refused:?}");
        assert_eq!(
            refused.stderr,
            "boom: refused: --after 8 names an entry that the cloud does not hold yet, whose number can still move: the last settled entry is 7\n",
            "{when}"
        );
    };
    held_back("while boom host runs");
    end_host(&place.store);
    held_back("with no boom host");

    // The page's two entries take the numbers after the reader's position.
    for (name, args) in page {
        object.write(&name, args);
    }
    start(&place.store, Some(&accounts)).unwrap();
    settles_at(&place, settled + 2);
    assert_eq!(acted(&acts(&place, settled)), [("sent_back", settled + 1)]);
    assert_eq!(sent(&sends(&place, settled)), [settled + 2]);

    // The cloud takes the withdrawal, which comes after them.
    object.let_pushes_go(cloud::CLIENT);
    settles_at(&place, settled + 3);
    assert_eq!(
        acted(&acts(&place, settled + 2)),
        [("withdrawn", settled + 3)]
    );
    end_host(&place.store);
}

/// The position that a store opened with no `boom host` gives, by what its
/// last sync left and what its accounts say.
#[test]
fn the_position_with_no_boom_host() {
    let place = Place::new();
    place.made();
    place.proposed("a-first", "It is the first.");
    place.proposed("a-second", "It is the second.");
    let accounts = accounts(&place);
    let head = || place.json(&["sends"])["head"].as_u64().unwrap();
    let synced_to = |entry: i64| {
        let log = place.eventlog();
        let changed = log
            .execute("UPDATE __livestore_sync_status SET head = ?1", [entry])
            .unwrap();
        assert_eq!(changed, 1);
    };
    assert_eq!(head(), 3, "no account names the drive");
    let host_toml = cloud::attach_at(&accounts, "acc-1", REFUSING, &["local"]);
    assert_eq!(head(), 0, "the drive never synced");
    synced_to(2);
    assert_eq!(head(), 2, "the drive synced up to entry 2");
    std::fs::write(&host_toml, "no attachment").unwrap();
    assert_eq!(head(), 2, "the account's host.toml does not read");
    std::fs::remove_file(&host_toml).unwrap();
    assert_eq!(head(), 3, "the drive left its account");
    // The log holds another entry at 3 than the tables, as where the tables
    // did not follow a pull yet.
    cloud::attach_at(&accounts, "acc-1", REFUSING, &["local"]);
    synced_to(3);
    assert_eq!(head(), 3, "the drive synced up to entry 3");
    place.alter_event(3, "It is the second.", "It is another.");
    assert_eq!(head(), 2, "the tables hold another entry 3 than the log");
}
