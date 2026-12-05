//! Two runs of the binary that write one store at one time: each one
//! lands, one after the other, each with the store alone (record-store,
//! "Two writes begun at once both land"). The other tests of the store
//! run in the crate, in src/tests/store.rs.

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

/// boom-host, "A write to a drive of the cloud": boom starts `boom host`
/// as its own process, the program it runs as, which answers on the
/// folder's socket until it is asked to end.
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
    let mut client = boom::host::Client::connect(&place.store).expect("boom host answers");
    client.end(&place.store);
    assert!(boom::host::Client::connect(&place.store).is_none());
    // The process ends and lets its folder go.
    let since = std::time::Instant::now();
    while boom::host::lock(&place.store).is_err() {
        assert!(
            since.elapsed() < std::time::Duration::from_secs(10),
            "boom host held its folder past its end"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
