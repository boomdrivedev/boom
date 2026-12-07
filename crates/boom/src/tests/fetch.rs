//! The get of a file from the cloud's object storage by its download: the
//! file's bytes, no more than its size, and words of a refused get that
//! hold no part of its URL.

use weir_attach::{Download, FileDownload, StoreFile};
use weir_bounded::Halt;
use weir_resident::sync::{AttachedTokens, Tokens as _};

use super::cloud::{self, Cloud, SIGNATURE};

/// The bytes of the file that each test gets.
const BYTES: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><text>get</text></svg>";

/// The download that `cloud` gives for the file of [`BYTES`] on a token
/// of the store `boom_d-1`, with the folder that holds its `host.toml`.
async fn download_of(cloud: &Cloud) -> (Download, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let host_toml = cloud.attach(dir.path(), "acc-1", &["d-1"]);
    let halt = Halt::default();
    let tokens = AttachedTokens::new(&host_toml, cloud::keys(), boom::host::host_calls());
    let token = tokens.token("boom_d-1", None, &halt).await.unwrap();
    let file = StoreFile::new(&boom::sha256_hex(BYTES), BYTES.len() as u64);
    let downloads = weir_attach::file_downloads(&host_toml, &token, &[file], &halt)
        .await
        .unwrap();
    let Some(FileDownload::Download(download)) = downloads.into_files().pop() else {
        panic!("the stand-in gives a download");
    };
    (download, dir)
}

/// Runs `test` on a runtime of one thread on tokio's real clock.
fn on_runtime<F: std::future::Future<Output = ()>>(test: F) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(test);
}

/// A get gives the bytes that the download's URL answers.
#[test]
fn a_get_gives_the_files_bytes() {
    on_runtime(async {
        let cloud = Cloud::start();
        let fingerprint = boom::sha256_hex(BYTES);
        cloud.object(&fingerprint, BYTES);
        let (download, _dir) = download_of(&cloud).await;
        let bytes = boom::fetch::get(&download, &Halt::default()).await.unwrap();
        assert_eq!(bytes, BYTES);
        assert_eq!(cloud.gets(), [fingerprint]);
    });
}

/// A get whose answer passes the file's size fails, naming the file and
/// its size.
#[test]
fn a_get_of_more_bytes_than_the_files_size_fails() {
    on_runtime(async {
        let cloud = Cloud::start();
        let fingerprint = boom::sha256_hex(BYTES);
        cloud.object(&fingerprint, &vec![b'x'; 10 << 20]);
        let (download, _dir) = download_of(&cloud).await;
        let words = boom::fetch::get(&download, &Halt::default())
            .await
            .unwrap_err();
        assert!(words.contains(&fingerprint), "{words}");
        assert!(
            words.contains(&format!("more than the file's {} bytes", BYTES.len())),
            "{words}"
        );
    });
}

/// A get that the cloud refuses fails, its words naming the file and the
/// status, and holding no part of the download's URL.
#[test]
fn the_words_of_a_refused_get_hold_no_part_of_its_url() {
    on_runtime(async {
        let cloud = Cloud::start();
        let fingerprint = boom::sha256_hex(BYTES);
        cloud.object(&fingerprint, BYTES);
        cloud.get_status(403);
        let (download, _dir) = download_of(&cloud).await;
        let words = boom::fetch::get(&download, &Halt::default())
            .await
            .unwrap_err();
        assert!(words.contains(&fingerprint), "{words}");
        assert!(words.contains("403"), "{words}");
        let address = cloud.origin.trim_start_matches("http://");
        for part in [
            download.url(),
            address,
            "/r2/",
            SIGNATURE,
            "stand-in-signature",
        ] {
            assert!(!words.contains(part), "{words} holds {part}");
        }
        assert_eq!(cloud.gets().len(), 1);
    });
}
