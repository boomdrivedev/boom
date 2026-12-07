//! The get of a file of a drive's boom store from the cloud's object
//! storage, by the download that the cloud gives for it: a `GET` of the
//! download's presigned URL
//! (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host).
//!
//! weir asks the cloud for the downloads and gets no file's bytes, so boom
//! gets each file, with the client that puts a file ([`crate::send`]). A
//! get is one try, within the family's limit for a try and ended at once
//! by its caller's halt; a get that fails is tried again by the drive's
//! next fetch. It reads the answer's body a part at a time and fails once
//! the bytes pass the file's size, so it holds no more than the size and
//! one part.
//!
//! A download's URL is a secret until it ends: no words of a failed get
//! hold it or any part of it (no-record-of-weirs-holds-a-secret, weir's).

use weir_attach::Download;
use weir_bounded::{Halt, TRY_FOR};

use crate::send::REMOTE;

/// The most bytes that a get sets aside before it reads its answer, so a
/// file's listed size never sets aside more than this.
const SET_ASIDE: usize = 1 << 20;

/// Gets the bytes of the file of `download` from the download's URL, in
/// one try within [`TRY_FOR`], ended at once by `halt`. A 2xx answer gives
/// its bytes, read a part at a time; the get fails once they pass the
/// file's size. Any other answer, or none, fails it, with words that name
/// the file's fingerprint and the status or the failure, and never the
/// URL.
pub async fn get(download: &Download, halt: &Halt) -> Result<Vec<u8>, String> {
    let file = download.file();
    let call = format!("the get of the file {}", file.fingerprint());
    if halt.halted() {
        return Err(weir_bounded::halted(&call, REMOTE));
    }
    let client = crate::send::client().map_err(|why| format!("{call} failed: {why}"))?;
    let failed = |error: reqwest::Error| {
        if error.is_timeout() {
            weir_bounded::stopped(&call, REMOTE, TRY_FOR)
        } else {
            format!("{call} with {REMOTE} failed: {}", crate::send::why(&error))
        }
    };
    let size = file.size();
    let got = async {
        let mut answer = client
            .get(download.url())
            .timeout(TRY_FOR)
            .send()
            .await
            .map_err(failed)?;
        if !answer.status().is_success() {
            return Err(format!(
                "{call} with {REMOTE} was answered {}",
                answer.status().as_u16()
            ));
        }
        let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or(0).min(SET_ASIDE));
        while let Some(part) = answer.chunk().await.map_err(failed)? {
            let read = u64::try_from(bytes.len() + part.len()).unwrap_or(u64::MAX);
            if read > size {
                return Err(format!(
                    "{call} with {REMOTE} gave more than the file's {size} bytes"
                ));
            }
            bytes.extend_from_slice(&part);
        }
        Ok(bytes)
    };
    tokio::select! {
        biased;
        () = halt.wait() => Err(weir_bounded::halted(&call, REMOTE)),
        got = got => got,
    }
}
