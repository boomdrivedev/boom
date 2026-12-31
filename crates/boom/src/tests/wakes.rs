//! The wake of boom host by a command: whom the one it wakes serves, and what
//! each command does where none may be started for it, as in a sandbox. It
//! starts none of its own there, says why in one line, and goes on as where
//! none answers (a-resident-that-the-service-manager-runs-belongs-to-the-host).

use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;

use std::path::Path;
use std::time::{Duration, Instant};

use boom::host::{self, Greeted, Log, Resident, Waits, Woken};
use boom::store::Starter;
use weir_resident::wake::{Serves, Unwoken};

use super::host::{accounts, attach, REFUSING};
use super::resident::{of, Running};
use super::support::Place;

/// What a starter says of a service manager that refuses.
const REFUSED: &str = "boom starts no boom host: the service manager refuses";

/// A place whose store of the drive `d-1` holds its first entry, and whose
/// computer an account's `host.toml` then attaches to `d-1`.
fn attached() -> Place {
    let place = Place::new();
    let ada = place.key("ada", 1);
    let init = place.run(&["init", "--person", "ada", "--key", &ada, "--drive", "d-1"]);
    assert_eq!(init.code, 0, "{init:?}");
    joined(&place);
    place
}

/// Attaches the computer of `place` to the drive `d-1`.
fn joined(place: &Place) {
    let config = place.env.xdg_config_home.clone().unwrap();
    attach(&config.join("flume/accounts"), "acc-1", REFUSING, &["d-1"]);
}

/// An agent's proposal to the drive `d-1`.
fn proposed(place: &Place) -> boom::cli::Outcome {
    place.run(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--provenance",
        "run-1",
        "--drive",
        "d-1",
    ])
}

/// How many entries the store of `d-1` holds.
fn entries(place: &Place) -> usize {
    let log = place.json(&["log", "--drive", "d-1"]);
    log["entries"].as_array().unwrap().len()
}

/// Where the service manager refuses, a write says so in one line and is
/// committed with the store opened alone.
#[test]
fn a_write_where_the_service_manager_refuses() {
    let mut place = attached();
    place.env.start_host = Starter(|_, _| Ok(Woken::StartsNone(REFUSED.to_owned())));
    let outcome = proposed(&place);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let said: Vec<&str> = outcome
        .stderr
        .lines()
        .filter(|line| line.contains("boom host"))
        .collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with(REFUSED), "{said:?}");
    assert!(said[0].contains("sends and receives nothing"), "{said:?}");
    assert!(!host::socket(&place.store).exists());
    assert_eq!(entries(&place), 2);
}

/// A command that waits for the Boom of a drive that the computer joined has
/// no store to go on with: it exits 3, with why, and makes no store.
#[test]
fn a_first_command_where_the_service_manager_refuses() {
    let mut place = Place::new();
    joined(&place);
    place.env.start_host = Starter(|_, _| Ok(Woken::StartsNone(REFUSED.to_owned())));
    let log = place.run(&["log", "--drive", "d-1"]);
    assert_eq!(log.code, 3, "{log:?}");
    assert!(log.stderr.contains("the drive d-1"), "{log:?}");
    assert!(log.stderr.contains(REFUSED), "{log:?}");
    assert!(!place.store.join("stores/boom_d-1").exists());
}

/// A socket that the command may not open is no sign that no boom host runs:
/// a write wakes none, names the socket, and goes on.
#[test]
fn a_write_where_the_socket_is_shut_off() {
    let mut place = attached();
    place.env.start_host = Starter(|_, _| panic!("it woke a boom host"));
    let socket = host::socket(&place.store);
    let _listener = UnixListener::bind(&socket).unwrap();
    std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o000)).unwrap();
    let outcome = proposed(&place);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let line = outcome.stderr.lines().next().unwrap();
    assert!(line.starts_with("boom starts no boom host: "), "{line}");
    assert!(line.contains(&socket.display().to_string()), "{line}");
    assert!(line.contains("outside of the sandbox"), "{line}");
    assert_eq!(entries(&place), 2);
}

/// A socket file that an ended boom host left takes no connection, and a
/// write wakes the next one.
#[test]
fn a_write_where_an_ended_boom_host_left_its_socket() {
    let mut place = attached();
    drop(UnixListener::bind(host::socket(&place.store)).unwrap());
    place.env.start_host = Starter(|_, _| Ok(Woken::StartsNone("it was woken".to_owned())));
    let outcome = proposed(&place);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(outcome.stderr.contains("it was woken"), "{outcome:?}");
}

/// Starts a `boom host` of `version` on a thread of the test, and returns once
/// it answers.
fn start_of(version: &str, folder: &Path, attached: Option<&Path>) -> Result<Woken, boom::Failure> {
    let resident = Resident {
        identity: of(Some(version)),
        log: Log::to(std::io::sink()),
        managed: false,
    };
    let (at, attached) = (folder.to_path_buf(), attached.map(accounts));
    std::thread::spawn(move || host::run_as(&at, attached, Waits::default(), &resident));
    host::answers(folder).map(|()| Woken::Answers(None))
}

/// A read of the drive `d-1`.
fn read(place: &Place) -> boom::cli::Outcome {
    let read = place.run(&["log", "--drive", "d-1"]);
    assert!(read.stdout.contains("ada"), "{read:?}");
    read
}

/// A read that has an older boom host end starts the new one where the drive
/// is attached, so the drive goes on syncing
/// (the-service-manager-starts-each-resident).
#[test]
fn a_read_in_place_of_an_older_boom_host() {
    let mut place = attached();
    let mut older = Running::of(&place.store, Some("0.44.0"));
    place.env.identity = of(Some("0.45.0"));
    place.env.start_host =
        Starter(|folder, accounts| start_of("0.45.0", folder, Some(accounts.unwrap())));
    let read = read(&place);
    assert_eq!(read.code, 0, "{read:?}");
    assert!(older.ended().is_some(), "the older boom host runs on");
    let next = host::Client::greet(&host::socket(&place.store), &of(Some("0.45.0")));
    assert!(matches!(next, Greeted::Answers(_)), "no newer one answers");
}

/// Where none may be started in its place, or its start fails, the read
/// answers from the store opened alone and says that nothing is sent.
#[test]
fn a_read_in_place_of_an_older_boom_host_that_none_follows() {
    for start in [
        Starter(|_, _| Ok(Woken::StartsNone(REFUSED.to_owned()))),
        Starter(|_, _| Err(boom::Failure::not_run(REFUSED))),
    ] {
        let mut place = attached();
        let _older = Running::of(&place.store, Some("0.44.0"));
        place.env.identity = of(Some("0.45.0"));
        place.env.start_host = start;
        let read = read(&place);
        assert_eq!(read.code, 0, "{read:?}");
        let said: Vec<&str> = read.stderr.lines().collect();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].starts_with(REFUSED), "{said:?}");
        assert!(said[0].contains("sends and receives nothing"), "{said:?}");
    }
}

/// A read of a drive that no account holds starts none in place of an older
/// one: it has nothing to send.
#[test]
fn a_read_of_a_drive_that_no_account_holds_after_an_older_boom_host() {
    let mut place = Place::new();
    place.made();
    let mut older = Running::of(&place.store, Some("0.44.0"));
    place.env.identity = of(Some("0.45.0"));
    place.env.start_host = Starter(|_, _| panic!("it woke a boom host"));
    let read = place.run(&["log"]);
    assert_eq!(read.code, 0, "{read:?}");
    assert_eq!(read.stderr, "");
    assert!(older.ended().is_some());
}

/// An older boom host that comes again after the command had one end, as a
/// service with no `--managed` starts it, is used as it is and named with
/// both versions.
#[test]
fn an_older_boom_host_that_comes_again() {
    let mut place = attached();
    let _older = Running::of(&place.store, Some("0.44.0"));
    place.env.identity = of(Some("0.45.0"));
    place.env.start_host = Starter(|folder, accounts| start_of("0.44.0", folder, accounts));
    let read = read(&place);
    assert_eq!(read.code, 0, "{read:?}");
    for words in ["boom host 0.44.0", "boom 0.45.0", "update the service"] {
        assert!(read.stderr.contains(words), "{words}: {read:?}");
    }
    assert_eq!(read.stderr.lines().count(), 1, "{read:?}");
    let next = host::Client::greet(&host::socket(&place.store), &of(Some("0.45.0")));
    assert!(matches!(next, Greeted::Another(_, theirs) if theirs == "0.44.0"));
}

/// Where a boom host holds the store and the command may not open its socket,
/// the command says so at once and waits for nothing.
#[test]
fn a_store_whose_boom_host_is_shut_off() {
    let place = attached();
    let _host = Running::of(&place.store, None);
    let socket = host::socket(&place.store);
    let mut client = host::Client::connect(&socket, &host::Identity::own()).unwrap();
    client.read("d-1", "SELECT 1", &[]).unwrap();
    let open = |open: bool| {
        let mode = if open { 0o600 } else { 0o000 };
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    open(false);
    let since = Instant::now();
    let read = place.run(&["log", "--drive", "d-1"]);
    let written = proposed(&place);
    let took = since.elapsed();
    open(true);
    for outcome in [&read, &written] {
        assert_eq!(outcome.code, 3, "{outcome:?}");
        let why = outcome.stderr.lines().last().unwrap();
        assert!(why.contains(&socket.display().to_string()), "{why}");
        assert!(why.contains("outside of the sandbox"), "{why}");
        assert!(!why.contains("another process"), "{why}");
    }
    assert!(took < Duration::from_secs(10), "it waited {took:?}");
}

/// A boom host that ends as it starts is named at once, with its last words,
/// and the command goes on as where none may be started.
#[test]
fn a_boom_host_that_ends_as_it_starts() {
    let place = Place::new();
    std::fs::create_dir_all(&place.store).unwrap();
    let program = place.dir.path().join("ends-at-once");
    std::fs::write(
        &program,
        "#!/bin/sh\necho 'it cannot open its folder' >&2\nexit 3\n",
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let since = Instant::now();
    let woken = host::wake(&program, &place.store, None, Serves::Run).unwrap();
    let took = since.elapsed();
    let Woken::StartsNone(words) = woken else {
        panic!("a boom host that ended answers");
    };
    assert!(words.starts_with("boom starts no boom host: "), "{words}");
    assert!(words.contains("it cannot open its folder"), "{words}");
    assert_eq!(words.lines().count(), 1, "{words}");
    assert!(took < Duration::from_secs(10), "it waited {took:?}");
}

/// A command where nobody is signed in at the screen says that the keychain
/// may not open for the boom host that it woke.
#[test]
fn a_boom_host_with_nobody_at_the_screen() {
    let words = host::with_no_screen("user/501/dev.boomdrive.boom").unwrap();
    assert!(words.contains("keychain"), "{words}");
    assert!(
        words.contains("launchctl bootout user/501/dev.boomdrive.boom"),
        "{words}"
    );
    for held in ["gui/501/dev.boomdrive.boom", "dev.boomdrive.boom"] {
        assert_eq!(host::with_no_screen(held), None);
    }
}

/// A boom host serves the run whose temporary folder holds its folder, and
/// else the computer, whatever the path looks like.
#[test]
fn whom_a_boom_host_serves() {
    let scratch = tempfile::tempdir().unwrap();
    let within = scratch.path().join("data/boom");
    std::fs::create_dir_all(&within).unwrap();
    let other = tempfile::tempdir().unwrap();
    assert_eq!(host::serves(&within, scratch.path(), None), Serves::Run);
    assert_eq!(host::serves(&within, other.path(), None), Serves::Computer);
    let gone = scratch.path().join("gone");
    assert_eq!(host::serves(&within, &gone, None), Serves::Computer);
    assert_eq!(host::serves(&within, "/".as_ref(), None), Serves::Computer);
}

/// A temporary folder that holds the person's home folder is no run's, so
/// their own stores in it serve the computer.
#[test]
fn a_temporary_folder_above_the_home_folder() {
    let above = tempfile::tempdir().unwrap();
    let home = above.path().join("ada");
    let stores = home.join(".local/share/boom");
    std::fs::create_dir_all(&stores).unwrap();
    for temporary in [above.path(), &home] {
        let serves = host::serves(&stores, temporary, Some(&home));
        assert_eq!(serves, Serves::Computer, "{}", temporary.display());
    }
    let run = home.join("tmp");
    let of_the_run = run.join("boom");
    std::fs::create_dir_all(&of_the_run).unwrap();
    assert_eq!(host::serves(&of_the_run, &run, Some(&home)), Serves::Run);
}

/// A refusal and a failure each give one line, with the cause and what to do.
#[test]
fn why_none_started() {
    let refused = host::unwoken(&Unwoken::Refused("gui/501: not permitted".to_owned()));
    let failed = host::unwoken(&Unwoken::Failed(std::io::Error::other("it took too long")));
    for (words, why) in [(&refused, "not permitted"), (&failed, "it took too long")] {
        assert!(words.starts_with("boom starts no boom host: "), "{words}");
        assert!(words.contains(why), "{words}");
        assert!(words.contains("`boom host`"), "{words}");
        assert_eq!(words.lines().count(), 1, "{words}");
    }
    assert!(refused.contains("sandbox"), "{refused}");
}
