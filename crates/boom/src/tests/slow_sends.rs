//! A commit through boom host that waits on the send of its file holds up no
//! other ask, and commits at the base that stands once the send ends
//! (a-call-that-can-wait-never-holds-a-queue). The cloud of each test holds
//! its answer to the ask for uploads until the test lets it go, so a test
//! waits on what happens and on no time.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Duration;

use boom::host::{self, Client, Committed, Host, Identity, Waits};
use serde_json::{json, Value};
use tokio::sync::Mutex;

use super::cloud::Cloud;
use super::fetches::pulled;
use super::sends::{file, listing, runtime, served, Machine};
use super::support;

/// The waits of these tests: a bound that no test comes near, since each
/// lets the cloud answer.
const LONG: Waits = Waits {
    bound: Duration::from_secs(25),
    between: Duration::from_secs(60),
    hold: Duration::from_secs(60),
};

/// How long a test waits for the cloud to be asked, before it fails.
const ASKED_WITHIN: Duration = Duration::from_secs(20);

/// A client of the machine's `boom host`.
fn client(machine: &Machine) -> Client {
    Client::connect(&host::socket(&machine.folder()), &Identity::own()).expect("boom host answers")
}

/// The commit of the proposal of `name`, which lists `files`, to `drive`
/// after the entry `base`, through a connection of its own.
fn commit(
    machine: &Machine,
    drive: &str,
    base: u64,
    name: &str,
    files: &[Vec<u8>],
) -> Result<Committed, boom::Failure> {
    let (name, args) = listing(name, files);
    client(machine).commit_raw(drive, base, vec![json!({"name": name, "args": args})])
}

/// The names of the claims that the store of `drive` holds, in the order of
/// the log, as boom host answers them.
fn claims(machine: &Machine, drive: &str) -> Vec<String> {
    client(machine)
        .read(drive, "SELECT signed FROM acts ORDER BY seq", &[])
        .unwrap()
        .rows
        .iter()
        .map(|row| {
            let signed: Value = serde_json::from_str(&row.get::<String>(0).unwrap()).unwrap();
            signed["claim"]["name"].as_str().unwrap().to_owned()
        })
        .collect()
}

/// Runs `test` on a thread of its own, while boom host answers.
async fn blocking<T: Send + 'static>(test: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(test).await.unwrap()
}

/// A machine whose `boom host` serves its socket, and whose cloud holds each
/// ask for uploads, with the word of each ask. The store of `d-1` holds one
/// entry already, since a store with none waits for the cloud's log.
fn slow() -> (Arc<Cloud>, Arc<Machine>, Receiver<()>, Vec<u8>) {
    let cloud = Arc::new(Cloud::start());
    let asked = cloud.hold_uploads();
    let machine = Arc::new(Machine::attached_to(&cloud));
    let listed = file(1);
    machine.keep("d-1", std::slice::from_ref(&listed));
    runtime().block_on(pulled(&machine, "d-1", 0, "first-claim", &[]));
    (cloud, machine, asked, listed)
}

/// Runs `during` while the commit of `slow-claim`, which lists a file, to
/// the store of `d-1` waits on its send, then lets the cloud answer:
/// what the commit answered. It fails where the commit was answered before.
fn while_a_send_waits(
    during: impl FnOnce(&Machine) + Send + 'static,
    after: impl FnOnce(&Machine, Committed) + Send + 'static,
) {
    let (cloud, machine, asked, listed) = slow();
    runtime().block_on(async {
        let (serving, stop) = served(&machine, machine.host(LONG));
        let on = machine.clone();
        blocking(move || {
            let sends = on.clone();
            let slow =
                std::thread::spawn(move || commit(&sends, "d-1", 1, "slow-claim", &[listed]));
            asked
                .recv_timeout(ASKED_WITHIN)
                .expect("the cloud is asked");
            during(&on);
            assert!(!slow.is_finished(), "the send ended before the other asks");
            cloud.answer_uploads();
            after(&on, slow.join().unwrap().unwrap());
        })
        .await;
        stop.cancel();
        serving.await.unwrap().unwrap();
        machine.end().await;
    });
}

#[test]
fn a_read_during_a_slow_send() {
    while_a_send_waits(
        |machine| {
            assert_eq!(claims(machine, "d-1"), ["first-claim"]);
            assert!(claims(machine, "d-2").is_empty());
        },
        |machine, committed| {
            assert_eq!(committed, Committed::Committed(2));
            assert_eq!(claims(machine, "d-1"), ["first-claim", "slow-claim"]);
        },
    );
}

/// Both commits that list no file are answered during the send, and the
/// store of `d-1` moved by one of them: the slow commit answers so, with the
/// number of its last event, and commits nothing.
#[test]
fn a_commit_during_a_slow_send() {
    while_a_send_waits(
        |machine| {
            for (drive, base) in [("d-1", 1), ("d-2", 0)] {
                assert_eq!(
                    commit(machine, drive, base, "quick-claim", &[]).unwrap(),
                    Committed::Committed(base + 1),
                    "{drive}"
                );
            }
        },
        |machine, committed| {
            assert_eq!(committed, Committed::Moved(2));
            assert_eq!(claims(machine, "d-1"), ["first-claim", "quick-claim"]);
        },
    );
}

/// An event that stops the tables comes from the sync during the send: the
/// commit is refused, naming that event, and nothing of it is committed.
#[test]
fn a_store_that_stops_during_a_send() {
    let (cloud, machine, asked, listed) = slow();
    runtime().block_on(async {
        let host = Arc::new(Mutex::new(machine.host(LONG)));
        let sends = host.clone();
        let slow = tokio::spawn(async move {
            host::commit(&sends, "d-1", 1, vec![listing("slow-claim", &[listed])]).await
        });
        blocking(move || {
            asked
                .recv_timeout(ASKED_WITHIN)
                .expect("the cloud is asked")
        })
        .await;
        let (name, args) = support::proposal_of("of-a-later-rule-set", boom::judge::RULES + 1);
        {
            let mut held = host.lock().await;
            let open = held.store("d-1").await.unwrap();
            let later = livestore_schema::EventInput::raw(name, args);
            open.commit(vec![later]).await.unwrap();
        }
        assert!(!slow.is_finished(), "the send ended before the event came");
        cloud.answer_uploads();
        let why = match slow.await.unwrap() {
            Err(boom::Failure::NotRun(why)) => why,
            answered => panic!("{answered:?}"),
        };
        assert!(
            why.contains("they stop before entry 2, v1.Proposed"),
            "{why}"
        );
        let mut held = host.lock().await;
        let open = held.store("d-1").await.unwrap();
        let events = open
            .log()
            .unwrap()
            .rows("SELECT name FROM eventlog", &[])
            .unwrap();
        assert_eq!(events.len(), 2, "{events:?}");
        held.shut().await;
        drop(held);
        machine.end().await;
    });
}

/// boom host, whose idle time is nothing here, does not end while a commit
/// waits on its send, though it looks each second whether to: it answers the
/// commit, and then ends as idle.
#[test]
fn a_send_longer_than_the_idle_time() {
    let (cloud, machine, asked, listed) = slow();
    runtime().block_on(async {
        let listener = host::bind(&machine.folder()).unwrap();
        let stop = machine.stop.child_token();
        let run = support::run_in(&machine.folder());
        // Until the commit's send began, the host has something to wait for.
        let began = Arc::new(AtomicBool::new(false));
        let has_begun = began.clone();
        let mut serving = tokio::spawn(host::serve_while(
            machine.host(LONG),
            run,
            listener,
            Duration::ZERO,
            stop,
            move |_: &Host| !has_begun.load(Ordering::SeqCst),
        ));
        let on = machine.clone();
        let slow =
            tokio::task::spawn_blocking(move || commit(&on, "d-1", 1, "slow-claim", &[listed]));
        blocking(move || {
            asked
                .recv_timeout(ASKED_WITHIN)
                .expect("the cloud is asked")
        })
        .await;
        began.store(true, Ordering::SeqCst);
        // It would end at its next look, a second away.
        let ended = tokio::time::timeout(Duration::from_secs(3), &mut serving).await;
        assert!(ended.is_err(), "it ended with a commit in hand");
        assert!(!slow.is_finished(), "the commit was answered with no send");
        cloud.answer_uploads();
        assert_eq!(slow.await.unwrap().unwrap(), Committed::Committed(2));
        serving.await.unwrap().unwrap();
        machine.end().await;
    });
}
