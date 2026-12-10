//! boom host follows the host's attachments: where the `host.toml` that
//! names a drive moves to another cloud while boom host runs, the drive's
//! store syncs with the cloud that the file names now, as flume host's
//! stores do. Each test stands in for two clouds on 127.0.0.1 and runs on
//! tokio's real clock.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;

use super::cloud::Cloud;
use super::sends::{runtime, served, soon, Machine, BRIEF};

/// An agent's proposal of `name`, which lists no file.
fn proposal(name: &str) -> (String, serde_json::Value) {
    super::sends::listing(name, &[])
}

/// Where the host is attached again to another cloud while boom host
/// runs, with an event that waits to push, the store's sync opens its
/// socket at the cloud that `host.toml` names now, and no more at the
/// cloud that it named before, and the log says so.
#[test]
fn a_host_attached_again_to_another_cloud() {
    let (before, after) = (Cloud::start(), Cloud::start());
    let machine = Machine::attached_to(&before);
    runtime().block_on(async {
        let said: Arc<Mutex<Vec<String>>> = Arc::default();
        let mut host = machine.host(BRIEF);
        let saying = said.clone();
        host.set_say(Arc::new(move |words| {
            saying.lock().unwrap().push(words.to_owned());
        }));
        host.commit("d-1", 0, vec![proposal("a-claim")])
            .await
            .unwrap();
        let (serving, stop) = served(&machine, host);
        assert!(
            soon(Duration::from_secs(10), || !before.syncs().is_empty()).await,
            "the sync opens its socket at the cloud that host.toml names"
        );
        after.attach(&machine.accounts(), "acc-1", &["d-1"]);
        let moved = soon(Duration::from_secs(10), || !after.syncs().is_empty()).await;
        assert!(
            moved,
            "{}",
            json!({
                "sockets at the cloud before": before.syncs(),
                "sockets at the cloud now": after.syncs(),
                "token asks at the cloud now": after.token_asks(),
            })
        );
        assert!(
            after
                .syncs()
                .iter()
                .all(|authorization| authorization.starts_with("Bearer bds1.stand-in-")),
            "{:?}",
            after.syncs()
        );
        let at_before = before.syncs().len();
        tokio::time::sleep(Duration::from_secs(3)).await;
        assert_eq!(
            before.syncs().len(),
            at_before,
            "no socket opens at the cloud before once the store follows the file"
        );
        // The log says the move, and the cloud the store syncs with now.
        let said = said.lock().unwrap().clone();
        let moved_line = format!(
            "the attachment of the drive d-1 is not the one its store opened with, where it syncs with the cloud at {} as ",
            before.origin
        );
        assert!(
            said.iter().any(|line| line.starts_with(&moved_line)),
            "{said:#?}"
        );
        let opened_line = format!(
            "the store of the drive d-1 opened: it syncs with the cloud at {} as ",
            after.origin
        );
        assert!(
            said.iter().any(|line| line.starts_with(&opened_line)),
            "{said:#?}"
        );
        stop.cancel();
        serving.await.unwrap().unwrap();
        machine.end().await;
    });
}
