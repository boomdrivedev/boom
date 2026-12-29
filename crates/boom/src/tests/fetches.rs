//! boom host fetches the files that a drive lacks: each file that the
//! store lists and `files.sqlite` does not keep, kept once its bytes
//! match, a wait after a fetch that leaves a file lacking, a fetch apart
//! from the commands, and a refused token's hold. A test makes the store
//! of a machine that pulled another's event: a `boom host` of the machine
//! with no cloud commits the event with its files kept, and the test then
//! takes the files out of `files.sqlite`. Each test stands in for the
//! cloud on 127.0.0.1 and runs on tokio's real clock, each wait of the
//! fetches set to a few seconds.

use std::path::Path;
use std::time::Duration;

use boom::host::{self, Committed, Host};
use serde_json::json;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::cloud::Cloud;
use super::sends::{file, listing, runtime, served, soon, Machine, BRIEF};

/// The files kept beside the store of `drive` in the folder of boom's
/// stores `folder`.
fn files_at(folder: &Path, drive: &str) -> boom::files::Files {
    boom::files::Files::at(&boom::store::Location::new(folder, drive).store())
}

/// The files that the machine keeps beside the store of `drive`.
fn files_of(machine: &Machine, drive: &str) -> boom::files::Files {
    files_at(&machine.folder(), drive)
}

/// Whether `bytes` are kept beside the store of `drive` in `folder`.
fn kept_at(folder: &Path, drive: &str, bytes: &[u8]) -> bool {
    files_at(folder, drive)
        .bytes(&boom::sha256_hex(bytes))
        .unwrap()
        .is_some_and(|kept| kept == bytes)
}

/// Whether the machine keeps `bytes` beside the store of `drive`.
fn kept(machine: &Machine, drive: &str, bytes: &[u8]) -> bool {
    kept_at(&machine.folder(), drive, bytes)
}

/// Makes the store of `drive` in `folder` hold, after its event `base`, an
/// event that lists `files` and that the machine pulled from another: a
/// `boom host` with no cloud, on `tasks` under `stop`, commits it with
/// each file kept, and each is then taken out of `files.sqlite`.
async fn pulled_into(
    folder: &Path,
    (tasks, stop): (&TaskTracker, &CancellationToken),
    drive: &str,
    base: u64,
    name: &str,
    files: &[Vec<u8>],
) {
    let beside = files_at(folder, drive);
    beside.keep(files.iter().map(Vec::as_slice)).unwrap();
    let alone = Mutex::new(Host::new(folder, None, tasks, stop));
    let committed = host::commit(&alone, drive, base, vec![listing(name, files)])
        .await
        .unwrap();
    assert_eq!(committed, Committed::Committed(base + 1));
    alone.lock().await.shut().await;
    let conn = rusqlite::Connection::open(beside.path()).unwrap();
    for bytes in files {
        conn.execute(
            "DELETE FROM files WHERE fingerprint = ?1",
            [boom::sha256_hex(bytes)],
        )
        .unwrap();
    }
    assert!(files.iter().all(|bytes| !kept_at(folder, drive, bytes)));
}

/// [`pulled_into`] the machine's folder, on its tasks.
async fn pulled(machine: &Machine, drive: &str, base: u64, name: &str, files: &[Vec<u8>]) {
    pulled_into(
        &machine.folder(),
        (&machine.tasks, &machine.stop),
        drive,
        base,
        name,
        files,
    )
    .await;
}

/// Commits, through the `boom host` that answers on the machine's socket,
/// an event of `drive` that lists `files`, at `base`, from a thread of its
/// own, as a command does.
async fn committed_through_the_socket(
    machine: &Machine,
    drive: &str,
    base: u64,
    name: &str,
    files: &[Vec<u8>],
) -> Committed {
    let (folder, drive) = (machine.folder(), drive.to_owned());
    let (name, args) = listing(name, files);
    tokio::task::spawn_blocking(move || {
        host::Client::connect(&host::socket(&folder), &boom::host::Identity::own())
            .expect("boom host answers")
            .commit_raw(&drive, base, vec![json!({"name": name, "args": args})])
            .unwrap()
    })
    .await
    .unwrap()
}

/// boom host fetches each file that the store lists and the machine lacks,
/// asks for no file that the machine keeps or has fetched, asks for 64
/// files at a time, and fetches nothing for a drive with no cloud, a
/// drive that no account holds among them.
mod lacking {
    use super::*;

    /// Where the store holds an event, made on another machine, that lists
    /// an image that the machine lacks and the cloud holds, boom host gets
    /// the image's bytes by its download's URL and keeps them, with no
    /// command.
    #[test]
    fn a_file_that_another_machine_made() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let image = file(1);
        let fingerprint = boom::sha256_hex(&image);
        cloud.object(&fingerprint, &image);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&image)).await;
            let mut host = machine.host(BRIEF);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            assert!(
                soon(Duration::from_secs(10), || kept(&machine, "d-1", &image)).await,
                "{:?}",
                cloud.download_asks()
            );
            assert_eq!(cloud.download_asks(), [[fingerprint.clone()]]);
            assert_eq!(cloud.gets(), [fingerprint]);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where the machine keeps each file that the store lists, boom host
    /// makes no ask for downloads.
    #[test]
    fn a_file_that_the_machine_keeps() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        cloud.object(&boom::sha256_hex(&listed), &listed);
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
            let (serving, stop) = served(&machine, host.into_inner());
            // Three times the wait between fetches, at a look each second.
            tokio::time::sleep(BRIEF.between * 3).await;
            assert!(
                cloud.download_asks().is_empty(),
                "{:?}",
                cloud.download_asks()
            );
            assert!(cloud.gets().is_empty());
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where boom host has kept a file that it fetched, and a later event
    /// of the store lists the same file, it asks for that file no more.
    #[test]
    fn a_file_fetched_once() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let image = file(1);
        cloud.object(&boom::sha256_hex(&image), &image);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&image)).await;
            let mut host = machine.host(BRIEF);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            assert!(soon(Duration::from_secs(10), || kept(&machine, "d-1", &image)).await);
            let committed = committed_through_the_socket(
                &machine,
                "d-1",
                1,
                "another-claim",
                std::slice::from_ref(&image),
            )
            .await;
            assert_eq!(committed, Committed::Committed(2));
            // Three times the wait between fetches, at a look each second.
            tokio::time::sleep(BRIEF.between * 3).await;
            assert_eq!(
                cloud.download_asks().len(),
                1,
                "{:?}",
                cloud.download_asks()
            );
            assert_eq!(cloud.gets().len(), 1);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where the store lists 65 files that the machine lacks and the cloud
    /// holds, boom host asks for the downloads of 64 and then of 1, and
    /// keeps each of the 65.
    #[test]
    fn more_files_than_one_ask_for_downloads() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let files: Vec<Vec<u8>> = (0..65).map(file).collect();
        for bytes in &files {
            cloud.object(&boom::sha256_hex(bytes), bytes);
        }
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", &files).await;
            let mut host = machine.host(BRIEF);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            assert!(
                soon(Duration::from_secs(15), || files
                    .iter()
                    .all(|bytes| kept(&machine, "d-1", bytes)))
                .await,
                "{:?}",
                cloud.download_asks()
            );
            let asks: Vec<usize> = cloud.download_asks().iter().map(Vec::len).collect();
            assert_eq!(asks, [64, 1]);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where boom host holds the store of the drive `local`, whose table
    /// `files` lists a file that the machine lacks, it makes no call to
    /// the cloud.
    #[test]
    fn a_drive_with_no_cloud_fetches_nothing() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        cloud.object(&boom::sha256_hex(&listed), &listed);
        runtime().block_on(async {
            pulled(
                &machine,
                "local",
                0,
                "a-claim",
                std::slice::from_ref(&listed),
            )
            .await;
            let mut host = machine.host(BRIEF);
            host.store("local").await.unwrap();
            let (serving, stop) = served(&machine, host);
            // Three times the wait between fetches, at a look each second.
            tokio::time::sleep(BRIEF.between * 3).await;
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
        assert!(!kept(&machine, "local", &listed));
        assert_eq!(cloud.token_asks(), 0);
        assert!(cloud.download_asks().is_empty());
        assert!(cloud.gets().is_empty());
    }

    /// Where boom host holds the store of the drive `d-2`, which no
    /// account holds, on a host whose account's `host.toml` names `d-1` at
    /// a cloud that holds a file that `d-2`'s table `files` lists and its
    /// `files.sqlite` does not keep, it makes no call to the cloud, and
    /// keeps nothing under the file's fingerprint.
    #[test]
    fn a_drive_that_no_account_holds_fetches_nothing() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        let fingerprint = boom::sha256_hex(&listed);
        cloud.object(&fingerprint, &listed);
        runtime().block_on(async {
            pulled(&machine, "d-2", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(BRIEF);
            host.store("d-2").await.unwrap();
            let (serving, stop) = served(&machine, host);
            // Three times the wait between fetches, at a look each second.
            tokio::time::sleep(BRIEF.between * 3).await;
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
        assert_eq!(files_of(&machine, "d-2").bytes(&fingerprint).unwrap(), None);
        assert_eq!(cloud.token_asks(), 0);
        assert!(cloud.download_asks().is_empty());
        assert!(cloud.gets().is_empty());
    }
}

/// boom host keeps a fetched file only once its bytes are the listed size
/// and hash to its fingerprint.
mod bytes {
    use super::*;

    /// Where a download's URL answers bytes of the file's size whose
    /// SHA-256 is not its fingerprint, `files.sqlite` keeps nothing under
    /// the fingerprint, and nothing under the bytes' own SHA-256.
    #[test]
    fn bytes_that_do_not_hash_to_the_fingerprint() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let (listed, other) = (file(1), file(2));
        assert_eq!(listed.len(), other.len());
        let fingerprint = boom::sha256_hex(&listed);
        cloud.object(&fingerprint, &other);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(BRIEF);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            // A second ask comes once the first fetch has ended with the
            // file lacking.
            assert!(
                soon(Duration::from_secs(10), || cloud.download_asks().len() >= 2).await,
                "{:?}",
                cloud.download_asks()
            );
            assert!(!cloud.gets().is_empty());
            let files = files_of(&machine, "d-1");
            assert_eq!(files.bytes(&fingerprint).unwrap(), None);
            assert_eq!(files.bytes(&boom::sha256_hex(&other)).unwrap(), None);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where a download's URL answers 10 MiB for a file whose listed size
    /// is 5 bytes, `files.sqlite` keeps nothing under the fingerprint.
    #[test]
    fn more_bytes_than_the_files_size() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let listed = b"hello".to_vec();
        let fingerprint = boom::sha256_hex(&listed);
        cloud.object(&fingerprint, &vec![b'x'; 10 << 20]);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(BRIEF);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            assert!(
                soon(Duration::from_secs(10), || cloud.download_asks().len() >= 2).await,
                "{:?}",
                cloud.download_asks()
            );
            assert!(!cloud.gets().is_empty());
            assert_eq!(files_of(&machine, "d-1").bytes(&fingerprint).unwrap(), None);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }
}

/// A fetch that leaves a file lacking holds the drive's fetches for the
/// wait between fetches, and a fetch goes on past a file that it cannot
/// keep and stops at the first failed ask or get.
mod waits {
    use boom::host::Waits;

    use super::*;
    use crate::tests::cloud::Downloads;

    /// The waits of these tests: three seconds between fetches, longer
    /// than the look of a second.
    const WAITING: Waits = Waits {
        between: Duration::from_secs(3),
        ..BRIEF
    };

    /// The times at which the next `asks` asks for downloads come, from
    /// the ask `from` on, looking each 50 milliseconds, within `within`.
    async fn times_of_asks(
        cloud: &Cloud,
        from: usize,
        asks: usize,
        within: Duration,
    ) -> Vec<tokio::time::Instant> {
        let until = tokio::time::Instant::now() + within;
        let mut times = Vec::new();
        let mut seen = from;
        while times.len() < asks && tokio::time::Instant::now() < until {
            let now = cloud.download_asks().len();
            for _ in seen..now {
                times.push(tokio::time::Instant::now());
            }
            seen = now;
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(times.len(), asks, "{:?}", cloud.download_asks());
        times
    }

    /// Asserts that each ask came the wait between fetches after the one
    /// before it, or later, give or take a look of the test.
    fn apart(times: &[tokio::time::Instant], between: Duration) {
        for pair in times.windows(2) {
            let gap = pair[1] - pair[0];
            assert!(
                gap + Duration::from_millis(100) >= between,
                "an ask came {gap:?} after the one before it"
            );
        }
    }

    /// Where the cloud answers a file that the store lists as not held,
    /// boom host gets nothing for it, makes no ask for downloads of the
    /// drive for the wait between fetches, and asks again after it.
    #[test]
    fn a_file_that_the_cloud_does_not_hold() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(WAITING);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            let times = times_of_asks(&cloud, 0, 2, Duration::from_secs(10)).await;
            apart(&times, WAITING.between);
            assert!(cloud.gets().is_empty(), "{:?}", cloud.gets());
            assert!(!kept(&machine, "d-1", &listed));
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where each ask for downloads fails, boom host asks again the wait
    /// between fetches after each failure, and no sooner.
    #[test]
    fn a_cloud_that_refuses_every_fetch() {
        let cloud = Cloud::start();
        cloud.downloads(Downloads::Failed);
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        cloud.object(&boom::sha256_hex(&listed), &listed);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(WAITING);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            let times = times_of_asks(&cloud, 0, 3, Duration::from_secs(15)).await;
            apart(&times, WAITING.between);
            assert!(cloud.gets().is_empty(), "{:?}", cloud.gets());
            assert!(!kept(&machine, "d-1", &listed));
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// A fetch goes on past a file that the cloud does not hold and past
    /// bytes that do not match, and keeps a file after them.
    #[test]
    fn a_fetch_goes_on_past_a_file_it_cannot_keep() {
        let cloud = Cloud::start();
        let machine = Machine::attached_to(&cloud);
        let (unheld, unmatched, held) = (file(1), file(2), file(3));
        cloud.object(&boom::sha256_hex(&unmatched), &file(4));
        cloud.object(&boom::sha256_hex(&held), &held);
        let files = [unheld.clone(), unmatched.clone(), held.clone()];
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", &files).await;
            let mut host = machine.host(WAITING);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            assert!(soon(Duration::from_secs(10), || kept(&machine, "d-1", &held)).await);
            assert_eq!(
                cloud.gets(),
                [boom::sha256_hex(&unmatched), boom::sha256_hex(&held)]
            );
            assert!(!kept(&machine, "d-1", &unheld));
            assert!(!kept(&machine, "d-1", &unmatched));
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// A fetch stops at the first failed get, and gets no file after it
    /// until the wait between fetches has passed.
    #[test]
    fn a_fetch_stops_at_the_first_failed_get() {
        let cloud = Cloud::start();
        cloud.get_status(500);
        let machine = Machine::attached_to(&cloud);
        let files = [file(1), file(2)];
        for bytes in &files {
            cloud.object(&boom::sha256_hex(bytes), bytes);
        }
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", &files).await;
            let mut host = machine.host(WAITING);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            assert!(soon(Duration::from_secs(10), || !cloud.gets().is_empty()).await);
            tokio::time::sleep(WAITING.between / 2).await;
            assert_eq!(cloud.gets(), [boom::sha256_hex(&files[0])]);
            assert_eq!(cloud.download_asks().len(), 1);
            assert!(!files.iter().any(|bytes| kept(&machine, "d-1", bytes)));
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }
}

/// A fetch runs apart from the commands that ask boom host.
mod apart {
    use std::time::Instant;

    use super::super::support::Place;
    use super::*;
    use crate::tests::cloud;

    /// Where a fetch of the drive `d-1` waits on a download's URL that
    /// never answers, `boom query --drive d-1 --repository shop` answers
    /// while the fetch still waits, and so does a commit through boom host.
    #[test]
    fn a_read_while_a_fetch_waits() {
        let place = Place::new();
        let cloud = Cloud::start();
        let accounts = place
            .env
            .xdg_config_home
            .clone()
            .unwrap()
            .join("flume/accounts");
        cloud.attach(&accounts, "acc-1", &["d-1"]);
        let image = file(1);
        cloud.object(&boom::sha256_hex(&image), &image);
        cloud.gets_unanswered();
        runtime().block_on(async {
            let (tasks, stop) = (TaskTracker::new(), CancellationToken::new());
            pulled_into(
                &place.store,
                (&tasks, &stop),
                "d-1",
                0,
                "a-claim",
                std::slice::from_ref(&image),
            )
            .await;
            stop.cancel();
            tasks.close();
            tasks.wait().await;
        });
        let (folder, attached) = (place.store.clone(), cloud::accounts(&accounts));
        let serving =
            std::thread::spawn(move || host::run_with_waits(&folder, Some(attached), BRIEF));
        host::answers(&place.store).unwrap();
        let mut client =
            host::Client::connect(&host::socket(&place.store), &boom::host::Identity::own())
                .expect("boom host answers");
        // The read opens the store, and the next look starts its fetch.
        client.read("d-1", "SELECT 1", &[]).unwrap();
        let until = Instant::now() + Duration::from_secs(10);
        while cloud.gets().is_empty() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(cloud.gets().len(), 1, "the fetch waits on its get");

        let began = Instant::now();
        let query = place.run(&["query", "--drive", "d-1", "--repository", "shop"]);
        let took = began.elapsed();
        assert_eq!(query.code, 0, "{query:?}");
        assert!(took < Duration::from_secs(5), "the query took {took:?}");

        let began = Instant::now();
        let (name, args) = listing("another-claim", &[]);
        let committed = client
            .commit_raw("d-1", 1, vec![json!({"name": name, "args": args})])
            .unwrap();
        let took = began.elapsed();
        assert_eq!(committed, Committed::Committed(2));
        assert!(took < Duration::from_secs(5), "the commit took {took:?}");

        assert_eq!(cloud.gets().len(), 1, "the fetch still waits");
        assert!(!kept_at(&place.store, "d-1", &image));
        client
            .end(&place.store, &crate::tests::support::ender())
            .unwrap();
        serving.join().unwrap().unwrap();
    }

    /// Where a fetch of the drive `d-1` waits on an ask for downloads that
    /// the cloud never answers, a commit through boom host answers.
    #[test]
    fn a_commit_while_the_ask_for_downloads_waits() {
        let cloud = Cloud::start();
        cloud.downloads(crate::tests::cloud::Downloads::Silent);
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(BRIEF);
            host.store("d-1").await.unwrap();
            let (serving, stop) = served(&machine, host);
            assert!(
                soon(Duration::from_secs(10), || !cloud
                    .download_asks()
                    .is_empty())
                .await,
                "the fetch asks for downloads"
            );
            let began = tokio::time::Instant::now();
            let committed =
                committed_through_the_socket(&machine, "d-1", 1, "another-claim", &[]).await;
            assert_eq!(committed, Committed::Committed(2));
            let took = began.elapsed();
            assert!(took < Duration::from_secs(5), "the commit took {took:?}");
            assert_eq!(cloud.download_asks().len(), 1, "the fetch still waits");
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }
}

/// A refused token holds the fetches of its drive, whether the cloud
/// refused it at a send or at a fetch.
mod refused_token {
    use boom::host::Waits;

    use super::*;
    use crate::tests::cloud::{Downloads, Tokens};

    /// The waits of these tests: a hold of four seconds, which a fifth of
    /// a second between fetches does not shorten.
    const HOLDING: Waits = Waits {
        bound: Duration::from_secs(2),
        between: Duration::from_millis(200),
        hold: Duration::from_secs(4),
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

    /// Asserts that no ask for downloads comes until `refused` and the
    /// hold, give or take half a second, and that one comes after it.
    async fn held_until_the_hold_has_passed(cloud: &Cloud, refused: tokio::time::Instant) {
        tokio::time::sleep_until(refused + HOLDING.hold - Duration::from_millis(500)).await;
        assert!(cloud.download_asks().is_empty(), "an ask in the hold");
        assert!(
            soon(Duration::from_secs(5), || !cloud.download_asks().is_empty()).await,
            "no ask after the hold"
        );
        assert!(refused.elapsed() >= HOLDING.hold);
    }

    /// Where the cloud refuses the ask for a sync token at a fetch, boom
    /// host makes no ask for downloads of the drive until the hold has
    /// passed, and asks again after it.
    #[test]
    fn a_refused_token_at_a_fetch_holds_the_fetches() {
        let cloud = Cloud::start();
        cloud.tokens(Tokens::Refused);
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        cloud.object(&boom::sha256_hex(&listed), &listed);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(HOLDING);
            opened(&mut host, &cloud).await;
            let before = cloud.token_asks();
            // The first look of boom host starts the fetch at once.
            let refused = tokio::time::Instant::now();
            let (serving, stop) = served(&machine, host);
            assert!(
                soon(Duration::from_secs(2), || cloud.token_asks() > before).await,
                "the fetch asks for a token"
            );
            tokio::time::sleep(Duration::from_millis(500)).await;
            cloud.tokens(Tokens::Given);
            held_until_the_hold_has_passed(&cloud, refused).await;
            assert!(soon(Duration::from_secs(5), || kept(&machine, "d-1", &listed)).await);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// Where the cloud refuses the ask for a sync token at a send, boom
    /// host makes no ask for downloads of the drive until the hold has
    /// passed, and asks again after it.
    #[test]
    fn a_refused_token_at_a_send_holds_the_fetches() {
        let cloud = Cloud::start();
        cloud.tokens(Tokens::Refused);
        let machine = Machine::attached_to(&cloud);
        let (lacking, sent) = (file(1), file(2));
        cloud.object(&boom::sha256_hex(&lacking), &lacking);
        machine.keep("d-1", std::slice::from_ref(&sent));
        runtime().block_on(async {
            pulled(
                &machine,
                "d-1",
                0,
                "a-claim",
                std::slice::from_ref(&lacking),
            )
            .await;
            let host = Mutex::new(machine.host(HOLDING));
            opened(&mut *host.lock().await, &cloud).await;
            let before = cloud.token_asks();
            let refused = tokio::time::Instant::now();
            let committed = host::commit(
                &host,
                "d-1",
                1,
                vec![listing("another-claim", std::slice::from_ref(&sent))],
            )
            .await
            .unwrap();
            assert_eq!(committed, Committed::Committed(2));
            assert_eq!(cloud.token_asks(), before + 1, "the send asked once");
            cloud.tokens(Tokens::Given);
            let (serving, stop) = served(&machine, host.into_inner());
            held_until_the_hold_has_passed(&cloud, refused).await;
            assert!(soon(Duration::from_secs(5), || kept(&machine, "d-1", &lacking)).await);
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }

    /// A token that the ask for downloads finds refused is dropped, so the
    /// next fetch asks on a new one.
    #[test]
    fn a_token_that_the_ask_for_downloads_refuses_is_dropped() {
        let cloud = Cloud::start();
        cloud.downloads(Downloads::Refused);
        let machine = Machine::attached_to(&cloud);
        let listed = file(1);
        cloud.object(&boom::sha256_hex(&listed), &listed);
        runtime().block_on(async {
            pulled(&machine, "d-1", 0, "a-claim", std::slice::from_ref(&listed)).await;
            let mut host = machine.host(HOLDING);
            opened(&mut host, &cloud).await;
            let (serving, stop) = served(&machine, host);
            assert!(
                soon(Duration::from_secs(5), || !cloud.download_asks().is_empty()).await,
                "the fetch asks for downloads"
            );
            cloud.downloads(Downloads::Answered);
            assert!(soon(Duration::from_secs(5), || kept(&machine, "d-1", &listed)).await);
            let tokens = cloud.download_tokens();
            assert_eq!(tokens.len(), 2, "{tokens:?}");
            assert_ne!(tokens[0], tokens[1], "the second ask has a new token");
            stop.cancel();
            serving.await.unwrap().unwrap();
            machine.end().await;
        });
    }
}
