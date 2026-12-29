//! The put of a file to the cloud's object storage by its upload: the
//! bytes and both headers, the type of an image, and words of a refused
//! put that hold no part of its URL.

use weir_attach::{FileUpload, StoreFile, Upload};
use weir_bounded::Halt;
use weir_resident::sync::{AttachedTokens, Tokens as _};

use super::cloud::{self, Cloud, SIGNATURE};

/// The bytes of the file that each test puts.
const BYTES: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><text>put</text></svg>";

/// The upload that `cloud` gives for `bytes` on a token of the store
/// `boom_d-1`, with the folder that holds its `host.toml`.
async fn upload_of(cloud: &Cloud, bytes: &[u8]) -> (Upload, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let host_toml = cloud.attach(dir.path(), "acc-1", &["d-1"]);
    let halt = Halt::default();
    let tokens = AttachedTokens::new(&host_toml, cloud::keys(), boom::host::host_calls());
    let token = tokens.token("boom_d-1", None, &halt).await.unwrap();
    let file = StoreFile::new(&boom::sha256_hex(bytes), bytes.len() as u64);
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
        let (upload, _dir) = upload_of(&cloud, BYTES).await;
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

/// A case of a put: its name, its bytes, and the `Content-Type` and the
/// `Content-Disposition` that the put has.
type ShownAs<'a> = (&'a str, &'a [u8], Option<&'a str>, Option<&'a str>);

/// A put of an image names the type that its bytes give, and a put of an
/// SVG, which can hold a script, names it an attachment. The upload signs
/// neither header, and a put of any other file has neither.
#[test]
fn a_put_names_an_images_type_and_an_svg_as_an_attachment() {
    let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let scripted: &[u8] =
        b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>";
    let cases: [ShownAs; 7] = [
        ("an SVG", BYTES, Some("image/svg+xml"), Some("attachment")),
        (
            "an SVG with a script",
            scripted,
            Some("image/svg+xml"),
            Some("attachment"),
        ),
        ("a PNG", &png, Some("image/png"), None),
        (
            "a JPEG",
            &[0xFF, 0xD8, 0xFF, 0xE0],
            Some("image/jpeg"),
            None,
        ),
        (
            "a WebP",
            b"RIFF\x24\0\0\0WEBPVP8 ",
            Some("image/webp"),
            None,
        ),
        ("a page of HTML", b"<html><svg/></html>", None, None),
        ("words", b"# A plan\n", None, None),
    ];
    on_runtime(async move {
        let cloud = Cloud::start();
        for (case, bytes, content_type, disposition) in cases {
            let (upload, _dir) = upload_of(&cloud, bytes).await;
            let mut signed: Vec<&str> =
                upload.headers().into_iter().map(|(name, _)| name).collect();
            signed.sort_unstable();
            assert_eq!(
                signed,
                ["content-length", "x-amz-checksum-sha256"],
                "{case}"
            );
            boom::send::put(&upload, bytes.to_vec(), &Halt::default())
                .await
                .unwrap();
            let puts = cloud.puts();
            let put = puts.last().unwrap();
            assert_eq!(put.fingerprint, boom::sha256_hex(bytes), "{case}");
            assert_eq!(put.bytes, bytes, "{case}");
            assert_eq!(put.header("content-type"), content_type, "{case}");
            assert_eq!(put.header("content-disposition"), disposition, "{case}");
        }
    });
}

/// A put that the cloud refuses fails, its words naming the file and the
/// status, and holding no part of the upload's URL.
#[test]
fn the_words_of_a_refused_put_hold_no_part_of_its_url() {
    on_runtime(async {
        let cloud = Cloud::start();
        cloud.put_status(403);
        let (upload, _dir) = upload_of(&cloud, BYTES).await;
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
