//! The Boom of a drive that a computer joins: the first command brings it
//! from the cloud through `boom host`, a command in the middle of the pull
//! says how far it is, and nothing writes a second first entry
//! (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up,
//! a-drives-boom-begins-once). Each
//! test's cloud is on 127.0.0.1, and each `boom host` on a thread of it.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use boom::host::{self, Client, Identity};
use boom::sign::{Key, Keys, Signer};
use boom::store::{ArrivalWait, Location, Starter};
use boom::{arrival, Failure};
use serde_json::{json, Value};
use weir_resident::health::{CloudSync, Heads, SyncFailure};
use weir_resident::kit;

use super::cloud::{self, Cloud, Tokens};
use super::hooks_store::{edit, started, FORGE, SLUICE};
use super::import_ledger::file_of_three;
use super::sends::{runtime, BRIEF};
use super::support::{end_any_host, end_host, Place};

const DRIVE: &str = "d-1";

/// An origin of this machine that refuses every connection.
const REFUSING: &str = "http://127.0.0.1:9";

/// How long a test waits for what the cloud's answers bring.
const SOON: Duration = Duration::from_secs(20);

/// Starts `boom host` on a thread of the test, with its keys in memory.
fn start(folder: &Path, accounts: Option<&Path>) -> Result<host::Woken, Failure> {
    let (at, accounts) = (folder.to_path_buf(), accounts.map(cloud::accounts));
    std::thread::spawn(move || host::run_with_waits(&at, accounts, BRIEF));
    host::answers(folder).map(|()| host::Woken::Answers(None))
}

/// The accounts folder of `place`.
fn accounts(place: &Place) -> PathBuf {
    let config = place.env.xdg_config_home.clone().unwrap();
    config.join("flume/accounts")
}

/// A computer with no store, whose commands start `boom host` on a thread.
fn computer() -> Place {
    let mut place = Place::new();
    place.env.start_host = Starter(start);
    place
}

/// The outcome of `args` on the drive [`DRIVE`].
fn on_drive(place: &Place, args: &[&str]) -> boom::cli::Outcome {
    let mut all = args.to_vec();
    all.extend(["--drive", DRIVE]);
    place.run(&all)
}

/// How many entries `boom log` gives, asserting that it answers.
fn entries(place: &Place) -> usize {
    let log = on_drive(place, &["log", "--json"]);
    assert_eq!(log.code, 0, "{log:?}");
    let log: Value = serde_json::from_str(&log.stdout).unwrap();
    log["entries"].as_array().unwrap().len()
}

/// Where the drive's store lies on the computer of `place`.
fn location(place: &Place) -> Location {
    Location::new(&place.store, DRIVE)
}

/// The events of a drive's log that another computer wrote: ada's
/// registration and two proposals.
fn log_elsewhere() -> Vec<(String, Value)> {
    let place = Place::new();
    let ada = place.key("ada", 1);
    let mut commands = vec![vec!["init", "--person", "ada", "--key", &ada]];
    for name in ["money-has-currency", "orders-are-paid-once"] {
        commands.push(vec![
            "propose",
            "invariant",
            name,
            "It holds.",
            "--repository",
            "shop",
            "--provenance",
            "run-1",
        ]);
    }
    for command in commands {
        let outcome = on_drive(&place, &command);
        assert_eq!(outcome.code, 0, "{command:?}: {outcome:?}");
    }
    let log = rusqlite::Connection::open(location(&place).event_log()).unwrap();
    let mut statement = log
        .prepare("SELECT name, argsJson FROM eventlog ORDER BY seqNumGlobal")
        .unwrap();
    let events: Vec<(String, Value)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get::<_, String>(1)?)))
        .unwrap()
        .map(|row| {
            let (name, args) = row.unwrap();
            (name, serde_json::from_str(&args).unwrap())
        })
        .collect();
    assert_eq!(events.len(), 3);
    events
}

/// The cloud of the account `acc-1`, whose drive [`DRIVE`] holds the three
/// entries of [`log_elsewhere`], and a computer that joined the drive.
struct Joined {
    // The object is served on it.
    _runtime: tokio::runtime::Runtime,
    object: kit::Cloud,
    cloud: Cloud,
    place: Place,
}

fn joined() -> Joined {
    let joined = joined_empty();
    for (name, args) in log_elsewhere() {
        joined.object.write(&name, args);
    }
    joined
}

/// [`joined`] with a brand-new drive, whose log in the cloud is empty.
fn joined_empty() -> Joined {
    let runtime = runtime();
    let object = runtime.block_on(kit::Cloud::serve());
    let cloud = Cloud::start();
    cloud.sync_with(&object.origin);
    let place = computer();
    cloud.attach(&accounts(&place), "acc-1", &[DRIVE]);
    Joined {
        _runtime: runtime,
        object,
        cloud,
        place,
    }
}

impl Drop for Joined {
    fn drop(&mut self) {
        end_any_host(&self.place.store);
    }
}

/// Asserts that `outcome` is not run, in one line, that tells nobody to make
/// a store.
fn not_run_in_one_line(outcome: &boom::cli::Outcome) {
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert_eq!(outcome.stdout, "", "{outcome:?}");
    assert_eq!(outcome.stderr.lines().count(), 1, "{outcome:?}");
    assert!(!outcome.stderr.contains("boom init"), "{outcome:?}");
}

/// Asserts that `init` opened the Boom of the drive that the cloud holds,
/// of `entries` entries and the first owner ada, and wrote nothing.
fn says_it_has_its_boom(init: &boom::cli::Outcome, entries: usize) {
    assert_eq!(init.code, 0, "{init:?}");
    for words in [
        "already has its Boom in the cloud",
        "first owner ada",
        "Nothing was written",
        &format!("{entries} entr"),
    ] {
        assert!(init.stdout.contains(words), "{words}: {init:?}");
    }
}

/// Runs a query on the drive until it says `words`: each is not run until
/// then, in one line.
fn says(place: &Place, words: &str) -> String {
    let until = Instant::now() + SOON;
    loop {
        let query = on_drive(place, &["query", "--repository", "shop"]);
        not_run_in_one_line(&query);
        if query.stderr.contains(words) {
            return query.stderr;
        }
        assert!(Instant::now() < until, "not {words:?}: {query:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The first command on a computer that joined the drive, a read, starts
/// `boom host`, which makes the store and brings the whole log.
#[test]
fn a_joined_computers_first_command() {
    let joined = joined();
    let place = &joined.place;
    assert!(!place.store.exists());
    assert_eq!(entries(place), 3);
    assert!(!location(place).arriving(), "the store is whole");
    end_host(&place.store);
    // The copy holds the log, and a read of it needs no boom host.
    assert_eq!(entries(place), 3);
    assert!(!end_any_host(&place.store), "a read started a boom host");
}

/// A drive that starts over with its store put aside gets the cloud's whole
/// log again, and no second first entry.
#[test]
fn a_store_put_aside() {
    let joined = joined();
    let place = &joined.place;
    assert_eq!(entries(place), 3);
    end_host(&place.store);
    let aside = place.dir.path().join("aside");
    std::fs::rename(location(place).store(), aside).unwrap();
    let ada = place.key("ada", 1);
    let init = on_drive(place, &["init", "--person", "ada", "--key", &ada]);
    says_it_has_its_boom(&init, 3);
    assert_eq!(entries(place), 3);
}

/// The first command may write: its proposal follows the cloud's entries.
#[test]
fn a_joined_computers_first_write() {
    let joined = joined();
    let proposed = on_drive(
        &joined.place,
        &[
            "propose",
            "invariant",
            "refunds-name-an-order",
            "Every refund names its order.",
            "--provenance",
            "run-2",
        ],
    );
    assert_eq!(proposed.code, 0, "{proposed:?}");
    assert_eq!(entries(&joined.place), 4);
}

/// While the first pull runs, a command says how far it is and gives
/// nothing of the part that came, neither alone nor through `boom host`,
/// also once the `boom host` that pulled has ended. The next one that
/// reaches the cloud has the rest.
#[test]
fn a_command_while_the_pull_runs() {
    let mut joined = joined();
    joined.place.env.arrival_wait = ArrivalWait(Duration::from_millis(200));
    joined.object.hold_past(cloud::CLIENT, 2);
    let place = &joined.place;
    says(place, "is still arriving, 2 of 3 entries so far");

    // A command of an older boom reads and commits with no ask of its own.
    let mut client = Client::connect(&host::socket(&place.store), &Identity::own()).unwrap();
    let still = |answered: Result<(), Failure>| match answered {
        Err(Failure::NotRun(why)) => assert!(why.contains("still arriving"), "{why}"),
        answered => panic!("{answered:?}"),
    };
    still(client.read(DRIVE, "SELECT 1", &[]).map(|_| ()));
    let event = json!({"name": "v1.Proposed", "args": {}});
    still(client.commit_raw(DRIVE, 2, vec![event]).map(|_| ()));
    drop(client);

    let ada = place.key("ada", 1);
    let init = on_drive(place, &["init", "--person", "ada", "--key", &ada]);
    not_run_in_one_line(&init);
    assert!(init.stderr.contains("still arriving"), "{init:?}");

    end_host(&place.store);
    assert!(location(place).arriving(), "the part keeps its mark");
    joined.object.hold_past(cloud::CLIENT, 100);
    joined.place.env.arrival_wait = ArrivalWait(SOON);
    assert_eq!(entries(&joined.place), 3);
}

/// The hooks of a session wait for nothing and say nothing, before the
/// first command and in the middle of the pull, and start no `boom host`.
#[test]
fn a_session_in_the_middle_of_the_pull() {
    let mut joined = joined();
    joined.place.env.boom_drive = Some(DRIVE.to_owned());
    joined.place.env.arrival_wait = ArrivalWait(Duration::from_millis(200));
    let place = &joined.place;
    let folder = place.repository("sluice", Some(SLUICE));
    let silent = |when: &str| {
        for (event, given) in [
            ("session-start", started("s-1", &folder, "startup")),
            ("pre-tool-use", edit("s-1", &folder, FORGE, "x")),
        ] {
            let outcome = boom::cli::run_with_input(
                ["hook", event, "--store", &place.store_arg()],
                &place.keys,
                &place.env,
                &mut given.to_string().as_bytes(),
            );
            let said = (
                outcome.code,
                outcome.stdout.as_str(),
                outcome.stderr.as_str(),
            );
            assert_eq!(said, (0, "", ""), "{when}, {event}");
        }
    };
    silent("with no store");
    assert!(!place.store.exists(), "a hook makes no store");
    joined.object.hold_past(cloud::CLIENT, 2);
    says(place, "2 of 3 entries so far");
    silent("in the middle of the pull");
}

/// Where the cloud cannot be reached, a command says so, `boom init`
/// refuses, and what is left is no store: once no account names the drive,
/// `boom init` makes its store.
#[test]
fn the_cloud_away() {
    let place = computer();
    let host_toml = cloud::attach_at(&accounts(&place), "acc-1", REFUSING, &[DRIVE]);
    let said = says(&place, "has not reached the cloud");
    assert!(said.contains(REFUSING), "{said}");
    let ada = place.key("ada", 1);
    let init = ["init", "--person", "ada", "--key", &ada];
    let refused = on_drive(&place, &init);
    assert_eq!(refused.code, 2, "{refused:?}");
    assert_eq!(
        refused.stderr,
        "boom: refused: Boom can't reach this drive's store in the cloud, so it can't tell whether the drive already has a Boom. Try again once this computer is online.\n"
    );
    assert!(location(&place).arriving());
    // A drive beside it names no store of this one.
    let other = place.run(&["log", "--drive", "d-2"]);
    assert_eq!(other.code, 3, "{other:?}");
    assert!(!other.stderr.contains(DRIVE), "{other:?}");

    end_host(&place.store);
    std::fs::remove_file(host_toml).unwrap();
    let made = on_drive(&place, &init);
    assert_eq!(made.code, 0, "{made:?}");
    assert_eq!(entries(&place), 1);
}

/// A computer that holds its Boom goes on while the cloud is away, as on a
/// train: it reads, it writes, and what it wrote waits to be sent.
#[test]
fn the_cloud_away_from_a_computer_that_has_its_boom() {
    let joined = joined();
    let place = &joined.place;
    assert_eq!(entries(place), 3);
    end_host(&place.store);
    cloud::attach_at(&accounts(place), "acc-1", REFUSING, &[DRIVE]);
    for (at, name) in ["refunds-name-an-order", "orders-have-a-buyer"]
        .into_iter()
        .enumerate()
    {
        let proposed = on_drive(
            place,
            &[
                "propose",
                "invariant",
                name,
                "It holds.",
                "--provenance",
                "run-2",
            ],
        );
        assert_eq!(proposed.code, 0, "{proposed:?}");
        assert_eq!(entries(place), 4 + at);
    }
    assert!(!location(place).arriving(), "the store is whole");
    let mut client = Client::connect(&host::socket(&place.store), &Identity::own()).unwrap();
    let answered = client.read(DRIVE, "SELECT 1", &[]).unwrap();
    assert_eq!(answered.fixed, 3, "the two proposals wait to be sent");
    drop(client);
    let ada = place.key("ada", 1);
    let init = on_drive(place, &["init", "--person", "ada", "--key", &ada]);
    says_it_has_its_boom(&init, 5);
}

/// Where the cloud refuses the computer's key, a command names the way on,
/// and once the computer is attached again the same `boom host` brings the
/// Boom, with no wait for the hour of the refusal.
#[test]
fn a_refused_key() {
    let joined = joined();
    let place = &joined.place;
    joined.cloud.tokens(Tokens::Refused);
    let said = says(place, "the cloud refused this computer's key");
    assert!(said.contains("flume host attach"), "{said}");
    let ada = place.key("ada", 1);
    let init = on_drive(place, &["init", "--person", "ada", "--key", &ada]);
    assert_eq!(init.code, 2, "{init:?}");
    assert!(init.stderr.contains("flume host attach"), "{init:?}");
    joined.cloud.tokens(Tokens::Given);
    std::fs::remove_file(accounts(place).join("acc-1").join(host::HOST_TOML)).unwrap();
    joined.cloud.attach(&accounts(place), "acc-2", &[DRIVE]);
    assert_eq!(entries(place), 3);
}

/// `boom init` on a drive whose log the cloud holds brings that log, says
/// so and writes nothing, whoever runs it and with no key asked.
#[test]
fn init_on_a_drive_that_has_its_boom() {
    let joined = joined();
    let place = &joined.place;
    let bo = place.key("bo", 2);
    let init = on_drive(place, &["init", "--person", "bo", "--key", &bo]);
    says_it_has_its_boom(&init, 3);
    let json = on_drive(place, &["init", "--person", "bo", "--key", &bo, "--json"]);
    let answer: Value = serde_json::from_str(&json.stdout).unwrap();
    assert_eq!(answer["format"], "boom-init/1");
    assert_eq!(answer["opened"], true);
    assert_eq!(answer["entries"], 3);
    assert_eq!(answer["first_owner"], "ada");
    assert_eq!(entries(place), 3);
    assert!(joined.object.pushes_of(cloud::CLIENT).is_empty());
}

/// `boom init` on a drive whose log the cloud says is empty writes its
/// first entry, which the cloud then holds.
#[test]
fn init_on_a_drive_whose_log_is_empty() {
    let joined = joined_empty();
    let place = &joined.place;
    let query = on_drive(place, &["query", "--repository", "shop"]);
    assert_eq!(query.code, 3, "{query:?}");
    assert!(query.stderr.contains("boom init makes one"), "{query:?}");
    let ada = place.key("ada", 1);
    let init = on_drive(place, &["init", "--person", "ada", "--key", &ada]);
    assert_eq!(init.code, 0, "{init:?}");
    assert!(init.stdout.contains("ada is the first owner"), "{init:?}");
    assert_eq!(entries(place), 1);
    assert_eq!(joined.object.log().len(), 1);
    assert_eq!(joined.object.pushes_of(cloud::CLIENT), [[1]]);
}

/// Two computers write a first entry at the same moment: the cloud takes
/// ada's from another computer while it has bo's in hand, so this computer
/// drops bo's, which no log ever holds, and opens the drive's Boom.
#[test]
fn two_first_entries_at_the_same_moment() {
    let joined = joined_empty();
    let place = &joined.place;
    let (name, args) = log_elsewhere().swap_remove(0);
    let bo = place.key("bo", 2);
    let object = &joined.object;
    object.hold_pushes_of(cloud::CLIENT);
    let init = std::thread::scope(|scope| {
        scope.spawn(move || {
            let until = Instant::now() + SOON;
            while object.pushes_of(cloud::CLIENT).is_empty() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
            object.write(&name, args);
            object.let_pushes_go(cloud::CLIENT);
        });
        on_drive(place, &["init", "--person", "bo", "--key", &bo])
    });
    says_it_has_its_boom(&init, 1);
    assert_eq!(object.aheads_of(cloud::CLIENT), 1);
    // What this computer writes next follows ada's entry, with no word of
    // bo's between them.
    let proposed = on_drive(
        place,
        &[
            "propose",
            "invariant",
            "refunds-name-an-order",
            "Every refund names its order.",
            "--provenance",
            "run-2",
        ],
    );
    assert_eq!(proposed.code, 0, "{proposed:?}");
    let log = on_drive(place, &["log", "--json"]);
    assert!(log.stdout.contains("ada"), "{log:?}");
    assert!(!log.stdout.contains("\"bo\""), "{log:?}");
    assert_eq!(entries(place), 2);
}

/// Another computer's first entry that comes while the person's key signs
/// this one's: the signed entry is dropped, and the drive's Boom opened.
#[test]
fn a_first_entry_while_the_key_signs() {
    /// The test's keys, which run `call` once when a key is asked for.
    struct Meanwhile<'a> {
        keys: &'a dyn Keys,
        call: std::cell::RefCell<Option<Box<dyn FnOnce() + 'a>>>,
    }
    impl Keys for Meanwhile<'_> {
        fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
            if let Some(call) = self.call.borrow_mut().take() {
                call();
            }
            self.keys.signer(key)
        }
    }
    let joined = joined_empty();
    let place = &joined.place;
    let (name, args) = log_elsewhere().swap_remove(0);
    let bo = place.key("bo", 2);
    let keys = Meanwhile {
        keys: &place.keys,
        call: std::cell::RefCell::new(Some(Box::new(|| {
            joined.object.write(&name, args);
        }))),
    };
    let init = place.run_with(
        &keys,
        &["init", "--person", "bo", "--key", &bo, "--drive", DRIVE],
    );
    says_it_has_its_boom(&init, 1);
    assert_eq!(entries(place), 1);
}

/// Makes a store of the drive on the computer of `joined` before an account
/// names the drive there: bo's registration and one proposal. The account
/// then names it.
fn began_alone(joined: &mut Joined) {
    let host_toml = accounts(&joined.place).join("acc-1").join(host::HOST_TOML);
    std::fs::remove_file(host_toml).unwrap();
    let place = &joined.place;
    let bo = place.key("bo", 2);
    for command in [
        vec!["init", "--person", "bo", "--key", &bo],
        vec![
            "propose",
            "invariant",
            "refunds-name-an-order",
            "Every refund names its order.",
            "--provenance",
            "run-2",
        ],
    ] {
        let outcome = on_drive(place, &command);
        assert_eq!(outcome.code, 0, "{command:?}: {outcome:?}");
    }
    joined.cloud.attach(&accounts(place), "acc-1", &[DRIVE]);
    joined.place.env.arrival_wait = ArrivalWait(SOON);
}

/// The cloud refuses the first entry of a store that this computer began
/// alone, as the drive's log begins with ada's: the store is set aside whole,
/// the drive's Boom is opened, one command says where the other lies, and
/// nothing of it is in the drive's log.
#[test]
fn a_second_first_entry_that_the_cloud_refuses() {
    let mut joined = joined();
    began_alone(&mut joined);
    let place = &joined.place;
    let bo = place.key("bo", 2);
    let init = on_drive(place, &["init", "--person", "bo", "--key", &bo]);
    says_it_has_its_boom(&init, 3);
    let asides: Vec<PathBuf> = std::fs::read_dir(place.store.join(boom::beginning::ASIDE))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let [aside] = asides.as_slice() else {
        panic!("one store set aside: {asides:?}");
    };
    let aside = aside.display().to_string();
    assert!(init.stderr.contains(&aside), "{init:?}");
    assert_eq!(init.stderr.lines().count(), 1, "{init:?}");

    // With no `--json`, standard error holds only what boom has to tell.
    let told = on_drive(place, &["log"]);
    assert_eq!((told.code, told.stderr.as_str()), (0, ""), "told once");
    let log = on_drive(place, &["log", "--json"]);
    assert_eq!(log.code, 0, "{log:?}");
    assert!(!log.stdout.contains("\"bo\""), "{log:?}");
    assert_eq!(entries(place), 3);
    assert_eq!(joined.object.log().len(), 3);
    assert_eq!(joined.object.pushes_of(cloud::CLIENT), [[1]]);

    let kept = boom::cli::run_with_input(
        ["log", "--json", "--drive", DRIVE, "--store", &aside],
        &place.keys,
        &place.env,
        &mut std::io::empty(),
    );
    assert_eq!(kept.code, 0, "{kept:?}");
    assert!(kept.stdout.contains("\"bo\""), "{kept:?}");
    let kept: Value = serde_json::from_str(&kept.stdout).unwrap();
    assert_eq!(kept["entries"].as_array().unwrap().len(), 2);
}

/// The cloud takes the first entry of a store that this computer began
/// alone, where the drive's log is empty: the rest of the store follows it,
/// each entry once, and nothing is set aside.
#[test]
fn a_store_begun_alone_whose_drive_joins() {
    let mut joined = joined_empty();
    began_alone(&mut joined);
    let place = &joined.place;
    let bo = place.key("bo", 2);
    let init = on_drive(place, &["init", "--person", "bo", "--key", &bo]);
    assert_eq!((init.code, init.stderr.as_str()), (0, ""), "{init:?}");
    assert!(init.stdout.contains("first owner bo"), "{init:?}");
    let until = Instant::now() + SOON;
    while joined.object.log().len() < 2 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(joined.object.log().len(), 2);
    assert_eq!(entries(place), 2);
    assert!(!place.store.join(boom::beginning::ASIDE).exists());
}

/// `boom import ledger` moves a file into a drive whose log the cloud says
/// is empty, and into none whose log holds another entry.
#[test]
fn a_ledger_and_the_clouds_log() {
    let empty = joined_empty();
    let file = file_of_three(&empty.place);
    let moved = on_drive(&empty.place, &["import", "ledger", &file]);
    assert_eq!(moved.code, 0, "{moved:?}");
    assert_eq!(entries(&empty.place), 3);

    let held = joined();
    let file = file_of_three(&held.place);
    let refused = on_drive(&held.place, &["import", "ledger", &file]);
    assert_eq!(refused.code, 2, "{refused:?}");
    assert_eq!(entries(&held.place), 3);
    assert_eq!(held.object.log().len(), 3);
}

/// An empty event log that a person laid by hand is taken as no store: the
/// next command brings the Boom into it.
#[test]
fn an_empty_log_laid_by_hand() {
    let joined = joined();
    let log = location(&joined.place).event_log();
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(&log, b"").unwrap();
    assert_eq!(arrival::log_is_empty(&log), Some(true));
    assert_eq!(entries(&joined.place), 3);
    end_host(&joined.place.store);
    assert_eq!(arrival::log_is_empty(&log), Some(false));
}

/// An account's `host.toml` that does not read: nothing says whether the
/// account holds the drive, so nothing offers or writes a first entry.
#[test]
fn an_account_that_does_not_read() {
    let place = computer();
    let folder = accounts(&place).join("acc-1");
    std::fs::create_dir_all(&folder).unwrap();
    let host_toml = folder.join(host::HOST_TOML);
    std::fs::write(&host_toml, "no attachment").unwrap();
    let named = host_toml.display().to_string();
    let query = on_drive(&place, &["query", "--repository", "shop"]);
    not_run_in_one_line(&query);
    assert!(query.stderr.contains(&named), "{query:?}");
    let ada = place.key("ada", 1);
    let init = on_drive(&place, &["init", "--person", "ada", "--key", &ada]);
    assert_eq!(init.code, 2, "{init:?}");
    assert!(init.stderr.contains(&named), "{init:?}");
    assert!(!place.store.exists());
}

/// A sync with the cloud that had no answer yet.
fn sync() -> CloudSync {
    CloudSync {
        connected: false,
        waiting: 0,
        caught_up: false,
        heads: Heads::default(),
        last_error: None,
        token_refusal: None,
        push_refusal: None,
        facts_refusal: None,
        last_answer: None,
        head_refusal: None,
        proof: None,
    }
}

/// The line of each state of an arrival: how far it is, or what stops it
/// and the way on.
#[test]
fn the_line_of_each_state() {
    let said = |sync: &CloudSync| {
        let words = arrival::words(DRIVE, sync, "https://cloud.example");
        assert_eq!(words.lines().count(), 1, "{words}");
        words
    };
    // Before weir has given up its first tries, it names no failure.
    assert_eq!(
        said(&sync()),
        "the Boom of the drive d-1 is not whole on this computer yet, and this computer has not reached the cloud at https://cloud.example: run the command again once it can."
    );
    let connected = CloudSync {
        connected: true,
        ..sync()
    };
    assert!(said(&connected).contains("has not said yet how many entries it holds"));
    let part = CloudSync {
        connected: true,
        heads: Heads {
            object: Some(10_266),
            copy: 4_000,
        },
        ..sync()
    };
    assert_eq!(
        said(&part),
        "the Boom of the drive d-1 is still arriving, 4000 of 10266 entries so far: run the command again in a moment"
    );
    let lost = CloudSync {
        connected: false,
        last_error: Some(SyncFailure {
            words: "the socket\nclosed".to_owned(),
            at: time::OffsetDateTime::UNIX_EPOCH,
        }),
        ..part
    };
    let words = said(&lost);
    assert!(words.contains("4000 of 10266 entries"), "{words}");
    assert!(words.ends_with("the socket closed"), "{words}");
    let refused = |kind: &str| {
        said(&CloudSync {
            token_refusal: Some(format!(
                "the sync of boom_d-1 asks for no token for an hour after the cloud's refusal: a token with https://cloud.example was refused 404, `{kind}`: The words of the cloud."
            )),
            ..sync()
        })
    };
    let left = refused("drive");
    assert!(left.contains("does not hold the drive any more"), "{left}");
    assert!(left.contains("flume host attach"), "{left}");
    for kind in ["key", "removed"] {
        let key = refused(kind);
        assert!(key.contains("refused this computer's key"), "{key}");
        assert!(key.contains("flume host attach"), "{key}");
    }
}
