//! A person's signature: the seam that signs, and the check that
//! verifies, which is the judge's.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub use boom_judge::sign::{
    check_key_type, fingerprint, form, key_line, signed_data, signing_key, verify, Form, NAMESPACE,
    TYPES,
};
use ssh_key::PublicKey;

use crate::Failure;

/// Something that signs with one key: a person's security key, through
/// their `ssh-keygen`, or a test's key made in software.
pub trait Signer {
    /// The key's public half.
    fn public_key(&self) -> &PublicKey;

    /// Signs `message` in the namespace `boom`, answering the armored
    /// SSH signature, or not run where the key's program did not sign.
    fn sign(&self, message: &[u8]) -> Result<String, Failure>;

    /// Tells the person `words` before the key asks for a touch: what the
    /// entry that it signs takes. The person's terminal gets them on
    /// standard error.
    fn tell(&self, words: &str) {
        use std::io::Write as _;
        let mut stderr = std::io::stderr();
        let _ = stderr.write_all(words.as_bytes());
        let _ = stderr.flush();
    }
}

/// A person's security key as a command names it: the path of its
/// private half, from `--key` or Boom's settings, and the program that
/// gives its passphrase, where Boom's settings name one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// The private key file; its public half is `<path>.pub`.
    pub path: PathBuf,
    /// The program `ssh-keygen` runs for the key's passphrase, as
    /// `SSH_ASKPASS`.
    pub askpass: Option<PathBuf>,
}

impl Key {
    /// The key at `path`, with no passphrase program.
    pub fn at(path: impl Into<PathBuf>) -> Key {
        Key {
            path: path.into(),
            askpass: None,
        }
    }
}

/// Turns the key a command names into a [`Signer`].
pub trait Keys {
    /// The signer for `key`, refused where its public key cannot be
    /// read.
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure>;
}

/// The person's own `ssh-keygen`, signing with the key a path names
/// and reading its public key from the file beside it, `<key>.pub`.
#[derive(Debug, Clone)]
pub struct SshKeygen {
    /// The program run to sign, `ssh-keygen` unless a test names
    /// another.
    pub program: PathBuf,
}

impl Default for SshKeygen {
    fn default() -> Self {
        SshKeygen {
            program: PathBuf::from("ssh-keygen"),
        }
    }
}

impl SshKeygen {
    /// The arguments it runs its program with to sign with `key`: the
    /// signed part on standard input, the signature on standard output.
    pub fn arguments(&self, key: &Path) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = ["-Y", "sign", "-n", NAMESPACE, "-f"]
            .into_iter()
            .map(OsString::from)
            .collect();
        arguments.push(key.as_os_str().to_owned());
        arguments
    }
}

/// The file a key's public half is read from: `<key>.pub`.
pub fn public_key_path(key: &Path) -> PathBuf {
    let mut path = key.as_os_str().to_owned();
    path.push(".pub");
    PathBuf::from(path)
}

/// Reads an OpenSSH public key file, refused where it cannot be read.
pub fn read_public_key(path: &Path) -> Result<PublicKey, Failure> {
    let text = std::fs::read_to_string(path).map_err(|error| {
        Failure::refused(format!(
            "the public key {} cannot be read: {error}",
            path.display()
        ))
    })?;
    PublicKey::from_openssh(text.trim()).map_err(|error| {
        Failure::refused(format!(
            "{} is not an OpenSSH public key: {error}",
            path.display()
        ))
    })
}

impl Keys for SshKeygen {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        let public_key = read_public_key(&public_key_path(&key.path))?;
        Ok(Box::new(SshKeygenSigner {
            program: self,
            key: key.clone(),
            public_key,
        }))
    }
}

struct SshKeygenSigner<'a> {
    program: &'a SshKeygen,
    key: Key,
    public_key: PublicKey,
}

impl Signer for SshKeygenSigner<'_> {
    fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<String, Failure> {
        use std::io::{Read, Write};
        use std::process::{Command, Stdio};

        let did_not_sign = |words: &str| {
            Failure::not_run(format!(
                "the key's program did not sign: {} {}",
                self.program.program.display(),
                words.trim()
            ))
        };
        let mut command = Command::new(&self.program.program);
        command.args(self.program.arguments(&self.key.path));
        // The passphrase program of Boom's settings: `ssh-keygen` runs it
        // for the passphrase, even where a terminal could ask.
        if let Some(askpass) = &self.key.askpass {
            command
                .env("SSH_ASKPASS", askpass)
                .env("SSH_ASKPASS_REQUIRE", "force");
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| did_not_sign(&format!("could not be run: {error}")))?;
        // The key's own prompt, a touch asked for, reaches the person as
        // the program writes it, and its words are kept for a failure.
        let mut stderr = child.stderr.take().expect("standard error is piped");
        let echo = std::thread::spawn(move || {
            let mut words = Vec::new();
            let mut buffer = [0u8; 1024];
            while let Ok(read) = stderr.read(&mut buffer) {
                if read == 0 {
                    break;
                }
                let _ = std::io::stderr().write_all(&buffer[..read]);
                words.extend_from_slice(&buffer[..read]);
            }
            String::from_utf8_lossy(&words).into_owned()
        });
        let written = child
            .stdin
            .take()
            .expect("standard input is piped")
            .write_all(message);
        let output = child.wait_with_output();
        let words = echo.join().unwrap_or_default();
        let output = output.map_err(|error| did_not_sign(&format!("did not finish: {error}")))?;
        if let Err(error) = written {
            return Err(did_not_sign(&format!(
                "did not read the entry: {error} {words}"
            )));
        }
        if !output.status.success() {
            return Err(did_not_sign(&format!(
                "exited with {}: {words}",
                output.status
            )));
        }
        String::from_utf8(output.stdout)
            .map_err(|_| did_not_sign("wrote a signature that is not text"))
    }
}
