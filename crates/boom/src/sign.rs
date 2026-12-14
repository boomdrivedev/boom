//! A person's signature: the seam that gives a command its signer, the
//! signer and the key of weir's signing crate, which boom asks to sign in
//! the namespace `boom`
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace),
//! and the check, which is the judge's; and the wait on a person's key
//! that its waiter bounds, [`Touch`].

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

pub use boom_judge::sign::{
    check_key_type, fingerprint, form, key_line, key_type_refused, signed_data, signing_key,
    verify, Form, NAMESPACE, TYPES,
};
use ssh_key::PublicKey;
pub use weir_sign::{public_key_path, Key, SignError, Signer, SshKeygen};

use crate::Failure;

/// Turns the key a command names into a [`Signer`]: the person's own
/// `ssh-keygen`, a test's keys made in software, or `boom mcp`'s, which
/// gives none.
pub trait Keys {
    /// The signer for `key`, refused where its public key cannot be
    /// read or is of a type that signs with no one present.
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure>;
}

impl Keys for SshKeygen {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        weir_sign::Keys::signer(self, key).map_err(failure)
    }
}

/// Signs `signed` with `signer` in the namespace `boom`, answering the
/// armored SSH signature.
pub fn sign(signer: &dyn Signer, signed: &[u8]) -> Result<String, Failure> {
    signer.sign(NAMESPACE, signed).map_err(failure)
}

/// Reads an OpenSSH public key file, refused where it cannot be read.
pub fn read_public_key(path: &Path) -> Result<PublicKey, Failure> {
    weir_sign::read_public_key(path).map_err(failure)
}

/// A key that did not sign: refused where its public key cannot be read,
/// it is of a type that signs with no one present, or its program wrote a
/// signature that the check refuses; not run where its program did not
/// sign.
pub fn failure(error: SignError) -> Failure {
    match error {
        SignError::KeyType { found } => Failure::refused(key_type_refused(&found)),
        SignError::NotSigned { .. } => Failure::not_run(error.to_string()),
        SignError::PublicKey { .. } | SignError::Refused(_) => Failure::refused(error.to_string()),
    }
}

/// How long `boom page` waits for a person's key to sign one act: its
/// passphrase program, then the touch. The key's own wait has no bound of
/// OpenSSH's, and the authenticator ends it after a time of its own
/// choosing, at least 10 seconds; this bound leaves the passphrase
/// program its time before that
/// (the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes).
pub const TOUCH_FOR: Duration = Duration::from_secs(120);

/// Where a signature that waits on a person's key is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The act is read and judged, and its key does not wait yet.
    Before,
    /// The key waits on the person, since the instant given.
    Waiting(Instant),
    /// The key signed within the bound.
    Signed,
    /// The waiter let the signature go at its bound: no act is written
    /// with it.
    Abandoned,
}

/// One act's wait on a person's key, which its waiter may bound: where
/// the key has not signed once the bound has passed, the signature is
/// abandoned, and a signature that comes after it writes nothing. A
/// command in a terminal waits with no bound, as long as the key's
/// program waits; `boom page` waits [`TOUCH_FOR`]. Its clones share one
/// wait, so the thread that signs and the page that asks for the touch
/// read the same one.
#[derive(Debug, Clone)]
pub struct Touch(Arc<Waited>);

#[derive(Debug)]
struct Waited {
    bound: Option<Duration>,
    phase: Mutex<Phase>,
}

impl Default for Touch {
    fn default() -> Touch {
        Touch::new(None)
    }
}

impl Touch {
    /// A wait of `bound`, or of no bound.
    pub fn new(bound: Option<Duration>) -> Touch {
        Touch(Arc::new(Waited {
            bound,
            phase: Mutex::new(Phase::Before),
        }))
    }

    /// Its bound; none where it waits as long as the key does.
    pub fn bound(&self) -> Option<Duration> {
        self.0.bound
    }

    /// Where the signature is.
    pub fn phase(&self) -> Phase {
        *self.lock()
    }

    /// The key starts to wait on the person; refused where the waiter let
    /// the signature go already.
    pub fn begin(&self) -> Result<(), Failure> {
        let mut phase = self.lock();
        if *phase == Phase::Abandoned {
            return Err(self.abandoned());
        }
        *phase = Phase::Waiting(Instant::now());
        Ok(())
    }

    /// The key has signed: refused, and the signature let go, where it
    /// came at or after the bound, or the waiter let it go already.
    pub fn end(&self) -> Result<(), Failure> {
        let mut phase = self.lock();
        match *phase {
            Phase::Waiting(since) if !self.due(since, Instant::now()) => {
                *phase = Phase::Signed;
                Ok(())
            }
            Phase::Before | Phase::Signed => Ok(()),
            Phase::Waiting(_) | Phase::Abandoned => {
                *phase = Phase::Abandoned;
                Err(self.abandoned())
            }
        }
    }

    /// Lets the signature go where the key has waited its bound at `now`:
    /// true where this let it go.
    pub fn abandon_if_due(&self, now: Instant) -> bool {
        let mut phase = self.lock();
        match *phase {
            Phase::Waiting(since) if self.due(since, now) => {
                *phase = Phase::Abandoned;
                true
            }
            _ => false,
        }
    }

    /// The words of a signature let go at its bound.
    pub fn abandoned_words(&self) -> String {
        match self.0.bound {
            Some(bound) => format!(
                "no touch came within {}, so the signature was abandoned",
                weir_bounded::span(bound)
            ),
            None => "the signature was abandoned".to_owned(),
        }
    }

    fn abandoned(&self) -> Failure {
        Failure::not_run(self.abandoned_words())
    }

    fn due(&self, since: Instant, now: Instant) -> bool {
        self.0
            .bound
            .is_some_and(|bound| now.saturating_duration_since(since) >= bound)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Phase> {
        self.0.phase.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
