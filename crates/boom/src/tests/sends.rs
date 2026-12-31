//! boom host sends a drive's files to the cloud: a commit's files before
//! it commits them, a commit that goes on where they cannot be sent, the
//! files of each event that waits to push, and a refused token's hold.
//! Each test stands in for the cloud on 127.0.0.1 and runs on tokio's
//! real clock, each wait of the sends set to a second or two.

use std::path::{Path, PathBuf};
use std::time::Duration;

use boom::host::{self, Committed, Host, Waits};
use serde_json::Value;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::cloud::{self, Cloud};

/// The waits of a test's sends: a bound of two seconds, a second between
/// sends, and a hold of two seconds.
pub(super) const BRIEF: Waits = Waits {
    bound: Duration::from_secs(2),
    between: Duration::from_secs(1),
    hold: Duration::from_secs(2),
};

/// A runtime of several threads on tokio's real clock.
pub(super) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
}

/// The bytes of a file of its own for `n`.
pub(super) fn file(n: usize) -> Vec<u8> {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\"><text>file {n}</text></svg>").into_bytes()
}

/// The event of an agent's proposal of `name` whose origin is each of
/// `files`, listing them.
pub(super) fn listing(name: &str, files: &[Vec<u8>]) -> (String, Value) {
    let listed: Vec<boom::entry::File> = files
        .iter()
        .map(|bytes| boom::entry::File::of(bytes))
        .collect();
    let mut claim = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        name,
        "A claim holds.",
        Vec::new(),
        None,
        None,
        None,
    );
    claim.origin = listed
        .iter()
        .enumerate()
        .map(|(at, file)| boom::claim::Origin::File {
            name: format!("file-{at}.svg"),
            fingerprint: file.fingerprint.clone(),
        })
        .collect();
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    let event = boom::entry::Event::of(&entry.signed_part(), None, &[]).listing(&listed);
    (event.name.clone(), event.args())
}

/// Makes the store of the drive `d-1` in `folder` hold one entry, the claim
/// `first-claim`, committed by a `boom host` of no account on `tasks` under
/// `stop`. A store of an attached drive with no entry waits for the cloud to
/// say whether its log is empty
/// (a-drives-boom-begins-once),
/// which a cloud that is away never says, so a test of a computer that has
/// its Boom begins here.
pub(super) async fn begun_at(folder: &Path, (tasks, stop): (&TaskTracker, &CancellationToken)) {
    let alone = Mutex::new(Host::new(folder, None, tasks, stop));
    let committed = host::commit(&alone, "d-1", 0, vec![listing("first-claim", &[])])
        .await
        .unwrap();
    assert_eq!(committed, Committed::Committed(1));
    alone.lock().await.shut().await;
}

/// A host's folder of boom's stores and of its accounts, attached to
/// `cloud` for the drive `d-1`.
pub(super) struct Machine {
    dir: tempfile::TempDir,
    pub(super) tasks: TaskTracker,
    pub(super) stop: CancellationToken,
}

impl Machine {
    pub(super) fn attached_to(cloud: &Cloud) -> Machine {
        let dir = tempfile::tempdir().unwrap();
        cloud.attach(&dir.path().join("accounts"), "acc-1", &["d-1"]);
        Machine {
            dir,
            tasks: TaskTracker::new(),
            stop: CancellationToken::new(),
        }
    }

    /// [`begun_at`] in the machine's folder, on its tasks.
    pub(super) async fn begun(&self) {
        begun_at(&self.folder(), (&self.tasks, &self.stop)).await;
    }

    /// The folder of boom's stores.
    pub(super) fn folder(&self) -> PathBuf {
        self.dir.path().join("boom")
    }

    /// A `boom host` of the machine, with `waits`.
    pub(super) fn host(&self, waits: Waits) -> Host {
        let mut host = Host::new(
            &self.folder(),
            Some(cloud::accounts(&self.dir.path().join("accounts"))),
            &self.tasks,
            &self.stop,
        );
        host.set_waits(waits);
        host
    }

    /// Writes the host's own `host.toml` beside the machine's accounts
    /// folder, naming `drives` and `cloud`'s origin.
    pub(super) fn host_own(&self, cloud: &Cloud, drives: &[&str]) {
        cloud::host_own_at(self.dir.path(), &cloud.origin, drives);
    }

    /// The files kept beside the store of `drive`.
    pub(super) fn files(&self, drive: &str) -> boom::files::Files {
        boom::files::Files::at(&boom::store::Location::new(&self.folder(), drive).store())
    }

    /// Keeps `files` beside the store of `drive`.
    pub(super) fn keep(&self, drive: &str, files: &[Vec<u8>]) {
        self.files(drive)
            .keep(files.iter().map(Vec::as_slice))
            .unwrap();
    }

    /// Stops what the machine's hosts started, and waits for it.
    pub(super) async fn end(&self) {
        self.stop.cancel();
        self.tasks.close();
        self.tasks.wait().await;
    }
}

/// The store's last event through `host`.
async fn last(host: &Mutex<Host>, drive: &str) -> u64 {
    let answered = host
        .lock()
        .await
        .read(drive, "SELECT coalesce(max(seq), 0) FROM acts", &[])
        .await
        .unwrap();
    answered.rows[0].get::<i64>(0).unwrap() as u64
}

/// Sends at a commit.
mod at_a_commit {
    use boom::store::Starter;
    use serde_json::json;

    use super::super::images::svg;
    use super::super::support::{path_arg, Place};
    use super::*;

    /// Starts `boom host` on a thread of the test, with its keys in memory,
    /// as `boom host` runs.
    fn start(folder: &Path, accounts: Option<&Path>) -> Result<host::Woken, boom::Failure> {
        let (at, accounts) = (folder.to_path_buf(), accounts.map(cloud::accounts));
        std::thread::spawn(move || host::run(&at, accounts));
        host::answers(folder).map(|()| host::Woken::Answers(None))
    }

    /// The last event of the drive `d-1`'s store, as the `boom host` of
    /// `folder` answers it.
    fn hosts_last(folder: &Path) -> Value {
        let mut client = host::Client::connect(&host::socket(folder), &boom::host::Identity::own())
            .expect("boom host runs");
        let answered = client
            .read("d-1", "SELECT max(seq) FROM acts", &[])
            .unwrap();
        json!(answered.rows[0].get::<u64>(0).unwrap())
    }

    /// `boom propose --drive d-1` of a narrative with an image that the
    /// cloud does not hold puts the image's bytes at its upload's URL,
    /// with its size and its SHA-256 in the upload's headers, commits the
    /// event after the put, and exits 0.
    #[test]
    fn a_file_that_the_cloud_does_not_hold() {
        let mut place = Place::new();
        let cloud = Cloud::start();
        let accounts = place
            .env
            .xdg_config_home
            .clone()
            .unwrap()
            .join("flume/accounts");
        let ada = place.key("ada", 1);
        let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-1"]);
        assert_eq!(init.code, 0, "{init:?}");
        cloud.attach(&accounts, "acc-1", &["d-1"]);
        place.env.start_host = Starter(start);
        let folder = place.store.clone();
        cloud.look(move || hosts_last(&folder));
        let image = svg("the parts");
        let folder = place.dir.path().join("narrative");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("parts.svg"), &image).unwrap();
        std::fs::write(
            folder.join("narrative.md"),
            "# The parts\n\n![The parts](parts.svg)\n",
        )
        .unwrap();
        let body = path_arg(&folder.join("narrative.md"));
        let proposed = place.run(&[
            "propose",
            "narrative",
            "boom-end-to-end",
            "Boom, end to end",
            "--body",
            &body,
            "--provenance",
            "run-1",
            "--drive",
            "d-1",
        ]);
        assert_eq!(proposed.code, 0, "{proposed:?}");
        let fingerprint = boom::sha256_hex(&image);
        let puts = cloud.puts();
        assert_eq!(puts.len(), 1, "{puts:?}");
        assert_eq!(puts[0].fingerprint, fingerprint);
        assert_eq!(puts[0].bytes, image);
        assert_eq!(
            puts[0].header("content-length"),
            Some(image.len().to_string().as_str())
        );
        assert_eq!(
            puts[0].header("x-amz-checksum-sha256"),
            Some(cloud::checksum(&fingerprint).as_str())
        );
        // At the put, the store's last event was the registration, and boom
        // host answered so while the send ran: the proposal was committed
        // after it.
        assert_eq!(puts[0].seen, Some(json!(1)));
        assert_eq!(hosts_last(&place.store), json!(2));
        host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own())
            .expect("boom host runs")
            .end(&place.store, &crate::tests::support::ender())
            .unwrap();
    }

    /// A file that the cloud answers as held is not put, and the commit
    /// goes on.
    #[test]
    fn a_file_that_the_cloud_holds() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let held = file(1);
        cloud.hold(&boom::sha256_hex(&held));
        machine.keep("d-1", std::slice::from_ref(&held));
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(BRIEF));
            let committed = host::commit(
                &host,
                "d-1",
                1,
                vec![listing("a-claim", std::slice::from_ref(&held))],
            )
            .await
            .unwrap();
            assert_eq!(committed, Committed::Committed(2));
            assert_eq!(cloud.upload_asks(), [[boom::sha256_hex(&held)]]);
            assert!(cloud.puts().is_empty(), "{:?}", cloud.puts());
            host.lock().await.shut().await;
            machine.end().await;
        });
    }

    /// A commit that lists 65 files asks for the uploads of 64 and then
    /// of 1, and puts each that the cloud does not hold.
    #[test]
    fn more_files_than_one_ask() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let files: Vec<Vec<u8>> = (0..65).map(file).collect();
        let held = boom::sha256_hex(&files[10]);
        cloud.hold(&held);
        machine.keep("d-1", &files);
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(BRIEF));
            let committed = host::commit(&host, "d-1", 1, vec![listing("a-claim", &files)])
                .await
                .unwrap();
            assert_eq!(committed, Committed::Committed(2));
            let asks: Vec<usize> = cloud.upload_asks().iter().map(Vec::len).collect();
            assert_eq!(asks, [64, 1]);
            let put: Vec<String> = cloud
                .puts()
                .into_iter()
                .map(|put| put.fingerprint)
                .collect();
            let unheld: Vec<String> = files
                .iter()
                .map(|bytes| boom::sha256_hex(bytes))
                .filter(|fingerprint| *fingerprint != held)
                .collect();
            assert_eq!(put, unheld);
            host.lock().await.shut().await;
            machine.end().await;
        });
    }

    /// A commit to the drive `local`, on a host attached for another
    /// drive, makes no call to the cloud.
    #[test]
    fn a_drive_with_no_cloud() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        machine.keep("local", std::slice::from_ref(&listed));
        runtime().block_on(async {
            let host = Mutex::new(machine.host(BRIEF));
            let committed = host::commit(
                &host,
                "local",
                0,
                vec![listing("a-claim", std::slice::from_ref(&listed))],
            )
            .await
            .unwrap();
            assert_eq!(committed, Committed::Committed(1));
            assert_eq!(last(&host, "local").await, 1);
            host.lock().await.shut().await;
            machine.end().await;
        });
        assert_eq!(cloud.token_asks(), 0);
        assert!(cloud.upload_asks().is_empty());
        assert!(cloud.puts().is_empty());
    }

    /// A commit of a file for the drive `d-2` on `machine`, through its
    /// `boom host`, makes no call to `cloud`, and `d-2`'s own
    /// `files.sqlite` keeps the file.
    fn committed_on_the_machine_alone(machine: &Machine, cloud: &Cloud) {
        let listed = file(1);
        machine.keep("d-2", std::slice::from_ref(&listed));
        runtime().block_on(async {
            let host = Mutex::new(machine.host(BRIEF));
            let committed = host::commit(
                &host,
                "d-2",
                0,
                vec![listing("a-claim", std::slice::from_ref(&listed))],
            )
            .await
            .unwrap();
            assert_eq!(committed, Committed::Committed(1));
            assert_eq!(last(&host, "d-2").await, 1);
            host.lock().await.shut().await;
            machine.end().await;
        });
        assert_eq!(cloud.token_asks(), 0);
        assert!(cloud.upload_asks().is_empty());
        assert!(cloud.puts().is_empty());
        assert_eq!(
            machine
                .files("d-2")
                .bytes(&boom::sha256_hex(&listed))
                .unwrap(),
            Some(listed)
        );
    }

    /// A commit to a drive that no account holds, on a host whose
    /// account's `host.toml` names another drive at a cloud that answers,
    /// makes no call to the cloud, and the drive's own `files.sqlite`
    /// keeps the file.
    #[test]
    fn a_commit_to_a_drive_that_no_account_holds() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        committed_on_the_machine_alone(&machine, &cloud);
    }

    /// A commit to a drive that the host's own `host.toml` names, with
    /// the origin of a cloud that answers, and that no account's
    /// `host.toml` names, makes no call to the cloud.
    #[test]
    fn a_commit_to_a_drive_of_the_hosts_own_host_toml() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        machine.host_own(&cloud, &["d-2"]);
        committed_on_the_machine_alone(&machine, &cloud);
    }
}

/// A commit whose sends fail goes on.
mod a_failed_send {
    use boom::store::Starter;

    use super::super::images::svg;
    use super::super::support::{path_arg, Place};
    use super::*;
    use crate::tests::cloud::Uploads;

    /// An origin of this machine that refuses every connection.
    const REFUSING: &str = "http://127.0.0.1:9";

    /// Starts `boom host` on a thread of the test, with its keys in
    /// memory and the waits of [`BRIEF`].
    fn start_briefly(folder: &Path, accounts: Option<&Path>) -> Result<host::Woken, boom::Failure> {
        let (at, accounts) = (folder.to_path_buf(), accounts.map(cloud::accounts));
        std::thread::spawn(move || host::run_with_waits(&at, accounts, BRIEF));
        host::answers(folder).map(|()| host::Woken::Answers(None))
    }

    /// `boom propose --drive d-1` of a narrative with an image, where the
    /// cloud refuses every connection, exits 0, and the store holds the
    /// proposal, which waits to sync.
    #[test]
    fn a_cloud_that_refuses_every_connection() {
        let mut place = Place::new();
        let accounts = place
            .env
            .xdg_config_home
            .clone()
            .unwrap()
            .join("flume/accounts");
        let ada = place.key("ada", 1);
        let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-1"]);
        assert_eq!(init.code, 0, "{init:?}");
        cloud::attach_at(&accounts, "acc-1", REFUSING, &["d-1"]);
        place.env.start_host = Starter(start_briefly);
        let folder = place.dir.path().join("narrative");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("parts.svg"), svg("the parts")).unwrap();
        std::fs::write(
            folder.join("narrative.md"),
            "# The parts\n\n![The parts](parts.svg)\n",
        )
        .unwrap();
        let body = path_arg(&folder.join("narrative.md"));
        let proposed = place.run(&[
            "propose",
            "narrative",
            "boom-end-to-end",
            "Boom, end to end",
            "--body",
            &body,
            "--provenance",
            "run-1",
            "--drive",
            "d-1",
        ]);
        assert_eq!(proposed.code, 0, "{proposed:?}");
        let mut client =
            host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own())
                .expect("boom host runs");
        let host::Answered { rows, fixed, .. } = client
            .read("d-1", "SELECT act FROM acts ORDER BY seq", &[])
            .unwrap();
        let acts: Vec<String> = rows.into_iter().map(|row| row.get(0).unwrap()).collect();
        assert_eq!(acts, ["registered", "proposed"]);
        assert!(fixed < 2, "the proposal waits to sync: {fixed}");
        client
            .end(&place.store, &crate::tests::support::ender())
            .unwrap();
    }

    /// Where the cloud never answers the ask for uploads, the commit goes
    /// on once the bound has passed, and answers.
    #[test]
    fn a_cloud_that_does_not_answer() {
        let cloud = Cloud::start();
        cloud.uploads(Uploads::Silent);
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        machine.keep("d-1", std::slice::from_ref(&listed));
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(BRIEF));
            host.lock().await.store("d-1").await.unwrap();
            let began = std::time::Instant::now();
            let committed = host::commit(
                &host,
                "d-1",
                1,
                vec![listing("a-claim", std::slice::from_ref(&listed))],
            )
            .await
            .unwrap();
            let took = began.elapsed();
            assert_eq!(committed, Committed::Committed(2));
            assert!(took >= BRIEF.bound, "it committed after {took:?}");
            assert!(
                took < BRIEF.bound + Duration::from_secs(5),
                "it committed after {took:?}"
            );
            assert_eq!(cloud.upload_asks().len(), 1);
            assert!(cloud.puts().is_empty());
            host.lock().await.shut().await;
            machine.end().await;
        });
    }

    /// A commit less than the wait between sends after a failed send
    /// makes no call to the cloud before it commits.
    #[test]
    fn a_commit_soon_after_a_failed_send() {
        let cloud = Cloud::start();
        cloud.uploads(Uploads::Failed);
        let machine = Machine::attached_to(&cloud);
        let (first, second) = (file(1), file(2));
        machine.keep("d-1", &[first.clone(), second.clone()]);
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(Waits {
                between: Duration::from_secs(60),
                ..BRIEF
            }));
            host::commit(&host, "d-1", 1, vec![listing("a-claim", &[first])])
                .await
                .unwrap();
            assert_eq!(cloud.upload_asks().len(), 1, "the first send asked");
            cloud.uploads(Uploads::Answered);
            let committed =
                host::commit(&host, "d-1", 2, vec![listing("another-claim", &[second])])
                    .await
                    .unwrap();
            assert_eq!(committed, Committed::Committed(3));
            // The sends hold their token, so a send would ask for uploads
            // first.
            assert_eq!(cloud.upload_asks().len(), 1, "the second commit asked");
            assert!(cloud.puts().is_empty());
            host.lock().await.shut().await;
            machine.end().await;
        });
    }

    /// `Host::new` bounds a commit's sends at 15 seconds, and waits a
    /// minute after a failed send.
    #[test]
    fn boom_host_bounds_its_sends_at_15_seconds_and_waits_a_minute() {
        let machine = Machine::attached_to(&Cloud::start());
        let host = Host::new(&machine.folder(), None, &machine.tasks, &machine.stop);
        assert_eq!(host.waits().bound, Duration::from_secs(15));
        assert_eq!(host.waits().between, Duration::from_secs(60));
    }
}

/// Whether `what` holds within `within`, looking again each 50
/// milliseconds on the runtime's clock.
pub(super) async fn soon(within: Duration, what: impl Fn() -> bool) -> bool {
    let until = tokio::time::Instant::now() + within;
    while tokio::time::Instant::now() < until {
        if what() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    what()
}

/// `host` served on a socket of `machine`'s folder until the stop that
/// it gives is cancelled.
pub(super) fn served(
    machine: &Machine,
    host: Host,
) -> (
    tokio::task::JoinHandle<Result<(), boom::Failure>>,
    CancellationToken,
) {
    let listener = host::bind(&machine.folder()).unwrap();
    let stop = machine.stop.child_token();
    let run = crate::tests::support::run_in(&machine.folder());
    let serving = tokio::spawn(host::serve(host, run, listener, host::IDLE, stop.clone()));
    (serving, stop)
}

/// The sends of the events that wait to push.
mod waiting_events {
    use super::*;
    use crate::tests::cloud::Uploads;

    /// Where the ask for uploads failed at the commit and the cloud
    /// answers from then on, boom host puts the event's file with no
    /// command once the wait between sends has passed.
    #[test]
    fn a_send_that_failed_at_the_commit() {
        let cloud = Cloud::start();
        cloud.uploads(Uploads::Failed);
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        machine.keep("d-1", std::slice::from_ref(&listed));
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(BRIEF));
            host::commit(
                &host,
                "d-1",
                1,
                vec![listing("a-claim", std::slice::from_ref(&listed))],
            )
            .await
            .unwrap();
            assert!(cloud.puts().is_empty());
            cloud.uploads(Uploads::Answered);
            let (serving, stop) = served(&machine, host.into_inner());
            assert!(
                soon(Duration::from_secs(10), || cloud.puts().len() == 1).await,
                "{:?}",
                cloud.upload_asks()
            );
            assert_eq!(cloud.puts()[0].bytes, listed);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where the store holds an event that waits to push and lists a file
    /// that the cloud does not hold, a boom host that starts and opens the
    /// store puts the file, with no commit.
    #[test]
    fn an_event_that_waited_while_boom_host_was_down() {
        let cloud = Cloud::start();
        cloud.uploads(Uploads::Failed);
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        machine.keep("d-1", std::slice::from_ref(&listed));
        runtime().block_on(async {
            machine.begun().await;
            let before = Mutex::new(machine.host(BRIEF));
            host::commit(
                &before,
                "d-1",
                1,
                vec![listing("a-claim", std::slice::from_ref(&listed))],
            )
            .await
            .unwrap();
            before.lock().await.shut().await;
            assert!(cloud.puts().is_empty());
            cloud.uploads(Uploads::Answered);
            let mut host = machine.host(BRIEF);
            host.store("d-1").await.unwrap();
            assert!(host.waits_to_sync(), "the event waits to push");
            let (serving, stop) = served(&machine, host);
            assert!(
                soon(Duration::from_secs(10), || cloud.puts().len() == 1).await,
                "{:?}",
                cloud.upload_asks()
            );
            assert_eq!(cloud.puts()[0].bytes, listed);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// A file that boom host put is not asked for again while its event
    /// still waits to push.
    #[test]
    fn a_file_sent_once() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        let fingerprint = boom::sha256_hex(&listed);
        machine.keep("d-1", std::slice::from_ref(&listed));
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(BRIEF));
            host::commit(
                &host,
                "d-1",
                1,
                vec![listing("a-claim", std::slice::from_ref(&listed))],
            )
            .await
            .unwrap();
            assert_eq!(cloud.puts().len(), 1);
            assert!(host.lock().await.waits_to_sync(), "the event waits to push");
            let (serving, stop) = served(&machine, host.into_inner());
            // Three times the wait between sends, at a look each second.
            tokio::time::sleep(BRIEF.between * 3).await;
            let asked = cloud
                .upload_asks()
                .iter()
                .filter(|ask| ask.contains(&fingerprint))
                .count();
            assert_eq!(asked, 1, "{:?}", cloud.upload_asks());
            assert_eq!(cloud.puts().len(), 1);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }
}

/// A refused token holds the sends of its drive.
mod refused_token {
    use super::*;
    use crate::tests::cloud::{Tokens, Uploads};

    /// The waits of these tests: a hold of two seconds, which a fifth of
    /// a second between sends does not shorten.
    const HOLDING: Waits = Waits {
        bound: Duration::from_secs(2),
        between: Duration::from_millis(200),
        hold: Duration::from_secs(2),
    };

    /// `host` with the store of the drive `d-1` open, once the store's own
    /// sync has asked the cloud for its one token.
    async fn opened(host: &mut Host, cloud: &Cloud) {
        host.store("d-1").await.unwrap();
        assert!(
            soon(Duration::from_secs(10), || cloud.token_asks() >= 1).await,
            "the store's sync asks for a token"
        );
    }

    /// Where the cloud refuses the ask for a sync token, boom host makes
    /// no call for that drive's sends until the hold has passed, commits
    /// each command's events in it, and asks again after it.
    #[test]
    fn a_refused_token() {
        let cloud = Cloud::start();
        cloud.tokens(Tokens::Refused);
        let machine = Machine::attached_to(&cloud);
        let files: Vec<Vec<u8>> = (1..=3).map(file).collect();
        machine.keep("d-1", &files);
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(HOLDING));
            opened(&mut *host.lock().await, &cloud).await;
            let before = cloud.token_asks();
            let committed = host::commit(&host, "d-1", 1, vec![listing("first", &files[0..1])])
                .await
                .unwrap();
            assert_eq!(committed, Committed::Committed(2));
            assert_eq!(cloud.token_asks(), before + 1, "the send asked once");
            let refused = cloud.token_asks();
            // Past the wait between sends, within the hold.
            tokio::time::sleep(HOLDING.between * 2).await;
            let committed = host::commit(&host, "d-1", 2, vec![listing("second", &files[1..2])])
                .await
                .unwrap();
            assert_eq!(committed, Committed::Committed(3));
            host.lock().await.send_waiting();
            tokio::time::sleep(HOLDING.between * 2).await;
            assert_eq!(cloud.token_asks(), refused, "a call in the hold");
            assert!(cloud.upload_asks().is_empty());
            // After the hold, a commit asks again.
            tokio::time::sleep(HOLDING.hold).await;
            cloud.tokens(Tokens::Given);
            let committed = host::commit(&host, "d-1", 3, vec![listing("third", &files[2..3])])
                .await
                .unwrap();
            assert_eq!(committed, Committed::Committed(4));
            assert_eq!(cloud.token_asks(), refused + 1);
            assert_eq!(cloud.upload_asks(), [[boom::sha256_hex(&files[2])]]);
            host.lock().await.shut().await;
            machine.end().await;
        });
    }

    /// A token that the ask for uploads finds refused is dropped, so the
    /// next send asks for a new one.
    #[test]
    fn a_token_that_the_ask_for_uploads_refuses_is_dropped() {
        let cloud = Cloud::start();
        cloud.uploads(Uploads::Refused);
        let machine = Machine::attached_to(&cloud);
        let files: Vec<Vec<u8>> = (1..=2).map(file).collect();
        machine.keep("d-1", &files);
        runtime().block_on(async {
            machine.begun().await;
            let host = Mutex::new(machine.host(HOLDING));
            opened(&mut *host.lock().await, &cloud).await;
            let before = cloud.token_asks();
            host::commit(&host, "d-1", 1, vec![listing("first", &files[0..1])])
                .await
                .unwrap();
            assert_eq!(cloud.token_asks(), before + 1);
            assert_eq!(cloud.upload_asks().len(), 1);
            cloud.uploads(Uploads::Answered);
            tokio::time::sleep(HOLDING.between * 2).await;
            host::commit(&host, "d-1", 2, vec![listing("second", &files[1..2])])
                .await
                .unwrap();
            assert_eq!(cloud.token_asks(), before + 2, "a new token was asked");
            assert_eq!(cloud.puts().len(), 1);
            host.lock().await.shut().await;
            machine.end().await;
        });
    }

    /// `Host::new` holds a refused token's drive for an hour.
    #[test]
    fn boom_host_holds_a_refused_token_an_hour() {
        let machine = Machine::attached_to(&Cloud::start());
        let host = Host::new(&machine.folder(), None, &machine.tasks, &machine.stop);
        assert_eq!(host.waits().hold, Duration::from_secs(60 * 60));
    }
}
