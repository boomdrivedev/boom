//! A stand-in for the cloud on 127.0.0.1, served on threads of the test:
//! the Worker's calls that a send and a fetch of boom host make,
//! `POST /host/v7/sync-token`, `POST /host/v7/file-uploads` and
//! `POST /host/v7/file-downloads`; R2's `PUT /r2/<fingerprint>`, the URL
//! of each upload that it gives, and R2's `GET /r2/<fingerprint>`, the URL
//! of each download that it gives; and the store's `/sync`, which it
//! answers 404, so each event waits to push, or passes on to the object
//! that a test names ([`Cloud::sync_with`]). It answers each body in the
//! form of weir's schema of calls, as weir's own stand-in of the Worker
//! does, answers each ask as the test sets it, and records each ask for
//! uploads or downloads, each put and each get. It is the one network
//! that the crate's own tests touch.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};

use base64::Engine as _;
use boom::host::{self, Accounts};
use serde_json::{json, Value};
use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
use weir_bounded::Halt;

/// How the stand-in answers an ask for a sync token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tokens {
    /// It gives a token of the store asked, its own for each ask, which
    /// ends in 2099.
    Given,
    /// It refuses the host's key.
    Refused,
}

/// How the stand-in answers an ask for uploads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uploads {
    /// It answers each file as held where R2 holds it, and with an upload
    /// to its own `PUT /r2/<fingerprint>` otherwise.
    Answered,
    /// It answers 500 with no refusal.
    Failed,
    /// It refuses the sync token.
    Refused,
    /// It reads the ask and never answers it.
    Silent,
    /// It reads the ask, tells the test, and answers it as [`Answered`]
    /// once the test says so.
    ///
    /// [`Answered`]: Uploads::Answered
    Held,
}

/// How the stand-in answers an ask for downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Downloads {
    /// It answers each file as held, with a download to its own
    /// `GET /r2/<fingerprint>`, where the test set bytes for it, and as not
    /// held otherwise.
    Answered,
    /// It answers 500 with no refusal.
    Failed,
    /// It refuses the sync token.
    Refused,
    /// It reads the ask and never answers it.
    Silent,
}

/// A put that R2 took: the file's fingerprint in its URL, its bytes, its
/// headers, and what the test saw at that moment.
#[derive(Debug, Clone)]
pub struct Put {
    /// The fingerprint in the put's URL.
    pub fingerprint: String,
    /// The bytes it put.
    pub bytes: Vec<u8>,
    /// Its headers, each name in lowercase.
    pub headers: Vec<(String, String)>,
    /// What the test's look gave when the put came.
    pub seen: Option<Value>,
}

impl Put {
    /// The value of the header `name`.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// A look that the test runs as each put comes.
type Look = Box<dyn Fn() -> Value + Send>;

/// What the stand-in answers and what it records.
struct Shared {
    tokens: Tokens,
    uploads: Uploads,
    downloads: Downloads,
    put_status: u16,
    get_status: u16,
    gets_answered: bool,
    held: BTreeSet<String>,
    objects: BTreeMap<String, Vec<u8>>,
    token_asks: usize,
    upload_asks: Vec<Vec<String>>,
    download_asks: Vec<Vec<String>>,
    download_tokens: Vec<String>,
    puts: Vec<Put>,
    gets: Vec<String>,
    look: Option<Look>,
    /// The address of the object that takes each call of `/sync`.
    object: Option<String>,
    unanswered: Vec<TcpStream>,
    /// Each ask for uploads that the stand-in holds, with its body.
    asks_held: Vec<(TcpStream, Value)>,
    /// Who is told of each ask for uploads that the stand-in holds.
    told: Option<std::sync::mpsc::Sender<()>>,
}

/// The stand-in, serving until the test ends.
pub struct Cloud {
    /// Its origin, `http://127.0.0.1:<port>`.
    pub origin: String,
    shared: Arc<Mutex<Shared>>,
}

/// The signature that each upload's and each download's URL carries, which no
/// words of boom's may hold.
pub const SIGNATURE: &str = "X-Amz-Signature=stand-in-signature";

/// The token under which [`Cloud::sync_with`] passes a machine's calls on.
pub const CLIENT: &str = "this-machine";

impl Cloud {
    /// A stand-in that gives tokens, answers each ask for uploads and for
    /// downloads, holds no file, takes each put and answers each get.
    pub fn start() -> Cloud {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let shared = Arc::new(Mutex::new(Shared {
            tokens: Tokens::Given,
            uploads: Uploads::Answered,
            downloads: Downloads::Answered,
            put_status: 200,
            get_status: 200,
            gets_answered: true,
            held: BTreeSet::new(),
            objects: BTreeMap::new(),
            token_asks: 0,
            upload_asks: Vec::new(),
            download_asks: Vec::new(),
            download_tokens: Vec::new(),
            puts: Vec::new(),
            gets: Vec::new(),
            look: None,
            object: None,
            unanswered: Vec::new(),
            asks_held: Vec::new(),
            told: None,
        }));
        let (serving, at) = (shared.clone(), origin.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                let (shared, origin) = (serving.clone(), at.clone());
                std::thread::spawn(move || serve(stream, &shared, &origin));
            }
        });
        Cloud { origin, shared }
    }

    fn shared(&self) -> std::sync::MutexGuard<'_, Shared> {
        self.shared
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Passes each call of `/sync` on to the object at `origin`, under the
    /// one token [`CLIENT`], by which a test names this machine to it.
    pub fn sync_with(&self, origin: &str) {
        self.shared().object = Some(origin.trim_start_matches("http://").to_owned());
    }

    /// Answers each ask for a token as `tokens`.
    pub fn tokens(&self, tokens: Tokens) {
        self.shared().tokens = tokens;
    }

    /// Answers each ask for uploads as `uploads`.
    pub fn uploads(&self, uploads: Uploads) {
        self.shared().uploads = uploads;
    }

    /// Holds each ask for uploads from now on until
    /// [`Cloud::answer_uploads`]: what is told of each as it comes.
    pub fn hold_uploads(&self) -> std::sync::mpsc::Receiver<()> {
        let (told, asked) = std::sync::mpsc::channel();
        let mut shared = self.shared();
        shared.uploads = Uploads::Held;
        shared.told = Some(told);
        asked
    }

    /// Answers each ask for uploads that the stand-in holds, and each that
    /// comes from now on.
    pub fn answer_uploads(&self) {
        let mut shared = self.shared();
        shared.uploads = Uploads::Answered;
        for (stream, asked) in std::mem::take(&mut shared.asks_held) {
            answer_uploads(stream, &asked, &shared.held, &self.origin);
        }
    }

    /// Answers each ask for downloads as `downloads`.
    pub fn downloads(&self, downloads: Downloads) {
        self.shared().downloads = downloads;
    }

    /// Answers each put with `status`.
    pub fn put_status(&self, status: u16) {
        self.shared().put_status = status;
    }

    /// Answers each get with `status`, and with no bytes where it is not a
    /// 2xx.
    pub fn get_status(&self, status: u16) {
        self.shared().get_status = status;
    }

    /// Reads each get and never answers it.
    pub fn gets_unanswered(&self) {
        self.shared().gets_answered = false;
    }

    /// R2 holds `bytes` under `fingerprint`, which an ask for uploads or
    /// for downloads answers as held and a get of it answers, whatever
    /// their SHA-256.
    pub fn object(&self, fingerprint: &str, bytes: &[u8]) {
        let mut shared = self.shared();
        shared.held.insert(fingerprint.to_owned());
        shared
            .objects
            .insert(fingerprint.to_owned(), bytes.to_vec());
    }

    /// R2 holds the file `fingerprint`.
    pub fn hold(&self, fingerprint: &str) {
        self.shared().held.insert(fingerprint.to_owned());
    }

    /// Runs `look` as each put comes, and keeps what it gives with the
    /// put.
    pub fn look(&self, look: impl Fn() -> Value + Send + 'static) {
        self.shared().look = Some(Box::new(look));
    }

    /// How many asks for a token came.
    pub fn token_asks(&self) -> usize {
        self.shared().token_asks
    }

    /// Each ask for uploads, its files' fingerprints in the order asked.
    pub fn upload_asks(&self) -> Vec<Vec<String>> {
        self.shared().upload_asks.clone()
    }

    /// Each ask for downloads, its files' fingerprints in the order asked.
    pub fn download_asks(&self) -> Vec<Vec<String>> {
        self.shared().download_asks.clone()
    }

    /// The sync token that each ask for downloads carried, in the order
    /// asked.
    pub fn download_tokens(&self) -> Vec<String> {
        self.shared().download_tokens.clone()
    }

    /// Each put, in the order it came.
    pub fn puts(&self) -> Vec<Put> {
        self.shared().puts.clone()
    }

    /// The fingerprint of each get, in the order it came.
    pub fn gets(&self) -> Vec<String> {
        self.shared().gets.clone()
    }

    /// Writes the `host.toml` of the account `account` in `accounts`,
    /// attaching the host to this stand-in for `drives` with the key of
    /// [`keys`], and gives its path.
    pub fn attach(&self, accounts: &Path, account: &str, drives: &[&str]) -> PathBuf {
        attach_at(accounts, account, &self.origin, drives)
    }
}

/// Writes the `host.toml` of the account `account` in `accounts`,
/// attaching the host to the cloud at `origin` for `drives` with the key
/// of [`keys`], and gives its path.
pub fn attach_at(accounts: &Path, account: &str, origin: &str, drives: &[&str]) -> PathBuf {
    written(&accounts.join(account), account, origin, drives)
}

/// Writes the host's own `host.toml` in `folder`, the folder that holds
/// the accounts folder, as flume's configuration folder holds it beside
/// `accounts/`, naming `drives` and the cloud at `origin` in the form of
/// an attachment, and gives its path.
pub fn host_own_at(folder: &Path, origin: &str, drives: &[&str]) -> PathBuf {
    written(folder, "acc-0", origin, drives)
}

/// Writes `host.toml` in `folder`, attaching the host to the account
/// `account`'s cloud at `origin` for `drives`, each of which lists
/// boom's store, and gives its path.
fn written(folder: &Path, account: &str, origin: &str, drives: &[&str]) -> PathBuf {
    std::fs::create_dir_all(folder).unwrap();
    let attachment = weir_attach::Attachment {
        host_id: host_key().id(),
        account_id: account.into(),
        cloud_origin: weir_attach::Origin::of_address(origin).unwrap(),
        drives: drives
            .iter()
            .map(|id| weir_attach::Drive {
                id: (*id).to_string(),
                name: None,
                stores: vec![boom::store::STORE.to_owned()],
            })
            .collect(),
        tools: Default::default(),
    };
    let path = folder.join(host::HOST_TOML);
    weir_attach::write_attachment(&path, &attachment).unwrap();
    path
}

/// The host's one key in these tests, made once.
fn host_key() -> &'static HostKey {
    static KEY: OnceLock<HostKey> = OnceLock::new();
    KEY.get_or_init(|| HostKey::make().unwrap())
}

/// A key store in memory that gives the host's one key for each
/// `host.toml`, in place of the host's credential store.
pub struct OneKey;

impl KeyStore for OneKey {
    fn keep(&self, _name: &KeyName, _key: &HostKey) -> Result<(), KeyError> {
        Ok(())
    }

    fn read<'a>(
        &'a self,
        _name: &'a KeyName,
        _halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(std::future::ready(Ok(Some(host_key().clone()))))
    }
}

/// The key store of these tests.
pub fn keys() -> Arc<OneKey> {
    Arc::new(OneKey)
}

/// The accounts of the folder `folder`, with the key of [`keys`].
pub fn accounts(folder: &Path) -> Accounts {
    Accounts {
        folder: folder.to_path_buf(),
        keys: keys(),
        labels: host::host_calls(),
    }
}

/// A request that the stand-in read.
struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

/// Reads one request of `stream`.
fn read(stream: &TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next()?.to_owned(), parts.next()?.to_owned());
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        let (name, value) = header.split_once(':')?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    let length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Request {
        method,
        path,
        headers,
        body,
    })
}

/// Answers `stream` with `status` and `body`, and closes it.
fn answer(mut stream: TcpStream, status: u16, body: Option<Value>) {
    let body = body.map(|body| body.to_string()).unwrap_or_default();
    let text = format!(
        "HTTP/1.1 {status} Stand-in\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(text.as_bytes());
    let _ = stream.flush();
}

/// Answers `stream` with 200 and `bytes`, and closes it.
fn answer_bytes(mut stream: TcpStream, bytes: &[u8]) {
    let head = format!(
        "HTTP/1.1 200 Stand-in\r\ncontent-type: application/octet-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        bytes.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(bytes);
    let _ = stream.flush();
}

/// Passes `request`, read from `stream`, on to `object` under the token
/// [`CLIENT`], and then what each side writes to the other, until one ends.
fn pass_on(stream: TcpStream, request: &Request, object: &str) {
    let Ok(mut to) = TcpStream::connect(object) else {
        return;
    };
    let mut head = format!("{} {} HTTP/1.1\r\n", request.method, request.path);
    for (name, value) in &request.headers {
        let bearer = format!("Bearer {CLIENT}");
        let value = if name == "authorization" {
            &bearer
        } else {
            value
        };
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    if to.write_all(head.as_bytes()).is_err() || to.write_all(&request.body).is_err() {
        return;
    }
    let (Ok(mut from_object), Ok(mut to_client)) = (to.try_clone(), stream.try_clone()) else {
        return;
    };
    let back = std::thread::spawn(move || {
        let _ = std::io::copy(&mut from_object, &mut to_client);
        let _ = to_client.shutdown(std::net::Shutdown::Both);
    });
    let mut from_client = stream;
    let _ = std::io::copy(&mut from_client, &mut to);
    let _ = to.shutdown(std::net::Shutdown::Both);
    let _ = back.join();
}

/// Serves one connection: reads its request, records it, and answers it
/// as the test set, or holds it open with no answer.
fn serve(stream: TcpStream, shared: &Mutex<Shared>, origin: &str) {
    let Some(request) = read(&stream) else {
        return;
    };
    let path = request
        .path
        .split('?')
        .next()
        .unwrap_or_default()
        .to_owned();
    let mut shared = shared
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if path.starts_with("/sync") {
        if let Some(object) = shared.object.clone() {
            drop(shared);
            pass_on(stream, &request, &object);
            return;
        }
    }
    match (request.method.as_str(), path.as_str()) {
        ("POST", "/host/v7/sync-token") => {
            shared.token_asks += 1;
            let asked: Value = serde_json::from_slice(&request.body).unwrap_or_default();
            match shared.tokens {
                Tokens::Given => answer(
                    stream,
                    200,
                    Some(json!({
                        "token": format!("bds1.stand-in-{}", shared.token_asks),
                        "store": asked["store"],
                        "expires_at": "2099-12-31T00:00:00Z",
                    })),
                ),
                Tokens::Refused => answer(
                    stream,
                    403,
                    Some(json!({"refused": "key", "words": "The host's key was not taken."})),
                ),
            }
        }
        ("POST", "/host/v7/file-uploads") => {
            let asked: Value = serde_json::from_slice(&request.body).unwrap_or_default();
            let files = asked["files"].as_array().cloned().unwrap_or_default();
            shared.upload_asks.push(
                files
                    .iter()
                    .map(|file| file["fingerprint"].as_str().unwrap_or_default().to_owned())
                    .collect(),
            );
            match shared.uploads {
                Uploads::Answered => answer_uploads(stream, &asked, &shared.held, origin),
                Uploads::Failed => answer(stream, 500, None),
                Uploads::Refused => answer(
                    stream,
                    401,
                    Some(json!({"refused": "token", "words": "The sync token was not taken."})),
                ),
                Uploads::Silent => shared.unanswered.push(stream),
                Uploads::Held => {
                    shared.asks_held.push((stream, asked));
                    if let Some(told) = &shared.told {
                        let _ = told.send(());
                    }
                }
            }
        }
        ("POST", "/host/v7/file-downloads") => {
            let asked: Value = serde_json::from_slice(&request.body).unwrap_or_default();
            let files = asked["files"].as_array().cloned().unwrap_or_default();
            shared.download_asks.push(
                files
                    .iter()
                    .map(|file| file["fingerprint"].as_str().unwrap_or_default().to_owned())
                    .collect(),
            );
            let token = request
                .headers
                .iter()
                .find(|(name, _)| name == "authorization")
                .map(|(_, value)| value.trim_start_matches("Bearer ").to_owned())
                .unwrap_or_default();
            shared.download_tokens.push(token);
            match shared.downloads {
                Downloads::Answered => {
                    let files: Vec<Value> = files
                        .iter()
                        .map(|file| download(file, &shared.objects, origin))
                        .collect();
                    answer(
                        stream,
                        200,
                        Some(json!({"store": asked["store"], "files": files})),
                    );
                }
                Downloads::Failed => answer(stream, 500, None),
                Downloads::Refused => answer(
                    stream,
                    401,
                    Some(json!({"refused": "token", "words": "The sync token was not taken."})),
                ),
                Downloads::Silent => shared.unanswered.push(stream),
            }
        }
        ("GET", get) if get.starts_with("/r2/") => {
            let fingerprint = get.trim_start_matches("/r2/").to_owned();
            shared.gets.push(fingerprint.clone());
            if !shared.gets_answered {
                shared.unanswered.push(stream);
                return;
            }
            let status = shared.get_status;
            let bytes = shared.objects.get(&fingerprint).cloned();
            drop(shared);
            match bytes {
                Some(bytes) if (200..300).contains(&status) => answer_bytes(stream, &bytes),
                Some(_) => answer(stream, status, None),
                None => answer(stream, 404, None),
            }
        }
        ("PUT", put) if put.starts_with("/r2/") => {
            let fingerprint = put.trim_start_matches("/r2/").to_owned();
            let seen = shared.look.as_ref().map(|look| look());
            let status = shared.put_status;
            if (200..300).contains(&status) && boom::sha256_hex(&request.body) == fingerprint {
                shared.held.insert(fingerprint.clone());
            }
            shared.puts.push(Put {
                fingerprint,
                bytes: request.body,
                headers: request.headers,
                seen,
            });
            answer(stream, status, None);
        }
        _ => answer(stream, 404, None),
    }
}

/// Answers `stream`, the ask for uploads `asked`, with each of its files.
fn answer_uploads(stream: TcpStream, asked: &Value, held: &BTreeSet<String>, origin: &str) {
    let files: Vec<Value> = asked["files"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|file| upload(file, held, origin))
        .collect();
    answer(
        stream,
        200,
        Some(json!({"store": asked["store"], "files": files})),
    );
}

/// The answer for the file `file` of an ask: held where R2 holds it, and
/// otherwise an upload to the stand-in's own `PUT /r2/<fingerprint>`,
/// with the file's size and the base64 of its SHA-256 in its headers.
fn upload(file: &Value, held: &BTreeSet<String>, origin: &str) -> Value {
    let fingerprint = file["fingerprint"].as_str().unwrap_or_default();
    let size = file["size"].as_u64().unwrap_or(0);
    if held.contains(fingerprint) {
        return json!({"fingerprint": fingerprint, "size": size, "held": true});
    }
    json!({
        "fingerprint": fingerprint,
        "size": size,
        "held": false,
        "url": format!("{origin}/r2/{fingerprint}?{SIGNATURE}"),
        "headers": {
            "content-length": size.to_string(),
            "x-amz-checksum-sha256": checksum(fingerprint),
        },
        "expires_at": "2099-12-31T00:00:00Z",
    })
}

/// The answer for the file `file` of an ask for downloads: held, with a
/// download to the stand-in's own `GET /r2/<fingerprint>`, where the test
/// set bytes for it, and not held otherwise.
fn download(file: &Value, objects: &BTreeMap<String, Vec<u8>>, origin: &str) -> Value {
    let fingerprint = file["fingerprint"].as_str().unwrap_or_default();
    let size = file["size"].as_u64().unwrap_or(0);
    if !objects.contains_key(fingerprint) {
        return json!({"fingerprint": fingerprint, "size": size, "held": false});
    }
    json!({
        "fingerprint": fingerprint,
        "size": size,
        "held": true,
        "url": format!("{origin}/r2/{fingerprint}?{SIGNATURE}"),
        "expires_at": "2099-12-31T00:00:00Z",
    })
}

/// The base64 of the SHA-256 whose hexadecimal is `fingerprint`, as R2's
/// checksum header writes it.
pub fn checksum(fingerprint: &str) -> String {
    let bytes: Vec<u8> = (0..fingerprint.len())
        .step_by(2)
        .filter_map(|at| u8::from_str_radix(fingerprint.get(at..at + 2)?, 16).ok())
        .collect();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}
