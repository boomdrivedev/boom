//! A person's signature: the seam that gives a command its signer, the
//! signer and the key of weir's signing crate, which boom asks to sign in
//! the namespace `boom`
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace),
//! and the check, which is the judge's; the wait on a person's key that
//! its waiter bounds, [`Touch`]; and the person's `ssh-keygen` run as a
//! process of boom's own, `boom sign`, which the waiter ends at its bound
//! with each program that it started
//! (an-act-a-page-lets-go-leaves-nothing-running).

use std::path::{Path, PathBuf};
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

    /// The signer for `key` whose signature `touch` bounds: where the
    /// key's program runs as a process of its own, it ends, with each
    /// program that it started, once `touch` lets the signature go. Keys
    /// that start no program give their own signer.
    fn bounded(&self, key: &Key, touch: &Touch) -> Result<Box<dyn Signer + '_>, Failure> {
        let _ = touch;
        self.signer(key)
    }
}

impl Keys for SshKeygen {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        weir_sign::Keys::signer(self, key).map_err(failure)
    }

    /// The person's `ssh-keygen`, run by `boom sign`, a process of boom's
    /// own in a process group of its own, which ends at the halt of
    /// `touch` (boom-page-signs-through-a-process-of-its-own-that-it-ends-at-the-bound).
    fn bounded(&self, key: &Key, touch: &Touch) -> Result<Box<dyn Signer + '_>, Failure> {
        let boom = std::env::current_exe().map_err(|error| {
            Failure::not_run(format!("boom cannot name its own program: {error}"))
        })?;
        Ok(Box::new(Apart {
            signer: weir_sign::Keys::signer(self, key).map_err(failure)?,
            program: self.program.clone(),
            key: key.clone(),
            boom,
            touch: touch.clone(),
        }))
    }
}

/// How long the act's thread waits, at most, for the group of a signature
/// let go to end: asked, given its grace, then killed.
pub const ENDED_FOR: Duration =
    Duration::from_secs(weir_bounded::GRACE.as_secs() + weir_bounded::KILLED_FOR.as_secs());

/// The person's `ssh-keygen` run as `boom sign <key>`, a process of
/// boom's own, which signs through weir-sign, so boom keeps no copy of
/// its code (boom-signs-and-checks-a-persons-act-through-weir-sign).
/// weir-bounded runs it in a process group of its own, the act on its
/// standard input, and ends the group at the halt of its wait: `boom
/// sign`, `ssh-keygen`, `ssh-sk-helper`, which holds the key, and the
/// passphrase program.
struct Apart<'a> {
    /// weir-sign's signer of the key, which gives its public half.
    signer: Box<dyn Signer + 'a>,
    program: PathBuf,
    key: Key,
    boom: PathBuf,
    touch: Touch,
}

impl Signer for Apart<'_> {
    fn public_key(&self) -> &PublicKey {
        self.signer.public_key()
    }

    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        let not_signed = |why: String| SignError::NotSigned {
            program: self.program.clone(),
            why,
        };
        let mut command = std::process::Command::new(&self.boom);
        command
            .arg("sign")
            .arg("--namespace")
            .arg(namespace)
            .arg("--program")
            .arg(&self.program)
            .arg(&self.key.path);
        if let Some(askpass) = &self.key.askpass {
            command.arg("--askpass").arg(askpass);
        }
        let ended = weir_bounded::output_given(
            &mut command,
            Some(act),
            None,
            weir_bounded::GRACE,
            LARGEST_ANSWER,
            self.touch.halt(),
            &weir_bounded::Count::default(),
            |_| {},
        )
        .map_err(|error| not_signed(format!("could not be run as boom sign: {error}")))?;
        if ended.stopped.is_some() {
            return Err(not_signed(
                "was ended, with each program that it started, once the signature was let go"
                    .to_owned(),
            ));
        }
        let said = String::from_utf8_lossy(&ended.stderr);
        let answer: Answer = serde_json::from_slice(&ended.stdout).map_err(|_| {
            not_signed(format!(
                "gave boom sign no answer, and boom sign ended with {}: {}",
                ended
                    .status
                    .map_or_else(|| "no exit".to_owned(), |status| status.to_string()),
                said.trim()
            ))
        })?;
        match answer {
            Answer::Signature(signature) => Ok(signature),
            Answer::NotSigned(why) => Err(not_signed(why)),
            Answer::Refused(why) => Err(not_signed(format!(
                "wrote a signature that the check refuses: {why}"
            ))),
        }
    }
}

/// The most of `boom sign`'s standard output and error that boom reads.
const LARGEST_ANSWER: u64 = 1024 * 1024;

/// The answer of `boom sign` on its standard output, one JSON object:
/// the armored signature, or why weir-sign's signer did not sign.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// The armored SSH signature.
    Signature(String),
    /// The key's program did not sign, with why and its words.
    NotSigned(String),
    /// The key's program wrote a signature that the check refuses.
    Refused(String),
}

/// `boom sign`: signs `act` with `key` through weir-sign's `ssh-keygen`
/// signer, `program`, in `namespace`, and gives the answer that
/// [`Apart`] reads.
pub fn sign_apart(program: PathBuf, key: &Key, namespace: &str, act: &[u8]) -> Answer {
    let keygen = SshKeygen { program };
    let signed =
        weir_sign::Keys::signer(&keygen, key).and_then(|signer| signer.sign(namespace, act));
    match signed {
        Ok(signature) => Answer::Signature(signature),
        Err(SignError::NotSigned { why, .. }) => Answer::NotSigned(why),
        Err(SignError::Refused(refusal)) => Answer::Refused(refusal.to_string()),
        Err(error @ (SignError::PublicKey { .. } | SignError::KeyType { .. })) => {
            Answer::NotSigned(error.to_string())
        }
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
    /// Set once the waiter lets the signature go: the key's program, run
    /// apart, then ends.
    halt: weir_bounded::Halt,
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
            halt: weir_bounded::Halt::default(),
        }))
    }

    /// The halt that the waiter sets once it lets the signature go.
    pub fn halt(&self) -> &weir_bounded::Halt {
        &self.0.halt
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
                self.0.halt.halt();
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
                self.0.halt.halt();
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
