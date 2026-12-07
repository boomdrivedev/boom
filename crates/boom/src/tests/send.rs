//! The put of a file to the cloud's object storage by its upload: the
//! bytes and both headers, and words of a refused put that hold no part
//! of its URL.

use weir_attach::{FileUpload, StoreFile, Upload};
use weir_bounded::Halt;
use weir_resident::sync::{AttachedTokens, Tokens as _};

use super::cloud::{self, Cloud, SIGNATURE};

/// The bytes of the file that each test puts.
const BYTES: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><text>put</text></svg>";

/// The upload that `cloud` gives for [`BYTES`] on a token of the store
/// `boom_d-1`, with the folder that holds its `host.toml`.
async fn upload_of(cloud: &Cloud) -> (Upload, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let host_toml = cloud.attach(dir.path(), "acc-1", &["d-1"]);
    let halt = Halt::default();
    let tokens = AttachedTokens::new(&host_toml, cloud::keys(), boom::host::host_calls());
    let token = tokens.token("boom_d-1", None, &halt).await.unwrap();
    let file = StoreFile::new(&boom::sha256_hex(BYTES), BYTES.len() as u64);
    let uploads = weir_attach::file_uploads(&host_toml, &token, &[file], &halt)
        .await
        .unwrap();
    let Some(FileUpload::Upload(upload)) = uploads.into_files().pop() else {
        panic!("the stand-in gives an upload");
    };
    (upload, dir)
}

/// Runs `test` on a runtime of one thread on tokio's real clock.
fn on_runtime<F: std::future::Future<Output = ()>>(test: F) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(test);
}

/// A put sends the file's bytes to its upload's URL, with the upload's
/// size and SHA-256 in its two headers.
#[test]
fn a_put_sends_the_bytes_and_both_headers() {
    on_runtime(async {
        let cloud = Cloud::start();
        let (upload, _dir) = upload_of(&cloud).await;
        boom::send::put(&upload, BYTES.to_vec(), &Halt::default())
            .await
            .unwrap();
        let puts = cloud.puts();
        assert_eq!(puts.len(), 1, "{puts:?}");
        let fingerprint = boom::sha256_hex(BYTES);
        assert_eq!(puts[0].fingerprint, fingerprint);
        assert_eq!(puts[0].bytes, BYTES);
        assert_eq!(
            puts[0].header("content-length"),
            Some(BYTES.len().to_string().as_str())
        );
        assert_eq!(
            puts[0].header("x-amz-checksum-sha256"),
            Some(cloud::checksum(&fingerprint).as_str())
        );
    });
}

/// A put that the cloud refuses fails, its words naming the file and the
/// status, and holding no part of the upload's URL.
#[test]
fn the_words_of_a_refused_put_hold_no_part_of_its_url() {
    on_runtime(async {
        let cloud = Cloud::start();
        cloud.put_status(403);
        let (upload, _dir) = upload_of(&cloud).await;
        let words = boom::send::put(&upload, BYTES.to_vec(), &Halt::default())
            .await
            .unwrap_err();
        assert!(words.contains(&boom::sha256_hex(BYTES)), "{words}");
        assert!(words.contains("403"), "{words}");
        let address = cloud.origin.trim_start_matches("http://");
        for part in [
            upload.url(),
            address,
            "/r2/",
            SIGNATURE,
            "stand-in-signature",
        ] {
            assert!(!words.contains(part), "{words} holds {part}");
        }
        assert_eq!(cloud.puts().len(), 1);
    });
}
