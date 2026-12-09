//! A person's signature: the check that verifies it, of a security key
//! and of a passkey, whose signature is in OpenSSH's form
//! `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`
//! (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use p256::ecdsa::signature::Verifier as _;
use sha2::{Digest as _, Sha256};
use ssh_key::{Algorithm, HashAlg, PublicKey, SshSig};

/// The namespace every person's signature in boom is made in.
pub const NAMESPACE: &str = "boom";

/// The two key types boom registers: security keys, whose signatures
/// carry the authenticator's user-presence flag
/// (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).
pub const TYPES: [&str; 2] = [
    "sk-ssh-ed25519@openssh.com",
    "sk-ecdsa-sha2-nistp256@openssh.com",
];

/// The user-presence bit of a security key signature's flags.
const USER_PRESENT: u8 = 0x01;

/// The attested data bit of a passkey signature's flags, which OpenSSH
/// refuses in a signature.
const ATTESTED_DATA: u8 = 0x40;

/// The extension data bit of a passkey signature's flags, set exactly
/// where the signature carries extensions.
const EXTENSION_DATA: u8 = 0x80;

/// The algorithm of a passkey's signature in OpenSSH's form: an
/// `sk-ecdsa-sha2-nistp256@openssh.com` key's signature made through
/// WebAuthn, which carries the client data that the browser signed.
pub const WEBAUTHN: &str = "webauthn-sk-ecdsa-sha2-nistp256@openssh.com";

/// The form of a person's signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A security key's signature, and every signature that is not a
    /// passkey's, which `ssh-key` reads.
    SecurityKey,
    /// A passkey's signature, in OpenSSH's form [`WEBAUTHN`], which boom
    /// reads in its own code: `ssh-key` 0.6 does not read it.
    Passkey,
}

/// The form of `signature`, an armored SSH signature: a passkey's where
/// the algorithm of the signature that it wraps is [`WEBAUTHN`], a
/// security key's otherwise.
pub fn form(signature: &str) -> Form {
    let algorithm = dearmor(signature).ok().and_then(|blob| {
        let envelope = Envelope::read(&blob, false).ok()?;
        Wire::new(envelope.signature)
            .named("algorithm")
            .ok()
            .map(<[u8]>::to_vec)
    });
    match algorithm {
        Some(algorithm) if algorithm == WEBAUTHN.as_bytes() => Form::Passkey,
        _ => Form::SecurityKey,
    }
}

/// A reader of SSH's wire encoding (RFC 4251): a byte, a `uint32` and a
/// `string`, each refused where the bytes end first.
struct Wire<'a> {
    bytes: &'a [u8],
}

impl<'a> Wire<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Wire { bytes }
    }

    fn take(&mut self, length: usize, what: &str) -> Result<&'a [u8], String> {
        if self.bytes.len() < length {
            return Err(format!("it ends before its {what}"));
        }
        let (taken, rest) = self.bytes.split_at(length);
        self.bytes = rest;
        Ok(taken)
    }

    fn byte(&mut self, what: &str) -> Result<u8, String> {
        Ok(self.take(1, what)?[0])
    }

    fn uint32(&mut self, what: &str) -> Result<u32, String> {
        let bytes = self.take(4, what)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// A `string`, naming `what` it holds where it is refused.
    fn named(&mut self, what: &str) -> Result<&'a [u8], String> {
        let length = self.uint32(what)?;
        let length = usize::try_from(length).map_err(|_| format!("its {what} is too long"))?;
        self.take(length, what)
    }

    /// Refuses bytes after the last field.
    fn end(&self, what: &str) -> Result<(), String> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(format!("it holds bytes after the last field of its {what}"))
        }
    }
}

/// The bytes of an armored SSH signature, as `ssh-keygen -Y sign` writes
/// it (PROTOCOL.sshsig).
fn dearmor(signature: &str) -> Result<Vec<u8>, String> {
    let mut lines = signature.trim().lines().map(str::trim);
    if lines.next() != Some("-----BEGIN SSH SIGNATURE-----") {
        return Err("it does not begin as an SSH signature".to_owned());
    }
    let mut text = String::new();
    let mut ended = false;
    for line in lines {
        if ended {
            return Err("it holds text after its end".to_owned());
        }
        if line == "-----END SSH SIGNATURE-----" {
            ended = true;
        } else {
            text.push_str(line);
        }
    }
    if !ended {
        return Err("it does not end as an SSH signature".to_owned());
    }
    STANDARD
        .decode(text)
        .map_err(|error| format!("it is not base64: {error}"))
}

/// The envelope of an SSH signature (PROTOCOL.sshsig): the key, the
/// namespace, the hash and the signature it wraps.
struct Envelope<'a> {
    public_key: &'a [u8],
    namespace: &'a [u8],
    hash: &'a [u8],
    signature: &'a [u8],
}

impl<'a> Envelope<'a> {
    /// Reads the envelope in `blob`, and holds it whole where `whole`.
    fn read(blob: &'a [u8], whole: bool) -> Result<Self, String> {
        let mut wire = Wire::new(blob);
        if wire.take(6, "preamble")? != b"SSHSIG" {
            return Err("it does not begin with SSHSIG".to_owned());
        }
        let version = wire.uint32("version")?;
        if version != 1 {
            return Err(format!("it is of version {version}, not 1"));
        }
        let envelope = Envelope {
            public_key: wire.named("key")?,
            namespace: wire.named("namespace")?,
            hash: {
                wire.named("reserved field")?;
                wire.named("hash algorithm")?
            },
            signature: wire.named("signature")?,
        };
        if whole {
            wire.end("envelope")?;
        }
        Ok(envelope)
    }
}

/// A passkey's signature in OpenSSH's form (PROTOCOL.u2f): the ECDSA
/// signature, the authenticator's flags and counter, the origin, the
/// client data that the browser signed, and the authenticator's
/// extensions.
struct Passkey<'a> {
    r: &'a [u8],
    s: &'a [u8],
    flags: u8,
    counter: u32,
    origin: &'a [u8],
    client_data: &'a [u8],
    extensions: &'a [u8],
}

impl<'a> Passkey<'a> {
    fn read(signature: &'a [u8]) -> Result<Self, String> {
        let mut wire = Wire::new(signature);
        if wire.named("algorithm")? != WEBAUTHN.as_bytes() {
            return Err(format!("its algorithm is not {WEBAUTHN}"));
        }
        let mut ecdsa = Wire::new(wire.named("ECDSA signature")?);
        let r = ecdsa.named("ECDSA r")?;
        let s = ecdsa.named("ECDSA s")?;
        ecdsa.end("ECDSA signature")?;
        let passkey = Passkey {
            r,
            s,
            flags: wire.byte("flags")?,
            counter: wire.uint32("counter")?,
            origin: wire.named("origin")?,
            client_data: wire.named("client data")?,
            extensions: wire.named("extensions")?,
        };
        wire.end("signature")?;
        if passkey.origin.contains(&0) {
            return Err("its origin holds a NUL".to_owned());
        }
        Ok(passkey)
    }
}

/// An SSH `mpint` of an ECDSA signature as the curve's 32 bytes, refused
/// where it is negative or longer.
fn scalar(mpint: &[u8], what: &str) -> Result<p256::FieldBytes, String> {
    if mpint.first().is_some_and(|byte| byte & 0x80 != 0) {
        return Err(format!("its {what} is negative"));
    }
    let start = mpint
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(mpint.len());
    let digits = &mpint[start..];
    if digits.len() > 32 {
        return Err(format!("its {what} is longer than the curve's"));
    }
    let mut bytes = p256::FieldBytes::default();
    bytes[32 - digits.len()..].copy_from_slice(digits);
    Ok(bytes)
}

/// The bytes that SSH's signature format signs over `signed` in the
/// namespace `boom` with SHA-512 (PROTOCOL.sshsig): `SSHSIG`, the
/// namespace, the reserved field, `sha512` and the SHA-512 of `signed`.
/// They are the challenge of a passkey's signature of `signed`, which
/// [`verify`] holds its client data to.
pub fn signed_data(signed: &[u8]) -> Vec<u8> {
    SshSig::signed_data(NAMESPACE, HashAlg::Sha512, signed)
        .expect("the namespace boom and SHA-512 write the signed data of any bytes")
}

/// Refuses a key of any type but the two security key types, naming its
/// type and the two boom registers.
pub fn check_key_type(key: &PublicKey) -> Result<(), String> {
    match key.algorithm() {
        Algorithm::SkEd25519 | Algorithm::SkEcdsaSha2NistP256 => Ok(()),
        other => Err(format!(
            "a key of type {} signs without showing its person present; boom registers {} and {}",
            other.as_str(),
            TYPES[0],
            TYPES[1]
        )),
    }
}

/// The public key an armored SSH signature names as its signer, where
/// it is one, a security key's or a passkey's.
pub fn signing_key(signature: &str) -> Option<PublicKey> {
    if form(signature) == Form::Passkey {
        let blob = dearmor(signature).ok()?;
        let envelope = Envelope::read(&blob, false).ok()?;
        return PublicKey::from_bytes(envelope.public_key).ok();
    }
    let signature = SshSig::from_pem(signature.trim_end().as_bytes()).ok()?;
    Some(PublicKey::new(signature.public_key().clone(), ""))
}

/// Verifies `signature`, an armored SSH signature, over `signed` by
/// `public_key`: one of the two security key types, in the namespace
/// `boom`, hashed with SHA-512, and its user-presence flag set, of a
/// security key or of a passkey in OpenSSH's form [`WEBAUTHN`]
/// (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).
/// Answers why where it does not.
pub fn verify(public_key: &PublicKey, signed: &[u8], signature: &str) -> Result<(), String> {
    check_key_type(public_key)?;
    if form(signature) == Form::Passkey {
        return verify_passkey(public_key, signed, signature);
    }
    let signature = SshSig::from_pem(signature.trim_end().as_bytes())
        .map_err(|error| format!("its signature is not an SSH signature: {error}"))?;
    if signature.namespace() != NAMESPACE {
        return Err(format!(
            "its signature is in the namespace {}, not {NAMESPACE}",
            signature.namespace()
        ));
    }
    if signature.hash_alg() != HashAlg::Sha512 {
        return Err(format!(
            "its signature hashes with {}, not sha512",
            signature.hash_alg().as_str()
        ));
    }
    if signature.public_key() != public_key.key_data() {
        return Err("its signature is by another key".to_owned());
    }
    public_key
        .verify(NAMESPACE, signed, &signature)
        .map_err(|error| format!("its signature does not verify: {error}"))?;
    let bytes = signature.signature().as_bytes();
    let flags = bytes
        .len()
        .checked_sub(5)
        .map(|at| bytes[at])
        .ok_or("its signature carries no security key flags")?;
    if flags & USER_PRESENT == 0 {
        return Err(
            "the signature does not show its person present: its user-presence flag is unset"
                .to_owned(),
        );
    }
    Ok(())
}

/// Verifies a passkey's signature as OpenSSH's `ssh-keygen -Y verify`
/// does (`ssh-ecdsa-sk.c`): the envelope as a security key's, then the
/// flags, the origin and the client data, whose challenge is the data
/// that SSH's signature format signs, then the ECDSA signature over the
/// application's hash, the flags, the counter, the extensions and the
/// client data's hash, and last the user-presence flag. Each refusal
/// says why, in that order.
fn verify_passkey(public_key: &PublicKey, signed: &[u8], signature: &str) -> Result<(), String> {
    let not_ssh = |why: String| format!("its signature is not an SSH signature: {why}");
    let blob = dearmor(signature).map_err(not_ssh)?;
    let envelope = Envelope::read(&blob, true).map_err(not_ssh)?;
    let passkey = Passkey::read(envelope.signature).map_err(not_ssh)?;
    if envelope.namespace != NAMESPACE.as_bytes() {
        return Err(format!(
            "its signature is in the namespace {}, not {NAMESPACE}",
            String::from_utf8_lossy(envelope.namespace)
        ));
    }
    if envelope.hash != HashAlg::Sha512.as_str().as_bytes() {
        return Err(format!(
            "its signature hashes with {}, not sha512",
            String::from_utf8_lossy(envelope.hash)
        ));
    }
    let registered = public_key
        .to_bytes()
        .map_err(|error| format!("its key cannot be written: {error}"))?;
    if envelope.public_key != registered.as_slice() {
        return Err("its signature is by another key".to_owned());
    }
    if passkey.flags & ATTESTED_DATA != 0 {
        return Err(
            "its passkey's flags say attested data, which a passkey's signature never holds"
                .to_owned(),
        );
    }
    if (passkey.flags & EXTENSION_DATA != 0) == passkey.extensions.is_empty() {
        return Err("its passkey's flags and its extensions disagree".to_owned());
    }
    if passkey.origin.contains(&b'"') {
        return Err("its passkey's origin holds a quote".to_owned());
    }
    let mut expected = br#"{"type":"webauthn.get","challenge":""#.to_vec();
    expected.extend_from_slice(URL_SAFE_NO_PAD.encode(signed_data(signed)).as_bytes());
    expected.extend_from_slice(br#"","origin":""#);
    expected.extend_from_slice(passkey.origin);
    expected.push(b'"');
    if !passkey.client_data.starts_with(&expected) {
        return Err("its passkey's client data does not name webauthn.get, the challenge of its signed part and its origin".to_owned());
    }
    let does_not_verify =
        |why: &dyn std::fmt::Display| format!("its signature does not verify: {why}");
    let key = public_key
        .key_data()
        .sk_ecdsa_p256()
        .ok_or_else(|| does_not_verify(&format!("a passkey's key is of type {}", TYPES[1])))?;
    let verifying_key = p256::ecdsa::VerifyingKey::from_sec1_bytes(key.ec_point().as_bytes())
        .map_err(|error| does_not_verify(&error))?;
    let ecdsa = p256::ecdsa::Signature::from_scalars(
        scalar(passkey.r, "ECDSA r").map_err(|why| does_not_verify(&why))?,
        scalar(passkey.s, "ECDSA s").map_err(|why| does_not_verify(&why))?,
    )
    .map_err(|error| does_not_verify(&error))?;
    // What the authenticator signed: the application's hash, the flags,
    // the counter, the extensions and the client data's hash. p256
    // verifies an `s` above half the curve's order, as OpenSSL does under
    // OpenSSH, so a browser's signature verifies whichever `s` it holds.
    let mut message = Sha256::digest(key.application().as_bytes()).to_vec();
    message.push(passkey.flags);
    message.extend_from_slice(&passkey.counter.to_be_bytes());
    message.extend_from_slice(passkey.extensions);
    message.extend_from_slice(&Sha256::digest(passkey.client_data));
    verifying_key
        .verify(&message, &ecdsa)
        .map_err(|error| does_not_verify(&error))?;
    if passkey.flags & USER_PRESENT == 0 {
        return Err(
            "the signature does not show its person present: its user-presence flag is unset"
                .to_owned(),
        );
    }
    Ok(())
}

/// A public key's fingerprint, `SHA256:<base64>`, as `ssh-keygen -l`
/// gives it, which names a key to a person.
pub fn fingerprint(key: &PublicKey) -> String {
    key.fingerprint(ssh_key::HashAlg::Sha256).to_string()
}

/// A public key as one OpenSSH line, its type and its key, with no
/// comment.
pub fn key_line(key: &PublicKey) -> String {
    PublicKey::new(key.key_data().clone(), "")
        .to_openssh()
        .expect("a public key writes as an OpenSSH line")
}
