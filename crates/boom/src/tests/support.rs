//! The tests' keys: security keys made in software from seeds a test
//! names, signing as an authenticator does with the flags the test
//! chooses, passkeys signing as a browser's passkey does, in OpenSSH's
//! form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, and plain
//! `ssh-ed25519` keys for the refusals.
//! No key is committed; each is made when its test runs
//! (no-credential-in-the-repository).
//! No one test file uses all of it.
#![allow(dead_code)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use base64::Engine as _;
use boom::sign::{Key, Keys, SignError, Signer};
use boom::Failure;
use ed25519_dalek::Signer as _;
use p256::ecdsa::signature::Signer as _;
use sha2::{Digest, Sha256};
use ssh_key::public::{Ed25519PublicKey, KeyData, SkEcdsaSha2NistP256, SkEd25519};
use ssh_key::{Algorithm, HashAlg, LineEnding, PublicKey, Signature, SshSig};

/// The flags of a signature made with its person present.
pub const PRESENT: u8 = 0x01;
/// The flags of a signature made with no one present.
pub const ABSENT: u8 = 0x00;

/// The application a security key made by `ssh-keygen -t ed25519-sk` names.
const APPLICATION: &str = "ssh:";

/// The relying party's id, the application of the tests' passkeys.
pub const RELYING_PARTY: &str = "boom.example";

/// The algorithm of a passkey's signature in OpenSSH's form.
pub const WEBAUTHN: &str = "webauthn-sk-ecdsa-sha2-nistp256@openssh.com";

/// What a key made in software signs as.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Made {
    /// A plain `ssh-ed25519` key.
    Plain,
    /// A security key, `sk-ssh-ed25519@openssh.com`.
    SecurityKey,
    /// A passkey, `sk-ecdsa-sha2-nistp256@openssh.com`, signing in
    /// OpenSSH's webauthn form.
    Passkey,
}

/// Each field that a passkey's signature carries, which a test sets to
/// make any signature of the form. Its default is what a browser's
/// passkey signs: the namespace `boom` and SHA-512, the client data of
/// `webauthn.get` whose challenge is the signed data and whose origin is
/// the relying party's, the person present, the counter 1, no
/// extensions, and the ECDSA signature with its `s` low.
#[derive(Clone, Debug)]
pub struct PasskeyAssertion {
    /// The namespace of the SSH signature.
    pub namespace: String,
    /// The hash of the message in the signed data.
    pub hash: HashAlg,
    /// The client data's type.
    pub kind: String,
    /// The bytes the client data's challenge encodes, the signed data
    /// where `None`.
    pub challenge: Option<Vec<u8>>,
    /// The origin, in the signature and in the client data.
    pub origin: String,
    /// The authenticator's flags.
    pub flags: u8,
    /// The signature counter.
    pub counter: u32,
    /// The authenticator's extensions, CBOR that boom never reads.
    pub extensions: Vec<u8>,
    /// Whether the ECDSA signature's `s` is the high one of the two.
    pub high_s: bool,
    /// Bytes written after the signature's last field.
    pub trailing: Vec<u8>,
}

impl Default for PasskeyAssertion {
    fn default() -> Self {
        PasskeyAssertion {
            namespace: boom::sign::NAMESPACE.to_owned(),
            hash: HashAlg::Sha512,
            kind: "webauthn.get".to_owned(),
            challenge: None,
            origin: format!("https://{RELYING_PARTY}"),
            flags: PRESENT,
            counter: 1,
            extensions: Vec::new(),
            high_s: false,
            trailing: Vec::new(),
        }
    }
}

/// Appends `bytes` to `out` as an SSH string: its length, then itself.
fn put_string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&u32::try_from(bytes.len()).unwrap().to_be_bytes());
    out.extend_from_slice(bytes);
}

/// Appends a scalar's 32 big-endian bytes to `out` as an SSH mpint.
fn put_mpint(out: &mut Vec<u8>, scalar: &[u8]) {
    let start = scalar
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(scalar.len());
    let mut bytes = Vec::new();
    if scalar.get(start).is_some_and(|byte| byte & 0x80 != 0) {
        bytes.push(0);
    }
    bytes.extend_from_slice(&scalar[start..]);
    put_string(out, &bytes);
}

/// An SSH signature's blob armored as `ssh-keygen -Y sign` writes it.
fn armor(blob: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(blob);
    let mut text = String::from("-----BEGIN SSH SIGNATURE-----\n");
    for line in encoded.as_bytes().chunks(70) {
        text.push_str(std::str::from_utf8(line).unwrap());
        text.push('\n');
    }
    text.push_str("-----END SSH SIGNATURE-----\n");
    text
}

#[derive(Clone)]
struct SoftKey {
    secret: [u8; 32],
    made: Made,
    flags: u8,
}

impl SoftKey {
    fn signing_key(&self) -> ed25519_dalek::SigningKey {
        ed25519_dalek::SigningKey::from_bytes(&self.secret)
    }

    /// A passkey's private key: its seed's 32 bytes as a scalar, below
    /// the curve's order for every seed but `0xff`.
    fn passkey_key(&self) -> p256::ecdsa::SigningKey {
        p256::ecdsa::SigningKey::from_bytes(&self.secret.into()).unwrap()
    }

    fn public_key(&self) -> PublicKey {
        let data = match self.made {
            Made::Plain => KeyData::Ed25519(Ed25519PublicKey(
                self.signing_key().verifying_key().to_bytes(),
            )),
            Made::SecurityKey => KeyData::SkEd25519(SkEd25519::new(
                Ed25519PublicKey(self.signing_key().verifying_key().to_bytes()),
                APPLICATION,
            )),
            Made::Passkey => KeyData::SkEcdsaSha2NistP256(SkEcdsaSha2NistP256::new(
                self.passkey_key().verifying_key().to_encoded_point(false),
                RELYING_PARTY,
            )),
        };
        PublicKey::new(data, "")
    }

    fn sign(&self, namespace: &str, message: &[u8]) -> String {
        if self.made == Made::Passkey {
            let assertion = PasskeyAssertion {
                namespace: namespace.to_owned(),
                flags: self.flags,
                ..PasskeyAssertion::default()
            };
            return self.sign_as_passkey(&assertion, message);
        }
        let signed_data = SshSig::signed_data(namespace, HashAlg::Sha512, message).unwrap();
        let signature = if self.made == Made::SecurityKey {
            // What an authenticator signs: the application's hash, the
            // flags, the counter and the message's hash.
            let counter: u32 = 1;
            let mut data = Vec::new();
            data.extend_from_slice(&Sha256::digest(APPLICATION.as_bytes()));
            data.push(self.flags);
            data.extend_from_slice(&counter.to_be_bytes());
            data.extend_from_slice(&Sha256::digest(&signed_data));
            let mut raw = self.signing_key().sign(&data).to_bytes().to_vec();
            raw.push(self.flags);
            raw.extend_from_slice(&counter.to_be_bytes());
            Signature::new(Algorithm::SkEd25519, raw).unwrap()
        } else {
            let raw = self.signing_key().sign(&signed_data).to_bytes().to_vec();
            Signature::new(Algorithm::Ed25519, raw).unwrap()
        };
        SshSig::new(
            self.public_key().key_data().clone(),
            namespace,
            HashAlg::Sha512,
            signature,
        )
        .unwrap()
        .to_pem(LineEnding::LF)
        .unwrap()
    }

    /// The armored SSH signature of `message` that a browser's passkey
    /// makes with `assertion`'s fields, in OpenSSH's webauthn form
    /// (PROTOCOL.sshsig, PROTOCOL.u2f).
    fn sign_as_passkey(&self, assertion: &PasskeyAssertion, message: &[u8]) -> String {
        let signed_data =
            SshSig::signed_data(&assertion.namespace, assertion.hash, message).unwrap();
        let challenge = assertion.challenge.as_deref().unwrap_or(&signed_data);
        let client_data = format!(
            r#"{{"type":"{}","challenge":"{}","origin":"{}","crossOrigin":false}}"#,
            assertion.kind,
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(challenge),
            assertion.origin
        );
        // What the authenticator signs: the application's hash, the
        // flags, the counter, the extensions and the client data's hash.
        let mut data = Vec::new();
        data.extend_from_slice(&Sha256::digest(RELYING_PARTY.as_bytes()));
        data.push(assertion.flags);
        data.extend_from_slice(&assertion.counter.to_be_bytes());
        data.extend_from_slice(&assertion.extensions);
        data.extend_from_slice(&Sha256::digest(client_data.as_bytes()));
        let signature: p256::ecdsa::Signature = self.passkey_key().sign(&data);
        let low = signature.normalize_s().unwrap_or(signature);
        let (r, s) = low.split_scalars();
        let s = if assertion.high_s { -s } else { s };
        let mut ecdsa = Vec::new();
        put_mpint(&mut ecdsa, &p256::FieldBytes::from(r));
        put_mpint(&mut ecdsa, &p256::FieldBytes::from(s));

        let mut inner = Vec::new();
        put_string(&mut inner, WEBAUTHN.as_bytes());
        put_string(&mut inner, &ecdsa);
        inner.push(assertion.flags);
        inner.extend_from_slice(&assertion.counter.to_be_bytes());
        put_string(&mut inner, assertion.origin.as_bytes());
        put_string(&mut inner, client_data.as_bytes());
        put_string(&mut inner, &assertion.extensions);
        inner.extend_from_slice(&assertion.trailing);

        let mut blob = b"SSHSIG".to_vec();
        blob.extend_from_slice(&1u32.to_be_bytes());
        put_string(&mut blob, &self.public_key().to_bytes().unwrap());
        put_string(&mut blob, assertion.namespace.as_bytes());
        put_string(&mut blob, b"");
        put_string(&mut blob, assertion.hash.as_str().as_bytes());
        put_string(&mut blob, &inner);
        armor(&blob)
    }
}

/// Keys made in software, each at a path in a test's folder with its
/// public half beside it, `<path>.pub`, counting the signatures they
/// make. A page signs on threads of its own, so the keys are shared
/// between threads; a clone holds what they hold then, and counts its
/// signatures in the same count, so a test sees each one that a page made.
pub struct SoftKeys {
    dir: PathBuf,
    keys: Mutex<HashMap<PathBuf, SoftKey>>,
    signatures: Arc<AtomicUsize>,
    told: Mutex<String>,
    asked: Mutex<Vec<Key>>,
}

impl Clone for SoftKeys {
    fn clone(&self) -> Self {
        SoftKeys {
            dir: self.dir.clone(),
            keys: Mutex::new(locked(&self.keys).clone()),
            signatures: Arc::clone(&self.signatures),
            told: Mutex::new(self.told()),
            asked: Mutex::new(self.asked()),
        }
    }
}

/// What `mutex` holds, where a thread that held it panicked too.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl SoftKeys {
    /// Keys whose files are in `dir`.
    pub fn new(dir: &Path) -> Self {
        SoftKeys {
            dir: dir.to_owned(),
            keys: Mutex::new(HashMap::new()),
            signatures: Arc::new(AtomicUsize::new(0)),
            told: Mutex::new(String::new()),
            asked: Mutex::new(Vec::new()),
        }
    }

    /// Each key a command asked for a signer, in order.
    pub fn asked(&self) -> Vec<Key> {
        locked(&self.asked).clone()
    }

    /// What a signer told the person before its key signed, each time.
    pub fn told(&self) -> String {
        locked(&self.told).clone()
    }

    /// How many signatures the keys have made.
    pub fn signatures(&self) -> usize {
        self.signatures.load(Ordering::SeqCst)
    }

    fn counted(&self) {
        self.signatures.fetch_add(1, Ordering::SeqCst);
    }

    fn make(&self, name: &str, seed: u8, made: Made) -> PathBuf {
        let key = SoftKey {
            secret: [seed; 32],
            made,
            flags: PRESENT,
        };
        let path = self.dir.join(name);
        key.public_key()
            .write_openssh_file(&boom::sign::public_key_path(&path))
            .unwrap();
        locked(&self.keys).insert(path.clone(), key);
        path
    }

    /// A security key, `sk-ssh-ed25519@openssh.com`, from `seed`,
    /// signing with its person present until a test sets its flags.
    pub fn security_key(&self, name: &str, seed: u8) -> PathBuf {
        self.make(name, seed, Made::SecurityKey)
    }

    /// A passkey from `seed`, below `0xff`: its public key is an
    /// `sk-ecdsa-sha2-nistp256@openssh.com` key whose application is the
    /// relying party's id, `boom.example`, and it signs as a browser's
    /// passkey does, with its person present until a test sets its
    /// flags.
    pub fn passkey(&self, name: &str, seed: u8) -> PathBuf {
        self.make(name, seed, Made::Passkey)
    }

    /// A plain key, `ssh-ed25519`, from `seed`.
    pub fn plain_key(&self, name: &str, seed: u8) -> PathBuf {
        self.make(name, seed, Made::Plain)
    }

    /// Sets the flags the key at `key` signs with: a security key's, or a
    /// passkey's.
    pub fn set_flags(&self, key: &Path, flags: u8) {
        locked(&self.keys).get_mut(key).unwrap().flags = flags;
    }

    /// Writes the secret of the security key at `key` beside it, as
    /// `<key>.seed`, its 32 bytes in hexadecimal: for a program that
    /// signs with it in the place of `ssh-keygen`, as the browser's test of
    /// the page's forms runs (crates/boom/tests/browser/key.mjs).
    pub fn write_seed(&self, key: &Path) {
        let secret = locked(&self.keys)[key].secret;
        let hex: String = secret.iter().map(|byte| format!("{byte:02x}")).collect();
        let mut seed = key.as_os_str().to_owned();
        seed.push(".seed");
        std::fs::write(seed, hex).unwrap();
    }

    /// The public key of the key at `key`.
    pub fn public_key(&self, key: &Path) -> PublicKey {
        locked(&self.keys)[key].public_key()
    }

    /// The public key file beside `key`.
    pub fn public_key_file(&self, key: &Path) -> PathBuf {
        boom::sign::public_key_path(key)
    }

    /// Signs `message` with the key at `key` in `namespace`.
    pub fn sign_with(&self, key: &Path, namespace: &str, message: &[u8]) -> String {
        self.counted();
        locked(&self.keys)[key].sign(namespace, message)
    }

    /// The signature of `message` that the passkey at `key` makes with
    /// each field of `assertion`.
    pub fn sign_as_passkey(
        &self,
        key: &Path,
        assertion: &PasskeyAssertion,
        message: &[u8],
    ) -> String {
        self.counted();
        let soft = &locked(&self.keys)[key];
        assert!(
            soft.made == Made::Passkey,
            "{} is not a passkey",
            key.display()
        );
        soft.sign_as_passkey(assertion, message)
    }
}

struct SoftSigner<'a> {
    key: SoftKey,
    public_key: PublicKey,
    keys: &'a SoftKeys,
}

impl Signer for SoftSigner<'_> {
    fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    fn sign(&self, namespace: &str, message: &[u8]) -> Result<String, SignError> {
        self.keys.counted();
        Ok(self.key.sign(namespace, message))
    }

    fn tell(&self, words: &str) {
        locked(&self.keys.told).push_str(words);
    }
}

impl Keys for SoftKeys {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        locked(&self.asked).push(key.clone());
        let soft = locked(&self.keys).get(&key.path).cloned().ok_or_else(|| {
            Failure::refused(format!(
                "the public key {}.pub cannot be read",
                key.path.display()
            ))
        })?;
        Ok(Box::new(SoftSigner {
            public_key: soft.public_key(),
            key: soft,
            keys: self,
        }))
    }
}

/// A test's own folder: its keys, its store, and the environment its
/// commands run in, `XDG_DATA_HOME` and `HOME` inside it.
pub struct Place {
    /// The folder, removed when the test ends.
    pub dir: tempfile::TempDir,
    /// The test's keys, in `<dir>/keys`.
    pub keys: SoftKeys,
    /// The environment commands run in.
    pub env: boom::cli::Env,
    /// The folder of boom's stores, `<dir>/boom`, which `--store` names:
    /// the drive's store is `stores/boom_local/` of it.
    pub store: PathBuf,
}

impl Place {
    /// A new folder with no store in it.
    pub fn new() -> Place {
        let dir = tempfile::tempdir().unwrap();
        let keys_dir = dir.path().join("keys");
        std::fs::create_dir(&keys_dir).unwrap();
        let env = boom::cli::Env {
            xdg_data_home: Some(dir.path().join("data")),
            xdg_config_home: Some(dir.path().join("config")),
            xdg_state_home: Some(dir.path().join("state")),
            home: Some(dir.path().join("home")),
            cwd: Some(dir.path().to_owned()),
            boom_repository: None,
            boom_drive: None,
            boom_correlation: None,
            start_host: boom::store::Starter::default(),
            store_wait: boom::store::Wait::default(),
            push_wait: boom::store::PushWait::default(),
            arrival_wait: boom::store::ArrivalWait::default(),
            store_speaks: boom::store::Speaks::default(),
            clock: boom::cli::Clock::Fixed(1_763_424_000),
            wait_poll: boom::cli::WAIT_POLL,
            identity: boom::host::Identity::own(),
        };
        let store = dir.path().join("boom");
        Place {
            keys: SoftKeys::new(&keys_dir),
            env,
            store,
            dir,
        }
    }

    /// Sets the clock commands read.
    pub fn at(&mut self, at: u64) {
        self.env.clock = boom::cli::Clock::Fixed(at);
    }

    /// A security key, its path as an argument.
    pub fn key(&self, name: &str, seed: u8) -> String {
        path_arg(&self.keys.security_key(name, seed))
    }

    /// The store's path as an argument.
    pub fn store_arg(&self) -> String {
        path_arg(&self.store)
    }

    /// Runs `args` with no `--store`, signing with the test's keys.
    pub fn run_bare(&self, args: &[&str]) -> boom::cli::Outcome {
        boom::cli::run(args.iter().copied(), &self.keys, &self.env)
    }

    /// Runs `args` on the place's store with `keys`.
    pub fn run_with(&self, keys: &dyn Keys, args: &[&str]) -> boom::cli::Outcome {
        let store = self.store_arg();
        let mut all: Vec<&str> = args.to_vec();
        all.extend(["--store", &store]);
        boom::cli::run_with_input(all, keys, &self.env, &mut std::io::empty())
    }

    /// Runs `args` on the place's store, signing with the test's keys.
    pub fn run(&self, args: &[&str]) -> boom::cli::Outcome {
        self.run_with(&self.keys, args)
    }

    /// The environment of the place with `BOOM_CORRELATION` holding `id`, as
    /// a launcher hands it over.
    pub fn env_under(&self, id: &str) -> boom::cli::Env {
        boom::cli::Env {
            boom_correlation: Some(id.into()),
            ..self.env.clone()
        }
    }

    /// Runs `args` on the place's store with `BOOM_CORRELATION` holding
    /// `id`.
    pub fn run_under(&self, id: &str, args: &[&str]) -> boom::cli::Outcome {
        let store = self.store_arg();
        let mut all: Vec<&str> = args.to_vec();
        all.extend(["--store", &store]);
        boom::cli::run_with_input(all, &self.keys, &self.env_under(id), &mut std::io::empty())
    }

    /// The answer of `args` with `--json` and with `BOOM_CORRELATION`
    /// holding `id`.
    pub fn json_under(&self, id: &str, args: &[&str]) -> serde_json::Value {
        let mut all: Vec<&str> = args.to_vec();
        all.push("--json");
        let outcome = self.run_under(id, &all);
        assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
        serde_json::from_str(&outcome.stdout).unwrap()
    }

    /// Runs `args` with `--json`, asserting it answers, and gives its
    /// answer.
    pub fn json(&self, args: &[&str]) -> serde_json::Value {
        let mut all: Vec<&str> = args.to_vec();
        all.push("--json");
        let outcome = self.run(&all);
        assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
        serde_json::from_str(&outcome.stdout).unwrap()
    }

    /// Makes the store with `ada` its first owner, giving ada's key.
    pub fn made(&self) -> String {
        let ada = self.key("ada", 1);
        let outcome = self.run(&["init", "--person", "ada", "--key", &ada]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        ada
    }

    /// Registers `name` with a new security key, signed by `owner`'s
    /// key, giving the new key.
    pub fn registered(&self, owner: &str, name: &str, seed: u8) -> String {
        let key = self.key(name, seed);
        let public = format!("{key}.pub");
        let outcome = self.run(&["register", name, &public, "--key", owner]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        key
    }

    /// A passkey, its path as an argument.
    pub fn passkey(&self, name: &str, seed: u8) -> String {
        path_arg(&self.keys.passkey(name, seed))
    }

    /// Registers `name` with a new passkey's key, signed by `owner`'s
    /// key, giving the passkey.
    pub fn registered_passkey(&self, owner: &str, name: &str, seed: u8) -> String {
        let key = self.passkey(name, seed);
        let public = format!("{key}.pub");
        let outcome = self.run(&["register", name, &public, "--key", owner]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        key
    }

    /// An agent's proposal of a first version of an invariant, giving
    /// its version.
    pub fn proposed(&self, name: &str, statement: &str) -> String {
        let answer = self.json(&[
            "propose",
            "invariant",
            name,
            statement,
            "--provenance",
            "run-1",
        ]);
        answer["version"].as_str().unwrap().to_owned()
    }

    /// The log's entries, as `boom log --json` gives them.
    pub fn log(&self) -> Vec<serde_json::Value> {
        self.json(&["log"])["entries"].as_array().unwrap().clone()
    }

    /// The claim `name`, as `boom show --json` gives it.
    pub fn show(&self, target: &str) -> serde_json::Value {
        self.json(&["show", target])
    }

    /// The newest version of the claim `name` that an entry proposed, as
    /// the entry holds it.
    pub fn last_proposal(&self, name: &str) -> boom::claim::Proposal {
        self.log()
            .iter()
            .rev()
            .filter_map(|entry| boom::entry::Entry::parse(entry["signed"].as_str().unwrap()).ok())
            .find_map(|entry| match entry.act {
                boom::entry::Act::Proposed { claim, .. } if claim.name == name => Some(*claim),
                _ => None,
            })
            .unwrap()
    }

    /// Where the store of the drive `local` is.
    pub fn location(&self) -> boom::store::Location {
        boom::store::Location {
            speaks: self.env.store_speaks,
            identity: self.env.identity.clone(),
            ..boom::store::Location::new(&self.store, boom::store::LOCAL)
        }
    }

    /// The folder of the store of the drive `local`.
    pub fn store_folder(&self) -> PathBuf {
        self.location().store()
    }

    /// A connection of the test's own to the store's tables, its state
    /// database, as another program opens it while no one holds the
    /// store.
    pub fn sqlite(&self) -> boom::db::Sqlite {
        let state = std::fs::read_dir(self.store_folder())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                name.starts_with("state") && name.ends_with(".db")
            })
            .expect("the store's state database");
        boom::db::Sqlite(rusqlite::Connection::open(state).unwrap())
    }

    /// The store's state database and the files SQLite keeps beside it.
    pub fn state_files(&self) -> Vec<PathBuf> {
        std::fs::read_dir(self.store_folder())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                name.starts_with("state") && name.contains(".db")
            })
            .collect()
    }

    /// The file name of the store's tables, `state<hash>.db`, whose hash
    /// is the fingerprint of the tables of this build, weir's table
    /// `build` among them (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
    pub fn tables_file(&self) -> String {
        self.state_files()
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .find(|name| name.ends_with(".db"))
            .expect("the store's state database")
    }

    /// Makes the store's tables of another shape, as a boom whose tables
    /// had another shape made them: its state database under the name of
    /// another shape, which the next opening of the store leaves, building
    /// its tables again from the whole log.
    pub fn older_form(&self) {
        for path in self.state_files() {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let rest = name.trim_start_matches("state");
            let suffix = &rest[rest.find(".db").unwrap()..];
            std::fs::rename(&path, path.with_file_name(format!("state0{suffix}"))).unwrap();
        }
    }

    /// Deletes the store's tables: its state database, which the next
    /// opening of the store builds again from the whole log.
    pub fn tables_deleted(&self) {
        for path in self.state_files() {
            std::fs::remove_file(path).unwrap();
        }
    }

    /// A connection of the test's own to the store's event log, as
    /// another program opens it while no one holds the store.
    pub fn eventlog(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.store_folder().join("eventlog.db")).unwrap()
    }

    /// The name of each event of the store's log, in order.
    pub fn event_names(&self) -> Vec<String> {
        let conn = self.eventlog();
        let mut statement = conn
            .prepare("SELECT name FROM eventlog ORDER BY seqNumGlobal")
            .unwrap();
        statement
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// Replaces `from` with `to` in the arguments of the event numbered
    /// `seq` in the store's event log, as another program does while no
    /// one holds the store.
    pub fn alter_event(&self, seq: i64, from: &str, to: &str) {
        let changed = self
            .eventlog()
            .execute(
                "UPDATE eventlog SET argsJson = replace(argsJson, ?1, ?2) WHERE seqNumGlobal = ?3",
                rusqlite::params![from, to, seq],
            )
            .unwrap();
        assert_eq!(changed, 1);
    }

    /// The store, opened alone by the test, as another program opens it.
    pub fn opened(&self) -> boom::store::Store {
        boom::store::Store::create_or_open(&self.location()).unwrap()
    }

    /// Commits `events` to the store as another program would, judged by
    /// the store's materializers alone.
    pub fn commit_by_hand(&self, events: &[boom::entry::Event]) {
        self.opened().commit_events(events).unwrap();
    }

    /// Commits `events` to the store as the sync brings them from another
    /// copy, whose files this machine need not keep, judged by the
    /// store's materializers alone.
    pub fn synced_by_hand(&self, events: &[boom::entry::Event]) {
        self.opened()
            .commit_inputs(
                events
                    .iter()
                    .map(|event| event.input(boom::checkers::own()).unwrap())
                    .collect(),
            )
            .unwrap();
    }

    /// Brings `events`, each its name and its arguments, into the store as
    /// the sync brings another copy's, though boom does not read each: the
    /// store opened by the test, offering each name.
    pub fn brought(&self, events: &[(&str, serde_json::Value)]) {
        self.committed_as(
            BROUGHT,
            events
                .iter()
                .map(|(name, args)| livestore_schema::EventInput::raw(*name, args.clone()))
                .collect(),
        );
    }

    /// Brings the event `event`, `v6.IntentAnswered` or `v99.Example`,
    /// which boom does not read and which stops the tables, and then an
    /// agent's proposal of `after-the-stop`.
    pub fn stopped_by(&self, event: &str) {
        self.brought(&[(event, unread_args()), proposal_after_the_stop()]);
    }

    /// Brings an agent's proposal of `of-a-later-rule-set` under the rule
    /// set `rules`, one that boom does not know and which stops the tables,
    /// and then an agent's proposal of `after-the-stop`.
    pub fn stopped_by_rule_set(&self, rules: u32) {
        self.brought(&[
            proposal_of("of-a-later-rule-set", rules),
            proposal_after_the_stop(),
        ]);
    }

    /// Commits `inputs` as they are, whatever they hold, as an older boom
    /// committed them, whose weir checked no event of a commit: the store
    /// opened by the test with a check that takes every event.
    pub fn committed_unchecked(&self, inputs: Vec<livestore_schema::EventInput>) {
        self.committed_as(UNCHECKED, inputs);
    }

    /// Commits `inputs` to the store opened by the test as `spoken`, whose
    /// schema has each name of it that boom does not read as an event with
    /// no materializer, as LiveStore takes such an event from the sync.
    fn committed_as(
        &self,
        spoken: weir_resident::check::Spoken,
        inputs: Vec<livestore_schema::EventInput>,
    ) {
        let location = self.location();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let tasks = tokio_util::task::TaskTracker::new();
        let stop = tokio_util::sync::CancellationToken::new();
        runtime.block_on(async {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
            let open = loop {
                let opening = taking(&location, spoken);
                match weir_resident::store::open(opening, &tasks, stop.child_token()).await {
                    Ok(open) => break open,
                    // A command of the test's holds the store as it reads.
                    Err(weir_resident::store::OpenError::Held(_))
                        if std::time::Instant::now() < until =>
                    {
                        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                    }
                    Err(error) => panic!("{error}"),
                }
            };
            open.commit(inputs).await.unwrap();
            open.shut().await.unwrap();
        });
        stop.cancel();
        tasks.close();
        runtime.block_on(tasks.wait());
    }

    /// The files that this machine keeps beside the store of the drive
    /// `local`.
    pub fn files(&self) -> boom::files::Files {
        boom::files::Files::at(&self.store_folder())
    }

    /// The store of the drive `local`, held by a raw opening of weir that
    /// answers no read, until it is dropped.
    pub fn held_raw(&self) -> RawHold {
        let location = self.location();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let tasks = tokio_util::task::TaskTracker::new();
        let stop = tokio_util::sync::CancellationToken::new();
        let opening = boom::store::opening(&location.folder, &location.drive, location.speaks.0);
        let open = runtime
            .block_on(weir_resident::store::open(
                opening,
                &tasks,
                stop.child_token(),
            ))
            .unwrap();
        RawHold {
            runtime,
            tasks,
            stop,
            open: Some(open),
        }
    }
}

/// The wait for a store that another process holds, in the tests that
/// hold it.
pub const SHORT_WAIT: boom::store::Wait = boom::store::Wait(std::time::Duration::from_millis(300));

/// The store of the place's drive, held by `open` on a thread of the
/// test, as another command holds it, until the test lets it go.
pub struct Holding {
    done: Option<std::sync::mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Holding {
    /// Holds the place's store with `open`, and returns once it holds it.
    pub fn with<T: 'static>(
        place: &Place,
        open: impl FnOnce(&boom::store::Location) -> T + Send + 'static,
    ) -> Holding {
        let (held_tx, held_rx) = std::sync::mpsc::channel();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
        let location = place.location();
        let thread = std::thread::spawn(move || {
            let held = open(&location);
            held_tx.send(()).unwrap();
            let _ = done_rx.recv();
            drop(held);
        });
        held_rx.recv().unwrap();
        Holding {
            done: Some(done_tx),
            thread: Some(thread),
        }
    }

    /// Lets the store go, and returns once it is free.
    pub fn release(mut self) {
        self.let_go();
    }

    fn let_go(&mut self) {
        if let Some(done) = self.done.take() {
            let _ = done.send(());
        }
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
    }
}

impl Drop for Holding {
    fn drop(&mut self) {
        self.let_go();
    }
}

/// A store held by a raw opening of weir, which serves no `reads.sock`:
/// as LiveStore holds a store while it opens it, or a command of another
/// boom. It lets the store go when it is dropped.
pub struct RawHold {
    runtime: tokio::runtime::Runtime,
    tasks: tokio_util::task::TaskTracker,
    stop: tokio_util::sync::CancellationToken,
    open: Option<weir_resident::store::OpenStore>,
}

impl Drop for RawHold {
    fn drop(&mut self) {
        if let Some(open) = self.open.take() {
            let _ = self.runtime.block_on(open.shut());
        }
        self.stop.cancel();
        self.tasks.close();
        self.runtime.block_on(self.tasks.wait());
    }
}

/// The generated names of version 1, which start [`boom::events::NAMES`].
const NAMES_OF_VERSION_1: &[&str] = {
    let names = boom::events::NAMES;
    let mut count = 0;
    while count < names.len() && matches!(names[count].as_bytes(), [b'v', b'1', b'.', ..]) {
        count += 1;
    }
    names.split_at(count).0
};

/// boom's store offering the events of version 1 alone, as a store that
/// the cloud speaks only at version 1 opens.
pub const SPEAKS_1: boom::store::Speaks = boom::store::Speaks(weir_resident::check::Spoken {
    names: NAMES_OF_VERSION_1,
    checker: boom::events::checker,
    makers: &[],
});

/// The checker of an event `v1.Any` whose schema takes every value, for the
/// event `name`.
fn takes_everything(_name: &str) -> Result<weir_instance::Checker, weir_instance::Refused> {
    weir_instance::checker(
        &[weir_instance::Version {
            number: 1,
            files: &[("Any", "{}")],
            shared: None,
        }],
        "v1.Any",
    )
}

/// boom's store as an older boom's weir spoke it, which checked no event
/// of a commit.
const UNCHECKED: weir_resident::check::Spoken = weir_resident::check::Spoken {
    names: NAMES_OF_VERSION_1,
    checker: takes_everything,
    makers: &[],
};

/// The opening of the store at `location` as `spoken`, by this build of
/// boom, that also takes each event of `spoken` that boom does not read.
fn taking(
    location: &boom::store::Location,
    spoken: weir_resident::check::Spoken,
) -> weir_resident::store::Opening {
    let mut schema = boom::ledger::schema();
    for name in spoken.names {
        if boom::entry::class_of(name) != boom::entry::Class::Read {
            schema = schema.event_without_materializer(&livestore_schema::EventDef::<
                serde_json::Value,
            >::synced(name));
        }
    }
    let mut opening = weir_resident::store::Opening::new(
        &weir_resident::store::Folders {
            data: location.folder.clone(),
            state: location.folder.clone(),
        },
        boom::store::STORE,
        &location.drive,
        schema,
        spoken,
        weir_resident::store::Build::new(boom::version::tree(), boom::version::build()),
    );
    opening.fields = boom::ledger::fields();
    opening
}

/// Each event of the pinned set, and `v99.Example`, which no set holds.
const NAMES_OF_A_NEWER_BOOM: &[&str] = &{
    let mut names = ["v99.Example"; boom::events::NAMES.len() + 1];
    let mut at = 0;
    while at < boom::events::NAMES.len() {
        names[at] = boom::events::NAMES[at];
        at += 1;
    }
    names
};

/// boom's store as a newer boom offers it, whose sync brings events that
/// this boom does not read.
const BROUGHT: weir_resident::check::Spoken = weir_resident::check::Spoken {
    names: NAMES_OF_A_NEWER_BOOM,
    checker: takes_everything,
    makers: &[],
};

/// The arguments of an event that boom does not read: ada's answer `yes`
/// to a version of an intent, in the words of version 6 of the store.
pub fn unread_args() -> serde_json::Value {
    let signed = serde_json::json!({
        "format": "boom-entry/1",
        "act": "intent_answered",
        "at": 1_763_424_060,
        "rules": boom::judge::RULES,
        "actor": {"person": "ada"},
        "read_up_to": {"number": 1, "head": "ab".repeat(32)},
        "signers_last_act": null,
        "name": "checkout-in-under-a-minute",
        "version": "0123456789ab",
        "answer": "yes",
    });
    serde_json::json!({
        "signed": signed.to_string(),
        "signature": null,
        "blobs": [],
        "files": [],
    })
}

/// An agent's proposal of `after-the-stop`, as the sync brings it.
pub fn proposal_after_the_stop() -> (&'static str, serde_json::Value) {
    proposal_of("after-the-stop", boom::judge::RULES)
}

/// An agent's proposal of the invariant `name` under the rule set `rules`,
/// as the sync brings it.
pub fn proposal_of(name: &str, rules: u32) -> (&'static str, serde_json::Value) {
    let entry = boom::entry::Entry {
        at: 1_763_424_120,
        rules,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-9".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(boom::claim::Proposal::new(
                boom::claim::Kind::Invariant,
                name,
                "A refund never exceeds the payment.",
                Vec::new(),
                None,
                None,
                None,
            )),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    (
        "v1.Proposed",
        boom::entry::Event::of(&entry.signed_part(), None, &[]).args(),
    )
}

/// Copies the folder `from`, each file and folder in it, to `to`.
pub fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            copy_folder(&path, &to.join(entry.file_name()));
        } else {
            std::fs::copy(&path, to.join(entry.file_name())).unwrap();
        }
    }
}

/// A path as an argument.
pub fn path_arg(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

impl Place {
    /// Runs `args`, asserting it refuses saying `words` and appends
    /// nothing.
    pub fn refused(&self, args: &[&str], words: &str) -> boom::cli::Outcome {
        let before = self.log();
        let outcome = self.run(args);
        assert_eq!(outcome.code, 2, "{args:?}: {outcome:?}");
        assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
        assert_eq!(self.log(), before, "{args:?} appended");
        outcome
    }

    /// The acts of the log's entries, in order.
    pub fn acts(&self) -> Vec<String> {
        self.log()
            .iter()
            .map(|entry| entry["act"].as_str().unwrap().to_owned())
            .collect()
    }
}

/// The scenario the tests' proposals give.
pub const SCENARIO: &str = "Given an amount, then it names its currency.";

impl Place {
    /// Writes `text` to a file in the place, giving its path.
    pub fn file(&self, name: &str, text: &str) -> String {
        let path = self.dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path_arg(&path)
    }

    /// An agent's proposal of a first version of `name` with the body
    /// in `body`, giving its answer.
    pub fn proposed_with_body(&self, name: &str, statement: &str, body: &str) -> serde_json::Value {
        self.json(&[
            "propose",
            "invariant",
            name,
            statement,
            "--body",
            body,
            "--provenance",
            "run-1",
        ])
    }
}

/// The parts of a decision after its context, for a body whose context a
/// test writes.
macro_rules! after_context {
    () => {
        "\n## Options\n\n1. This way.\n   - Good: every part knows it.\n2. Another way.\n   - Bad: no part knows it.\n\n## Outcome\n\nChosen option: 1, because every part knows it.\n\n## Consequences\n\nEvery part follows it.\n"
    };
}
#[allow(unused_imports)]
pub(crate) use after_context;

/// A decision's body: its context, options, outcome and consequences.
pub const DECISION: &str = concat!("## Context\n\nThe shop needs one way.\n", after_context!());

/// The body of a decision whose context is `context`, a heading with what
/// stands under it.
pub fn decision_of(context: &str) -> String {
    format!("{context}{}", after_context!())
}

impl Place {
    /// A file holding a decision's body, its path as an argument.
    pub fn decision_body(&self) -> String {
        self.file("decision.md", DECISION)
    }
}

/// A body of a few lines, with a character past ASCII.
pub const BODY: &str =
    "Breaks the rule:\n- an amount that is a number alone,\n  with no currency: 40.00\n\nDoes not break it:\n- 40.00 €\n";

impl Place {
    /// An agent's proposal of `statement` amending `base`, giving its
    /// version.
    pub fn amended(&self, name: &str, statement: &str, base: &str) -> String {
        let answer = self.json(&[
            "propose",
            "invariant",
            name,
            statement,
            "--amends",
            base,
            "--provenance",
            "run-2",
        ]);
        assert_eq!(answer["base"], base);
        answer["version"].as_str().unwrap().to_owned()
    }

    /// Accepts `name@version` with `key`, asserting it answers.
    pub fn accepted(&self, name: &str, version: &str, key: &str) -> serde_json::Value {
        self.json(&["accept", &format!("{name}@{version}"), "--key", key])
    }

    /// The status `boom show` gives `name@version`.
    pub fn status(&self, name: &str, version: &str) -> String {
        self.show(&format!("{name}@{version}"))["status"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}

impl Place {
    /// A store of three entries: ada's registration and two agents'
    /// proposals, of `money-has-currency` and `refund-within-payment`.
    pub fn three_entries(&self) -> String {
        let ada = self.made();
        self.proposed("money-has-currency", "Every amount names its currency.");
        self.proposed(
            "refund-within-payment",
            "A refund never exceeds the payment.",
        );
        ada
    }

    /// The log's events as the store's event log holds them, `(number,
    /// signed)`.
    pub fn rows(&self) -> Vec<(i64, String)> {
        let conn = self.eventlog();
        let mut statement = conn
            .prepare("SELECT seqNumGlobal, argsJson FROM eventlog ORDER BY seqNumGlobal")
            .unwrap();
        statement
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .into_iter()
            .map(|(seq, args)| {
                let args: serde_json::Value = serde_json::from_str(&args).unwrap();
                (seq, args["signed"].as_str().unwrap().to_owned())
            })
            .collect()
    }
}

impl Place {
    /// Commits `entry`'s event to the store as another program would,
    /// judged by the store's materializers alone, giving its signed part.
    /// A person's act that a key signs, of rule set 2 and naming no read,
    /// names the read that boom would give it: how far the store's log
    /// goes, and the person's last signed act.
    pub fn append_by_hand(&self, entry: &boom::entry::Entry, sign_with: Option<&Path>) -> String {
        let mut entry = entry.clone();
        if let (Some(_), None, boom::entry::Actor::Person(person)) =
            (sign_with, &entry.read, &entry.actor)
        {
            if entry.rules >= boom::judge::READS {
                entry.read = Some(self.opened().reading(person).unwrap());
            }
        }
        let signed = entry.signed_part();
        let signature = sign_with.map(|key| self.keys.sign_with(key, "boom", signed.as_bytes()));
        self.commit_by_hand(&[boom::entry::Event::of(&signed, signature.as_deref(), &[])]);
        signed
    }
}

/// An accept of `name@version` by `person`, at a fixed time.
pub fn accept_entry(person: &str, name: &str, version: &str) -> boom::entry::Entry {
    boom::entry::Entry {
        at: 1_763_424_500,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Person(person.to_owned()),
        act: boom::entry::Act::accepted(name, version),
    }
}

/// The remote of the repository `shop` in the tests.
pub const SHOP_REMOTE: &str = "git@github.com:example/shop.git";

/// Makes `at` a git folder with no commit and no configuration.
pub fn git_folder(at: &Path) {
    for part in ["objects", "refs"] {
        std::fs::create_dir_all(at.join(part)).unwrap();
    }
    std::fs::write(at.join("HEAD"), "ref: refs/heads/main\n").unwrap();
}

impl Place {
    /// Makes the empty folder `name` in the place, giving its path.
    pub fn empty_folder(&self, name: &str) -> PathBuf {
        let folder = self.dir.path().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Writes `text`, from the test's code, as `folder`'s
    /// `.config/boom.toml`, a file boom no longer reads.
    pub fn declare(&self, folder: &Path, text: &str) {
        std::fs::create_dir_all(folder.join(".config")).unwrap();
        std::fs::write(folder.join(".config/boom.toml"), text).unwrap();
    }

    /// Makes a repository's folder `name` in the place, holding a `.git`
    /// folder whose configuration names `remote` as its `origin`, where
    /// it is given, giving its path. The folder holds what git asks of a
    /// repository, and no commit.
    pub fn repository(&self, name: &str, remote: Option<&str>) -> PathBuf {
        let folder = self.empty_folder(name);
        git_folder(&folder.join(".git"));
        let mut config = String::from("[core]\n\tbare = false\n");
        if let Some(remote) = remote {
            config.push_str(&format!("[remote \"origin\"]\n\turl = {remote}\n"));
        }
        std::fs::write(folder.join(".git/config"), config).unwrap();
        folder
    }

    /// Registers the repository `name` with `remote`, as the owner whose
    /// key is `owner`.
    pub fn repo_added(&self, owner: &str, name: &str, remote: &str) {
        let outcome = self.run(&["repo", "add", name, "--remote", remote, "--key", owner]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
    }

    /// Runs `args` on the place's store with `cwd` its working folder and
    /// `BOOM_REPOSITORY` set to `launcher`.
    pub fn run_launched(&self, cwd: &Path, launcher: &str, args: &[&str]) -> boom::cli::Outcome {
        let mut env = self.env.clone();
        env.cwd = Some(cwd.to_owned());
        env.boom_repository = Some(launcher.to_owned());
        let store = self.store_arg();
        let mut all: Vec<&str> = args.to_vec();
        all.extend(["--store", &store]);
        boom::cli::run_with_input(all, &self.keys, &env, &mut std::io::empty())
    }

    /// Runs `args` on the place's store with `cwd` its working folder.
    pub fn run_in(&self, cwd: &Path, args: &[&str]) -> boom::cli::Outcome {
        let mut env = self.env.clone();
        env.cwd = Some(cwd.to_owned());
        let store = self.store_arg();
        let mut all: Vec<&str> = args.to_vec();
        all.extend(["--store", &store]);
        boom::cli::run_with_input(all, &self.keys, &env, &mut std::io::empty())
    }

    /// Runs `args` with `--json` and `cwd` its working folder, asserting
    /// it answers, and gives its answer.
    pub fn json_in(&self, cwd: &Path, args: &[&str]) -> serde_json::Value {
        let mut all: Vec<&str> = args.to_vec();
        all.push("--json");
        let outcome = self.run_in(cwd, &all);
        assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
        serde_json::from_str(&outcome.stdout).unwrap()
    }

    /// The log's last entry and the tree's head there, as an answer's
    /// `head` gives them: the root of the tree over the leaves that `boom
    /// log --json` gives.
    pub fn head(&self) -> serde_json::Value {
        let log = self.log();
        let leaves: Vec<String> = log
            .iter()
            .map(|entry| entry["leaf"].as_str().unwrap().to_owned())
            .collect();
        serde_json::json!({
            "number": log.len(),
            "hash": boom::tree::root(&leaves),
        })
    }

    /// The signed part of the log's last entry, as JSON.
    pub fn last_signed(&self) -> serde_json::Value {
        let last = self.log().pop().unwrap();
        serde_json::from_str(last["signed"].as_str().unwrap()).unwrap()
    }
}

impl Place {
    /// Writes a folder `name` in the place holding `files`, each a file
    /// name and its text, giving the folder's path.
    pub fn folder(&self, name: &str, files: &[(&str, &str)]) -> String {
        let dir = self.dir.path().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        for (file, text) in files {
            std::fs::write(dir.join(file), text).unwrap();
        }
        path_arg(&dir)
    }
}

impl Place {
    /// An agent's proposal of a version of a decision with no base,
    /// giving its version.
    pub fn proposed_decision(&self, name: &str, statement: &str) -> String {
        let body = self.decision_body();
        let answer = self.json(&[
            "propose",
            "decision",
            name,
            statement,
            "--body",
            &body,
            "--provenance",
            "run-3",
        ]);
        answer["version"].as_str().unwrap().to_owned()
    }
}

impl Place {
    /// Serves `lines`, each one line of a client's, through
    /// `boom::mcp::serve` in the test's own process, on the place's store
    /// with `cwd` its working folder, and gives each answer read back as
    /// JSON.
    pub fn mcp_lines(&self, cwd: &Path, lines: &[String]) -> Vec<serde_json::Value> {
        let mut env = self.env.clone();
        env.cwd = Some(cwd.to_owned());
        let mut input = String::new();
        for line in lines {
            input.push_str(line);
            input.push('\n');
        }
        let mut output = Vec::new();
        boom::mcp::serve(input.as_bytes(), &mut output, Some(&self.store), &env);
        String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    /// Serves `requests`, one a line, with `cwd` the working folder,
    /// giving each answer.
    pub fn mcp_in(&self, cwd: &Path, requests: &[serde_json::Value]) -> Vec<serde_json::Value> {
        let lines: Vec<String> = requests.iter().map(ToString::to_string).collect();
        self.mcp_lines(cwd, &lines)
    }

    /// Serves `requests`, one a line, in the place's own folder, giving
    /// each answer.
    pub fn mcp(&self, requests: &[serde_json::Value]) -> Vec<serde_json::Value> {
        self.mcp_in(self.dir.path(), requests)
    }
}

/// A client's `initialize`, naming the protocol version `2025-06-18`.
pub fn initialize(id: u64) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "a test", "version": "1"},
        },
    })
}

/// A client's request of `method` with `params`.
pub fn request(id: u64, method: &str, params: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

impl Place {
    /// Sends `initialize` and one `tools/call` of `tool` with
    /// `arguments`, with `cwd` the working folder, and gives the call's
    /// result.
    pub fn call_in(
        &self,
        cwd: &Path,
        tool: &str,
        arguments: serde_json::Value,
    ) -> serde_json::Value {
        let answers = self.mcp_in(
            cwd,
            &[
                initialize(1),
                request(
                    2,
                    "tools/call",
                    serde_json::json!({"name": tool, "arguments": arguments}),
                ),
            ],
        );
        assert_eq!(answers.len(), 2, "{answers:?}");
        assert!(answers[1].get("result").is_some(), "{answers:?}");
        answers[1]["result"].clone()
    }

    /// Sends `initialize` and one `tools/call` of `tool` with
    /// `arguments`, in the place's own folder, and gives the call's
    /// result.
    pub fn call(&self, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
        self.call_in(self.dir.path(), tool, arguments)
    }
}

/// A call's result's one text item, read as JSON.
pub fn text(result: &serde_json::Value) -> serde_json::Value {
    let content = result["content"].as_array().unwrap();
    assert_eq!(content.len(), 1, "{result}");
    assert_eq!(content[0]["type"], "text", "{result}");
    serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap()
}

/// A narrative's body: a heading, two paragraphs of text, the second
/// naming `status-read-from-events`, and a list of two items.
pub const NARRATIVE: &str = "# What Boom is\n\nBoom keeps claims.\n\nA record never holds its status: `status-read-from-events` says how.\n\n- An agent proposes.\n- A person accepts.\n";

impl Place {
    /// Makes the store with `person` its first and only owner, giving
    /// their key.
    pub fn made_by(&self, person: &str) -> String {
        let key = self.key(person, 7);
        let outcome = self.run(&["init", "--person", person, "--key", &key]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        key
    }

    /// An agent's proposal of the narrative `name` titled `title`, with
    /// the body `body` and `extra`, giving its answer.
    pub fn narrative(
        &self,
        name: &str,
        title: &str,
        body: &str,
        extra: &[&str],
    ) -> serde_json::Value {
        let file = self.file(&format!("{name}.md"), body);
        let mut args = vec!["propose", "narrative", name, title, "--body", &file];
        args.extend(extra);
        if !extra.contains(&"--provenance") {
            args.extend(["--provenance", "run-1"]);
        }
        self.json(&args)
    }

    /// A note on paragraph `paragraph` of `target`, by the one person of
    /// the store, its first where it registers several, with no key,
    /// giving its answer.
    pub fn noted(&self, target: &str, paragraph: u64, words: &str) -> serde_json::Value {
        let paragraph = paragraph.to_string();
        let persons: Vec<String> = self
            .log()
            .iter()
            .filter(|entry| entry["act"] == "registered")
            .map(|entry| {
                let signed: serde_json::Value =
                    serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
                signed["person"].as_str().unwrap().to_owned()
            })
            .collect();
        self.json(&[
            "note",
            target,
            "--paragraph",
            &paragraph,
            words,
            "--person",
            &persons[0],
        ])
    }

    /// The path of the key of `person`, as `key` made it, as an argument.
    pub fn key_of(&self, person: &str) -> String {
        path_arg(&self.dir.path().join("keys").join(person))
    }

    /// Writes Boom's settings, naming `key` as the person's key.
    pub fn settings_key(&self, key: &str) {
        let folder = self.env.xdg_config_home.as_ref().unwrap().join("boom");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("config.toml"),
            format!("[key]\npath = \"{key}\"\n"),
        )
        .unwrap();
    }
}

/// A small generator of numbers, the same on every run from the same
/// seed.
pub struct Numbers(pub u64);

impl Numbers {
    /// The next number, below `bound`.
    pub fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }
}

/// The claims that the version `?@?` supersedes, in the order of its list,
/// by the tables alone.
const LEAVES: &str = "SELECT held.target_name, held.target_version, claims.kind, gone.statement, \
     coalesce(json_extract(own.proposal, '$.supersedes[' || held.position || '].reason'), \
     json_extract(own.proposal, '$.supersedes.reason')) \
     FROM edges AS held \
     JOIN versions AS own ON own.name = held.name AND own.version = held.version \
     JOIN versions AS gone ON gone.name = held.target_name AND gone.version = held.target_version \
     JOIN claims ON claims.name = gone.name AND claims.term = gone.term \
     WHERE held.edge = 'supersedes' AND held.name = ? AND held.version = ? \
     ORDER BY held.position";

/// The batches that the rows of `db` give, by SQL alone and with no
/// judge, as a page reads them: those that wait, each in the form of an
/// example's `waiting`, and those that each act closed, in the form of its
/// `closed`.
pub fn batches_by_sql(db: &dyn boom::db::Db) -> (Vec<serde_json::Value>, Vec<serde_json::Value>) {
    use boom::db::{Bind as _, SqlValue};
    use serde_json::{json, Value};
    let read = |sql: &str, binds: &[SqlValue]| -> Vec<Vec<Value>> {
        let rows = db.rows(sql, binds).unwrap();
        rows.into_iter().map(|row| row.0).collect()
    };
    let parsed = |text: &Value| -> Value { serde_json::from_str(text.as_str().unwrap()).unwrap() };
    let waiting = read(
        "SELECT batch, shape, claim, version, kind, title, counts, proposer, repositories, \
         refused, correlation FROM waiting_batches ORDER BY since, batch, shape",
        &[],
    )
    .into_iter()
    .map(|row| {
        let key = [
            row[0].as_str().unwrap().bind(),
            row[1].as_str().unwrap().bind(),
        ];
        let named = |statuses: &str| -> Vec<Value> {
            read(
                &format!(
                    "SELECT claim, version, kind, status FROM waiting_batch_versions \
                     WHERE batch = ? AND shape = ? AND status {statuses} ORDER BY position"
                ),
                &key,
            )
            .into_iter()
            .map(|row| {
                json!({ "claim": row[0], "version": row[1], "kind": row[2], "status": row[3] })
            })
            .collect()
        };
        let notes: Vec<Value> = read(
            "SELECT shown FROM waiting_batch_notes WHERE batch = ? AND shape = ? ORDER BY entry",
            &key,
        )
        .iter()
        .map(|row| parsed(&row[0]))
        .collect();
        // Of a batch that Boom takes, each version that its accept leaves
        // waiting, with why: a narrative, and what only that one brought.
        let remains: Vec<Value> = read(
            "SELECT held.claim, held.version, held.kind, held.refused \
             FROM waiting_batch_versions AS held JOIN waiting_batches AS own \
             ON own.batch = held.batch AND own.shape = held.shape \
             WHERE held.batch = ? AND held.shape = ? AND own.refused IS NULL \
             AND (held.kind = 'narrative' AND held.refused IS NOT NULL \
             OR held.refused LIKE '% includes it, and goes on waiting') ORDER BY held.position",
            &key,
        )
        .into_iter()
        .map(|row| json!({ "claim": row[0], "version": row[1], "kind": row[2], "why": row[3] }))
        .collect();
        let mut batch = json!({
            "shape": row[1],
            "claim": row[2],
            "version": row[3],
            "kind": row[4],
            "title": row[5],
            "counts": row[6],
            "proposer": parsed(&row[7]),
            "repositories": parsed(&row[8]),
            "refused": row[9],
            "correlation": row[10],
            "versions": named("= 'proposed'"),
            "accepted": named("= 'accepted'"),
            "closed": named("NOT IN ('proposed', 'accepted')"),
            "notes": notes,
        });
        // Each claim that the accept takes out of force, by the edges of the
        // versions that it takes, each with the reason that its proposal
        // gives, in a list or outside one.
        let goes_on = |taken: &Value| {
            remains
                .iter()
                .any(|left| left["claim"] == taken["claim"] && left["version"] == taken["version"])
        };
        let taken: Vec<Value> = batch["versions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|taken| !goes_on(taken))
            .cloned()
            .collect();
        let leaves: Vec<Value> = taken
            .iter()
            .flat_map(|taken| {
                let (claim, version) = (
                    taken["claim"].as_str().unwrap(),
                    taken["version"].as_str().unwrap(),
                );
                read(LEAVES, &[claim.bind(), version.bind()])
                    .into_iter()
                    .map(move |row| {
                        json!({
                            "claim": row[0],
                            "version": row[1],
                            "kind": row[2],
                            "statement": row[3],
                            "reason": row[4],
                            "by": format!("{claim}@{version}"),
                        })
                    })
            })
            .collect();
        batch["leaves_force"] = json!(leaves);
        if !remains.is_empty() {
            batch["remains"] = json!(remains);
        }
        batch
    })
    .collect();
    let closed = read(
        "SELECT shape, claim, version, kind, title, act, number, person, at, reason, correlation \
         FROM closed_batches ORDER BY number, position",
        &[],
    )
    .into_iter()
    .map(|row| {
        json!({
            "shape": row[0],
            "claim": row[1],
            "version": row[2],
            "kind": row[3],
            "title": row[4],
            "act": row[5],
            "number": row[6],
            "person": row[7],
            "at": row[8],
            "reason": row[9],
            "correlation": row[10],
        })
    })
    .collect();
    (waiting, closed)
}

/// Holds the batches that the rows of `db` give to those that the judge
/// computes from its other tables, for no person, naming `at` where they
/// differ.
pub fn held_to_the_judges_batches(db: &dyn boom::db::Db, at: &str) {
    let (waiting, closed) = batches_by_sql(db);
    let judged: Vec<serde_json::Value> = boom::batch::waiting(db, None)
        .unwrap()
        .batches
        .iter()
        .map(boom::batch::Batch::json)
        .collect();
    assert_eq!(waiting, judged, "the batches that wait after {at}");
    let judged: Vec<serde_json::Value> = boom::batch::closed(db)
        .unwrap()
        .iter()
        .map(boom::batch::Closed::json)
        .collect();
    assert_eq!(closed, judged, "the closed batches after {at}");
}

/// Holds the rows of each table of the context map in `db` to the map that
/// the judge computes from every claim of `db`, naming the table and `at`
/// where they differ.
pub fn held_to_the_map(db: &dyn boom::db::Db, at: &str) {
    let state = boom::store::load_state(db).unwrap();
    let repositories = boom_judge::tables::repository_names(db).unwrap();
    for (table, rows) in boom::view::map(&state, &repositories) {
        assert_eq!(
            boom::ledger::rows_of(db, table).unwrap(),
            rows,
            "the rows of {table} after {at}"
        );
    }
}

/// The rows that `sql` with `binds` reads of `db`, each a list of its
/// values.
fn read_rows(
    db: &dyn boom::db::Db,
    sql: &str,
    binds: &[boom::db::SqlValue],
) -> Vec<Vec<serde_json::Value>> {
    let rows = db.rows(sql, binds).unwrap();
    rows.into_iter().map(|row| row.0).collect()
}

/// The levels that the rows of `db` give, by SQL alone and with no judge,
/// as a page reads them, each in the form of an example's `levels`.
pub fn levels_by_sql(db: &dyn boom::db::Db) -> Vec<serde_json::Value> {
    use boom::db::{Bind as _, SqlValue};
    use serde_json::{json, Value};
    let read = |sql: &str, binds: &[&Value]| {
        let binds: Vec<SqlValue> = binds
            .iter()
            .map(|value| value.as_str().unwrap().bind())
            .collect();
        read_rows(db, sql, &binds)
    };
    let claims = |level: &Value, status: &str| -> Vec<Value> {
        read(
            "SELECT claims.name, claims.kind, versions.version, versions.statement \
             FROM level_claims AS held \
             JOIN versions ON versions.name = held.claim AND versions.version = held.version \
             JOIN claims ON claims.name = versions.name AND claims.term = versions.term \
             WHERE held.level = ? AND versions.status = ? \
             ORDER BY claims.name, claims.term, versions.proposed_in",
            &[level, &json!(status)],
        )
        .into_iter()
        .map(|row| {
            let narratives: Vec<Value> = read(
                "SELECT DISTINCT book.name FROM page_claims AS held \
                 JOIN book ON book.name = held.claim AND book.version = held.version \
                 WHERE book.part <> 'outline' AND held.included = ? ORDER BY book.name",
                &[&row[0]],
            )
            .into_iter()
            .map(|row| row[0].clone())
            .collect();
            let open = &read(
                "SELECT count(*) FROM page_notes WHERE claim = ? AND open = 1",
                &[&row[0]],
            )[0][0];
            json!({
                "claim": row[0],
                "kind": row[1],
                "version": row[2],
                "statement": row[3],
                "narratives": narratives,
                "open_notes": open,
            })
        })
        .collect()
    };
    read(
        "SELECT level, repository, context, context_version FROM levels \
         ORDER BY repository, context",
        &[],
    )
    .into_iter()
    .map(|row| {
        let context = if row[2].is_null() {
            Value::Null
        } else {
            let shown = &read(
                "SELECT status, statement FROM versions WHERE name = ? AND version = ?",
                &[&row[2], &row[3]],
            )[0];
            let globs: Vec<Value> = read(
                "SELECT paths.repository || ':' || paths.pattern FROM paths \
                 JOIN claims ON claims.name = paths.name AND claims.standing = paths.version \
                 WHERE paths.name = ? ORDER BY paths.position",
                &[&row[2]],
            )
            .into_iter()
            .map(|row| row[0].clone())
            .collect();
            json!({
                "name": row[2],
                "version": row[3],
                "status": shown[0],
                "statement": shown[1],
                "globs": globs,
            })
        };
        json!({
            "level": row[0],
            "repository": row[1],
            "context": context,
            "accepted": claims(&row[0], "accepted"),
            "proposed": claims(&row[0], "proposed"),
        })
    })
    .collect()
}

/// The page of `claim@version` that the rows of `db` give, by SQL alone
/// and with no judge, in the form of the judge's page without the words of
/// a paragraph.
pub fn page_by_sql(db: &dyn boom::db::Db, claim: &str, version: &str) -> serde_json::Value {
    use boom::db::Bind as _;
    use serde_json::{json, Value};
    let of_version = [claim.bind(), version.bind()];
    let included: Vec<(Value, Value)> = read_rows(
        db,
        "SELECT held.paragraph, held.included, held.included_version, claims.kind, \
         versions.statement, versions.status FROM page_claims AS held \
         JOIN versions ON versions.name = held.included \
         AND versions.version = held.included_version \
         JOIN claims ON claims.name = versions.name AND claims.term = versions.term \
         WHERE held.claim = ? AND held.version = ? ORDER BY held.position",
        &of_version,
    )
    .into_iter()
    .map(|row| {
        let included = json!({
            "claim": row[1],
            "version": row[2],
            "kind": row[3],
            "statement": row[4],
            "status": row[5],
        });
        (row[0].clone(), included)
    })
    .collect();
    let named_at = |paragraph: &Value| -> Vec<&Value> {
        included
            .iter()
            .filter(|(at, _)| at == paragraph)
            .map(|(_, included)| included)
            .collect()
    };
    // Each note on a version of the claim, and of no term of the same
    // word that binds something else.
    let notes: Vec<(Value, Value, Value)> = read_rows(
        db,
        "SELECT held.version, held.paragraph, held.shown FROM page_notes AS held \
         JOIN versions ON versions.name = held.claim AND versions.version = held.version \
         WHERE held.claim = ? AND versions.term = \
         (SELECT term FROM versions WHERE name = held.claim AND version = ?) \
         ORDER BY held.entry",
        &of_version,
    )
    .into_iter()
    .map(|row| {
        let shown = serde_json::from_str(row[2].as_str().unwrap()).unwrap();
        (row[0].clone(), row[1].clone(), shown)
    })
    .collect();
    let paragraphs: Vec<Value> = read_rows(
        db,
        "SELECT number, kind, fingerprint, html FROM page_paragraphs \
         WHERE claim = ? AND version = ? ORDER BY number",
        &of_version,
    )
    .into_iter()
    .map(|row| {
        let at_it: Vec<&Value> = notes
            .iter()
            .filter(|(of, at, _)| of == version && *at == row[0])
            .map(|(_, _, shown)| shown)
            .collect();
        json!({
            "number": row[0],
            "kind": row[1],
            "fingerprint": row[2],
            "html": row[3],
            "claims": named_at(&row[0]),
            "notes": at_it,
        })
    })
    .collect();
    let others: Vec<&Value> = notes
        .iter()
        .filter(|(of, _, _)| of != version)
        .map(|(_, _, shown)| shown)
        .collect();
    let of_claim = &read_rows(
        db,
        "SELECT claims.kind, versions.correlation FROM versions \
         JOIN claims ON claims.name = versions.name AND claims.term = versions.term \
         WHERE versions.name = ? AND versions.version = ?",
        &of_version,
    )[0];
    let mut page = json!({
        "claim": claim,
        "kind": of_claim[0],
        "version": version,
        "correlation": of_claim[1],
        "paragraphs": paragraphs,
        "unnamed": named_at(&Value::Null),
        "others": others,
    });
    let related = read_rows(
        db,
        "SELECT relationship, line FROM page_relationships WHERE claim = ? AND version = ?",
        &of_version,
    );
    if let Some(row) = related.first() {
        page["relationship"] = serde_json::from_str(row[0].as_str().unwrap()).unwrap();
        page["line"] = row[1].clone();
    }
    let tiers = read_rows(
        db,
        "SELECT testing_tier, planning_tier, lighter FROM page_tiers \
         WHERE claim = ? AND version = ?",
        &of_version,
    );
    if let Some(row) = tiers.first() {
        page["testing_tier"] = row[0].clone();
        page["planning_tier"] = row[1].clone();
        page["lighter"] = serde_json::from_str(row[2].as_str().unwrap()).unwrap();
    }
    page
}

/// Holds the page of each version of the claims that `filter`, a condition
/// on the table `versions` with `binds`, selects to the judge's, but for
/// the words of a paragraph, naming `at` where they differ.
fn held_to_pages(db: &dyn boom::db::Db, filter: &str, binds: &[boom::db::SqlValue], at: &str) {
    for row in read_rows(
        db,
        &format!("SELECT name, version FROM versions WHERE {filter} ORDER BY proposed_in"),
        binds,
    ) {
        let (claim, version) = (row[0].as_str().unwrap(), row[1].as_str().unwrap());
        let mut judged = boom_judge::page::page(db, claim, version, "blob:sha256-")
            .unwrap()
            .unwrap()
            .json();
        for (list, words) in [("paragraphs", "words"), ("others", "paragraph_words")] {
            for held in judged[list].as_array_mut().unwrap() {
                assert!(held.as_object_mut().unwrap().remove(words).is_some());
            }
        }
        assert_eq!(
            page_by_sql(db, claim, version),
            judged,
            "the page of {claim}@{version} after {at}"
        );
    }
}

/// Holds the levels and the design book that the rows of `db` give to
/// those that the judge computes from its other tables, naming `at` where
/// they differ.
fn held_to_the_levels(db: &dyn boom::db::Db, at: &str) {
    let judged: Vec<serde_json::Value> = boom::view::levels_of(db)
        .unwrap()
        .iter()
        .map(boom::view::Level::json)
        .collect();
    assert_eq!(levels_by_sql(db), judged, "the levels after {at}");
    let state = boom::store::view_state(db).unwrap();
    assert_eq!(
        boom::ledger::rows_of(db, "book").unwrap(),
        book_rows(&state),
        "the book after {at}"
    );
    // The order that a reader of the rows gives them is the book's.
    assert_eq!(
        boom::view::kept(db).unwrap(),
        boom::view::book(&state, None),
        "the order of the book after {at}"
    );
}

/// Holds the levels, the design book and the page of each version of each
/// claim that `event`, the log's last, names, as the rows of `db` give
/// them, to those that the judge computes.
pub fn held_to_the_book(db: &dyn boom::db::Db, event: &boom::ledger::Logged) {
    use boom::db::Bind as _;
    let at = format!("entry {}, {}", event.number, event.name);
    held_to_the_levels(db, &at);
    let signed = boom::entry::Event::signed_of(&event.args);
    let entry = boom::entry::Entry::parse(&signed).unwrap();
    let named: std::collections::BTreeSet<&str> = entry
        .act
        .targets()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    for name in named {
        held_to_pages(db, "name = ?", &[name.bind()], &at);
    }
}

/// Holds the levels, the design book and the page of every version, as
/// the rows of `db` give them, to those that the judge computes, naming
/// `at` where they differ.
pub fn held_to_every_page(db: &dyn boom::db::Db, at: &str) {
    held_to_the_levels(db, at);
    held_to_pages(db, "1 = 1", &[], at);
}

/// The rows of the table `book` for the design book that `state` gives, by
/// name.
pub fn book_rows(state: &boom::judge::State) -> Vec<serde_json::Value> {
    let mut rows = boom::view::book_rows(state);
    rows.sort_by(|one, other| one.name.cmp(&other.name));
    rows.into_iter()
        .map(|row| {
            serde_json::json!([
                row.name,
                row.part,
                row.chapter,
                row.section,
                row.place,
                row.heading,
                row.version,
                row.title,
                row.status,
                row.open_notes,
                row.body,
            ])
        })
        .collect()
}

/// A command of a version newer than each version that a test gives a
/// `boom host`, whose ask to end each of the tests' hosts takes
/// (an-older-client-never-ends-a-newer-resident).
pub fn ender() -> boom::host::Identity {
    boom::host::Identity {
        version: boom::version::Version::parse("999.0.0"),
        ..boom::host::Identity::own()
    }
}

/// Asks the `boom host` of `folder` to end, as [`ender`], and returns once
/// it has gone: it fails the test where none answers or it refuses.
pub fn end_host(folder: &Path) {
    assert!(
        end_any_host(folder),
        "no boom host answers at {}",
        folder.display()
    );
}

/// Asks the `boom host` of `folder` to end, as [`ender`], where one
/// answers, and returns once it has gone, giving whether one answered:
/// for a test's host that may have ended already, as where the test ends
/// it. It fails the test where the host refuses.
pub fn end_any_host(folder: &Path) -> bool {
    let identity = ender();
    let mut client = match boom::host::Client::greet(&boom::host::socket(folder), &identity) {
        boom::host::Greeted::Answers(client) | boom::host::Greeted::Another(client, _) => client,
        boom::host::Greeted::Silent => return false,
    };
    client.end(folder, &identity).unwrap();
    true
}

/// The run of a `boom host` of `version`, the empty text for none, in the
/// state folder `folder`, its log going nowhere: for a host that a test
/// serves on a runtime of its own.
pub fn run_of(folder: &Path, version: &str) -> weir_resident::run::Run {
    std::fs::create_dir_all(folder).unwrap();
    boom::host::Resident {
        identity: boom::host::Identity {
            version: boom::version::Version::parse(version),
            ..boom::host::Identity::own()
        },
        log: boom::host::Log::to(std::io::sink()),
        managed: false,
    }
    .start(folder)
    .unwrap()
}

/// The run of a `boom host` of this process's own version, of none in a
/// test, in the state folder `folder` ([`run_of`]).
pub fn run_in(folder: &Path) -> weir_resident::run::Run {
    run_of(folder, &boom::version::word())
}

/// Two invariants and a decision of `shop`, each its kind, its name, its
/// statement and why `refund-within-payment` supersedes it.
pub const RETIRED: [(&str, &str, &str, &str); 3] = [
    (
        "invariant",
        "no-refund-over-the-total",
        "No refund is over the total of its order.",
        "It follows from this one.",
    ),
    (
        "invariant",
        "a-refund-names-its-payment",
        "A refund names its payment.",
        "The payment bounds the refund, so each refund names it.",
    ),
    (
        "decision",
        "refunds-are-checked-by-hand",
        "A person checks each refund by hand.",
        "The rule holds with no check by hand.",
    ),
];

/// The invariant that supersedes the claims of [`RETIRED`].
pub const RETIRING: &str = "refund-within-payment";

/// What [`RETIRING`] says.
pub const RETIRING_WORDS: &str = "A refund is never more than what is left of its payment.";

impl Place {
    /// An agent's proposal of a first version of the claim `name` of the
    /// kind `kind`, bound to `shop`, giving `<name>@<version>`.
    pub fn of_shop(&self, kind: &str, name: &str, statement: &str, extra: &[&str]) -> String {
        let body = self.decision_body();
        let mut args = vec!["propose", kind, name, statement, "--repository", "shop"];
        if kind == "decision" {
            args.extend(["--body", &body]);
        }
        args.extend(extra);
        args.extend(["--provenance", "run-1"]);
        let answer = self.json(&args);
        format!("{name}@{}", answer["version"].as_str().unwrap())
    }

    /// The three claims of [`RETIRED`], each proposed by an agent and
    /// accepted with `key`, each `<name>@<version>`.
    pub fn three_of_shop(&self, key: &str) -> [String; 3] {
        RETIRED.map(|(kind, name, statement, _)| {
            let claim = self.of_shop(kind, name, statement, &[]);
            self.json(&["accept", &claim, "--key", key]);
            claim
        })
    }

    /// An agent's proposal of a first version of [`RETIRING`] that
    /// supersedes each of `claims`, a `<name>@<version>` of [`RETIRED`],
    /// with its reason there, giving `<name>@<version>`.
    pub fn retiring(&self, claims: &[String]) -> String {
        let supersessions: Vec<String> = claims
            .iter()
            .map(|claim| {
                let (_, _, _, reason) = RETIRED
                    .into_iter()
                    .find(|(_, name, _, _)| claim.starts_with(&format!("{name}@")))
                    .unwrap();
                format!("{claim}={reason}")
            })
            .collect();
        let mut extra = Vec::new();
        for supersession in &supersessions {
            extra.extend(["--supersedes", supersession.as_str()]);
        }
        self.of_shop("invariant", RETIRING, RETIRING_WORDS, &extra)
    }
}
