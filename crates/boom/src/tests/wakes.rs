//! The wake of boom host by a command: whom the one it wakes serves, and what
//! each command does where none may be started for it, as in a sandbox. It
//! starts none of its own there, says why in one line, and goes on as where
//! none answers (a-resident-that-the-service-manager-runs-belongs-to-the-host).

use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;

use boom::host::{self, Woken};
use boom::store::Starter;
use weir_resident::wake::{Serves, Unwoken};

use super::host::{attach, REFUSING};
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
    assert_eq!(said, [REFUSED]);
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

/// A boom host serves the run whose temporary folder holds its folder, and
/// else the computer, whatever the path looks like.
#[test]
fn whom_a_boom_host_serves() {
    let scratch = tempfile::tempdir().unwrap();
    let within = scratch.path().join("data/boom");
    std::fs::create_dir_all(&within).unwrap();
    let other = tempfile::tempdir().unwrap();
    assert_eq!(host::serves(&within, scratch.path()), Serves::Run);
    assert_eq!(host::serves(&within, other.path()), Serves::Computer);
    let gone = scratch.path().join("gone");
    assert_eq!(host::serves(&within, &gone), Serves::Computer);
    assert_eq!(host::serves(&within, "/".as_ref()), Serves::Computer);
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
