//! The put of a file of a drive's boom store to the cloud's object
//! storage, by the upload that the cloud gives for it: a `PUT` of the
//! file's bytes to the upload's presigned URL, with the upload's two
//! headers, which the URL signs
//! (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host).
//!
//! The put of an image also names the image's type, by the reading of its
//! bytes that `boom propose` takes an image by, so that a browser draws
//! it: no browser draws an SVG that comes with no type. An SVG can hold a
//! script, which an image element never runs and a page does, so the put
//! of an SVG names it an attachment too: the storage gives both headers
//! back with the file, an image element draws it, and its link downloads
//! it. The URL signs neither header, and S3's presigned `PUT` takes a
//! header outside its signature where its name does not start with
//! `x-amz-`.
//!
//! weir asks the cloud for the uploads and sends no file's bytes, so boom
//! puts each file. It puts with reqwest at the release and the features
//! that weir-attach's calls take, on rustls with ring and webpki's roots,
//! given to the client whole, so a build holds one copy of each and boom
//! installs no TLS provider for the process. A put is one try, within the
//! family's limit for a try and ended at its caller's halt; a put that
//! fails is tried again by the next send of the drive.
//!
//! An upload's URL is a secret until it ends: no words of a failed put
//! hold it or any part of it (no-record-of-weirs-holds-a-secret, weir's).

use std::sync::Arc;

use reqwest::header::{HeaderName, CONTENT_DISPOSITION, CONTENT_TYPE};
use weir_attach::Upload;
use weir_bounded::{Halt, TRY_FOR};

use crate::image;

/// Where a put goes and a get comes from, as a failure's words name it.
pub(crate) const REMOTE: &str = "the cloud's object storage";

/// Puts `bytes`, the file of `upload`, to the upload's URL with its two
/// headers and, where `bytes` are an image, the headers of [`shown_as`],
/// in one try within [`TRY_FOR`], ended at once by `halt`. A 2xx answer is a put. Any other answer, or none, fails it, with words
/// that name the file's fingerprint and the status or the failure, and
/// never the URL.
pub async fn put(upload: &Upload, bytes: Vec<u8>, halt: &Halt) -> Result<(), String> {
    let call = format!("the put of the file {}", upload.file().fingerprint());
    if halt.halted() {
        return Err(weir_bounded::halted(&call, REMOTE));
    }
    let client = client().map_err(|why| format!("{call} failed: {why}"))?;
    let shown = shown_as(&bytes);
    let mut request = client.put(upload.url()).timeout(TRY_FOR).body(bytes);
    for (name, value) in upload.headers() {
        request = request.header(name, value);
    }
    for (name, value) in shown {
        request = request.header(name, value);
    }
    let sent = tokio::select! {
        biased;
        () = halt.wait() => return Err(weir_bounded::halted(&call, REMOTE)),
        sent = request.send() => sent,
    };
    match sent {
        Ok(answer) if answer.status().is_success() => Ok(()),
        Ok(answer) => Err(format!(
            "{call} with {REMOTE} was answered {}",
            answer.status().as_u16()
        )),
        Err(error) if error.is_timeout() => Err(weir_bounded::stopped(&call, REMOTE, TRY_FOR)),
        Err(error) => Err(format!("{call} with {REMOTE} failed: {}", why(&error))),
    }
}

/// The headers that say how a browser shows the file `bytes`: an image's
/// type, and for an SVG, which can hold a script, that its link downloads
/// it. None for a file that is no image.
fn shown_as(bytes: &[u8]) -> Vec<(HeaderName, &'static str)> {
    let Some(kind) = image::kind(bytes) else {
        return Vec::new();
    };
    let mut headers = vec![(CONTENT_TYPE, kind.content_type())];
    if kind == image::Kind::Svg {
        headers.push((CONTENT_DISPOSITION, "attachment"));
    }
    headers
}

/// The client of one put or one get: no redirect, no proxy, no idle
/// connection, and rustls on ring with webpki's roots, as weir-attach's
/// calls are made.
pub(crate) fn client() -> Result<reqwest::Client, &'static str> {
    // ring is the provider of weir-attach's calls and of LiveStore's
    // socket, which rustls marks old for its lack of post-quantum key
    // exchange; boom's put and get take the family's one provider.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let roots = webpki_roots::TLS_SERVER_ROOTS
        .iter()
        .cloned()
        .collect::<rustls::RootCertStore>();
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| "no TLS could be set up for it")?
        .with_root_certificates(roots)
        .with_no_client_auth();
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .pool_max_idle_per_host(0)
        .tls_backend_preconfigured(tls)
        .build()
        .map_err(|_| "no HTTP client could be made for it")
}

/// Why `error` ended a put or a get, in words of boom's own that hold no
/// header and no URL: the kind of the I/O error under it, where one is.
pub(crate) fn why(error: &reqwest::Error) -> String {
    if error.is_builder() {
        return "its request could not be made".to_owned();
    }
    let mut source = std::error::Error::source(error);
    let mut kind = None;
    while let Some(under) = source {
        if let Some(io) = under.downcast_ref::<std::io::Error>() {
            kind = Some(io.kind());
            break;
        }
        source = under.source();
    }
    let what = if error.is_connect() {
        "no connection was made"
    } else {
        "the connection failed before an answer"
    };
    match kind {
        Some(kind) => format!("{what}: {kind}"),
        None => what.to_owned(),
    }
}
