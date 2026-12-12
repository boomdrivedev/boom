//! A person's signature: the seam that gives a command its signer, the
//! signer and the key of weir's signing crate, which boom asks to sign in
//! the namespace `boom`
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace),
//! and the check, which is the judge's.

use std::path::Path;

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
