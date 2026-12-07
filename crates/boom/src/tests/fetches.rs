//! boom host fetches the files that a drive lacks: each file that the
//! store lists and `files.sqlite` does not keep, kept once its bytes
//! match, a wait after a fetch that leaves a file lacking, a fetch apart
//! from the commands, and a refused token's hold. A test makes the store
//! of a machine that pulled another's event: a `boom host` of the machine
//! with no cloud commits the event with its files kept, and the test then
//! takes the files out of `files.sqlite`. Each test stands in for the
//! cloud on 127.0.0.1 and runs on tokio's real clock, each wait of the
//! fetches set to a few seconds.

use std::time::Duration;

use boom::host::{self, Committed, Host};
use serde_json::json;

use super::cloud::Cloud;
use super::sends::{file, listing, runtime, served, soon, Machine, BRIEF};

/// The files that the machine keeps beside the store of `drive`.
fn files_of(machine: &Machine, drive: &str) -> boom::files::Files {
    boom::files::Files::at(&boom::store::Location::new(&machine.folder(), drive).store())
}

/// Whether the machine keeps `bytes` beside the store of `drive`.
fn kept(machine: &Machine, drive: &str, bytes: &[u8]) -> bool {
    files_of(machine, drive)
        .bytes(&boom::sha256_hex(bytes))
        .unwrap()
        .is_some_and(|kept| kept == bytes)
}

/// Makes the store of `drive` hold, after its event `base`, an event that
/// lists `files` and that the machine pulled from another: a `boom host`
/// of the machine with no cloud commits it with each file kept, and each
/// is then taken out of `files.sqlite`.
async fn pulled(machine: &Machine, drive: &str, base: u64, name: &str, files: &[Vec<u8>]) {
    machine.keep(drive, files);
    let mut alone = Host::new(&machine.folder(), None, &machine.tasks, &machine.stop);
    let committed = alone
        .commit(drive, base, vec![listing(name, files)])
        .await
        .unwrap();
    assert_eq!(committed, Committed::Committed(base + 1));
    alone.shut().await;
    let conn = rusqlite::Connection::open(files_of(machine, drive).path()).unwrap();
    for bytes in files {
        conn.execute(
            "DELETE FROM files WHERE fingerprint = ?1",
            [boom::sha256_hex(bytes)],
        )
        .unwrap();
    }
    assert!(files.iter().all(|bytes| !kept(machine, drive, bytes)));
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
        host::Client::connect(&folder)
            .expect("boom host answers")
            .commit_raw(&drive, base, vec![json!({"name": name, "args": args})])
            .unwrap()
    })
    .await
    .unwrap()
}

/// boom host fetches each file that the store lists and the machine lacks,
/// asks for no file that the machine keeps or has fetched, asks for 64
/// files at a time, and fetches nothing for a drive with no cloud.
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
            let mut host = machine.host(BRIEF);
            host.commit(
                "d-1",
                0,
                vec![listing("a-claim", std::slice::from_ref(&listed))],
            )
            .await
            .unwrap();
            let (serving, stop) = served(&machine, host);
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
