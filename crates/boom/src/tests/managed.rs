//! `boom host --managed`, which the computer's service manager starts: it
//! takes the place of a boom host that a command started, with no write lost
//! and none written twice, waits for one that does not end, leaves a newer
//! one alone, and never ends for being idle
//! (the-service-manager-starts-each-resident,
//! an-older-client-never-ends-a-newer-resident).

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use boom::host::{self, Client, Committed, Found, Greeted, Host, Hosted, Log, Resident, Waits};
use boom::managed::{self, Ended, Wait};
use boom::Failure;
use serde_json::{json, Value};
use weir_resident::kit::{self, Setup};

use super::cloud::{self, Cloud};
use super::resident::{of, Lines, Running};
use super::sends::{file, listing, runtime, Machine};
use super::support::{self, Place};

/// A wait whose bound passes at once, for a test that sees what comes after.
const BRIEF: Wait = Wait {
    bound: Duration::from_millis(200),
    later: Duration::from_millis(50),
};

/// Waits of the sends that no test comes near.
const LONG: Waits = Waits {
    bound: Duration::from_secs(25),
    between: Duration::from_secs(60),
    hold: Duration::from_secs(60),
};

/// Returns once `holds`, and fails the test after 20 seconds.
fn until(what: &str, holds: impl Fn() -> bool) {
    let since = Instant::now();
    while !holds() {
        assert!(since.elapsed() < Duration::from_secs(20), "never: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A managed `boom host` on a thread of the test, its log in memory.
struct Managed {
    folder: PathBuf,
    lines: Lines,
    thread: Option<JoinHandle<Result<Ended, Failure>>>,
}

impl Managed {
    fn start(folder: &Path, version: &str, wait: Wait) -> Managed {
        Managed::attached(folder, version, wait, None)
    }

    fn attached(folder: &Path, version: &str, wait: Wait, accounts: Option<PathBuf>) -> Managed {
        let lines = Lines::default();
        let resident = Resident {
            identity: of(Some(version)),
            log: Log::to(lines.clone()),
            managed: true,
        };
        let at = folder.to_path_buf();
        let thread = std::thread::spawn(move || {
            let accounts = accounts.map(|accounts| cloud::accounts(&accounts));
            managed::run(&at, accounts, LONG, wait, &resident)
        });
        Managed {
            folder: folder.to_path_buf(),
            lines,
            thread: Some(thread),
        }
    }

    fn says(&self, words: &str) -> bool {
        self.lines.text().contains(words)
    }

    fn leads(&self) -> bool {
        self.says(", leads the stores of ")
    }

    /// What its run gave, once it ended.
    fn ended(&mut self) -> Result<Ended, Failure> {
        until("the managed boom host ends", || {
            self.thread.as_ref().unwrap().is_finished()
        });
        self.thread.take().unwrap().join().unwrap()
    }
}

impl Drop for Managed {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            // One that never came to lead ends once it leads.
            while !thread.is_finished() {
                support::end_any_host(&self.folder);
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// The names of the claims of `drive`, in the order of the log, as the
/// `boom host` of `folder` answers them.
fn claims(folder: &Path, drive: &str) -> Vec<String> {
    let mut client = Client::connect(&host::socket(folder), &of(Some("0.45.0"))).unwrap();
    let answered = client
        .read(drive, "SELECT signed FROM acts ORDER BY seq", &[])
        .unwrap();
    answered
        .rows
        .iter()
        .filter_map(|row| {
            let signed: Value = serde_json::from_str(&row.get::<String>(0).unwrap()).unwrap();
            signed["claim"]["name"].as_str().map(str::to_owned)
        })
        .collect()
}

/// A command of 0.45.0 on the `boom host` of `folder`, for `drive`.
fn command(folder: &Path, drive: &str) -> Hosted {
    let identity = of(Some("0.45.0"));
    match Client::find(&host::socket(folder), &identity) {
        Found::Answers(client, _) => Hosted::of_host(client, drive, folder, &identity),
        Found::Silent | Found::StartsNone(_) => panic!("no boom host answers"),
    }
}

/// An event as a commit names it.
fn event(name: &str, files: &[Vec<u8>]) -> Value {
    let (name, args) = listing(name, files);
    json!({"name": name, "args": args})
}

/// A boom host that a command started sends the file of a commit when the
/// service manager starts another. The first ends once it has answered the
/// commit, a command that asks meanwhile is answered by the second, and each
/// commit is in the log one time.
#[test]
fn a_woken_boom_host_with_an_act_in_hand() {
    let cloud = Cloud::start();
    let asked = cloud.hold_uploads();
    let machine = Machine::attached_to(&cloud);
    let folder = machine.folder();
    let accounts = folder.parent().unwrap().join("accounts");
    let listed = file(1);
    machine.keep("d-1", std::slice::from_ref(&listed));
    runtime().block_on(machine.begun());

    let lines = Lines::default();
    let woken = {
        let (at, accounts) = (folder.clone(), cloud::accounts(&accounts));
        let resident = Resident {
            identity: of(Some("0.45.0")),
            log: Log::to(lines.clone()),
            managed: false,
        };
        std::thread::spawn(move || host::run_as(&at, Some(accounts), LONG, &resident))
    };
    host::answers(&folder).unwrap();
    let mut probe = UnixStream::connect(host::socket(&folder)).unwrap();
    let slow = {
        let folder = folder.clone();
        std::thread::spawn(move || {
            command(&folder, "d-1").commit_raw(1, vec![event("slow-claim", &[listed])])
        })
    };
    asked
        .recv_timeout(Duration::from_secs(20))
        .expect("the cloud is asked");

    let mut managed = Managed::attached(&folder, "0.45.0", Wait::default(), Some(accounts));
    // The first takes no more asks once it closes a connection with none.
    assert_eq!(probe.read(&mut [0; 1]).unwrap(), 0);
    assert!(!slow.is_finished(), "the act in hand was cut short");
    assert!(!managed.leads(), "two boom hosts lead the folder");
    // It said that it ends before it answered no more, so a wake in this
    // time waits for its process to go.
    let ending = std::fs::read_to_string(folder.join("resident/ending")).unwrap();
    let pid = format!("pid: {}", std::process::id());
    assert!(ending.lines().any(|line| line == pid), "{ending}");
    let waits = {
        let folder = folder.clone();
        std::thread::spawn(move || {
            command(&folder, "d-1").commit_raw(2, vec![event("next-claim", &[])])
        })
    };
    cloud.answer_uploads();
    assert_eq!(slow.join().unwrap().unwrap(), Committed::Committed(2));
    assert_eq!(waits.join().unwrap().unwrap(), Committed::Committed(3));
    woken.join().unwrap().unwrap();
    assert!(
        lines.last().ends_with(&format!(
            " boom host: ends: asked to end by 0.45.0, pid {}",
            std::process::id()
        )),
        "{}",
        lines.text()
    );
    assert!(managed.leads());
    assert!(!folder.join("resident/ending").exists());
    assert_eq!(
        claims(&folder, "d-1"),
        ["first-claim", "slow-claim", "next-claim"]
    );
    support::end_host(&folder);
    assert_eq!(managed.ended().unwrap(), Ended::Ran);
    runtime().block_on(machine.end());
}

/// A managed boom host opens each store that syncs with no ask, so the
/// events that the one before it had not sent go.
#[test]
fn a_managed_boom_host_leads_each_store_that_syncs() {
    let cloud = Cloud::start();
    let machine = Machine::attached_to(&cloud);
    let folder = machine.folder();
    let accounts = folder.parent().unwrap().join("accounts");
    runtime().block_on(machine.begun());
    let managed = Managed::attached(&folder, "0.45.0", BRIEF, Some(accounts));
    until("the store of d-1 opens", || {
        managed.says("the store of the drive d-1 opened, synced with the cloud")
    });
    drop(managed);
    runtime().block_on(machine.end());
}

/// A command that has read through a boom host that then ends for a managed
/// one commits through the managed one.
#[test]
fn a_command_goes_on_through_the_next_boom_host() {
    let place = Place::new();
    place.made();
    let mut woken = Running::of(&place.store, Some("0.45.0"));
    let command = command(&place.store, "local");
    assert_eq!(command.fixed().unwrap(), 1);
    let _managed = Managed::start(&place.store, "0.45.0", Wait::default());
    assert!(matches!(woken.ended(), Some(Ok(()))));
    assert_eq!(
        command.commit_raw(1, vec![event("a-claim", &[])]).unwrap(),
        Committed::Committed(2)
    );
    assert_eq!(claims(&place.store, "local"), ["a-claim"]);
}

/// A boom host writes a commit and ends with no answer: the command finds
/// its event in the log through the next one, and writes it no second time.
#[test]
fn a_commit_whose_answer_was_lost_is_written_once() {
    let place = Place::new();
    place.made();
    let folder = place.store.clone();
    let lock = host::lock(&folder).unwrap();
    let listener = UnixListener::bind(host::socket(&folder)).unwrap();
    let ends = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut writer = stream.try_clone().unwrap();
        let mut lines = BufReader::new(stream).lines();
        lines.next().unwrap().unwrap();
        let hello = of(Some("0.45.0")).hello(json!({"answer": "hello"}));
        writeln!(writer, "{hello}").unwrap();
        let ask: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        assert_eq!(ask["ask"], "commit");
        drop(listener);
        std::fs::remove_file(host::socket(&folder)).unwrap();
        lock.unlock().unwrap();
        // The next boom host runs, and its log holds the event, before the
        // command sees its connection closed.
        let next = Running::of(&folder, Some("0.45.0"));
        let mut client =
            Client::connect(&host::socket(&folder), &of(Some("0.45.0"))).expect("it answers");
        let events = ask["events"].as_array().unwrap().clone();
        client.commit_raw("local", 1, events).unwrap();
        next
    });
    let committed = command(&place.store, "local")
        .commit_raw(1, vec![event("a-claim", &[])])
        .unwrap();
    let _next = ends.join().unwrap();
    assert_eq!(committed, Committed::Committed(2));
    assert_eq!(claims(&place.store, "local"), ["a-claim"]);
}

/// Two managed boom hosts start at once: one leads, and the other asks it
/// nothing that ends it, names its process, and leads once it has ended.
#[test]
fn two_managed_boom_hosts_at_once() {
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let one = Managed::start(&place.store, "0.45.0", BRIEF);
    let other = Managed::start(&place.store, "0.45.0", BRIEF);
    until("one leads", || one.leads() || other.leads());
    let (mut leads, mut waits) = if one.leads() {
        (one, other)
    } else {
        (other, one)
    };
    let named = format!("waits for process {}", std::process::id());
    until("the other names the process", || waits.says(&named));
    assert!(!waits.leads());
    assert!(!waits.says("asks process"), "{}", waits.lines.text());
    assert!(!leads.lines.text().contains(": ends: "));
    support::end_host(&place.store);
    assert_eq!(leads.ended().unwrap(), Ended::Ran);
    until("the other leads", || waits.leads());
    support::end_host(&place.store);
    assert_eq!(waits.ended().unwrap(), Ended::Ran);
}

/// A managed boom host of a newer version has an older managed one end, and
/// that one's service is told by its exit code to start it again.
#[test]
fn a_newer_managed_boom_host_has_an_older_one_end() {
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let mut older = Managed::start(&place.store, "0.44.0", BRIEF);
    until("the older leads", || older.leads());
    let newer = Managed::start(&place.store, "0.45.0", Wait::default());
    let ended = older.ended().unwrap();
    assert_eq!(ended, Ended::Ran);
    assert_eq!(ended.code(), 75);
    assert!(older.lines.last().ends_with("ends: 0.45.0 takes over"));
    until("the newer leads", || newer.leads());
}

/// A boom host that takes the connection and answers no ask is not ended by
/// force: the managed one asks it one time, names its process, and leads once
/// it has ended by itself.
#[test]
fn an_older_boom_host_that_does_not_answer() {
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let folder = place.store.clone();
    let lock = host::lock(&folder).unwrap();
    let listener = UnixListener::bind(host::socket(&folder)).unwrap();
    let (let_go, ends) = mpsc::channel::<()>();
    let (sent, asks) = mpsc::channel::<String>();
    let mute = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let kept = stream.try_clone().unwrap();
        let reads = std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let _ = sent.send(line);
            }
        });
        ends.recv().unwrap();
        drop(listener);
        std::fs::remove_file(host::socket(&folder)).unwrap();
        lock.unlock().unwrap();
        kept.shutdown(std::net::Shutdown::Both).unwrap();
        reads.join().unwrap();
    });
    let managed = Managed::start(&place.store, "0.45.0", BRIEF);
    let named = format!("waits for process {} to end", std::process::id());
    until("it names the process", || managed.says(&named));
    // Several of its longer looks later, it waits still, and said so once.
    std::thread::sleep(BRIEF.later * 5);
    assert!(!managed.leads());
    assert!(!managed.thread.as_ref().unwrap().is_finished());
    assert_eq!(managed.lines.text().matches(&named).count(), 1);
    let_go.send(()).unwrap();
    mute.join().unwrap();
    until("it leads", || managed.leads());
    let asked: Vec<Value> = asks
        .iter()
        .map(|line| serde_json::from_str(&line).unwrap())
        .collect();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0]["ask"], "hello");
}

/// A newer boom host runs: a managed one of an older version leaves it
/// alone, says why, and ends with exit 0, by the record of the newest version
/// and, where a person removed that, by the newer one's `hello`.
#[test]
fn a_newer_boom_host_is_left_alone() {
    let place = Place::new();
    let newer = Running::of(&place.store, Some("0.46.0"));
    for recorded in [true, false] {
        if !recorded {
            std::fs::remove_file(place.store.join("resident/newest")).unwrap();
        }
        let mut older = Managed::start(&place.store, "0.45.0", Wait::default());
        let ended = older.ended().unwrap();
        assert_eq!(ended, Ended::LeftToNewer);
        assert_eq!(ended.code(), 0);
        let said = older.lines.text();
        assert!(said.contains("0.46.0"), "{said}");
        assert!(said.contains("0.45.0"), "{said}");
        assert!(said.contains("Update the service"), "{said}");
        assert!(newer.answers());
        assert!(!newer.lines.text().contains(": ends: "));
    }
}

/// A managed boom host runs on past the time after which one that a command
/// started ends as idle.
#[test]
fn a_managed_boom_host_does_not_end_for_being_idle() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("boom");
        std::fs::create_dir_all(&folder).unwrap();
        let tasks = kit.tasks();
        let mut host = Host::new(&folder, None, tasks.tracker(), tasks.token());
        host.set_managed();
        host.store("local").await.unwrap();
        let listener = host::bind(&folder).unwrap();
        let stop = tasks.token().child_token();
        let run = support::run_in(&folder);
        let served = tokio::spawn(host::serve(host, run, listener, host::IDLE, stop.clone()));
        tokio::time::sleep(host::IDLE * 3).await;
        assert!(!served.is_finished(), "it ended for being idle");
        stop.cancel();
        served.await.unwrap().unwrap();
    });
}

/// A newer command has a managed boom host end, waits for the one that the
/// service manager starts next, and says to update the service where that one
/// is older too. It has the next one end no second time.
#[test]
fn a_newer_command_waits_for_the_services_next() {
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let mut first = Managed::start(&place.store, "0.44.0", BRIEF);
    until("it leads", || first.leads());
    let folder = place.store.clone();
    let service = std::thread::spawn(move || {
        first.ended().unwrap();
        std::thread::sleep(Duration::from_millis(300));
        Managed::start(&folder, "0.44.0", BRIEF)
    });
    let found = Client::find(&host::socket(&place.store), &of(Some("0.45.0")));
    let next = service.join().unwrap();
    let Found::Answers(client, Some(words)) = found else {
        panic!("the next boom host is not used, or not named");
    };
    assert!(words.contains("boom host 0.44.0"), "{words}");
    assert!(words.contains("boom 0.45.0"), "{words}");
    assert!(words.contains("update the service"), "{words}");
    assert!(!next.lines.text().contains(": ends: "));
    drop(client);
}

/// Where the service manager starts no other in time, the command starts
/// none and says so.
#[test]
fn a_service_that_starts_no_other() {
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let mut managed = Managed::start(&place.store, "0.44.0", BRIEF);
    until("it leads", || managed.leads());
    let socket = host::socket(&place.store);
    assert!(matches!(
        Client::greet(&socket, &of(Some("0.45.0"))),
        Greeted::Another(..)
    ));
    let within = Duration::from_millis(300);
    let Found::StartsNone(words) = Client::find_within(&socket, &of(Some("0.45.0")), within) else {
        panic!("the command found a boom host, or may start one");
    };
    assert!(words.contains("boom starts no boom host"), "{words}");
    assert!(words.contains("boom host 0.44.0"), "{words}");
    assert_eq!(managed.ended().unwrap(), Ended::Ran);
}
