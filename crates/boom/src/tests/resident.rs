//! boom host's version rule and its end line, through weir-resident's run
//! and reach: the newest version that has run as `boom host`, which a
//! start older than it refuses; a newer command's take-over and an older
//! one's use of boom host as it is; boom host's refusal of an ask to end
//! from an older command; a write that starts no boom host; and the one
//! line of why boom host ends
//! (an-older-client-never-ends-a-newer-resident,
//! a-resident-writes-why-it-ends,
//! a-tool-reads-its-version-from-the-package-that-installed-it).

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use boom::host::{self, Identity, Log, Resident};
use weir_resident::version::{Newest, Version};

use super::support::{self, Place};

/// A command or a `boom host` of `version`, none for no version, of this
/// build's revision and build.
pub(super) fn of(version: Option<&str>) -> Identity {
    Identity {
        version: version.map(|v| Version::parse(v).unwrap()),
        ..Identity::own()
    }
}

/// A log in memory, which a test reads.
#[derive(Clone, Default)]
pub(super) struct Lines(Arc<Mutex<Vec<u8>>>);

impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Lines {
    /// The log's text.
    pub(super) fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    /// The log's last line.
    pub(super) fn last(&self) -> String {
        self.text().lines().last().unwrap_or_default().to_owned()
    }
}

/// A `boom host` of the folder `folder`, of `version`, run on a thread of
/// the test with its log in memory, until it ends.
pub(super) struct Running {
    folder: PathBuf,
    thread: Option<std::thread::JoinHandle<Result<(), boom::Failure>>>,
    pub(super) lines: Lines,
}

impl Running {
    /// Starts it, and gives it once it answers, or what its start gave
    /// where it ended first, as a start that it refused.
    pub(super) fn start(folder: &Path, version: Option<&str>) -> Result<Running, boom::Failure> {
        std::fs::create_dir_all(folder).unwrap();
        let lines = Lines::default();
        let resident = Resident {
            identity: of(version),
            log: Log::to(lines.clone()),
            managed: false,
        };
        let at = folder.to_path_buf();
        let thread =
            std::thread::spawn(move || host::run_as(&at, None, host::Waits::default(), &resident));
        let since = std::time::Instant::now();
        loop {
            if std::os::unix::net::UnixStream::connect(host::socket(folder)).is_ok() {
                return Ok(Running {
                    folder: folder.to_path_buf(),
                    thread: Some(thread),
                    lines,
                });
            }
            if thread.is_finished() {
                return Err(thread.join().unwrap().expect_err("it ended with no answer"));
            }
            assert!(
                since.elapsed() < std::time::Duration::from_secs(30),
                "boom host did not answer"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Starts it, asserting that it answers.
    pub(super) fn of(folder: &Path, version: Option<&str>) -> Running {
        Running::start(folder, version).unwrap()
    }

    /// Whether it ended, within ten seconds, and what its run gave.
    pub(super) fn ended(&mut self) -> Option<Result<(), boom::Failure>> {
        let since = std::time::Instant::now();
        let thread = self.thread.as_ref()?;
        while !thread.is_finished() {
            if since.elapsed() > std::time::Duration::from_secs(10) {
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        self.thread.take().map(|thread| thread.join().unwrap())
    }

    /// Whether it answers a `hello` still.
    pub(super) fn answers(&self) -> bool {
        std::os::unix::net::UnixStream::connect(host::socket(&self.folder)).is_ok()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if self.thread.is_some() {
            support::end_any_host(&self.folder);
            let _ = self.ended();
        }
    }
}

/// A connection of the test's own to the `boom host` of `folder`, on
/// which it asks each line and reads each answer.
pub(super) struct Asking {
    reader: BufReader<std::os::unix::net::UnixStream>,
    writer: std::os::unix::net::UnixStream,
}

impl Asking {
    pub(super) fn to(folder: &Path) -> Asking {
        let stream = std::os::unix::net::UnixStream::connect(host::socket(folder)).unwrap();
        Asking {
            reader: BufReader::new(stream.try_clone().unwrap()),
            writer: stream,
        }
    }

    /// The answer to `ask`.
    pub(super) fn ask(&mut self, ask: serde_json::Value) -> serde_json::Value {
        writeln!(self.writer, "{ask}").unwrap();
        let mut line = String::new();
        self.reader.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    /// The answer to a `hello` of a command of `version`.
    pub(super) fn hello(&mut self, version: &str) -> serde_json::Value {
        self.ask(
            of(Version::parse(version).map(|_| version)).hello(serde_json::json!({"ask": "hello"})),
        )
    }
}

/// Records `version` as the newest that has run as `boom host` in
/// `folder`.
pub(super) fn recorded(folder: &Path, version: &str) {
    std::fs::create_dir_all(folder).unwrap();
    Newest {
        version: Version::parse(version).unwrap(),
        program: None,
    }
    .raise(folder)
    .unwrap();
}

/// The version that `resident/newest` of `folder` names, none where it
/// is not there.
pub(super) fn newest(folder: &Path) -> Option<String> {
    Newest::read(folder)
        .unwrap()
        .map(|newest| newest.version.to_string())
}

/// boom host keeps the newest version that has run in `resident/newest`
/// of the folder that `--store` names, raised at each start and never
/// lowered, and a start older than it starts none.
mod newest {
    use super::*;

    /// The record rises: 0.44.0 runs and ends, then 0.45.0 starts.
    #[test]
    fn the_record_rises() {
        let place = Place::new();
        let mut first = Running::of(&place.store, Some("0.44.0"));
        assert_eq!(newest(&place.store).as_deref(), Some("0.44.0"));
        support::end_host(&place.store);
        assert!(matches!(first.ended(), Some(Ok(()))));
        let _second = Running::of(&place.store, Some("0.45.0"));
        assert_eq!(newest(&place.store).as_deref(), Some("0.45.0"));
        assert!(place.store.join("resident/newest").is_file());
    }

    /// An older boom host starts none: it exits 3, says that 0.44.0 is
    /// older than 0.45.0 and names `resident/newest`, binds no socket, and
    /// the record still names 0.45.0.
    #[test]
    fn an_older_boom_host_starts_none() {
        let place = Place::new();
        recorded(&place.store, "0.45.0");
        let Err(boom::Failure::NotRun(why)) = Running::start(&place.store, Some("0.44.0")) else {
            panic!("an older boom host started");
        };
        assert!(why.contains("0.44.0 is older than 0.45.0"), "{why}");
        assert!(why.contains("resident/newest"), "{why}");
        assert!(!host::socket(&place.store).exists());
        assert_eq!(newest(&place.store).as_deref(), Some("0.45.0"));
    }

    /// A boom host of no version starts none where a record is there.
    #[test]
    fn a_boom_host_of_no_version() {
        let place = Place::new();
        recorded(&place.store, "0.45.0");
        let Err(boom::Failure::NotRun(why)) = Running::start(&place.store, None) else {
            panic!("a boom host of no version started");
        };
        assert!(why.contains("gives no version"), "{why}");
        assert!(why.contains("older than 0.45.0"), "{why}");
        assert!(!host::socket(&place.store).exists());
    }

    /// A boom host of no version runs where no record is there, and
    /// writes none.
    #[test]
    fn a_boom_host_of_no_version_where_no_record_is_there() {
        let place = Place::new();
        let running = Running::of(&place.store, None);
        assert!(running.answers());
        assert!(!place.store.join("resident/newest").exists());
    }

    /// A record that a person removes: a boom host of 0.44.0 then runs,
    /// and raises the record to 0.44.0.
    #[test]
    fn a_record_that_a_person_removes() {
        let place = Place::new();
        recorded(&place.store, "0.45.0");
        std::fs::remove_file(place.store.join("resident/newest")).unwrap();
        let running = Running::of(&place.store, Some("0.44.0"));
        assert!(running.answers());
        assert_eq!(newest(&place.store).as_deref(), Some("0.44.0"));
    }
}

/// A newer command has boom host take over, and an older one, or one of
/// no version, uses it as it is.
mod take_over {
    use super::super::host::{StandIn, ANOTHER_REVISION};
    use super::*;

    /// The asks that `stand_in` took that end it: each `end`, whole.
    fn ends(stand_in: &StandIn) -> Vec<serde_json::Value> {
        stand_in
            .asks()
            .into_iter()
            .filter(|ask| ask["ask"] == "end")
            .collect()
    }

    /// A boom host of an older version than the command's is asked
    /// `hello`, then to take over, and ends; the command then commits to
    /// the store.
    #[test]
    fn a_boom_host_of_another_version() {
        let mut place = Place::new();
        place.made();
        place.env.identity = of(Some("0.44.0"));
        let stand_in = StandIn::of(&place, "0.43.0", ANOTHER_REVISION);
        place.proposed("money-has-currency", "Every amount names its currency.");
        assert_eq!(stand_in.asked(), ["hello", "end"]);
        assert_eq!(
            ends(&stand_in),
            [serde_json::json!({"ask": "end", "version": "0.44.0", "take_over": true})]
        );
        drop(stand_in);
        assert_eq!(place.acts(), ["registered", "proposed"]);
    }

    /// A boom host of a newer version than the command's is asked nothing
    /// that ends it, and the command commits through it.
    #[test]
    fn a_newer_boom_host() {
        let mut place = Place::new();
        place.made();
        place.env.identity = of(Some("0.43.0"));
        let stand_in = StandIn::of(&place, "0.44.0", ANOTHER_REVISION);
        place.proposed("money-has-currency", "Every amount names its currency.");
        let asked = stand_in.asked();
        assert!(!asked.contains(&"end".to_owned()), "{asked:?}");
        assert!(asked.contains(&"commit".to_owned()), "{asked:?}");
        drop(stand_in);
        assert_eq!(place.acts(), ["registered", "proposed"]);
    }

    /// A command of no version asks no boom host to end or to take over,
    /// of a version or of none, and commits through it.
    #[test]
    fn a_command_of_no_version() {
        for theirs in ["0.43.0", ""] {
            let mut place = Place::new();
            place.made();
            place.env.identity = of(None);
            let stand_in = StandIn::of(&place, theirs, ANOTHER_REVISION);
            place.proposed("money-has-currency", "Every amount names its currency.");
            let asked = stand_in.asked();
            assert!(!asked.contains(&"end".to_owned()), "{theirs}: {asked:?}");
            assert!(asked.contains(&"commit".to_owned()), "{theirs}: {asked:?}");
            drop(stand_in);
            assert_eq!(place.acts(), ["registered", "proposed"], "{theirs}");
        }
    }

    /// The hello of a prerelease: a command of 0.45.3-pre.2 names it, and
    /// a boom host of 0.45.3-pre.2 answers with it.
    #[test]
    fn the_hello_of_a_prerelease() {
        let mut place = Place::new();
        place.made();
        place.env.identity = of(Some("0.45.3-pre.2"));
        let stand_in = StandIn::of(&place, "0.45.3-pre.2", boom::version::tree());
        let log = place.run(&["log"]);
        assert_eq!(log.code, 0, "{log:?}");
        assert_eq!(stand_in.asks()[0]["ask"], "hello");
        assert_eq!(stand_in.asks()[0]["version"], "0.45.3-pre.2");
        drop(stand_in);

        let _running = Running::of(&place.store, Some("0.45.3-pre.2"));
        let answer = Asking::to(&place.store).hello("0.45.3-pre.2");
        assert_eq!(answer["answer"], "hello");
        assert_eq!(answer["version"], "0.45.3-pre.2");
    }

    /// A bolt's prerelease is newer than the release before it: a command
    /// of 0.45.3-pre.2 has a boom host of 0.45.2 take over.
    #[test]
    fn a_bolts_prerelease() {
        let mut place = Place::new();
        place.made();
        place.env.identity = of(Some("0.45.3-pre.2"));
        let stand_in = StandIn::of(&place, "0.45.2", ANOTHER_REVISION);
        place.proposed("money-has-currency", "Every amount names its currency.");
        assert_eq!(
            ends(&stand_in),
            [serde_json::json!({"ask": "end", "version": "0.45.3-pre.2", "take_over": true})]
        );
        drop(stand_in);
        assert_eq!(place.acts(), ["registered", "proposed"]);
    }

    /// A boom host of no version, where the folder holds no record, takes
    /// a command of a version's take-over.
    #[test]
    fn a_boom_host_of_no_version() {
        let mut place = Place::new();
        place.made();
        assert!(!place.store.join("resident/newest").exists());
        place.env.identity = of(Some("0.44.0"));
        let stand_in = StandIn::of(&place, "", ANOTHER_REVISION);
        place.proposed("money-has-currency", "Every amount names its currency.");
        assert_eq!(
            ends(&stand_in),
            [serde_json::json!({"ask": "end", "version": "0.44.0", "take_over": true})]
        );
        drop(stand_in);
        assert_eq!(place.acts(), ["registered", "proposed"]);
    }

    /// A boom host of the command's version and another revision is asked
    /// nothing that ends it, and the command commits through it.
    #[test]
    fn a_boom_host_of_the_same_version_and_another_revision() {
        let mut place = Place::new();
        place.made();
        place.env.identity = of(Some("0.44.0"));
        let stand_in = StandIn::of(&place, "0.44.0", ANOTHER_REVISION);
        place.proposed("money-has-currency", "Every amount names its currency.");
        let asked = stand_in.asked();
        assert!(!asked.contains(&"end".to_owned()), "{asked:?}");
        assert!(asked.contains(&"commit".to_owned()), "{asked:?}");
        drop(stand_in);
        assert_eq!(place.acts(), ["registered", "proposed"]);
    }
}

/// boom host refuses an ask to end from a command older than the newest
/// version that has run as it, or of no version, and an ask to take over
/// from one that is not newer, and runs on.
mod refuses {
    use super::*;

    /// A command of 0.44.0 asks a boom host of 0.45.0 to end.
    #[test]
    fn an_older_command_asks_boom_host_to_end() {
        let place = Place::new();
        let running = Running::of(&place.store, Some("0.45.0"));
        let mut asking = Asking::to(&place.store);
        asking.hello("0.44.0");
        let answer = asking.ask(serde_json::json!({"ask": "end", "version": "0.44.0"}));
        assert_eq!(answer["answer"], "refused", "{answer}");
        let reason = answer["reason"].as_str().unwrap();
        assert!(
            reason.contains("0.44.0") && reason.contains("0.45.0"),
            "{reason}"
        );
        assert!(running.answers());
        assert!(
            !running.lines.text().contains("ends:"),
            "{}",
            running.lines.text()
        );
    }

    /// A command of no version asks a boom host of 0.45.0, or of no
    /// version, to end.
    #[test]
    fn a_command_of_no_version_asks_boom_host_to_end() {
        for theirs in [Some("0.45.0"), None] {
            let place = Place::new();
            let running = Running::of(&place.store, theirs);
            let mut asking = Asking::to(&place.store);
            asking.hello("");
            let answer = asking.ask(serde_json::json!({"ask": "end", "version": ""}));
            assert_eq!(answer["answer"], "refused", "{theirs:?}: {answer}");
            let reason = answer["reason"].as_str().unwrap();
            assert!(
                reason.contains("a client that gives no version ends no resident"),
                "{reason}"
            );
            assert!(running.answers(), "{theirs:?}");
        }
    }

    /// An ask to end that names no version is judged by the version that
    /// its connection's `hello` named.
    #[test]
    fn an_ask_to_end_that_names_no_version() {
        let place = Place::new();
        let running = Running::of(&place.store, Some("0.45.0"));
        let mut asking = Asking::to(&place.store);
        asking.hello("0.44.0");
        let answer = asking.ask(serde_json::json!({"ask": "end"}));
        assert_eq!(answer["answer"], "refused", "{answer}");
        let reason = answer["reason"].as_str().unwrap();
        assert!(
            reason.contains("0.44.0") && reason.contains("0.45.0"),
            "{reason}"
        );
        assert!(running.answers());
    }

    /// A command of 0.45.0 asks a boom host of 0.45.0 to take over.
    #[test]
    fn a_take_over_by_a_command_of_the_same_version() {
        let place = Place::new();
        let running = Running::of(&place.store, Some("0.45.0"));
        let mut asking = Asking::to(&place.store);
        asking.hello("0.45.0");
        let answer = asking.ask(serde_json::json!({
            "ask": "end",
            "version": "0.45.0",
            "take_over": true,
        }));
        assert_eq!(answer["answer"], "refused", "{answer}");
        let reason = answer["reason"].as_str().unwrap();
        assert!(reason.contains("not newer than 0.45.0"), "{reason}");
        assert!(running.answers());
    }

    /// `boom verify` of 0.44.0, while a boom host of 0.45.0 holds the
    /// store, exits 3 with the words of boom host's refusal, and boom host
    /// runs on.
    #[test]
    fn an_older_booms_verify() {
        let mut place = Place::new();
        place.made();
        let running = Running::of(&place.store, Some("0.45.0"));
        place.env.identity = of(Some("0.44.0"));
        let verified = place.run(&["verify"]);
        assert_eq!(verified.code, 3, "{verified:?}");
        assert!(
            verified.stderr.contains("an end asked by 0.44.0, pid ")
                && verified.stderr.contains("is older than 0.45.0"),
            "{verified:?}"
        );
        assert!(running.answers());
    }
}

/// A write from a boom older than the newest boom host starts none.
mod start {
    use super::*;

    /// No boom host runs, `resident/newest` names 0.45.0, an account's
    /// `host.toml` names the drive d-1, and a boom of 0.44.0, or of no
    /// version, proposes to d-1: it starts no boom host, says so on its
    /// standard error, naming 0.45.0 and `resident/newest`, and the
    /// proposal is committed to the store of d-1 opened alone.
    #[test]
    fn a_write_from_a_boom_older_than_the_newest_boom_host() {
        for version in [Some("0.44.0"), None] {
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
            super::super::host::attach(&accounts, "acc-1", super::super::host::REFUSING, &["d-1"]);
            place.env.start_host = boom::store::Starter(|_, _| panic!("it started a boom host"));
            recorded(&place.store, "0.45.0");
            place.env.identity = of(version);
            let proposed = place.run(&[
                "propose",
                "invariant",
                "money-has-currency",
                "Every amount names its currency.",
                "--repository",
                "shop",
                "--provenance",
                "run-1",
                "--drive",
                "d-1",
            ]);
            assert_eq!(proposed.code, 0, "{version:?}: {proposed:?}");
            assert!(
                proposed.stderr.starts_with("boom starts no boom host: "),
                "{version:?}: {proposed:?}"
            );
            let said = proposed.stderr.lines().next().unwrap();
            assert!(said.contains("0.45.0"), "{said}");
            assert!(said.contains("resident/newest"), "{said}");
            assert!(!host::socket(&place.store).exists(), "{version:?}");
            let log = place.json(&["log", "--drive", "d-1"]);
            assert_eq!(log["entries"].as_array().unwrap().len(), 2, "{log}");
        }
    }
}

/// boom host writes why it ends, in weir-resident's line.
mod ends {
    use super::*;

    /// A command of 0.45.0 has a boom host of 0.44.0 take over: the last
    /// line of its log is `ends: 0.45.0 takes over`.
    #[test]
    fn a_take_over() {
        let place = Place::new();
        let mut running = Running::of(&place.store, Some("0.44.0"));
        assert!(host::Client::connect(&host::socket(&place.store), &of(Some("0.45.0"))).is_none());
        assert!(matches!(running.ended(), Some(Ok(()))));
        let last = running.lines.last();
        assert!(
            last.ends_with(" boom host: ends: 0.45.0 takes over"),
            "{last}"
        );
    }

    /// A command of 0.45.0 asks a boom host of 0.45.0 to end: the last
    /// line of its log names the command's version and process id.
    #[test]
    fn a_commands_ask_to_end() {
        let place = Place::new();
        let mut running = Running::of(&place.store, Some("0.45.0"));
        let mut asking = Asking::to(&place.store);
        asking.hello("0.45.0");
        let answer = asking.ask(serde_json::json!({"ask": "end", "version": "0.45.0"}));
        assert_eq!(answer["answer"], "ending", "{answer}");
        assert!(matches!(running.ended(), Some(Ok(()))));
        let last = running.lines.last();
        assert!(
            last.ends_with(&format!(
                " boom host: ends: asked to end by 0.45.0, pid {}",
                std::process::id()
            )),
            "{last}"
        );
    }
}
