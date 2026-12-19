//! Two runs of the binary that write one store at one time both land, one
//! after the other, each with the store alone; `boom host` runs as its own
//! process; and of two packages of boom, a command of the newer ends the
//! older's `boom host`. The other tests of the store run in the crate, in
//! src/tests/store.rs.

use super::support;

use support::Place;

fn agents_proposal_command(place: &Place, name: &str) -> std::process::Command {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_boom"));
    command
        .args([
            "propose",
            "invariant",
            name,
            "Every amount names its currency.",
            "--provenance",
            name,
            "--store",
        ])
        .arg(&place.store)
        // The drive is the store's own, whatever drive the test runs under.
        .env_remove("BOOM_DRIVE")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null());
    command
}

#[test]
fn two_proposals_at_once_both_land() {
    let _slot = super::slot();
    let place = Place::new();
    place.made();
    let mut one = agents_proposal_command(&place, "money-has-currency")
        .spawn()
        .unwrap();
    let mut two = agents_proposal_command(&place, "refund-within-payment")
        .spawn()
        .unwrap();
    assert_eq!(one.wait().unwrap().code(), Some(0));
    assert_eq!(two.wait().unwrap().code(), Some(0));
    let log = place.log();
    assert_eq!(log.len(), 3);
    let mut proposed: Vec<String> = log[1..]
        .iter()
        .map(|entry| {
            entry["actor"]["agent"]["provenance"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    proposed.sort();
    assert_eq!(proposed, ["money-has-currency", "refund-within-payment"]);
    for (at, entry) in log.iter().enumerate() {
        assert_eq!(entry["number"], at + 1);
        assert_eq!(entry["counted"], true);
    }
}

/// A write to a drive of the cloud: boom starts `boom host` as its own
/// process, the program it runs as, which answers on the folder's socket
/// until it is asked to end.
#[test]
fn boom_host_started_as_its_own_process() {
    let _slot = super::slot();
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    boom::host::start_process_of(
        std::path::Path::new(env!("CARGO_BIN_EXE_boom")),
        &place.store,
    )
    .unwrap();
    let mut client = boom::host::Client::connect(
        &boom::host::socket(&place.store),
        &boom::host::Identity::own(),
    )
    .expect("boom host answers");
    client.end(&place.store);
    assert!(boom::host::Client::connect(
        &boom::host::socket(&place.store),
        &boom::host::Identity::own()
    )
    .is_none());
    // The process ends and lets its folder go.
    let since = std::time::Instant::now();
    while boom::host::lock(&place.store).is_err() {
        assert!(
            since.elapsed() < std::time::Duration::from_secs(10),
            "boom host held its folder past its end"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // It said its start and its end in its log in the folder.
    let log = std::fs::read_to_string(place.store.join(boom::host_log::LOG)).unwrap();
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(lines.len(), 2, "{log}");
    // The built binary has no boom.version beside it, so no version.
    assert!(
        lines[0].ends_with(&format!(
            " boom host: boom host of no version, revision {}, leads the stores of {}",
            boom::version::REVISION,
            place.store.display()
        )),
        "{log}"
    );
    assert!(
        lines[1].ends_with(" boom host: boom host ends: a command asked it to end"),
        "{log}"
    );
    // A second boom host keeps the first one's log as host.log.1.
    boom::host::start_process_of(
        std::path::Path::new(env!("CARGO_BIN_EXE_boom")),
        &place.store,
    )
    .unwrap();
    let mut client = boom::host::Client::connect(
        &boom::host::socket(&place.store),
        &boom::host::Identity::own(),
    )
    .expect("boom host answers");
    client.end(&place.store);
    assert_eq!(
        std::fs::read_to_string(place.store.join(boom::host_log::PREVIOUS_LOG)).unwrap(),
        log
    );
}

/// A copy of the built binary in a package of `version`, with
/// `boom.version` beside it, as the flake's `withVersion` writes it.
fn packaged(place: &Place, version: &str) -> std::path::PathBuf {
    let bin = place.dir.path().join(format!("boom-{version}")).join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let copy = bin.join("boom");
    std::fs::copy(env!("CARGO_BIN_EXE_boom"), &copy).unwrap();
    std::fs::write(bin.join(boom::version::FILE), format!("{version}\n")).unwrap();
    copy
}

/// `program` run in the place's environment alone, so it reads no
/// account of the machine's.
fn in_place(place: &Place, program: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    command
        .env("XDG_DATA_HOME", place.dir.path().join("data"))
        .env("XDG_CONFIG_HOME", place.dir.path().join("config"))
        .env("XDG_STATE_HOME", place.dir.path().join("state"))
        .env("HOME", place.dir.path().join("home"))
        .env_remove("BOOM_DRIVE")
        .env_remove("BOOM_REPOSITORY")
        .current_dir(place.dir.path())
        .stdin(std::process::Stdio::null());
    command
}

/// A `boom host` of the place's folder, run from `program` as its own
/// process with its log in the folder, and ended when the test lets it go.
struct HostProcess(std::process::Child);

impl HostProcess {
    fn of(place: &Place, program: &std::path::Path) -> HostProcess {
        let log = boom::host_log::take(&place.store).unwrap();
        let child = in_place(place, program)
            .args(["host", "--store"])
            .arg(&place.store)
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .spawn()
            .unwrap();
        let host = HostProcess(child);
        boom::host::answers(&place.store).unwrap();
        host
    }

    /// The version that the `boom host` on the place's socket names in
    /// its answer to a `hello`.
    fn version(place: &Place) -> serde_json::Value {
        use std::io::{BufRead, Write};
        let mut stream =
            std::os::unix::net::UnixStream::connect(boom::host::socket(&place.store)).unwrap();
        writeln!(stream, r#"{{"ask":"hello"}}"#).unwrap();
        let mut line = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut line)
            .unwrap();
        serde_json::from_str::<serde_json::Value>(&line).unwrap()["version"].clone()
    }

    /// Whether the process has ended, within ten seconds.
    fn ended(&mut self) -> bool {
        let since = std::time::Instant::now();
        while since.elapsed() < std::time::Duration::from_secs(10) {
            if self.0.try_wait().unwrap().is_some() {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        false
    }
}

impl Drop for HostProcess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Two packages of boom, as the flake's `withVersion` gives them: a
/// command of the newer asks the older's `boom host` to end, which ends at
/// that ask and no kill, and reads the store alone; a command of the older
/// reads through the newer's `boom host`, which runs on
/// (an-older-client-never-ends-a-newer-resident;
/// a-tool-reads-its-version-from-the-package-that-installed-it).
#[test]
fn a_newer_packages_command_ends_an_older_packages_boom_host() {
    let _slot = super::slot();
    let place = Place::new();
    place.made();
    let older = packaged(&place, "0.44.0");
    let newer = packaged(&place, "0.45.0");
    let log = |place: &Place| {
        let mut command = in_place(place, &newer);
        command.args(["log", "--json", "--store"]).arg(&place.store);
        command
    };

    let mut host = HostProcess::of(&place, &older);
    assert_eq!(HostProcess::version(&place), "0.44.0");
    let read = log(&place).output().unwrap();
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    assert!(host.ended(), "the older boom host runs on");
    let said = std::fs::read_to_string(place.store.join(boom::host_log::LOG)).unwrap();
    let lines: Vec<&str> = said.lines().collect();
    assert!(lines[0].contains(" boom host 0.44.0, revision "), "{said}");
    assert!(
        lines
            .last()
            .unwrap()
            .ends_with(" boom host: boom host ends: a command asked it to end"),
        "{said}"
    );
    drop(host);

    let mut host = HostProcess::of(&place, &newer);
    assert_eq!(HostProcess::version(&place), "0.45.0");
    let read = in_place(&place, &older)
        .args(["log", "--json", "--store"])
        .arg(&place.store)
        .output()
        .unwrap();
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    assert!(
        host.0.try_wait().unwrap().is_none(),
        "the newer boom host ended"
    );
    assert_eq!(HostProcess::version(&place), "0.45.0");
    let said = std::fs::read_to_string(place.store.join(boom::host_log::LOG)).unwrap();
    assert!(!said.contains("boom host ends"), "{said}");
}
