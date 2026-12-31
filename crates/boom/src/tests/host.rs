//! boom host, boom's resident: the stores it leads, the commands that
//! ask it and those that open the store alone, the writes that start it,
//! and its end.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use boom::host::{self, Accounts, Host};
use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
use weir_bounded::Halt;
use weir_resident::kit::{self, Setup};
use weir_resident::sync::Backend;

use super::support::Place;

/// A host's keys kept in memory, in place of the host's credential store.
#[derive(Default)]
struct MemoryKeys(Mutex<BTreeMap<String, HostKey>>);

impl KeyStore for MemoryKeys {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.0
            .lock()
            .unwrap()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        _halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        let key = self.0.lock().unwrap().get(name.account()).cloned();
        Box::pin(std::future::ready(Ok(key)))
    }
}

/// An origin of this machine that refuses every connection.
pub(super) const REFUSING: &str = "http://127.0.0.1:9";

/// An attachment of the host to the account `account`'s cloud at
/// `origin` for `drives`, each of which lists boom's store.
fn attachment(account: &str, origin: &str, drives: &[&str]) -> weir_attach::Attachment {
    weir_attach::Attachment {
        host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
        account_id: account.into(),
        cloud_origin: weir_attach::Origin::of_address(origin).unwrap(),
        drives: drives
            .iter()
            .map(|id| weir_attach::Drive {
                id: (*id).to_string(),
                name: None,
                stores: vec![boom::store::STORE.to_owned()],
            })
            .collect(),
        tools: Default::default(),
    }
}

/// Writes the account `account`'s `host.toml` in `accounts`, attaching the
/// host to the cloud at `origin` for `drives`.
pub(super) fn attach(accounts: &Path, account: &str, origin: &str, drives: &[&str]) {
    let folder = accounts.join(account);
    std::fs::create_dir_all(&folder).unwrap();
    weir_attach::write_attachment(
        &folder.join(host::HOST_TOML),
        &attachment(account, origin, drives),
    )
    .unwrap();
}

/// Writes the host's own `host.toml` beside the accounts folder
/// `accounts`, as flume's configuration folder holds it beside
/// `accounts/`, naming `drives` and the cloud at `origin` in the form of
/// an attachment, so it would attach them if boom read it as one.
fn host_own(accounts: &Path, origin: &str, drives: &[&str]) {
    let folder = accounts.parent().unwrap();
    std::fs::create_dir_all(folder).unwrap();
    weir_attach::write_attachment(
        &folder.join(host::HOST_TOML),
        &attachment("acc-0", origin, drives),
    )
    .unwrap();
}

/// The accounts of the folder `folder`, with keys in memory.
pub(super) fn accounts(folder: &Path) -> Accounts {
    Accounts {
        folder: folder.to_path_buf(),
        keys: Arc::new(MemoryKeys::default()),
        labels: host::host_calls(),
    }
}

/// A second boom host for a folder exits 3, and the first runs on.
#[test]
fn a_second_boom_host_exits_3() {
    let place = Place::new();
    let lock = host::lock(&place.store).unwrap();
    let store = place.store_arg();
    let second = place.run_bare(&["host", "--store", &store]);
    assert_eq!(second.code, 3, "{second:?}");
    assert!(
        second.stderr.contains("a boom host runs for the folder"),
        "{second:?}"
    );
    // The first runs on: it holds the folder's lock still.
    assert!(host::lock(&place.store).is_err());
    // It lets go as `boom host` does, by an unlock: a program that another
    // test starts at this moment holds a copy of the open file until it
    // runs, and a closed file alone keeps the lock while a copy is open.
    lock.unlock().unwrap();
    assert!(host::lock(&place.store).is_ok());
}

/// A command that looks whether the folder is free holds its lock for an
/// instant: a boom host that starts in that instant asks for the lock
/// again, and runs once the command lets it go.
#[test]
fn a_boom_host_that_starts_while_a_command_looks_at_the_lock() {
    let place = Place::new();
    let look = host::lock(&place.store).unwrap();
    let folder = place.store.clone();
    let starting = std::thread::spawn(move || host::run(&folder, None));
    // Long enough for the host to find the lock held, and far less than it
    // asks for the lock.
    std::thread::sleep(std::time::Duration::from_millis(100));
    let refused = starting.is_finished();
    look.unlock().unwrap();
    if refused {
        panic!("boom host ended at the look: {:?}", starting.join());
    }
    host::answers(&place.store).unwrap();
    assert!(super::support::end_any_host(&place.store));
    starting.join().unwrap().unwrap();
}

/// boom host leads the store of a drive that an account's `host.toml`
/// names, with the cloud as its backend, and the stores of a drive that
/// no account holds and of the drive `local`, with none.
#[test]
fn boom_host_leads_booms_stores() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("boom");
        let accounts_folder = kit.state().join("accounts");
        attach(&accounts_folder, "acc-1", REFUSING, &["d-1"]);
        let tasks = kit.tasks();
        let mut host = Host::new(
            &folder,
            Some(accounts(&accounts_folder)),
            tasks.tracker(),
            tasks.token(),
        );
        host.store("d-1").await.unwrap();
        assert_eq!(
            host.backend("d-1"),
            Some(Backend::Cloud {
                origin: weir_attach::Origin::of_address(REFUSING).unwrap(),
                host: "hst-21fe31dfa154a261626bf854046fd227".into(),
            })
        );
        host.store("d-2").await.unwrap();
        assert_eq!(host.backend("d-2"), Some(Backend::None));
        host.store("local").await.unwrap();
        assert_eq!(host.backend("local"), Some(Backend::None));
        assert!(folder.join("stores/boom_d-1").is_dir());
        assert!(folder.join("stores/boom_d-2").is_dir());
        assert!(folder.join("stores/boom_local").is_dir());
        host.shut().await;
    });
}

/// The host's own `host.toml` attaches no drive: a drive that it names,
/// with a `cloud_origin`, and that no account's `host.toml` names, has no
/// backend.
#[test]
fn a_drive_of_the_hosts_own_host_toml() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("boom");
        let accounts_folder = kit.state().join("accounts");
        attach(&accounts_folder, "acc-1", REFUSING, &["d-1"]);
        host_own(&accounts_folder, REFUSING, &["d-2"]);
        let tasks = kit.tasks();
        let mut host = Host::new(
            &folder,
            Some(accounts(&accounts_folder)),
            tasks.tracker(),
            tasks.token(),
        );
        host.store("d-2").await.unwrap();
        assert_eq!(host.backend("d-2"), Some(Backend::None));
        assert!(folder.join("stores/boom_d-2").is_dir());
        host.shut().await;
    });
}

/// A `boom host` of the place's folder, run on a thread of the test,
/// which ends when the test lets it go.
pub(super) struct Serving {
    folder: std::path::PathBuf,
    thread: Option<std::thread::JoinHandle<Result<(), boom::Failure>>>,
}

impl Serving {
    pub(super) fn of(folder: &Path, accounts: Option<Accounts>) -> Serving {
        let at = folder.to_path_buf();
        let thread = std::thread::spawn(move || host::run(&at, accounts));
        host::answers(folder).unwrap();
        Serving {
            folder: folder.to_path_buf(),
            thread: Some(thread),
        }
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        super::support::end_any_host(&self.folder);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Whether a process holds the lock of the store of the drive `local`.
fn held(place: &Place) -> bool {
    held_at(&place.store_folder())
}

/// Whether a process holds the lock of the store in the folder `store`.
fn held_at(store: &Path) -> bool {
    let lock = std::fs::File::open(store.join("leader.lock")).unwrap();
    match lock.try_lock() {
        Ok(()) => {
            lock.unlock().unwrap();
            false
        }
        Err(_) => true,
    }
}

/// A read while boom host runs goes through boom host, and gives what a
/// read of the store alone gives.
#[test]
fn a_read_through_boom_host() {
    let place = Place::new();
    let ada = place.made();
    let version = place.json(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--repository",
        "shop",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("money-has-currency", &version, &ada);
    let alone = place.json(&["query", "--repository", "shop"]);
    let serving = Serving::of(&place.store, None);
    let asked = place.json(&["query", "--repository", "shop"]);
    // The query answered while boom host held the store: it read through
    // boom host and opened no store.
    assert!(held(&place));
    assert_eq!(asked["claims"], alone["claims"]);
    drop(serving);
    assert!(!held(&place));
}

/// A command of `version`, none for no version, of this build's revision
/// and build.
fn command_of(version: Option<&str>) -> host::Identity {
    host::Identity {
        version: version.map(|v| boom::version::Version::parse(v).unwrap()),
        ..host::Identity::own()
    }
}

/// The revision that each stand-in of another boom names.
pub(super) const ANOTHER_REVISION: &str = "0123456789abcdef0123456789abcdef01234567";

/// A stand-in `boom host` of the place's folder on `host.sock`: it
/// answers a `hello` as a `boom host` of the version and the revision it
/// is given does, passes each other ask to a `boom host` on a thread of
/// the test that leads the place's store, and keeps each ask in order.
/// It ends on `end`, as the one behind it does, or when the test lets it
/// go.
pub(super) struct StandIn {
    asks: Arc<Mutex<Vec<serde_json::Value>>>,
    ended: Arc<std::sync::atomic::AtomicBool>,
    stop: tokio_util::sync::CancellationToken,
    front: Option<std::thread::JoinHandle<()>>,
    behind: Option<std::thread::JoinHandle<()>>,
}

impl StandIn {
    pub(super) fn of(place: &Place, version: &str, revision: &str) -> StandIn {
        use std::sync::atomic::{AtomicBool, Ordering};
        let stop = tokio_util::sync::CancellationToken::new();
        let behind_folder = place.dir.path().join("behind");
        std::fs::create_dir_all(&behind_folder).unwrap();
        let behind = {
            let (store, at, stop) = (place.store.clone(), behind_folder.clone(), stop.clone());
            let version = version.to_owned();
            std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let tasks = tokio_util::task::TaskTracker::new();
                    let listener = host::bind(&at).unwrap();
                    let host = Host::new(&store, None, &tasks, &stop);
                    // Its run is of the stand-in's version, in a folder of
                    // its own, so the place's folder holds no record of it.
                    let run = super::support::run_of(&at, &version);
                    host::serve(host, run, listener, host::IDLE, stop.clone())
                        .await
                        .unwrap();
                    stop.cancel();
                    tasks.close();
                    tasks.wait().await;
                });
            })
        };
        host::answers(&behind_folder).unwrap();
        let hello = serde_json::json!({
            "answer": "hello",
            "version": version,
            "revision": revision,
            "build": "rustc 1.0.0 (0000000 2015-05-15) for a stand-in",
        });
        let asks: Arc<Mutex<Vec<serde_json::Value>>> = Arc::default();
        let ended = Arc::new(AtomicBool::new(false));
        let folder = place.store.clone();
        let lock = host::lock(&folder).unwrap();
        let listener = std::os::unix::net::UnixListener::bind(host::socket(&folder)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let front = {
            let (asks, ended) = (asks.clone(), ended.clone());
            let behind_socket = host::socket(&behind_folder);
            std::thread::spawn(move || {
                let mut serving = Vec::new();
                while !ended.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            stream.set_nonblocking(false).unwrap();
                            let (hello, asks, ended, behind) = (
                                hello.clone(),
                                asks.clone(),
                                ended.clone(),
                                behind_socket.clone(),
                            );
                            serving.push(std::thread::spawn(move || {
                                stand_in_connection(stream, &hello, &behind, &asks, &ended);
                            }));
                        }
                        Err(_) => std::thread::sleep(std::time::Duration::from_millis(5)),
                    }
                }
                drop(listener);
                std::fs::remove_file(host::socket(&folder)).unwrap();
                // An unlock, as `boom host` ends with: a closed file alone keeps
                // the lock while a program that another test starts holds a copy.
                lock.unlock().unwrap();
                for thread in serving {
                    let _ = thread.join();
                }
            })
        };
        host::answers(&place.store).unwrap();
        StandIn {
            asks,
            ended,
            stop,
            front: Some(front),
            behind: Some(behind),
        }
    }

    /// The asks that came, by their names, in order.
    pub(super) fn asked(&self) -> Vec<String> {
        self.asks
            .lock()
            .unwrap()
            .iter()
            .map(|ask| ask["ask"].as_str().unwrap().to_owned())
            .collect()
    }

    /// The asks that came, whole, in order.
    pub(super) fn asks(&self) -> Vec<serde_json::Value> {
        self.asks.lock().unwrap().clone()
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.ended.store(true, std::sync::atomic::Ordering::SeqCst);
        self.stop.cancel();
        if let Some(front) = self.front.take() {
            let _ = front.join();
        }
        if let Some(behind) = self.behind.take() {
            let _ = behind.join();
        }
    }
}

/// One connection of a [`StandIn`]: it answers a `hello` with `hello`,
/// and passes each other ask to the `boom host` on `behind`, and ends
/// where that host ends at an ask to end or to take over.
fn stand_in_connection(
    stream: std::os::unix::net::UnixStream,
    hello: &serde_json::Value,
    behind: &Path,
    asks: &Mutex<Vec<serde_json::Value>>,
    ended: &std::sync::atomic::AtomicBool,
) {
    use std::io::{BufRead, BufReader, Write};
    let mut writer = stream.try_clone().unwrap();
    let mut passed: Option<(
        BufReader<std::os::unix::net::UnixStream>,
        std::os::unix::net::UnixStream,
    )> = None;
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { return };
        let ask: serde_json::Value = serde_json::from_str(&line).unwrap();
        asks.lock().unwrap().push(ask.clone());
        let answer = if ask["ask"] == "hello" {
            hello.to_string()
        } else {
            let (reader, writer) = passed.get_or_insert_with(|| {
                let stream = std::os::unix::net::UnixStream::connect(behind).unwrap();
                (BufReader::new(stream.try_clone().unwrap()), stream)
            });
            writer.write_all(format!("{line}\n").as_bytes()).unwrap();
            let mut back = String::new();
            reader.read_line(&mut back).unwrap();
            if ask["ask"] == "end" && back.contains("\"ending\"") {
                ended.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            back.trim_end().to_owned()
        };
        if writer.write_all(format!("{answer}\n").as_bytes()).is_err() {
            return;
        }
    }
}

/// The hello: a command of 0.44.0 names its version, its revision and
/// its build, and a `boom host` on a thread of the test answers with its
/// own three.
#[test]
fn the_hello() {
    use std::io::{BufRead, BufReader, Write};
    let mut place = Place::new();
    place.made();
    place.env.identity = command_of(Some("0.44.0"));
    let stand_in = StandIn::of(&place, "0.44.0", boom::version::tree());
    let log = place.run(&["log"]);
    assert_eq!(log.code, 0, "{log:?}");
    assert_eq!(
        stand_in.asks()[0],
        serde_json::json!({
            "ask": "hello",
            "version": "0.44.0",
            "revision": boom::version::tree(),
            "build": boom::version::build(),
        })
    );
    assert!(stand_in.asked().contains(&"read".to_owned()));
    drop(stand_in);

    let serving = Serving::of(&place.store, None);
    let stream = std::os::unix::net::UnixStream::connect(host::socket(&place.store)).unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut writer = stream;
    let ask = place
        .env
        .identity
        .hello(serde_json::json!({"ask": "hello"}));
    writer.write_all(format!("{ask}\n").as_bytes()).unwrap();
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let answer: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(
        answer,
        serde_json::json!({
            "answer": "hello",
            "version": boom::version::word(),
            "revision": boom::version::tree(),
            "build": boom::version::build(),
        })
    );
    drop((reader, writer));
    drop(serving);
}

/// Two proposals at once through boom host both count, and a commit at a
/// base that the store moved past commits nothing.
#[test]
fn two_proposals_at_once_through_boom_host() {
    let place = Place::new();
    place.made();
    let serving = Serving::of(&place.store, None);
    let propose = |name: &'static str| {
        let store = place.store_arg();
        let env = place.env.clone();
        let dir = place.dir.path().join("keys");
        move || {
            let keys = super::support::SoftKeys::new(&dir);
            boom::cli::run(
                [
                    "propose",
                    "invariant",
                    name,
                    "A claim proposed at the same moment as another.",
                    "--provenance",
                    "run-1",
                    "--store",
                    &store,
                ],
                &keys,
                &env,
            )
        }
    };
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(propose("first-claim"));
        let second = scope.spawn(propose("second-claim"));
        (first.join().unwrap(), second.join().unwrap())
    });
    assert_eq!(first.code, 0, "{first:?}");
    assert_eq!(second.code, 0, "{second:?}");
    let log = place.log();
    assert_eq!(log.len(), 3);
    assert!(log.iter().all(|entry| entry["counted"] == true), "{log:?}");
    // A commit at a base the store moved past commits nothing.
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    assert_eq!(
        client.commit_raw("local", 1, Vec::new()).unwrap(),
        host::Committed::Moved(3)
    );
    drop(client);
    drop(serving);
    assert_eq!(place.log().len(), 3);
}

/// A read with no boom host opens the store alone, and leaves it free
/// when the command exits.
#[test]
fn a_read_with_no_boom_host() {
    let place = Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let shown = place.run(&["show", "money-has-currency", "--json"]);
    assert_eq!(shown.code, 0, "{shown:?}");
    let shown: serde_json::Value = serde_json::from_str(&shown.stdout).unwrap();
    assert_eq!(shown["claim"], "money-has-currency", "{shown}");
    assert_eq!(shown["versions"][0]["version"], version.as_str(), "{shown}");
    assert!(!place.store.join(host::SOCKET).exists());
    assert!(
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).is_none()
    );
    assert!(!held(&place), "the store is free when the command exits");
}

/// A read with no boom host, on a drive that a `host.toml` names: the
/// read starts no `boom host`, and opens the store alone with no
/// backend, so it opens no connection to the drive's object.
#[test]
fn a_read_of_a_drive_of_the_cloud_with_no_boom_host() {
    let mut place = Place::new();
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-1"]);
    assert_eq!(init.code, 0, "{init:?}");
    attached(&mut place, &["d-1"]);
    assert!(
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).is_none()
    );
    let log = place.run(&["log", "--json", "--drive", "d-1"]);
    assert_eq!(log.code, 0, "{log:?}");
    let log: serde_json::Value = serde_json::from_str(&log.stdout).unwrap();
    assert_eq!(log["entries"][0]["act"], "registered", "{log}");
    assert!(
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).is_none(),
        "a read starts none"
    );
    let location = boom::store::Location::new(&place.store, "d-1");
    let store = boom::store::Store::open(&location).unwrap();
    assert_eq!(
        store.backend(),
        Some(weir_resident::sync::Backend::None),
        "a command alone opens the store with no backend"
    );
}

/// A store held by another process past the wait: the command exits 3,
/// naming the store's folder, and writes nothing.
#[test]
fn a_store_held_past_the_limit() {
    let mut place = Place::new();
    place.made();
    let before = place.rows();
    place.env.store_wait = boom::store::Wait(std::time::Duration::from_millis(300));
    let (held_tx, held_rx) = std::sync::mpsc::channel();
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let location = place.location();
    let holder = std::thread::spawn(move || {
        let store = boom::store::Store::open(&location).unwrap();
        held_tx.send(()).unwrap();
        done_rx.recv().unwrap();
        drop(store);
    });
    held_rx.recv().unwrap();
    let outcome = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--provenance",
        "run-1",
    ]);
    done_tx.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains(&super::support::path_arg(&place.store_folder())),
        "{outcome:?}"
    );
    assert_eq!(place.rows(), before);
}

/// Starts `boom host` on a thread of the test, with its keys in memory.
fn start_in_thread(
    folder: &Path,
    accounts_folder: Option<&Path>,
) -> Result<host::Woken, boom::Failure> {
    let at = folder.to_path_buf();
    let attached = accounts_folder.map(accounts);
    std::thread::spawn(move || host::run(&at, attached));
    host::answers(folder).map(|()| host::Woken::Answers(None))
}

/// Attaches the place's host for `drives`, in the accounts folder of its
/// configuration, and starts `boom host` on a thread of the test.
pub(super) fn attached(place: &mut Place, drives: &[&str]) {
    let accounts_folder = place
        .env
        .xdg_config_home
        .clone()
        .unwrap()
        .join("flume/accounts");
    attach(&accounts_folder, "acc-1", REFUSING, drives);
    place.env.start_host = boom::store::Starter(start_in_thread);
}

/// A write to a drive that `host.toml` names starts boom host, and
/// commits through it.
#[test]
fn a_write_to_a_drive_of_the_cloud_starts_boom_host() {
    let mut place = Place::new();
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-1"]);
    assert_eq!(init.code, 0, "{init:?}");
    attached(&mut place, &["d-1"]);
    assert!(
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).is_none()
    );
    let proposed = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--provenance",
        "run-1",
        "--drive",
        "d-1",
    ]);
    assert_eq!(proposed.code, 0, "{proposed:?}");
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own())
            .expect("the proposal started boom host");
    let rows = client
        .read("d-1", "SELECT act FROM acts ORDER BY seq", &[])
        .unwrap()
        .rows;
    let acts: Vec<String> = rows.into_iter().map(|row| row.get(0).unwrap()).collect();
    assert_eq!(acts, ["registered", "proposed"]);
    // boom host refuses a read that writes.
    assert!(matches!(
        client.read("d-1", "DELETE FROM acts", &[]),
        Err(boom::Failure::Refused(_))
    ));
    client.end(&place.store, &super::support::ender()).unwrap();
}

/// A read of a drive that `host.toml` names starts no boom host.
#[test]
fn a_read_starts_no_boom_host() {
    let mut place = Place::new();
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-2"]);
    assert_eq!(init.code, 0, "{init:?}");
    attached(&mut place, &["d-2"]);
    let query = place.run(&["query", "--drive", "d-2", "--repository", "shop"]);
    assert_eq!(query.code, 0, "{query:?}");
    assert!(
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).is_none()
    );
}

/// A write to a drive that no account holds starts no boom host, on a
/// host whose account's `host.toml` names another drive.
#[test]
fn a_write_to_a_drive_that_no_account_holds_starts_no_boom_host() {
    let mut place = Place::new();
    attached(&mut place, &["d-1"]);
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-2"]);
    assert_eq!(init.code, 0, "{init:?}");
    let proposed = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--provenance",
        "run-1",
        "--drive",
        "d-2",
    ]);
    assert_eq!(proposed.code, 0, "{proposed:?}");
    let acts: Vec<String> = place.json(&["log", "--drive", "d-2"])["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["act"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(acts, ["registered", "proposed"]);
    assert!(
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).is_none()
    );
    assert!(!held_at(&place.store.join("stores/boom_d-2")));
}

/// A write to the drive `local` starts no boom host.
#[test]
fn a_write_to_the_drive_local_starts_no_boom_host() {
    let mut place = Place::new();
    attached(&mut place, &["d-1"]);
    place.made();
    place.proposed("money-has-currency", "Every amount names its currency.");
    assert_eq!(place.acts(), ["registered", "proposed"]);
    assert!(
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).is_none()
    );
    assert!(!held(&place));
}

/// An agent's proposal of `name`, as its event.
fn proposal(name: &str) -> (String, serde_json::Value) {
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(boom::claim::Proposal::new(
                boom::claim::Kind::Invariant,
                name,
                "A claim holds.",
                Vec::new(),
                None,
                None,
                None,
            )),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    let event = boom::entry::Event::of(&entry.signed_part(), None, &[]);
    (event.name.clone(), event.args())
}

/// boom host ends when it is idle: it holds the store of the drive
/// `local`, and no ask comes for ten minutes.
#[test]
fn boom_host_ends_when_idle() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("boom");
        std::fs::create_dir_all(&folder).unwrap();
        let tasks = kit.tasks();
        let mut host = Host::new(&folder, None, tasks.tracker(), tasks.token());
        host.store("local").await.unwrap();
        let listener = host::bind(&folder).unwrap();
        let stop = tasks.token().child_token();
        let lines = super::resident::Lines::default();
        let run = host::Resident {
            identity: host::Identity::own(),
            log: host::Log::to(lines.clone()),
            managed: false,
        }
        .start(&folder)
        .unwrap();
        let served = tokio::spawn(host::serve(host, run, listener, host::IDLE, stop));
        tokio::time::sleep(host::IDLE - std::time::Duration::from_secs(60)).await;
        assert!(!served.is_finished(), "it ended before ten minutes");
        tokio::time::sleep(std::time::Duration::from_secs(120)).await;
        assert!(served.is_finished(), "it runs on past ten minutes");
        served.await.unwrap().unwrap();
        // Its last line names why it ends, in weir-resident's words.
        let last = lines.last();
        assert!(last.ends_with(" boom host: ends: idle for 600s"), "{last}");
        // The store is free.
        let mut again = Host::new(&folder, None, tasks.tracker(), tasks.token());
        again.store("local").await.unwrap();
        again.shut().await;
    });
}

/// An event that the object has not taken keeps boom host running past
/// ten minutes with no ask.
#[test]
fn boom_host_runs_on_while_an_event_waits_to_sync() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("boom");
        let accounts_folder = kit.state().join("accounts");
        attach(&accounts_folder, "acc-1", REFUSING, &["d-1"]);
        let tasks = kit.tasks();
        super::sends::begun_at(&folder, (tasks.tracker(), tasks.token())).await;
        let host = tokio::sync::Mutex::new(Host::new(
            &folder,
            Some(accounts(&accounts_folder)),
            tasks.tracker(),
            tasks.token(),
        ));
        let committed = host::commit(&host, "d-1", 1, vec![proposal("a-claim")])
            .await
            .unwrap();
        assert_eq!(committed, host::Committed::Committed(2));
        assert!(host.lock().await.waits_to_sync());
        let listener = host::bind(&folder).unwrap();
        let stop = tasks.token().child_token();
        let run = super::support::run_in(&folder);
        let served = tokio::spawn(host::serve(
            host.into_inner(),
            run,
            listener,
            host::IDLE,
            stop.clone(),
        ));
        tokio::time::sleep(host::IDLE * 2).await;
        assert!(
            !served.is_finished(),
            "it ended with an event that waits to sync"
        );
        // It ends when it is stopped, and shuts each store.
        stop.cancel();
        served.await.unwrap().unwrap();
    });
}

/// Once the object takes the event that waited to sync, boom host ends
/// at its next look. The object here is the test, which says when the
/// event is taken.
#[test]
fn boom_host_ends_once_the_event_syncs() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("boom");
        let accounts_folder = kit.state().join("accounts");
        attach(&accounts_folder, "acc-1", REFUSING, &["d-1"]);
        let tasks = kit.tasks();
        super::sends::begun_at(&folder, (tasks.tracker(), tasks.token())).await;
        let host = tokio::sync::Mutex::new(Host::new(
            &folder,
            Some(accounts(&accounts_folder)),
            tasks.tracker(),
            tasks.token(),
        ));
        host::commit(&host, "d-1", 1, vec![proposal("a-claim")])
            .await
            .unwrap();
        assert!(host.lock().await.waits_to_sync());
        let taken = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let synced = taken.clone();
        let listener = host::bind(&folder).unwrap();
        let stop = tasks.token().child_token();
        let run = super::support::run_in(&folder);
        let served = tokio::spawn(host::serve_while(
            host.into_inner(),
            run,
            listener,
            host::IDLE,
            stop,
            move |host: &Host| {
                host.waits_to_sync() && !synced.load(std::sync::atomic::Ordering::SeqCst)
            },
        ));
        tokio::time::sleep(host::IDLE * 2).await;
        assert!(!served.is_finished(), "it ended while the event waits");
        taken.store(true, std::sync::atomic::Ordering::SeqCst);
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        assert!(served.is_finished(), "it runs on once the event synced");
        served.await.unwrap().unwrap();
    });
}

/// boom host ends on the ask `end` of a command of a version, as a
/// boom host of no version, where no record is there, takes it.
#[test]
fn boom_host_ends_on_end() {
    kit::run(Setup::default(), |kit| async move {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
        let folder = kit.state().join("boom");
        std::fs::create_dir_all(&folder).unwrap();
        let tasks = kit.tasks();
        let host = Host::new(&folder, None, tasks.tracker(), tasks.token());
        let listener = host::bind(&folder).unwrap();
        let stop = tasks.token().child_token();
        let run = super::support::run_in(&folder);
        let served = tokio::spawn(host::serve(host, run, listener, host::IDLE, stop));
        let stream = tokio::net::UnixStream::connect(folder.join(host::SOCKET))
            .await
            .unwrap();
        let (read, mut write) = stream.into_split();
        let mut lines = tokio::io::BufReader::new(read).lines();
        write
            .write_all(b"{\"ask\":\"hello\",\"version\":\"0.45.0\"}\n{\"ask\":\"end\"}\n")
            .await
            .unwrap();
        let hello: serde_json::Value =
            serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(hello["answer"], "hello");
        assert_eq!(hello["version"], boom::version::word());
        let ending: serde_json::Value =
            serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(ending["answer"], "ending");
        served.await.unwrap().unwrap();
    });
}

/// `boom host` refuses an event that does not hold to its schema, and
/// commits nothing.
#[test]
fn boom_host_refuses_an_event_that_breaks_its_schema() {
    let place = Place::new();
    place.made();
    let serving = Serving::of(&place.store, None);
    let rows = place.rows();
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    let event = super::events::breaking_its_schema();
    let refused = client
        .commit_raw(
            "local",
            1,
            vec![serde_json::json!({"name": event.name, "args": event.args()})],
        )
        .unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    assert!(why.contains("/signed fails `minLength`"), "{why}");
    drop(client);
    drop(serving);
    assert_eq!(place.rows(), rows);
}

/// `boom host` refuses an event whose signed part holds a field `colour`,
/// at the look before a key signs and at the commit, naming the event and
/// the field's place and no part of its value, and commits nothing.
#[test]
fn boom_host_refuses_a_field_that_it_does_not_know() {
    let place = Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let serving = Serving::of(&place.store, None);
    let rows = place.rows();
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    let mut signed = super::events::withdrawal(&[("money-has-currency", &version)]);
    signed["colour"] = "ultramarine".into();
    let event = boom::entry::Event::of(&signed.to_string(), None, &[]);
    assert_eq!(event.name, "v1.Withdrawn");
    let looked = client
        .look("local", &[(event.name.clone(), event.args())])
        .map(|_| ());
    let committed = client
        .commit_raw(
            "local",
            2,
            vec![serde_json::json!({"name": event.name, "args": event.args()})],
        )
        .map(|_| ());
    for refused in [looked, committed] {
        let Err(boom::Failure::Refused(why)) = refused else {
            panic!("{refused:?}");
        };
        assert!(
            why.contains("v1.Withdrawn") && why.contains("/signed: /colour"),
            "{why}"
        );
        assert!(!why.contains("ultramarine"), "{why}");
    }
    drop(client);
    drop(serving);
    assert_eq!(place.rows(), rows);
}

/// `boom host` refuses a member's accept, which only the cloud writes,
/// naming its event and its permission, and an event that boom does not
/// read, naming it, and commits neither.
#[test]
fn boom_host_refuses_an_event_that_boom_does_not_commit() {
    let place = Place::new();
    place.made();
    let serving = Serving::of(&place.store, None);
    let rows = place.rows();
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    for (name, words) in [
        ("v2.Accepted", "boomdrive.record.accept"),
        ("v6.IntentAnswered", "does not read"),
        ("v1.Example", "none of boom's schema"),
    ] {
        let args = super::support::unread_args();
        let refused = client
            .commit_raw(
                "local",
                1,
                vec![serde_json::json!({"name": name, "args": args})],
            )
            .unwrap_err();
        let boom::Failure::Refused(why) = refused else {
            panic!("{refused:?}");
        };
        assert!(why.contains(name) && why.contains(words), "{why}");
    }
    drop(client);
    drop(serving);
    assert_eq!(place.rows(), rows);
}

/// `boom host` refuses, with weir's words, an event that holds to its
/// schema and that the cloud would refuse, and commits nothing.
#[test]
fn boom_host_refuses_an_event_that_the_cloud_would_refuse() {
    let place = Place::new();
    place.made();
    let serving = Serving::of(&place.store, None);
    let rows = place.rows();
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    let event = super::events::past_the_cap();
    let refused = client
        .commit_raw(
            "local",
            1,
            vec![serde_json::json!({"name": event.name, "args": event.args()})],
        )
        .unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    assert!(
        why.contains("v1.Withdrawn") && why.contains("its one message of the sync would be"),
        "{why}"
    );
    assert!(why.contains("past the cap of 900000 bytes"), "{why}");
    drop(client);
    drop(serving);
    assert_eq!(place.rows(), rows);
}

/// `boom host` refuses a read whose statement writes, whether or not it gives
/// rows, and the tables stay.
#[test]
fn a_statement_that_writes_is_refused() {
    let place = Place::new();
    place.three_entries();
    let tables = |place: &Place| -> Vec<Vec<serde_json::Value>> {
        let db = place.sqlite();
        boom::ledger::table_names()
            .into_iter()
            .map(|table| boom::ledger::rows_of(&db, table).unwrap())
            .collect()
    };
    let before = tables(&place);
    let serving = Serving::of(&place.store, None);
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    for statement in [
        "UPDATE versions SET statement = 'Forged.'",
        "UPDATE versions SET statement = 'Forged.' RETURNING name",
        "INSERT INTO versions DEFAULT VALUES RETURNING name",
    ] {
        let refused = client.read("local", statement, &[]).unwrap_err();
        assert!(
            matches!(&refused, boom::Failure::Refused(why) if why.contains("this one writes")),
            "{statement}: {refused:?}"
        );
    }
    drop(client);
    drop(serving);
    assert_eq!(tables(&place), before);
}

/// A read whose columns share a name gives each of them, in its place.
#[test]
fn a_read_with_two_columns_of_one_name() {
    let place = Place::new();
    place.three_entries();
    let serving = Serving::of(&place.store, None);
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    let answered = client
        .read(
            "local",
            "SELECT a.seq, b.seq FROM acts a JOIN acts b ON b.seq = a.seq + 1 ORDER BY a.seq",
            &[],
        )
        .unwrap();
    let pairs: Vec<(u64, u64)> = answered
        .rows
        .iter()
        .map(|row| (row.get(0).unwrap(), row.get(1).unwrap()))
        .collect();
    assert_eq!(pairs, [(1, 2), (2, 3)]);
    drop(client);
    drop(serving);
}

/// A `boom host` of the place's folder that answers each read from the
/// store's tables and each commit with `moved`, as where other writers
/// move the store under each commit; it counts the commits asked, and
/// serves each connection on its own thread until an `end` comes.
fn moving_host(place: &Place) -> (std::thread::JoinHandle<usize>, std::path::PathBuf) {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let state = place
        .state_files()
        .into_iter()
        .find(|path| path.extension().is_some_and(|ext| ext == "db"))
        .unwrap();
    let socket = place.store.join(host::SOCKET);
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    listener.set_nonblocking(true).unwrap();
    let thread = std::thread::spawn(move || {
        let commits = Arc::new(AtomicUsize::new(0));
        let ended = Arc::new(AtomicBool::new(false));
        let mut serving = Vec::new();
        while !ended.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    stream.set_nonblocking(false).unwrap();
                    let (state, commits, ended) = (state.clone(), commits.clone(), ended.clone());
                    serving.push(std::thread::spawn(move || {
                        moving_connection(&state, stream, &commits, &ended);
                    }));
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(5)),
            }
        }
        for thread in serving {
            let _ = thread.join();
        }
        commits.load(Ordering::SeqCst)
    });
    (thread, socket)
}

/// One connection of [`moving_host`].
fn moving_connection(
    state: &Path,
    stream: std::os::unix::net::UnixStream,
    commits: &std::sync::atomic::AtomicUsize,
    ended: &std::sync::atomic::AtomicBool,
) {
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::Ordering;
    let conn =
        rusqlite::Connection::open_with_flags(state, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let last: u64 = conn
        .query_row("SELECT coalesce(max(seq), 0) FROM judgments", [], |row| {
            row.get(0)
        })
        .unwrap();
    let mut writer = stream.try_clone().unwrap();
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { return };
        let ask: serde_json::Value = serde_json::from_str(&line).unwrap();
        let answer = match ask["ask"].as_str().unwrap() {
            "hello" => host::Identity::own().hello(serde_json::json!({"answer": "hello"})),
            "read" => {
                let binds: Vec<rusqlite::types::Value> = ask["binds"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|bind| {
                        let bind: boom::db::SqlValue =
                            serde_json::from_value(bind.clone()).unwrap();
                        boom::db::to_sql(&bind)
                    })
                    .collect();
                let mut statement = conn.prepare(ask["sql"].as_str().unwrap()).unwrap();
                let columns = statement.column_count();
                let rows: Vec<serde_json::Value> = statement
                    .query_map(rusqlite::params_from_iter(binds), |row| {
                        (0..columns)
                            .map(|at| {
                                use rusqlite::types::ValueRef;
                                Ok(match row.get_ref(at)? {
                                    ValueRef::Null => serde_json::Value::Null,
                                    ValueRef::Integer(n) => n.into(),
                                    ValueRef::Real(r) => r.into(),
                                    ValueRef::Text(t) => String::from_utf8_lossy(t).into(),
                                    ValueRef::Blob(b) => b
                                        .iter()
                                        .map(|byte| serde_json::Value::from(*byte))
                                        .collect(),
                                })
                            })
                            .collect::<rusqlite::Result<Vec<_>>>()
                            .map(serde_json::Value::Array)
                    })
                    .unwrap()
                    .collect::<rusqlite::Result<_>>()
                    .unwrap();
                serde_json::json!({"answer": "rows", "rows": rows, "fixed": last})
            }
            "commit" => {
                commits.fetch_add(1, Ordering::SeqCst);
                serde_json::json!({"answer": "moved", "last": last + 1})
            }
            _ => {
                ended.store(true, Ordering::SeqCst);
                serde_json::json!({"answer": "ending"})
            }
        };
        if writer.write_all(format!("{answer}\n").as_bytes()).is_err() {
            return;
        }
    }
}

/// A commit through boom host holds at the base that the command read:
/// where the store moves under each commit, the command reads and judges
/// again, up to 32 times, then exits 3 and commits nothing.
#[test]
fn a_store_that_moves_under_each_commit() {
    let place = Place::new();
    place.made();
    let before = place.rows();
    let (moving, socket) = moving_host(&place);
    let outcome = place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--provenance",
        "run-1",
    ]);
    host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own())
        .unwrap()
        .end(&place.store, &crate::tests::support::ender())
        .unwrap();
    let commits = moving.join().unwrap();
    let _ = std::fs::remove_file(socket);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("moved under each of 32 commits"),
        "{outcome:?}"
    );
    assert_eq!(commits, 32);
    assert_eq!(place.rows(), before);
}

/// `boom host` refuses an event that lists a file that `files.sqlite`
/// does not keep, naming it, and commits nothing.
#[test]
fn an_event_whose_file_the_machine_does_not_keep_through_boom_host() {
    let place = Place::new();
    place.made();
    let serving = Serving::of(&place.store, None);
    let rows = place.rows();
    let (name, short) = proposal("a-claim-holds");
    let entry = boom::entry::Entry::parse(short["signed"].as_str().unwrap()).unwrap();
    let boom::entry::Act::Proposed { mut claim, .. } = entry.act.clone() else {
        panic!("{entry:?}");
    };
    let file = boom::entry::File::of(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>");
    claim.origin = vec![boom::claim::Origin::File {
        name: "mockup.svg".to_owned(),
        fingerprint: file.fingerprint.clone(),
    }];
    let entry = boom::entry::Entry {
        act: boom::entry::Act::Proposed {
            claim,
            imported: None,
            attach: None,
            correlation: None,
        },
        ..entry
    };
    let event = boom::entry::Event::of(&entry.signed_part(), None, &[])
        .listing(std::slice::from_ref(&file));
    let mut client =
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own()).unwrap();
    let refused = client
        .commit_raw(
            "local",
            1,
            vec![serde_json::json!({"name": name, "args": event.args()})],
        )
        .unwrap_err();
    assert_eq!(
        refused,
        boom::Failure::Refused(format!(
            "an event lists the file {}, which this machine does not keep beside the store",
            file.fingerprint
        ))
    );
    drop(client);
    drop(serving);
    assert_eq!(place.rows(), rows);
}

/// A person's key that takes its time: before it signs, `touch` runs, as
/// what the machine does while the person reads what the act takes and
/// touches the key.
struct SlowKeys<'a> {
    keys: &'a super::support::SoftKeys,
    touch: &'a dyn Fn(),
}

struct SlowSigner<'a> {
    signer: Box<dyn boom::sign::Signer + 'a>,
    touch: &'a dyn Fn(),
}

impl boom::sign::Keys for SlowKeys<'_> {
    fn signer(
        &self,
        key: &boom::sign::Key,
    ) -> Result<Box<dyn boom::sign::Signer + '_>, boom::Failure> {
        Ok(Box::new(SlowSigner {
            signer: self.keys.signer(key)?,
            touch: self.touch,
        }))
    }
}

impl boom::sign::Signer for SlowSigner<'_> {
    fn public_key(&self) -> &ssh_key::PublicKey {
        self.signer.public_key()
    }

    fn sign(&self, namespace: &str, message: &[u8]) -> Result<String, boom::sign::SignError> {
        (self.touch)();
        self.signer.sign(namespace, message)
    }

    fn tell(&self, words: &str) {
        self.signer.tell(words);
    }
}

/// Returns once no `boom host` of the folder `folder` holds its lock, and
/// fails the test after 30 seconds.
fn host_gone(folder: &Path) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while host::lock(folder).is_err() {
        assert!(
            std::time::Instant::now() < until,
            "boom host of {} runs on",
            folder.display()
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

/// Asks the `boom host` of `folder` to end, as a command of a newer
/// version does, its `hello` naming 99.0.0, and returns once it has gone.
fn ended_by_a_newer_version(folder: &Path) {
    use std::io::{BufRead, BufReader, Write};
    let stream = std::os::unix::net::UnixStream::connect(host::socket(folder)).unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut writer = stream;
    let mut answer = |ask: &str| {
        writer.write_all(format!("{ask}\n").as_bytes()).unwrap();
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        serde_json::from_str::<serde_json::Value>(&line).unwrap()
    };
    let hello = answer(r#"{"ask":"hello","version":"99.0.0"}"#);
    assert_eq!(hello["version"], boom::version::word());
    assert_eq!(answer(r#"{"ask":"end"}"#)["answer"], "ending");
    host_gone(folder);
}

/// A `boom host` of the folder `folder` on a thread of the test, which
/// ends once no ask has come for `idle`.
fn serving_idle(folder: &Path, idle: std::time::Duration) -> std::thread::JoinHandle<()> {
    let at = folder.to_path_buf();
    let thread = std::thread::spawn(move || {
        let lock = host::lock(&at).unwrap();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let tasks = tokio_util::task::TaskTracker::new();
            let stop = tokio_util::sync::CancellationToken::new();
            let listener = host::bind(&at).unwrap();
            let host = Host::new(&at, None, &tasks, &stop);
            let run = super::support::run_in(&at);
            host::serve(host, run, listener, idle, stop.clone())
                .await
                .unwrap();
            stop.cancel();
            tasks.close();
            tasks.wait().await;
        });
        std::fs::remove_file(host::socket(&at)).unwrap();
        // An unlock, as `boom host` ends with: a closed file alone keeps
        // the lock while a program that another test starts holds a copy.
        lock.unlock().unwrap();
    });
    host::answers(folder).unwrap();
    thread
}

/// Runs `act` of the person ada, whose key ends `boom host` while it
/// signs by `end`, and asserts that the act answers and its entry
/// counts: the store's last act is `last`.
fn signed_while_boom_host_ends(place: &Place, act: &[&str], end: &dyn Fn(), last: &str) {
    let ended = std::cell::Cell::new(false);
    let touch = || {
        end();
        ended.set(true);
    };
    let keys = SlowKeys {
        keys: &place.keys,
        touch: &touch,
    };
    let outcome = place.run_with(&keys, act);
    assert!(ended.get(), "the key signed nothing: {outcome:?}");
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let entry = place.log().last().unwrap().clone();
    assert_eq!(entry["act"], last, "{entry}");
    assert_eq!(entry["counted"], true, "{entry}");
}

/// The order of 2026-12-12 on deneb: `boom accept` reads through boom
/// host, and while the person's key signs, a command of a newer version
/// asks boom host to end. The accept commits, as it would had boom host
/// run on.
#[test]
fn an_accept_commits_where_a_command_of_another_version_ends_boom_host_while_the_key_signs() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let _serving = Serving::of(&place.store, None);
    let target = format!("money-has-currency@{version}");
    signed_while_boom_host_ends(
        &place,
        &["accept", &target, "--key", &ada],
        &|| ended_by_a_newer_version(&place.store),
        "accepted",
    );
    assert_eq!(place.status("money-has-currency", &version), "accepted");
}

/// `boom accept` reads through boom host, and the person's key takes
/// longer than boom host waits for an ask. The accept commits.
#[test]
fn an_accept_commits_where_boom_host_ends_idle_while_the_key_signs() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let serving = serving_idle(&place.store, std::time::Duration::from_secs(1));
    let target = format!("money-has-currency@{version}");
    signed_while_boom_host_ends(
        &place,
        &["accept", &target, "--key", &ada],
        &|| host_gone(&place.store),
        "accepted",
    );
    serving.join().unwrap();
    assert_eq!(place.status("money-has-currency", &version), "accepted");
}

/// `boom accept` holds the store alone, with no `boom host`, and lets it
/// go while the person's key signs: another command writes meanwhile,
/// from another thread as from another process, and the accept commits
/// after it at the base that it then reads.
#[test]
fn an_accept_lets_go_of_the_store_that_it_holds_alone_while_the_key_signs() {
    let mut place = Place::new();
    place.env.store_wait = super::support::SHORT_WAIT;
    let place = place;
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let written = std::cell::RefCell::new(None);
    let touch = || {
        let other = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    place.run(&[
                        "propose",
                        "invariant",
                        "names-no-plan",
                        "A claim names no plan.",
                        "--provenance",
                        "run-2",
                    ])
                })
                .join()
                .unwrap()
        });
        *written.borrow_mut() = Some(other);
    };
    let keys = SlowKeys {
        keys: &place.keys,
        touch: &touch,
    };
    let target = format!("money-has-currency@{version}");
    let outcome = place.run_with(&keys, &["accept", &target, "--key", &ada]);
    let other = written.borrow_mut().take().expect("the key signed nothing");
    assert_eq!(other.code, 0, "{other:?}");
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let acts: Vec<_> = place
        .log()
        .iter()
        .rev()
        .take(2)
        .map(|entry| (entry["act"].clone(), entry["counted"].clone()))
        .collect();
    assert_eq!(
        acts,
        [
            (serde_json::json!("accepted"), serde_json::json!(true)),
            (serde_json::json!("proposed"), serde_json::json!(true)),
        ]
    );
    assert_eq!(place.status("money-has-currency", &version), "accepted");
}

/// A reject reads through boom host, which ends while the person's key
/// signs, and a note runs meanwhile, from another thread as from another
/// process, with no key asked. Each commits, and counts.
#[test]
fn a_reject_and_a_note_commit_where_boom_host_ends_while_the_key_signs() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let target = format!("money-has-currency@{version}");
    let _serving = Serving::of(&place.store, None);
    signed_while_boom_host_ends(
        &place,
        &["reject", &target, "--reason", "Not yet.", "--key", &ada],
        &|| {
            let signatures = place.keys.signatures();
            let noted = std::thread::scope(|scope| {
                scope
                    .spawn(|| {
                        place.run(&[
                            "note",
                            &target,
                            "--paragraph",
                            "0",
                            "Name the currency's code.",
                        ])
                    })
                    .join()
                    .unwrap()
            });
            assert_eq!(noted.code, 0, "{noted:?}");
            assert_eq!(place.keys.signatures(), signatures, "the note asked a key");
            ended_by_a_newer_version(&place.store);
        },
        "rejected",
    );
    let log = place.log();
    let noted = &log[log.len() - 2];
    assert_eq!(noted["act"], "noted", "{noted}");
    assert_eq!(noted["signature"], serde_json::Value::Null, "{noted}");
    assert_eq!(noted["counted"], true, "{noted}");
}
