//! What boom host says in its log: its lines, what it says of a store's
//! sync as it changes, a failure said once an hour in the same words, and
//! the log that a command gives the boom host it starts.

use std::time::Duration;

use boom::host_log::{self, Heard, SAID_AGAIN_AFTER};
use time::OffsetDateTime;
use tokio::time::Instant;
use weir_resident::health::{CloudSync, PushRefusal, SyncFailure, SyncHealth};

/// The time `unix` seconds after the epoch, in UTC.
fn at(unix: i64) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(unix).unwrap()
}

/// A store's sync with the cloud, connected or not, with `waiting`
/// events that wait to push and the failure `failure` last.
fn cloud(connected: bool, waiting: usize, failure: Option<(&str, i64)>) -> SyncHealth {
    SyncHealth::Cloud(CloudSync {
        connected,
        waiting,
        last_error: failure.map(|(words, second)| SyncFailure {
            words: words.to_owned(),
            at: at(1_796_881_980) + time::Duration::seconds(second),
        }),
        token_refusal: None,
        facts_refusal: None,
        push_refusal: None,
        caught_up: false,
        heads: Default::default(),
        last_answer: None,
        head_refusal: None,
        proof: None,
    })
}

/// Each line starts with its time in UTC to the second and `boom host:`.
#[test]
fn a_line_starts_with_its_utc_time() {
    let at = at(1_796_882_011)
        .replace_millisecond(250)
        .unwrap()
        .to_offset(time::UtcOffset::from_hms(-5, 0, 0).unwrap());
    assert_eq!(
        host_log::line(at, "boom host 1.2.3 leads the stores of /s"),
        "2026-12-10T05:53:31Z boom host: boom host 1.2.3 leads the stores of /s\n"
    );
}

/// The log says a store's sync as it changes: its connection made and
/// lost, each failure with its words and its time, and nothing at a look
/// where nothing changed. A store with no backend has nothing to say.
#[test]
fn the_log_says_a_syncs_changes() {
    let mut heard = Heard::default();
    let now = Instant::now();
    assert!(heard.sync("d-1", &SyncHealth::NoBackend, now).is_empty());
    assert!(heard.sync("d-1", &cloud(false, 0, None), now).is_empty());
    assert_eq!(
        heard.sync("d-1", &cloud(true, 0, None), now),
        ["the sync of the drive d-1 is connected to the cloud; no event waits to push"]
    );
    assert!(heard.sync("d-1", &cloud(true, 0, None), now).is_empty());
    let closed = Some(("IsOfflineError: Close { code: 4401 }: token expired", 0));
    assert_eq!(
        heard.sync("d-1", &cloud(false, 2, closed), now),
        [
            "the sync of the drive d-1 lost its connection to the cloud; 2 events wait to push",
            "the sync of the drive d-1 failed at 2026-12-10T05:53:00Z: IsOfflineError: Close { code: 4401 }: token expired; 2 events wait to push",
        ]
    );
    assert!(heard.sync("d-1", &cloud(false, 2, closed), now).is_empty());
}

/// A failure that comes again in the same words is said once an hour,
/// and one in other words at once.
#[test]
fn the_same_failure_is_said_once_an_hour() {
    let mut heard = Heard::default();
    let start = Instant::now();
    let refused = "IsOfflineError: Upgrade: HTTP error: 401 Unauthorized";
    let mut said = 0;
    // A reconnect each 30 seconds for two hours, each failing alike.
    for attempt in 0..240 {
        let now = start + Duration::from_secs(30 * attempt);
        let health = cloud(
            false,
            1,
            Some((refused, i64::try_from(attempt).unwrap() * 30)),
        );
        said += heard.sync("d-1", &health, now).len();
    }
    assert_eq!(said, 2, "once at the first failure, and once an hour later");
    let later = start + SAID_AGAIN_AFTER * 2;
    let other = cloud(false, 1, Some(("IsOfflineError: Open: refused", 7300)));
    assert_eq!(heard.sync("d-1", &other, later).len(), 1);
    assert_eq!(
        heard.failed("d-1", "send of files", "500", later),
        Some("the send of files of the drive d-1 failed: 500".to_owned())
    );
    assert_eq!(heard.failed("d-1", "send of files", "500", later), None);
}

/// The log says the cloud's refusal of a store's push, and when the cloud
/// takes the events it refused.
#[test]
fn the_log_says_a_refused_push() {
    let mut heard = Heard::default();
    let now = Instant::now();
    let refused = SyncHealth::Cloud(CloudSync {
        connected: true,
        waiting: 1,
        last_error: None,
        token_refusal: None,
        facts_refusal: None,
        push_refusal: Some(PushRefusal {
            event: "v1.Proposed".into(),
            reason: "v1.Proposed lists a file that the cloud does not hold".into(),
            since: at(1_796_879_078),
        }),
        caught_up: false,
        heads: Default::default(),
        last_answer: None,
        head_refusal: None,
        proof: None,
    });
    let lines = heard.sync("d-1", &refused, now);
    assert!(
        lines.contains(&"the cloud refuses the push of the drive d-1 at v1.Proposed since 2026-12-10T05:04:38Z: v1.Proposed lists a file that the cloud does not hold".to_owned()),
        "{lines:?}"
    );
    assert_eq!(
        heard.sync("d-1", &cloud(true, 0, None), now),
        ["the cloud took the events of the drive d-1 that it refused"]
    );
}

/// The log says a stop of a store's tables once, with the drive, the
/// entry and the event, whatever the sync brings after it, and says it
/// again only where the tables went on and stopped again.
#[test]
fn the_log_says_a_stop_once() {
    let stop = |number| {
        Some(boom::db::Stopped {
            number,
            event: "v6.IntentAnswered".to_owned(),
            rules: None,
        })
    };
    let mut heard = Heard::default();
    assert_eq!(heard.stop("d-1", None), None);
    let line = heard.stop("d-1", stop(3)).unwrap();
    assert!(line.starts_with("the store of the drive d-1: "), "{line}");
    assert!(line.contains("entry 3, v6.IntentAnswered"), "{line}");
    assert_eq!(heard.stop("d-1", stop(3)), None);
    assert!(heard.stop("d-2", stop(3)).is_some());
    assert_eq!(heard.stop("d-1", None), None);
    assert!(heard.stop("d-1", stop(9)).unwrap().contains("entry 9"));
}

/// Wakes that a service manager refuses write their lines to `host.log`, and
/// however many come, the log of the last boom host stays as `host.log.1`.
#[test]
fn refused_wakes_push_no_boom_hosts_log_out() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    let log = path.join(host_log::LOG);
    std::fs::write(&log, "the last host's lines\n").unwrap();
    let mut wakes = String::new();
    for _ in 0..3 {
        drop(host_log::take(path).unwrap());
        assert_eq!(std::fs::read_to_string(&log).unwrap(), wakes);
        wakes.push_str(concat!(
            "2026-12-30T05:53:31Z boom host: woken by boom, given HOME, PATH\n",
            "2026-12-30T05:53:31Z boom host: started no resident: it is refused\n",
        ));
        std::fs::write(&log, &wakes).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(path.join(host_log::PREVIOUS_LOG)).unwrap(),
        "the last host's lines\n"
    );
    // The log of a boom host that ran after a wake is kept as any other.
    wakes.push_str("2026-12-30T05:53:32Z boom host: boom host 0.45.0\n");
    std::fs::write(&log, &wakes).unwrap();
    drop(host_log::take(path).unwrap());
    assert_eq!(
        std::fs::read_to_string(path.join(host_log::PREVIOUS_LOG)).unwrap(),
        wakes
    );
}

/// The log that a command gives the boom host it starts: `host.log`, the
/// one before it kept as `host.log.1`. A log that a boom host still holds
/// is never moved.
#[test]
fn a_started_boom_host_takes_its_log() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path();
    std::fs::write(path.join(host_log::LOG), "the first host's lines\n").unwrap();
    drop(host_log::take(path).unwrap());
    assert_eq!(
        std::fs::read_to_string(path.join(host_log::PREVIOUS_LOG)).unwrap(),
        "the first host's lines\n"
    );
    assert_eq!(std::fs::read(path.join(host_log::LOG)).unwrap(), b"");
    // An empty log is the next host's own, and stays in place.
    drop(host_log::take(path).unwrap());
    assert_eq!(
        std::fs::read_to_string(path.join(host_log::PREVIOUS_LOG)).unwrap(),
        "the first host's lines\n"
    );
    // A log that a running boom host holds is appended to, not moved.
    std::fs::write(path.join(host_log::LOG), "the running host's lines\n").unwrap();
    let lock = boom::host::lock(path).unwrap();
    drop(host_log::take(path).unwrap());
    drop(lock);
    assert_eq!(
        std::fs::read_to_string(path.join(host_log::LOG)).unwrap(),
        "the running host's lines\n"
    );
}
