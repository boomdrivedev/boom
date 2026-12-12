//! Two runs of the binary that write one store at one time both land, one
//! after the other, each with the store alone. The other tests of the
//! store run in the crate, in src/tests/store.rs.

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
