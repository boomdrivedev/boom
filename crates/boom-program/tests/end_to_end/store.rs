//! Two runs of the binary that write one store at one time both land, one
//! after the other, each with the store alone; `boom host` runs as its own
//! process; and of two packages of boom, a command of the newer ends the
//! older's `boom host`. The other tests of the store run in the crate boom, in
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

/// The program proposes a relationship between two contexts on a store that
/// it made, which commits one `v8.Proposed`, and shows its line.
#[test]
fn a_relationship_on_a_store_that_boom_makes() {
    let _slot = super::slot();
    let place = Place::new();
    let ada = place.made();
    let run = |args: &[&str]| -> serde_json::Value {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_boom"))
            .args(args)
            .args(["--json", "--store"])
            .arg(&place.store)
            .env_remove("BOOM_DRIVE")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    };
    for name in ["catalog", "checkout"] {
        let glob = format!("shop:src/{name}/**");
        let answer = run(&[
            "propose",
            "context",
            name,
            "It owns its part.",
            "--path",
            &glob,
            "--provenance",
            "run-1",
        ]);
        place.accepted(name, answer["version"].as_str().unwrap(), &ada);
    }
    let before = place.event_names().len();
    run(&[
        "propose",
        "relationship",
        "checkout-conforms-to-catalog",
        "Checkout takes the words of the catalog as they are.",
        "--pattern",
        "conformist",
        "--upstream",
        "catalog",
        "--downstream",
        "checkout",
        "--provenance",
        "run-1",
    ]);
    let names = place.event_names();
    assert_eq!(names.len(), before + 1);
    assert_eq!(names.last().unwrap(), "v8.Proposed");
    let shown = run(&["show", "checkout-conforms-to-catalog"]);
    assert_eq!(shown["kind"], "relationship", "{shown}");
    assert_eq!(
        shown["newest"]["line"], "catalog -> checkout: conformist",
        "{shown}"
    );
}

/// The program proposes a term of a context on a store that it made, and
/// `boom query` gives it in the context's language once it is accepted.
#[test]
fn a_contexts_language_on_a_store_that_boom_makes() {
    let _slot = super::slot();
    let place = Place::new();
    let ada = place.made();
    let run = |args: &[&str]| -> serde_json::Value {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_boom"))
            .args(args)
            .args(["--json", "--store"])
            .arg(&place.store)
            .env_remove("BOOM_DRIVE")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    };
    for args in [
        [
            "propose",
            "context",
            "checkout",
            "Checkout takes a cart to a placed order.",
            "--path",
            "shop:src/checkout/**",
        ],
        [
            "propose",
            "term",
            "cart",
            "What a person will buy.",
            "--context",
            "checkout",
        ],
    ] {
        let mut all = args.to_vec();
        all.extend(["--provenance", "run-1"]);
        let answer = run(&all);
        place.accepted(args[2], answer["version"].as_str().unwrap(), &ada);
    }
    let answer = run(&["query", "--repository", "shop"]);
    let claims = answer["claims"].as_array().unwrap();
    assert_eq!(claims.len(), 1, "{answer}");
    assert_eq!(claims[0]["name"], "checkout", "{answer}");
    let language = claims[0]["language"].as_array().unwrap();
    assert_eq!(language.len(), 1, "{answer}");
    assert_eq!(language[0]["name"], "cart", "{answer}");
    assert_eq!(
        language[0]["statement"], "What a person will buy.",
        "{answer}"
    );
}

/// A write to a drive of the cloud: boom starts `boom host` as its own
/// process, the program it runs as, which answers on the folder's socket
/// until it is asked to end.
#[test]
fn boom_host_started_as_its_own_process() {
    let _slot = super::slot();
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    // A package of a version, so a command of that version's ask to end
    // passes (an-older-client-never-ends-a-newer-resident).
    let program = packaged(&place, "0.45.0");
    boom::host::start_process_of(&program, &place.store, None).unwrap();
    let ours = command_of("0.45.0");
    let mut client = boom::host::Client::connect(&boom::host::socket(&place.store), &ours)
        .expect("boom host answers");
    client.end(&place.store, &ours).unwrap();
    assert!(boom::host::Client::connect(&boom::host::socket(&place.store), &ours).is_none());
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
    assert_eq!(lines.len(), 3, "{log}");
    assert!(lines[0].contains(" boom host: woken by "), "{log}");
    assert!(
        lines[1].ends_with(&format!(
            " boom host: boom host 0.45.0, tree {}, leads the stores of {}",
            env!("BOOM_TREE"),
            place.store.display()
        )),
        "{log}"
    );
    // Its last line names why it ends, in weir-resident's words
    // (a-resident-writes-why-it-ends).
    assert!(
        lines[2].ends_with(&format!(
            " boom host: ends: asked to end by 0.45.0, pid {}",
            std::process::id()
        )),
        "{log}"
    );
    // A second boom host keeps the first one's log as host.log.1.
    boom::host::start_process_of(&program, &place.store, None).unwrap();
    let mut client = boom::host::Client::connect(&boom::host::socket(&place.store), &ours)
        .expect("boom host answers");
    client.end(&place.store, &ours).unwrap();
    assert_eq!(
        std::fs::read_to_string(place.store.join(boom::host_log::PREVIOUS_LOG)).unwrap(),
        log
    );
}

/// The service manager's job of the `boom host` of a test's own folder, by
/// the label of that folder alone, which goes when the test lets it go.
struct Job(String);

impl Drop for Job {
    fn drop(&mut self) {
        let (program, args): (&str, Vec<Vec<String>>) = if cfg!(target_os = "macos") {
            let user = std::process::Command::new("id").arg("-u").output().unwrap();
            let user = String::from_utf8_lossy(&user.stdout).trim().to_owned();
            let domains = ["gui", "user"];
            let out = domains
                .map(|domain| vec!["bootout".to_owned(), format!("{domain}/{user}/{}", self.0)]);
            ("/bin/launchctl", out.to_vec())
        } else {
            let stop = ["--user", "stop"].map(str::to_owned);
            let mut stop = stop.to_vec();
            stop.push(format!("{}.service", self.0));
            ("systemctl", vec![stop])
        };
        for args in args {
            // A job that has gone already is what it wants.
            let _ = std::process::Command::new(program).args(args).output();
        }
    }
}

/// A `boom host` that serves the computer is started by its service manager:
/// it is no child of its waker, and is given none of its variables but those
/// that any resident needs. In a sandbox, whose service manager refuses, none
/// starts, and the answer says so and what to do
/// (a-resident-that-the-service-manager-runs-belongs-to-the-host).
#[test]
fn a_boom_host_that_serves_the_computer() {
    use boom::host::Woken;
    use weir_resident::wake::Serves;

    let _slot = super::slot();
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let program = packaged(&place, "0.45.0");
    let _job = Job(weir_resident::wake::label_of(boom::host::NAME, &place.store).unwrap());
    // Cargo gives each test this variable, so the waker has it.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let said = || std::fs::read_to_string(place.store.join(boom::host_log::LOG)).unwrap();
    let accounts = place.dir.path().join("accounts of the waker");
    match boom::host::wake(&program, &place.store, Some(&accounts), Serves::Computer).unwrap() {
        Woken::StartsNone(words) => {
            assert!(words.starts_with("boom starts no boom host: "), "{words}");
            assert!(words.contains("`boom host`"), "{words}");
            assert!(!boom::host::socket(&place.store).exists());
            boom::host::lock(&place.store).expect("no boom host holds the folder");
        }
        Woken::Answers(words) => {
            let log = said();
            let woken = log.lines().next().unwrap();
            assert!(woken.contains(" boom host: woken by "), "{log}");
            assert!(woken.contains("HOME"), "{log}");
            assert!(!woken.contains("CARGO"), "{log}");
            let given = std::env::var_os("XDG_CONFIG_HOME").is_some();
            assert_eq!(woken.contains("XDG_CONFIG_HOME"), given, "{log}");
            if words.is_none() {
                let mark = std::fs::read_to_string(place.store.join("resident/run")).unwrap();
                let pid = mark
                    .lines()
                    .find_map(|line| line.strip_prefix("pid: "))
                    .unwrap();
                let parent = std::process::Command::new("ps")
                    .args(["-o", "ppid=", "-p", pid])
                    .output()
                    .unwrap();
                let parent = String::from_utf8_lossy(&parent.stdout).trim().to_owned();
                assert!(!parent.is_empty(), "the boom host {pid} is gone");
                assert_ne!(parent, std::process::id().to_string());
                // It reads the accounts that its waker reads, by name.
                let run = std::process::Command::new("ps")
                    .args(["-ww", "-o", "args=", "-p", pid])
                    .output()
                    .unwrap();
                let run = String::from_utf8_lossy(&run.stdout).trim().to_owned();
                let named = format!("--accounts {}", accounts.display());
                assert!(run.ends_with(&named), "{run}");
            }
            ended_by(&place, "0.45.0");
        }
    }
}

/// The `boom host` that a command wakes, and one that a service starts with
/// `--managed`, read the accounts folder that they are given and none of their
/// own configuration, so a command and its `boom host` never read two.
#[test]
fn a_boom_host_reads_the_accounts_that_it_is_given() {
    let _slot = super::slot();
    let attached = |place: &Place| {
        let accounts = place.dir.path().join("elsewhere/flume/accounts");
        let account = accounts.join("acc-1");
        std::fs::create_dir_all(&account).unwrap();
        std::fs::write(
            account.join("host.toml"),
            r#"format = "weir-attachment/1"
host_id = "hst-21fe31dfa154a261626bf854046fd227"
account_id = "acc-1"
cloud_origin = "http://127.0.0.1:9"

[[drives]]
id = "d-1"
stores = ["boom"]
"#,
        )
        .unwrap();
        accounts
    };
    let opened = |place: &Place, said: &dyn Fn() -> String| {
        let identity = command_of("0.45.0");
        let socket = boom::host::socket(&place.store);
        let mut client = match boom::host::Client::greet(&socket, &identity) {
            boom::host::Greeted::Answers(client) | boom::host::Greeted::Another(client, _) => {
                client
            }
            boom::host::Greeted::Silent => panic!("no boom host answers"),
        };
        // No cloud answers, so the store opens and gives no rows.
        let _ = client.read("d-1", "SELECT 1", &[]);
        let said = said();
        assert!(
            said.contains("the store of the drive d-1 opened, synced with the cloud"),
            "{said}"
        );
        drop(client);
        ended_by(place, "0.45.0");
    };

    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let program = packaged(&place, "0.45.0");
    let log = place.store.join(boom::host_log::LOG);
    let accounts = attached(&place);
    boom::host::start_process_of(&program, &place.store, Some(&accounts)).unwrap();
    opened(&place, &|| std::fs::read_to_string(&log).unwrap());

    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let accounts = attached(&place);
    let log = place.store.join("managed.log");
    let _managed = in_place(&place, &program)
        .args(["host", "--managed", "--store"])
        .arg(&place.store)
        .arg("--accounts")
        .arg(&accounts)
        .stdout(std::process::Stdio::null())
        .stderr(std::fs::File::create(&log).unwrap())
        .spawn()
        .map(HostProcess)
        .unwrap();
    boom::host::answers(&place.store).unwrap();
    opened(&place, &|| std::fs::read_to_string(&log).unwrap());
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
/// command of the newer has the older's `boom host` take over, which ends
/// at that ask and no kill, and reads the store alone; a command of the
/// older reads through the newer's `boom host`, which runs on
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
    assert!(lines[0].contains(" boom host 0.44.0, tree "), "{said}");
    assert!(
        lines
            .last()
            .unwrap()
            .ends_with(" boom host: ends: 0.45.0 takes over"),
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
    assert!(!said.contains(" boom host: ends: "), "{said}");
}

/// A command of the package of `version`, as its `hello` and its asks
/// name it.
fn command_of(version: &str) -> boom::host::Identity {
    boom::host::Identity {
        version: boom::version::Version::parse(version),
        ..boom::host::Identity::own()
    }
}

/// Asks the `boom host` of the place's folder to end, as a command of
/// `version`, and returns once it has let its socket go.
fn ended_by(place: &Place, version: &str) {
    let identity = command_of(version);
    let mut client = match boom::host::Client::greet(&boom::host::socket(&place.store), &identity) {
        boom::host::Greeted::Answers(client) | boom::host::Greeted::Another(client, _) => client,
        boom::host::Greeted::Silent => panic!("no boom host answers"),
    };
    client.end(&place.store, &identity).unwrap();
}

/// A `boom host` of a package of 0.45.0 has run and ended, and one of a
/// package of 0.44.0 starts for the same folder: it exits 3, naming 0.45.0
/// (an-older-client-never-ends-a-newer-resident).
#[test]
fn an_older_packages_boom_host_after_a_newer_one() {
    let _slot = super::slot();
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let older = packaged(&place, "0.44.0");
    let newer = packaged(&place, "0.45.0");
    let mut host = HostProcess::of(&place, &newer);
    ended_by(&place, "0.45.0");
    assert!(host.ended(), "the newer boom host runs on");
    drop(host);

    let started = in_place(&place, &older)
        .args(["host", "--store"])
        .arg(&place.store)
        .output()
        .unwrap();
    assert_eq!(started.status.code(), Some(3), "{started:?}");
    let said = String::from_utf8_lossy(&started.stderr);
    assert!(said.contains("0.44.0 is older than 0.45.0"), "{said}");
    assert!(said.contains("resident/newest"), "{said}");
    assert!(!boom::host::socket(&place.store).exists());
}

/// `boom host` is sent `SIGTERM`: it exits 0, and the last line of its log
/// is `ends: signal SIGTERM` (a-resident-writes-why-it-ends).
#[test]
fn boom_host_writes_why_it_ends_at_a_signal() {
    let _slot = super::slot();
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let program = packaged(&place, "0.45.0");
    let mut host = HostProcess::of(&place, &program);
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &host.0.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    assert!(host.ended(), "boom host runs on past SIGTERM");
    assert_eq!(host.0.wait().unwrap().code(), Some(0));
    let said = std::fs::read_to_string(place.store.join(boom::host_log::LOG)).unwrap();
    assert!(
        said.lines()
            .last()
            .unwrap()
            .ends_with(" boom host: ends: signal SIGTERM"),
        "{said}"
    );
}

/// `boom host --managed` takes the place of the `boom host` that a command
/// started. Its exit code says whether its service is to start it again: 75
/// after an ask to end and after a signal, and 0 where a newer one has run
/// (the-service-manager-starts-each-resident).
#[test]
fn a_managed_boom_host_tells_its_service_by_its_exit_code() {
    let _slot = super::slot();
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let program = packaged(&place, "0.45.0");
    let managed = |program: &std::path::Path| {
        in_place(&place, program)
            .args(["host", "--managed", "--store"])
            .arg(&place.store)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(HostProcess)
            .unwrap()
    };
    let mut woken = HostProcess::of(&place, &program);
    let mut first = managed(&program);
    assert!(woken.ended(), "the boom host of a command runs on");
    assert_eq!(woken.0.wait().unwrap().code(), Some(0));
    boom::host::answers(&place.store).unwrap();
    ended_by(&place, "0.45.0");
    assert!(first.ended());
    assert_eq!(first.0.wait().unwrap().code(), Some(75));

    let mut second = managed(&program);
    boom::host::answers(&place.store).unwrap();
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &second.0.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    assert!(second.ended());
    assert_eq!(second.0.wait().unwrap().code(), Some(75));

    let mut older = managed(&packaged(&place, "0.44.0"));
    assert!(older.ended());
    assert_eq!(older.0.wait().unwrap().code(), Some(0));
}

/// A `boom host` of 0.45.0 is killed with `SIGKILL`, and a command starts
/// another in the same folder: the second's log says that the last run, of
/// 0.45.0, with the first one's process id and its start, ended with no
/// line (a-resident-writes-why-it-ends).
#[test]
fn a_boom_host_after_a_run_that_left_no_line() {
    let _slot = super::slot();
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let program = packaged(&place, "0.45.0");
    let mut first = HostProcess::of(&place, &program);
    let pid = first.0.id();
    first.0.kill().unwrap();
    first.0.wait().unwrap();
    drop(first);

    boom::host::start_process_of(&program, &place.store, None).unwrap();
    let said = std::fs::read_to_string(place.store.join(boom::host_log::LOG)).unwrap();
    let line = said
        .lines()
        .find(|line| line.contains("ended with no line"))
        .unwrap_or_else(|| panic!("{said}"));
    assert!(
        line.contains(&format!(
            " boom host: the last run, of 0.45.0, pid {pid}, started 20"
        )),
        "{line}"
    );
    ended_by(&place, "0.45.0");
}
