//! `boom host`, boom's resident
//! (boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers):
//! the one process of a host that leads boom's store for each drive that
//! a command asks of it, each opened through `weir-resident`, and synced
//! with the drive's object while a `host.toml` of the host names the
//! drive. For such a drive it sends each file that a commit's events
//! list to the cloud before it commits them, and the files of each event
//! that waits to push, until the cloud holds them
//! (boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits),
//! and fetches each file that the store lists and the machine lacks,
//! keeping it once its bytes match its size and fingerprint
//! (boom-host-fetches-each-file-that-a-drive-lacks-and-keeps-it-once-its-bytes-match).
//!
//! It listens on `host.sock` in the folder of boom's stores, and speaks
//! JSON lines: a `hello` with boom's version first, then `read`, SQL that
//! reads the tables of a drive's store, which it refuses where a
//! statement writes; `commit`, events at the base the command read,
//! which it commits only where the store's last event is still that base;
//! and `end`. One `boom host` runs for each folder: it holds `host.lock`
//! while it runs. It ends once no ask has come for ten minutes and none
//! of its stores holds an event that waits to sync, on `end`, and when it
//! is stopped, and it shuts each store before it exits.
//!
//! A send asks the cloud, on a sync token of the drive's store, for an
//! upload of each file that boom host has not sent since it started,
//! [`FILES_PER_ASK`] at a time, puts each file that the cloud does not
//! hold with the bytes that `files.sqlite` keeps, and stops at the first
//! failure. A commit's sends run within [`SEND_BOUND`], and a commit
//! within [`SEND_AGAIN_AFTER`] of a failed send of its drive sends
//! nothing, so a machine that cannot reach the cloud pays for one failed
//! connection a minute. Where the cloud refuses the ask for the sync
//! token, boom host asks the cloud nothing for that drive's sends for
//! [`REFUSAL_HELD_FOR`]. A commit goes on where its files cannot be sent:
//! the object then refuses the event's push, the event waits on this
//! copy, and a later send lets it through
//! (a-refused-push-waits-on-its-copy-and-is-shown).
//!
//! A fetch asks the cloud, on the sync token that the drive's sends hold
//! too, for a download of each file that the store's table `files` lists
//! and `files.sqlite` does not keep, [`FILES_PER_ASK`] at a time, gets
//! each file that the cloud holds by its download's URL
//! ([`crate::fetch`]), and keeps it only where its bytes are the listed
//! size and hash to its fingerprint. It goes on past a file that the cloud
//! does not hold and past bytes that do not match, and stops at the first
//! failed ask or get. boom host looks for the files that a drive lacks at
//! the first look after its store opens and at each look where the
//! store's last event has changed. A fetch runs on boom host's tasks,
//! apart from the commands: it holds the drive's state and never the
//! host. After a fetch that leaves a file lacking, the drive fetches
//! nothing for [`SEND_AGAIN_AFTER`], then looks again, and a refused token
//! holds its fetches for [`REFUSAL_HELD_FOR`], as it holds its sends.
//!
//! boom writes the socket, its start and its end here, until
//! `weir-resident` gives a resident's socket, as flume and sluice will
//! take it (one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership).

use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixListener;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{
    file_downloads, file_uploads, read_attachment, CallError, CallLabels, FileDownload, FileUpload,
    HostKey, KeyError, KeyName, KeyStore, StoreFile, SyncToken, FILES_PER_ASK,
};
use weir_bounded::Halt;
use weir_resident::store::{OpenStore, Opening};
use weir_resident::sync::{Attached, AttachedTokens, Backend};

use crate::db::{Db, Row, SqlValue};
use crate::files::Files;
use crate::host_log::{Heard, Say};
use crate::store::STORE;
use crate::Failure;

/// The socket that `boom host` listens on, in the folder of boom's stores.
pub const SOCKET: &str = "host.sock";

/// The lock that one `boom host` holds in the folder of boom's stores.
pub const LOCK: &str = "host.lock";

/// How long `boom host` waits for an ask before it ends, where none of its
/// stores holds an event that waits to sync.
pub const IDLE: Duration = Duration::from_secs(10 * 60);

/// How often `boom host` looks whether it is idle.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// How long a command waits for an answer of `boom host`, and for a
/// `boom host` it starts to answer, or one it asks to end to go.
const WAIT: Duration = Duration::from_secs(30);

/// How often a command looks again at a `boom host` it waits for.
const LOOK_AGAIN: Duration = Duration::from_millis(25);

/// How long the sends of one commit may run before the commit goes on.
pub const SEND_BOUND: Duration = Duration::from_secs(15);

/// How long after a failed send of a drive boom host sends nothing for it,
/// and after a fetch that left a file lacking fetches nothing for it.
pub const SEND_AGAIN_AFTER: Duration = Duration::from_secs(60);

/// How long boom host asks the cloud nothing for a drive's sends and
/// fetches after the cloud refuses the ask for the sync token of the
/// drive's store, whatever weir's revision does for the store's own sync.
pub const REFUSAL_HELD_FOR: Duration = Duration::from_secs(60 * 60);

/// The waits of boom host's sends and fetches, which [`Host::new`] sets
/// to [`SEND_BOUND`], [`SEND_AGAIN_AFTER`] and [`REFUSAL_HELD_FOR`], and a
/// test sets shorter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waits {
    /// How long the sends of one commit may run.
    pub bound: Duration,
    /// How long after a failed send of a drive its sends wait, and after a
    /// fetch that left a file lacking its fetches.
    pub between: Duration,
    /// How long a refused token holds the sends and the fetches of its
    /// drive.
    pub hold: Duration,
}

impl Default for Waits {
    fn default() -> Waits {
        Waits {
            bound: SEND_BOUND,
            between: SEND_AGAIN_AFTER,
            hold: REFUSAL_HELD_FOR,
        }
    }
}

/// The version of boom that a `hello` names.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The file of each account's folder that attaches the host to it, as
/// flume writes it.
pub const HOST_TOML: &str = "host.toml";

/// The first word of each call that the host signs to the cloud, as
/// flume's attach names it.
const HOST_CALLS_WORD: &str = "boomdrive";

/// The scheme of the header of each call that the host signs to the
/// cloud.
const HOST_CALLS_SCHEME: &str = "BoomdriveHost";

/// The labels of the calls that the host signs to the cloud, by which a
/// store's sync asks the cloud for its tokens.
pub fn host_calls() -> CallLabels {
    CallLabels::new(HOST_CALLS_WORD, HOST_CALLS_SCHEME)
        .expect("host calls version 1's labels are labels")
}

/// The host's credential store, reached at each ask for a token and at no
/// other time, so no opening, and no store with no backend, reads it.
pub struct HostCredentials;

impl KeyStore for HostCredentials {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        weir_attach::credential_store()?.keep(name, key)
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        weir_attach::credential_store()?.read(name)
    }
}

/// Where the host's attachments lie, as sluice finds them: flume's
/// accounts folder, each account's `host.toml` in a folder of its own
/// (a-hosts-attachment-lies-in-flumes-configuration-folder), with the
/// store of the host's key and the calls' labels.
#[derive(Clone)]
pub struct Accounts {
    /// The accounts folder.
    pub folder: PathBuf,
    /// What keeps the host's key.
    pub keys: Arc<dyn KeyStore + Send + Sync>,
    /// The labels of the host's calls.
    pub labels: CallLabels,
}

impl Accounts {
    /// The accounts of the folder `folder`, with the host's credential
    /// store.
    pub fn at(folder: &Path) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys: Arc::new(HostCredentials),
            labels: host_calls(),
        }
    }

    /// The `host.toml` that names `drive`: the first of the accounts, in
    /// the order of their folders, that reads and names it; none for the
    /// drive `local`, or where none names it.
    pub fn naming(&self, drive: &str) -> Option<PathBuf> {
        if drive == crate::store::LOCAL {
            return None;
        }
        let mut folders: Vec<PathBuf> = std::fs::read_dir(&self.folder)
            .ok()?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        folders.sort();
        folders
            .into_iter()
            .map(|folder| folder.join(HOST_TOML))
            .find(|path| {
                matches!(read_attachment(path), Ok(Some(attachment))
                if attachment.drives.iter().any(|named| named.id == drive))
            })
    }

    /// What attaches `drive`'s store as the files stand now: the
    /// `host.toml` that names it, the first of the accounts in the order of
    /// their folders that reads and names it, and the backend that the file
    /// gives the store; none of either for the drive `local`, or where no
    /// file names it. Where none that reads names it and a `host.toml` does
    /// not read, as one that an attach is writing, it gives the words that
    /// name the file, and the store stays as it is
    /// (a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it).
    pub fn attaching(&self, drive: &str) -> Result<(Option<PathBuf>, Backend), String> {
        if drive == crate::store::LOCAL {
            return Ok((None, Backend::None));
        }
        let mut folders: Vec<PathBuf> = std::fs::read_dir(&self.folder)
            .map_err(|error| {
                format!(
                    "the accounts folder {} cannot be read: {error}",
                    self.folder.display()
                )
            })?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        folders.sort();
        let mut unread = Vec::new();
        for path in folders.into_iter().map(|folder| folder.join(HOST_TOML)) {
            match read_attachment(&path) {
                Ok(Some(attachment)) if attachment.drives.iter().any(|named| named.id == drive) => {
                    let backend = Backend::Cloud {
                        origin: attachment.cloud_origin,
                        host: attachment.host_id,
                    };
                    return Ok((Some(path), backend));
                }
                Ok(_) => {}
                Err(error) => unread.push(format!("{}: {error}", path.display())),
            }
        }
        if unread.is_empty() {
            Ok((None, Backend::None))
        } else {
            Err(unread.join("; "))
        }
    }

    /// What attaches `drive`'s store, where a `host.toml` names it.
    fn attached(&self, drive: &str) -> Option<Attached> {
        let host_toml = self.naming(drive)?;
        let tokens = AttachedTokens::new(&host_toml, self.keys.clone(), self.labels.clone());
        Some(Attached {
            host_toml,
            tokens: Arc::new(tokens),
        })
    }
}

/// The accounts folder of flume's configuration: `flume/accounts/` under
/// `$XDG_CONFIG_HOME`, or under `~/.config`.
pub fn accounts_folder(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let config = xdg_config_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".config")))?;
    Some(config.join("flume").join("accounts"))
}

/// What a commit through `boom host` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Committed {
    /// It committed the events; the log's last event is now this.
    Committed(u64),
    /// The store's last event was no longer the base: it is this, and
    /// nothing was committed.
    Moved(u64),
}

/// boom's stores that `boom host` leads, by drive, and the sends and the
/// fetches of each drive whose store syncs with the cloud.
pub struct Host {
    folder: PathBuf,
    accounts: Option<Accounts>,
    stores: HashMap<String, OpenStore>,
    clouds: HashMap<String, Arc<Cloud>>,
    waits: Waits,
    tasks: TaskTracker,
    stop: CancellationToken,
    say: Say,
    heard: Heard,
    /// The `host.toml` that each store opened with, none where none named
    /// its drive.
    host_tomls: HashMap<String, Option<PathBuf>>,
    /// Each drive whose store boom host shut to follow its attachment and
    /// did not open again yet.
    reopening: std::collections::BTreeSet<String>,
}

impl Host {
    /// The stores of the folder `folder`, attached through `accounts`,
    /// opened on `tasks` under `stop`.
    pub fn new(
        folder: &Path,
        accounts: Option<Accounts>,
        tasks: &TaskTracker,
        stop: &CancellationToken,
    ) -> Host {
        Host {
            folder: folder.to_path_buf(),
            accounts,
            stores: HashMap::new(),
            clouds: HashMap::new(),
            waits: Waits::default(),
            tasks: tasks.clone(),
            stop: stop.clone(),
            say: crate::host_log::nowhere(),
            heard: Heard::default(),
            host_tomls: HashMap::new(),
            reopening: std::collections::BTreeSet::new(),
        }
    }

    /// Brings each store that the host holds into line with the host's
    /// attachments as they stand, as flume host brings its own
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    /// Where the `host.toml` that names a store's drive, or the backend
    /// that it gives, is not the one the store opened with, as when the
    /// host is attached again to a cloud at another address, it shuts the
    /// store and opens it again with the files' own. The store then syncs
    /// with the cloud that the files name, and its events that wait to
    /// push go there. A store that does not open again is opened at each
    /// look until it does. Where a `host.toml` does not read, every store
    /// stays as it is.
    pub async fn follow_attachments(&mut self) {
        let Some(accounts) = self.accounts.clone() else {
            return;
        };
        let drives: std::collections::BTreeSet<String> = self
            .stores
            .keys()
            .chain(self.reopening.iter())
            .cloned()
            .collect();
        for drive in drives {
            let Ok((host_toml, backend)) = accounts.attaching(&drive) else {
                continue;
            };
            if let Some(open) = self.stores.get(&drive) {
                if self.host_tomls.get(&drive) == Some(&host_toml) && *open.backend() == backend {
                    continue;
                }
                let before = synced(open.backend());
                let open = self.stores.remove(&drive).expect("the store is held");
                self.clouds.remove(&drive);
                self.host_tomls.remove(&drive);
                self.reopening.insert(drive.clone());
                (self.say)(&format!(
                    "the attachment of the drive {drive} is not the one its store opened with, where it {before}; boom host opens the store again"
                ));
                if let Err(error) = open.shut().await {
                    (self.say)(&format!(
                        "the store of the drive {drive} did not shut: {error}"
                    ));
                }
            }
            if self.store(&drive).await.is_ok() {
                self.reopening.remove(&drive);
            }
        }
    }

    /// Says each line of the host's work through `say`, in place of
    /// nowhere.
    pub fn set_say(&mut self, say: Say) {
        self.say = say;
    }

    /// Says what changed in the sync of each store since the last look,
    /// and each failure of a drive's sends and fetches since then.
    pub fn say_what_changed(&mut self) {
        let now = tokio::time::Instant::now();
        let mut lines = Vec::new();
        for (drive, open) in &self.stores {
            lines.extend(self.heard.sync(drive, &open.health(), now));
        }
        for (drive, cloud) in &self.clouds {
            let unsaid = std::mem::take(&mut cloud.kept().unsaid);
            lines.extend(
                unsaid
                    .into_iter()
                    .filter_map(|(what, words)| self.heard.failed(drive, what, &words, now)),
            );
        }
        for line in lines {
            (self.say)(&line);
        }
    }

    /// The waits of the host's sends and fetches.
    pub fn waits(&self) -> Waits {
        self.waits
    }

    /// Sets the waits of the host's sends and fetches to `waits`.
    pub fn set_waits(&mut self, waits: Waits) {
        self.waits = waits;
    }

    /// The store of `drive`, opened at its first ask and held while the
    /// host runs: with the backend of the `host.toml` that names the
    /// drive, and none otherwise.
    pub async fn store(&mut self, drive: &str) -> Result<&OpenStore, Failure> {
        if !self.stores.contains_key(drive) {
            let mut opening = Opening::new(
                &self.folder,
                STORE,
                drive,
                crate::ledger::schema(),
                crate::ledger::SPOKEN,
            );
            let attached = self
                .accounts
                .as_ref()
                .and_then(|accounts| accounts.attached(drive));
            opening.attached = attached.clone();
            let open = weir_resident::store::open(opening, &self.tasks, self.stop.child_token())
                .await
                .map_err(|error| {
                    let now = tokio::time::Instant::now();
                    let words = error.to_string();
                    if let Some(line) =
                        self.heard
                            .failed(drive, "opening of the store", &words, now)
                    {
                        (self.say)(&line);
                    }
                    Failure::not_run(words)
                })?;
            self.host_tomls.insert(
                drive.to_owned(),
                attached.as_ref().map(|attached| attached.host_toml.clone()),
            );
            (self.say)(&format!(
                "the store of the drive {drive} opened: it {}",
                synced(open.backend())
            ));
            if let (Backend::Cloud { .. }, Some(attached)) = (open.backend(), attached) {
                let files = Files::at(&crate::store::Location::new(&self.folder, drive).store());
                self.clouds.insert(
                    drive.to_owned(),
                    Arc::new(Cloud::new(open.id(), attached, files)),
                );
            }
            self.stores.insert(drive.to_owned(), open);
        }
        Ok(&self.stores[drive])
    }

    /// The backend of `drive`'s store, where the host holds it.
    pub fn backend(&self, drive: &str) -> Option<Backend> {
        self.stores.get(drive).map(|open| open.backend().clone())
    }

    /// The reads of `drive`'s store, its leader's tables.
    async fn leader(&mut self, drive: &str) -> Result<livestore_sync::Leader, Failure> {
        self.store(drive)
            .await?
            .leader()
            .ok_or_else(|| Failure::not_run(format!("the store of the drive {drive} is shut")))
    }

    /// The rows that `sql`, a statement that reads, gives on `drive`'s
    /// tables, with the number of the newest event that the store's
    /// orderer had fixed: refused where the statement writes.
    pub async fn read(
        &mut self,
        drive: &str,
        sql: &str,
        binds: &[SqlValue],
    ) -> Result<(Vec<Row>, u64), Failure> {
        let backend = self.store(drive).await?.backend().clone();
        let leader = self.leader(drive).await?;
        let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
        let conn = db.state_conn();
        let readonly = conn
            .prepare(sql)
            .map_err(|error| {
                Failure::refused(format!("boom host reads no such statement: {error}"))
            })?
            .readonly();
        if !readonly {
            return Err(Failure::refused(
                "boom host answers a read with a statement that reads, and this one writes",
            ));
        }
        let rows = crate::db::Sqlite(conn).rows(sql, binds)?;
        let last = crate::store::head_entry(&crate::db::Sqlite(conn))?.0;
        let fixed = match backend {
            Backend::None => last,
            Backend::Cloud { .. } => {
                let upstream = leader.sync_state().borrow().upstream_head.global;
                u64::try_from(upstream).unwrap_or(0).min(last)
            }
        };
        Ok((rows, fixed))
    }

    /// Commits `events`, each its name and its arguments, to `drive`'s
    /// store where its last event is still `base`: the store moved
    /// otherwise, and nothing is committed. Refused, and nothing
    /// committed, where an event does not hold to its schema or lists a
    /// file that this machine does not keep beside the store. For a store
    /// that syncs with the cloud, it first sends each file that the events
    /// list and the host has not sent, so the store pushes each event
    /// after its files.
    pub async fn commit(
        &mut self,
        drive: &str,
        base: u64,
        events: Vec<(String, Value)>,
    ) -> Result<Committed, Failure> {
        let leader = self.leader(drive).await?;
        let last = {
            let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
            crate::store::head_entry(&crate::db::Sqlite(db.state_conn()))?.0
        };
        if last != base {
            return Ok(Committed::Moved(last));
        }
        let files = Files::at(&crate::store::Location::new(&self.folder, drive).store());
        let listed = listed_files(events.iter().map(|(_, args)| args));
        if let Some(fingerprint) = files.first_unkept(listed.iter().map(String::as_str))? {
            return Err(Failure::refused(format!(
                "an event lists the file {fingerprint}, which this machine does not keep beside the store"
            )));
        }
        let inputs = events
            .into_iter()
            .map(|(name, args)| {
                crate::entry::held_to_schema(&name, &args).map_err(Failure::refused)?;
                crate::ledger::raw(&name, args)
                    .ok_or_else(|| Failure::refused(format!("{name} is none of boom's events")))
            })
            .collect::<Result<Vec<_>, Failure>>()?;
        if let Some(cloud) = self.clouds.get(drive).cloned() {
            let unsent = cloud.unsent(&listed);
            if !unsent.is_empty() && cloud.may_send(&self.waits) {
                let bound = self.waits.bound;
                let sent = tokio::time::timeout(bound, cloud.send(&unsent, &Halt::default()))
                    .await
                    .unwrap_or_else(|_| {
                        Err(weir_bounded::stopped(
                            "the sends of a commit",
                            "the cloud",
                            bound,
                        ))
                    });
                cloud.ended(&sent);
            }
        }
        self.store(drive)
            .await?
            .commit(inputs)
            .await
            .map_err(crate::store::commit_failure)?;
        let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
        Ok(Committed::Committed(
            crate::store::head_entry(&crate::db::Sqlite(db.state_conn()))?.0,
        ))
    }

    /// Starts a send of the files of the events that wait to push, for
    /// each drive whose store syncs with the cloud, where an event lists a
    /// file that the cloud has neither answered as held nor taken, the
    /// drive's last failed send is at least the wait between sends old,
    /// and no such send of the drive runs. Each runs on the host's tasks
    /// under its stop, with no bound, and records how it ended.
    pub fn send_waiting(&self) {
        for (drive, cloud) in &self.clouds {
            let Some(leader) = self.stores.get(drive).and_then(OpenStore::leader) else {
                continue;
            };
            let listed = {
                let state = leader.sync_state();
                let state = state.borrow();
                listed_files(state.pending.iter().map(|event| &event.args))
            };
            let unsent = cloud.unsent(&listed);
            if unsent.is_empty() || !cloud.may_send(&self.waits) || !cloud.begin() {
                continue;
            }
            let (cloud, stop) = (cloud.clone(), self.stop.clone());
            self.tasks.spawn(async move {
                let halt = Halt::default();
                let sent = tokio::select! {
                    () = stop.cancelled() => None,
                    sent = cloud.send(&unsent, &halt) => Some(sent),
                };
                cloud.finished(sent.as_ref());
            });
        }
    }

    /// Starts a fetch of the files that each drive whose store syncs with
    /// the cloud lacks: where no fetch of the drive runs, neither the wait
    /// after a fetch that left a file lacking nor the hold of a refused
    /// token holds the drive, and the store's table `files` lists a file
    /// that `files.sqlite` does not keep. It reads the table at the first
    /// look after the store opens, at each look where the store's last
    /// event has changed, and at the first look after the wait, and reads
    /// nothing at another look. Each fetch runs on the host's tasks under
    /// its stop, holding the drive's state and never the host, so a command
    /// is answered while it waits, and records how it ended.
    pub fn fetch_lacking(&self) {
        for (drive, cloud) in &self.clouds {
            let Some(leader) = self.stores.get(drive).and_then(OpenStore::leader) else {
                continue;
            };
            if !cloud.may_fetch(&self.waits) {
                continue;
            }
            let listed = {
                let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
                let tables = crate::db::Sqlite(db.state_conn());
                let Ok((last, _)) = crate::store::head_entry(&tables) else {
                    continue;
                };
                if cloud.looked() == Some(last) {
                    continue;
                }
                let Ok(listed) = listed_in(&tables) else {
                    continue;
                };
                cloud.look(last);
                listed
            };
            let Ok(lacking) = cloud.files.unkept(listed) else {
                continue;
            };
            if lacking.is_empty() || !cloud.begin_fetch() {
                continue;
            }
            let (cloud, stop) = (cloud.clone(), self.stop.clone());
            self.tasks.spawn(async move {
                let halt = Halt::default();
                let fetched = tokio::select! {
                    () = stop.cancelled() => None,
                    fetched = cloud.fetch(&lacking, &halt) => Some(fetched),
                };
                cloud.fetched(fetched.as_ref());
            });
        }
    }

    /// Whether a store of the host holds an event that waits to sync with
    /// its object.
    pub fn waits_to_sync(&self) -> bool {
        self.stores.values().any(|open| {
            matches!(open.backend(), Backend::Cloud { .. })
                && open
                    .leader()
                    .is_some_and(|leader| !leader.sync_state().borrow().pending.is_empty())
        })
    }

    /// Shuts each store, so its locks are free.
    pub async fn shut(&mut self) {
        for (_, open) in self.stores.drain() {
            let _ = open.shut().await;
        }
    }
}

/// What boom host holds for one drive whose store syncs with the cloud:
/// the store's id, what attaches the host, the files beside the store, and
/// what the drive's sends and fetches keep while boom host runs.
struct Cloud {
    store_id: String,
    attached: Attached,
    files: Files,
    kept: Mutex<Kept>,
}

/// What the sends and the fetches of one drive keep in memory while boom
/// host runs.
#[derive(Default)]
struct Kept {
    /// The sync token that the sends and the fetches hold, which weir
    /// gives back until it is due.
    token: Option<SyncToken>,
    /// Each file that the cloud answered as held or took from a put.
    sent: HashSet<String>,
    /// When the drive's last send failed, where it failed.
    failed: Option<tokio::time::Instant>,
    /// When the cloud last refused the ask for the sync token of the
    /// drive's store, at a send or at a fetch.
    refused: Option<tokio::time::Instant>,
    /// Whether a send of the events that wait to push runs.
    running: bool,
    /// Whether a fetch of the files that the drive lacks runs.
    fetching: bool,
    /// When the drive's last fetch that left a file lacking ended.
    lacked: Option<tokio::time::Instant>,
    /// The store's last event at the last look for the files that the
    /// drive lacks. A fetch that leaves a file lacking forgets it, so the
    /// look after the wait reads the table again.
    looked: Option<u64>,
    /// Each failure of a send or a fetch since boom host last said what
    /// changed, what failed and its words.
    unsaid: Vec<(&'static str, String)>,
}

impl Cloud {
    fn new(store_id: &str, attached: Attached, files: Files) -> Cloud {
        Cloud {
            store_id: store_id.to_owned(),
            attached,
            files,
            kept: Mutex::new(Kept::default()),
        }
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the drive's sends may ask the cloud now: not within
    /// `waits.between` of the last failed send, nor within `waits.hold` of
    /// the cloud's refusal of the ask for a token, at a send or at a fetch.
    fn may_send(&self, waits: &Waits) -> bool {
        let kept = self.kept();
        !kept
            .failed
            .is_some_and(|failed| failed.elapsed() < waits.between)
            && !kept
                .refused
                .is_some_and(|refused| refused.elapsed() < waits.hold)
    }

    /// Records how a send of the drive ended: the time of a failure, and
    /// none after a send that sent each of its files.
    fn ended(&self, sent: &Result<(), String>) {
        let mut kept = self.kept();
        kept.failed = sent.as_ref().err().map(|_| tokio::time::Instant::now());
        if let Err(words) = sent {
            kept.unsaid.push(("send of files", words.clone()));
        }
    }

    /// Marks a send of the events that wait to push as running: false
    /// where one runs already.
    fn begin(&self) -> bool {
        let mut kept = self.kept();
        !std::mem::replace(&mut kept.running, true)
    }

    /// Marks the send of the events that wait to push as ended, and
    /// records how, where it was not stopped.
    fn finished(&self, sent: Option<&Result<(), String>>) {
        self.kept().running = false;
        if let Some(sent) = sent {
            self.ended(sent);
        }
    }

    /// Whether the drive's fetches may ask the cloud now: no fetch of the
    /// drive runs, and it is not within `waits.between` of the end of a
    /// fetch that left a file lacking, nor within `waits.hold` of the
    /// cloud's refusal of the ask for a token, at a send or at a fetch.
    fn may_fetch(&self, waits: &Waits) -> bool {
        let kept = self.kept();
        !kept.fetching
            && !kept
                .lacked
                .is_some_and(|lacked| lacked.elapsed() < waits.between)
            && !kept
                .refused
                .is_some_and(|refused| refused.elapsed() < waits.hold)
    }

    /// The store's last event at the last look for the files that the
    /// drive lacks, where one is kept.
    fn looked(&self) -> Option<u64> {
        self.kept().looked
    }

    /// Keeps `last` as the store's last event at this look for the files
    /// that the drive lacks.
    fn look(&self, last: u64) {
        self.kept().looked = Some(last);
    }

    /// Marks a fetch of the files that the drive lacks as running: false
    /// where one runs already.
    fn begin_fetch(&self) -> bool {
        let mut kept = self.kept();
        !std::mem::replace(&mut kept.fetching, true)
    }

    /// Marks the fetch as ended, and records how: where it left a file
    /// lacking, or failed, the time, and the look is forgotten so the look
    /// after the wait reads the table again; where it kept each file, no
    /// time. A fetch that was stopped forgets the look alone.
    fn fetched(&self, fetched: Option<&Result<bool, String>>) {
        let mut kept = self.kept();
        kept.fetching = false;
        match fetched {
            Some(Ok(true)) => kept.lacked = None,
            Some(Ok(false) | Err(_)) => {
                kept.lacked = Some(tokio::time::Instant::now());
                kept.looked = None;
                if let Some(Err(words)) = fetched {
                    kept.unsaid.push(("fetch of files", words.clone()));
                }
            }
            None => kept.looked = None,
        }
    }

    /// The files of `listed`, by their fingerprints, that the cloud has
    /// neither answered as held nor taken, each once.
    fn unsent(&self, listed: &[String]) -> Vec<String> {
        let kept = self.kept();
        let mut unsent: Vec<String> = Vec::new();
        for fingerprint in listed {
            if !kept.sent.contains(fingerprint) && !unsent.contains(fingerprint) {
                unsent.push(fingerprint.clone());
            }
        }
        unsent
    }

    /// Sends the files `fingerprints`: asks the cloud for their uploads,
    /// [`FILES_PER_ASK`] at a time, and puts each that it does not hold.
    /// Each file held or put is kept as sent as it comes, and the send
    /// stops at the first failure, giving its words.
    async fn send(&self, fingerprints: &[String], halt: &Halt) -> Result<(), String> {
        let mut files = Vec::with_capacity(fingerprints.len());
        for fingerprint in fingerprints {
            let size = self
                .files
                .size(fingerprint)
                .map_err(|failure| words(&failure))?
                .ok_or_else(|| format!("the file {fingerprint} is not kept beside the store"))?;
            files.push(StoreFile::new(fingerprint, size));
        }
        let token = self.token(halt).await?;
        for ask in files.chunks(FILES_PER_ASK) {
            let uploads = file_uploads(&self.attached.host_toml, &token, ask, halt)
                .await
                .map_err(|error| self.ask_failed(&error))?;
            for upload in uploads.into_files() {
                let fingerprint = upload.file().fingerprint().to_owned();
                if let FileUpload::Upload(upload) = upload {
                    let bytes = self
                        .files
                        .bytes(&fingerprint)
                        .map_err(|failure| words(&failure))?
                        .ok_or_else(|| {
                            format!("the file {fingerprint} is not kept beside the store")
                        })?;
                    crate::send::put(&upload, bytes, halt).await?;
                }
                self.kept().sent.insert(fingerprint);
            }
        }
        Ok(())
    }

    /// Fetches `files`, each a file that the drive lacks: asks the cloud
    /// for their downloads, [`FILES_PER_ASK`] at a time, gets each that it
    /// holds, and keeps each whose bytes are its size and hash to its
    /// fingerprint, dropping other bytes. It goes on past a file that the
    /// cloud does not hold and past bytes that do not match, and stops at
    /// the first failed ask or get, giving its words. It gives whether it
    /// kept each file.
    async fn fetch(&self, files: &[StoreFile], halt: &Halt) -> Result<bool, String> {
        let token = self.token(halt).await?;
        let mut kept_each = true;
        for ask in files.chunks(FILES_PER_ASK) {
            let downloads = file_downloads(&self.attached.host_toml, &token, ask, halt)
                .await
                .map_err(|error| self.ask_failed(&error))?;
            for download in downloads.into_files() {
                let FileDownload::Download(download) = download else {
                    kept_each = false;
                    continue;
                };
                let bytes = crate::fetch::get(&download, halt).await?;
                if matches(download.file(), &bytes) {
                    self.files
                        .keep([bytes.as_slice()])
                        .map_err(|failure| words(&failure))?;
                } else {
                    kept_each = false;
                }
            }
        }
        Ok(kept_each)
    }

    /// The words of an ask for uploads or downloads that `error` ended. A
    /// token that the cloud refuses is dropped, so the next send or fetch
    /// asks for a new one.
    fn ask_failed(&self, error: &CallError) -> String {
        if refused(error) {
            self.kept().token = None;
        }
        error.to_string()
    }

    /// A sync token of the drive's store, the one the sends and the
    /// fetches hold where it is not due. Where the cloud refuses the ask,
    /// the refusal's time is kept, which holds the drive's sends and
    /// fetches.
    async fn token(&self, halt: &Halt) -> Result<SyncToken, String> {
        let held = self.kept().token.clone();
        let token = self
            .attached
            .tokens
            .token(&self.store_id, held, halt)
            .await
            .map_err(|error| {
                if refused(&error) {
                    self.kept().refused = Some(tokio::time::Instant::now());
                }
                error.to_string()
            })?;
        self.kept().token = Some(token.clone());
        Ok(token)
    }
}

/// What a store with the backend `backend` does, in words: it syncs with
/// the cloud at its origin as the host, or it has no backend.
fn synced(backend: &Backend) -> String {
    match backend {
        Backend::Cloud { origin, host } => {
            format!("syncs with the cloud at {} as {host}", origin.as_str())
        }
        Backend::None => "has no backend, so nothing of it leaves this machine".to_owned(),
    }
}

/// Whether the cloud refused the call that `error` ended.
fn refused(error: &CallError) -> bool {
    matches!(error.failure(), Some(weir_attach::Failure::Refused { .. }))
}

/// Whether `bytes` are the file `file`: its size, and a SHA-256 that is
/// its fingerprint.
fn matches(file: &StoreFile, bytes: &[u8]) -> bool {
    u64::try_from(bytes.len()).is_ok_and(|size| size == file.size())
        && crate::sha256_hex(bytes) == file.fingerprint()
}

/// Each file that the store's table `files` lists, by its fingerprint and
/// its size.
fn listed_in(tables: &dyn Db) -> Result<Vec<StoreFile>, Failure> {
    tables
        .rows("SELECT fingerprint, size FROM files", &[])?
        .iter()
        .map(|row| Ok(StoreFile::new(&row.get::<String>(0)?, row.get::<u64>(1)?)))
        .collect()
}

/// The fingerprints of the files that the events of `args` list.
fn listed_files<'a>(args: impl Iterator<Item = &'a Value>) -> Vec<String> {
    args.filter_map(|args| args.get("files")?.as_array())
        .flatten()
        .filter_map(|file| file.get("fingerprint")?.as_str().map(str::to_owned))
        .collect()
}

/// The words of `failure`.
fn words(failure: &Failure) -> String {
    match failure {
        Failure::Refused(why) | Failure::NotRun(why) => why.clone(),
    }
}

/// Takes the lock of the folder `folder` with no wait, so one `boom host`
/// runs for it: not run where one runs.
pub fn lock(folder: &Path) -> Result<File, Failure> {
    std::fs::create_dir_all(folder).map_err(|error| {
        Failure::not_run(format!(
            "the folder {} could not be made: {error}",
            folder.display()
        ))
    })?;
    let path = folder.join(LOCK);
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|error| {
            Failure::not_run(format!(
                "the lock {} could not be opened: {error}",
                path.display()
            ))
        })?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(Failure::not_run(format!(
            "a boom host runs for the folder {}",
            folder.display()
        ))),
        Err(TryLockError::Error(error)) => Err(Failure::not_run(format!(
            "the lock {} could not be taken: {error}",
            path.display()
        ))),
    }
}

/// The socket of the folder `folder`, bound, in place of one a host that
/// ended left: the caller holds the folder's lock.
pub fn bind(folder: &Path) -> Result<UnixListener, Failure> {
    let path = folder.join(SOCKET);
    let _ = std::fs::remove_file(&path);
    UnixListener::bind(&path).map_err(|error| {
        Failure::not_run(format!(
            "the socket {} could not be bound: {error}",
            path.display()
        ))
    })
}

/// When `boom host` last had an ask.
type Asked = Arc<std::sync::Mutex<tokio::time::Instant>>;

/// Serves `host` on `listener` until `stop` is cancelled, an `end` comes,
/// or no ask has come for `idle` and none of its stores holds an event
/// that waits to sync; then shuts each store. At each look it starts the
/// sends of the files of the events that wait to push
/// ([`Host::send_waiting`]) and the fetches of the files that each drive
/// lacks ([`Host::fetch_lacking`]).
pub async fn serve(
    host: Host,
    listener: UnixListener,
    idle: Duration,
    stop: CancellationToken,
) -> Result<(), Failure> {
    serve_while(host, listener, idle, stop, Host::waits_to_sync).await
}

/// Serves `host` as [`serve`] does, with `waits` telling whether one of
/// its stores holds an event that waits to sync: the seam where a test
/// stands in for the object that takes the event.
pub async fn serve_while(
    host: Host,
    listener: UnixListener,
    idle: Duration,
    stop: CancellationToken,
    waits: impl Fn(&Host) -> bool,
) -> Result<(), Failure> {
    let host = Arc::new(tokio::sync::Mutex::new(host));
    let asked: Asked = Arc::new(std::sync::Mutex::new(tokio::time::Instant::now()));
    let ended = stop.child_token();
    let connections = TaskTracker::new();
    let mut look = tokio::time::interval(LOOK_EVERY);
    loop {
        tokio::select! {
            () = ended.cancelled() => break,
            accepted = listener.accept() => {
                if let Ok((stream, _)) = accepted {
                    connections.spawn(connection(host.clone(), stream, asked.clone(), ended.clone()));
                }
            }
            _ = look.tick() => {
                // A command holds the host while it reads or commits, and a
                // commit while it sends: this look then starts no send and
                // no fetch.
                if let Ok(mut host) = host.try_lock() {
                    host.follow_attachments().await;
                    host.send_waiting();
                    host.fetch_lacking();
                    host.say_what_changed();
                }
                let since = asked.lock().unwrap_or_else(PoisonError::into_inner).elapsed();
                if since >= idle && !waits(&*host.lock().await) {
                    let host = host.lock().await;
                    (host.say)(&format!(
                        "boom host ends: no ask came for {} seconds, and no event waits to sync",
                        idle.as_secs()
                    ));
                    break;
                }
            }
        }
    }
    if ended.is_cancelled() {
        let host = host.lock().await;
        (host.say)(if stop.is_cancelled() {
            "boom host ends: it was stopped"
        } else {
            "boom host ends: a command asked it to end"
        });
    }
    ended.cancel();
    connections.close();
    connections.wait().await;
    host.lock().await.shut().await;
    Ok(())
}

/// Answers the asks of one connection, one line each, until it closes or
/// an `end` comes.
async fn connection(
    host: Arc<tokio::sync::Mutex<Host>>,
    stream: tokio::net::UnixStream,
    asked: Asked,
    ended: CancellationToken,
) {
    let (read, mut write) = stream.into_split();
    let mut lines = tokio::io::BufReader::new(read).lines();
    loop {
        let line = tokio::select! {
            () = ended.cancelled() => return,
            line = lines.next_line() => line,
        };
        let Ok(Some(line)) = line else {
            return;
        };
        *asked.lock().unwrap_or_else(PoisonError::into_inner) = tokio::time::Instant::now();
        let (answer, end) = answer(&host, &line).await;
        let mut text = answer.to_string();
        text.push('\n');
        if write.write_all(text.as_bytes()).await.is_err() {
            return;
        }
        if end {
            ended.cancel();
            return;
        }
    }
}

/// The answer to the ask `line`, and whether the host ends.
async fn answer(host: &tokio::sync::Mutex<Host>, line: &str) -> (Value, bool) {
    let failed = |failure: Failure| match failure {
        Failure::Refused(why) => json!({"answer": "refused", "reason": why}),
        Failure::NotRun(why) => json!({"answer": "failed", "reason": why}),
    };
    let Ok(ask) = serde_json::from_str::<Value>(line) else {
        return (failed(Failure::refused("an ask is one JSON object")), false);
    };
    let drive = ask["drive"]
        .as_str()
        .unwrap_or(crate::store::LOCAL)
        .to_owned();
    match ask["ask"].as_str() {
        Some("hello") => (json!({"answer": "hello", "version": VERSION}), false),
        Some("end") => (json!({"answer": "ending"}), true),
        Some("read") => {
            let sql = ask["sql"].as_str().unwrap_or_default();
            let binds: Vec<SqlValue> =
                serde_json::from_value(ask["binds"].clone()).unwrap_or_default();
            let read = host.lock().await.read(&drive, sql, &binds).await;
            match read {
                Ok((rows, fixed)) => (
                    json!({
                        "answer": "rows",
                        "rows": rows.into_iter().map(|row| Value::Array(row.0)).collect::<Vec<_>>(),
                        "fixed": fixed,
                    }),
                    false,
                ),
                Err(failure) => (failed(failure), false),
            }
        }
        Some("commit") => {
            let base = ask["base"].as_u64().unwrap_or(0);
            let events: Vec<(String, Value)> = ask["events"]
                .as_array()
                .map(|events| {
                    events
                        .iter()
                        .map(|event| {
                            (
                                event["name"].as_str().unwrap_or_default().to_owned(),
                                event["args"].clone(),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            let committed = host.lock().await.commit(&drive, base, events).await;
            match committed {
                Ok(Committed::Committed(last)) => {
                    (json!({"answer": "committed", "last": last}), false)
                }
                Ok(Committed::Moved(last)) => (json!({"answer": "moved", "last": last}), false),
                Err(failure) => (failed(failure), false),
            }
        }
        _ => (
            failed(Failure::refused(
                "boom host answers hello, read, commit and end",
            )),
            false,
        ),
    }
}

/// `boom host --store <folder>`: leads boom's stores of the folder until
/// it ends, attached through `accounts`. Not run where another `boom host`
/// runs for the folder.
pub fn run(folder: &Path, accounts: Option<Accounts>) -> Result<(), Failure> {
    run_with_waits(folder, accounts, Waits::default())
}

/// `boom host` as [`run`] runs it, its sends waiting `waits`.
pub fn run_with_waits(
    folder: &Path,
    accounts: Option<Accounts>,
    waits: Waits,
) -> Result<(), Failure> {
    let lock = lock(folder)?;
    let runtime = weir_resident::tasks::runtime(64)
        .map_err(|error| Failure::not_run(format!("no runtime could be made: {error}")))?;
    let answered = runtime.block_on(async {
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let stopping = stop.clone();
        tokio::spawn(async move {
            stopped().await;
            stopping.cancel();
        });
        let listener = bind(folder)?;
        let say = crate::host_log::on_stderr();
        say(&format!(
            "boom host {VERSION} leads the stores of {}",
            folder.display()
        ));
        let mut host = Host::new(folder, accounts, &tasks, &stop);
        host.set_waits(waits);
        host.set_say(say);
        let served = serve(host, listener, IDLE, stop.clone()).await;
        stop.cancel();
        tasks.close();
        tasks.wait().await;
        served
    });
    let _ = std::fs::remove_file(folder.join(SOCKET));
    let _ = lock.unlock();
    drop(lock);
    answered
}

/// Returns once the process is told to stop: an interrupt or a
/// termination.
async fn stopped() {
    let mut terminate =
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(signal) => signal,
            Err(_) => return std::future::pending().await,
        };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminate.recv() => {}
    }
}

/// A command's connection to `boom host`.
pub struct Client {
    reader: BufReader<std::os::unix::net::UnixStream>,
    writer: std::os::unix::net::UnixStream,
}

impl Client {
    /// The `boom host` of the folder `folder`, where one answers its
    /// socket with a `hello` of this boom's version. One of another
    /// version is asked to end, and none answers then.
    pub fn connect(folder: &Path) -> Option<Client> {
        let mut client = Client::reach(folder)?;
        let hello = client
            .ask(&json!({"ask": "hello", "version": VERSION}))
            .ok()?;
        if hello["version"] == VERSION {
            return Some(client);
        }
        let _ = client.ask(&json!({"ask": "end"}));
        drop(client);
        gone(folder);
        None
    }

    /// The socket of the folder `folder`, where something answers it.
    fn reach(folder: &Path) -> Option<Client> {
        let stream = std::os::unix::net::UnixStream::connect(folder.join(SOCKET)).ok()?;
        stream.set_read_timeout(Some(WAIT)).ok()?;
        let reader = BufReader::new(stream.try_clone().ok()?);
        Some(Client {
            reader,
            writer: stream,
        })
    }

    /// The answer of `boom host` to `ask`.
    fn ask(&mut self, ask: &Value) -> Result<Value, Failure> {
        let lost =
            |error: std::io::Error| Failure::not_run(format!("boom host did not answer: {error}"));
        let mut text = ask.to_string();
        text.push('\n');
        self.writer.write_all(text.as_bytes()).map_err(lost)?;
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).map_err(lost)?;
        if read == 0 {
            return Err(Failure::not_run("boom host closed its socket"));
        }
        let answer: Value = serde_json::from_str(&line).map_err(|error| {
            Failure::not_run(format!("boom host's answer is not JSON: {error}"))
        })?;
        match answer["answer"].as_str() {
            Some("refused") => Err(Failure::refused(
                answer["reason"].as_str().unwrap_or_default(),
            )),
            Some("failed") => Err(Failure::not_run(
                answer["reason"].as_str().unwrap_or_default(),
            )),
            _ => Ok(answer),
        }
    }

    /// The rows of `sql` on `drive`'s tables, through `boom host`, with
    /// the number of the newest event its orderer had fixed.
    pub fn read(
        &mut self,
        drive: &str,
        sql: &str,
        binds: &[SqlValue],
    ) -> Result<(Vec<Row>, u64), Failure> {
        let answer = self.ask(&json!({
            "ask": "read",
            "drive": drive,
            "sql": sql,
            "binds": binds,
        }))?;
        let rows = answer["rows"]
            .as_array()
            .map(|rows| {
                rows.iter()
                    .map(|row| Row(row.as_array().cloned().unwrap_or_default()))
                    .collect()
            })
            .unwrap_or_default();
        Ok((rows, answer["fixed"].as_u64().unwrap_or(0)))
    }

    /// Commits `events` to `drive`'s store through `boom host`, at `base`.
    pub fn commit(
        &mut self,
        drive: &str,
        base: u64,
        events: &[crate::entry::Event],
    ) -> Result<Committed, Failure> {
        let events: Vec<Value> = events
            .iter()
            .map(|event| json!({"name": event.name, "args": event.args()}))
            .collect();
        self.commit_raw(drive, base, events)
    }

    /// Commits `events`, each its name and its arguments as they are, to
    /// `drive`'s store through `boom host`, at `base`.
    pub fn commit_raw(
        &mut self,
        drive: &str,
        base: u64,
        events: Vec<Value>,
    ) -> Result<Committed, Failure> {
        let answer = self.ask(&json!({
            "ask": "commit",
            "drive": drive,
            "base": base,
            "events": events,
        }))?;
        let last = answer["last"].as_u64().unwrap_or(0);
        match answer["answer"].as_str() {
            Some("committed") => Ok(Committed::Committed(last)),
            Some("moved") => Ok(Committed::Moved(last)),
            _ => Err(Failure::not_run(format!(
                "boom host gave no answer to a commit: {answer}"
            ))),
        }
    }

    /// Asks `boom host` to end, and returns once it has let its socket
    /// go.
    pub fn end(&mut self, folder: &Path) {
        let _ = self.ask(&json!({"ask": "end"}));
        let _ = self.writer.shutdown(std::net::Shutdown::Both);
        gone(folder);
    }
}

/// Returns once no `boom host` of the folder `folder` answers its
/// socket, or after [`WAIT`].
fn gone(folder: &Path) {
    let until = std::time::Instant::now() + WAIT;
    while std::time::Instant::now() < until {
        if std::os::unix::net::UnixStream::connect(folder.join(SOCKET)).is_err()
            && lock_is_free(folder)
        {
            return;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// Whether no `boom host` holds the folder's lock.
fn lock_is_free(folder: &Path) -> bool {
    let Ok(file) = File::open(folder.join(LOCK)) else {
        return true;
    };
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            true
        }
        Err(_) => false,
    }
}

/// Starts `boom host` for the folder `folder`, the program of this
/// process, as its own process, and returns once it answers or after
/// [`WAIT`].
pub fn start_process(folder: &Path) -> Result<(), Failure> {
    let program = std::env::current_exe()
        .map_err(|error| Failure::not_run(format!("boom cannot name its own program: {error}")))?;
    start_process_of(&program, folder)
}

/// Starts `boom host --store <folder>` as its own process, from the
/// program `program`, and returns once it answers. Its output goes to its
/// log in the folder, `host.log`, and the log of the `boom host` before it
/// is kept as `host.log.1` ([`crate::host_log::take`]).
pub fn start_process_of(program: &Path, folder: &Path) -> Result<(), Failure> {
    let log = crate::host_log::take(folder)?;
    let output = log.try_clone().map_err(|error| {
        Failure::not_run(format!("boom host's log could not be shared: {error}"))
    })?;
    std::process::Command::new(program)
        .arg("host")
        .arg("--store")
        .arg(folder)
        .stdin(std::process::Stdio::null())
        .stdout(output)
        .stderr(log)
        .spawn()
        .map_err(|error| Failure::not_run(format!("boom host could not start: {error}")))?;
    answers(folder)
}

/// Returns once a `boom host` of the folder `folder` answers its socket,
/// or not run after [`WAIT`].
pub fn answers(folder: &Path) -> Result<(), Failure> {
    let until = std::time::Instant::now() + WAIT;
    while std::time::Instant::now() < until {
        if std::os::unix::net::UnixStream::connect(folder.join(SOCKET)).is_ok() {
            return Ok(());
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    Err(Failure::not_run(format!(
        "boom host did not answer at {} within {} seconds",
        folder.join(SOCKET).display(),
        WAIT.as_secs()
    )))
}

/// The reads of a drive's store through `boom host`.
pub struct Hosted {
    client: std::cell::RefCell<Client>,
    drive: String,
}

impl Hosted {
    /// The reads of `drive`'s store through `client`.
    pub fn new(client: Client, drive: &str) -> Hosted {
        Hosted {
            client: std::cell::RefCell::new(client),
            drive: drive.to_owned(),
        }
    }

    /// The number of the newest event that the store's orderer had fixed.
    pub fn fixed(&self) -> Result<u64, Failure> {
        Ok(self
            .client
            .borrow_mut()
            .read(&self.drive, "SELECT 1", &[])?
            .1)
    }

    /// Commits `events` at `base`.
    pub fn commit(&self, base: u64, events: &[crate::entry::Event]) -> Result<Committed, Failure> {
        self.client.borrow_mut().commit(&self.drive, base, events)
    }

    /// Commits `events`, each its name and its arguments as they are, at
    /// `base`.
    pub fn commit_raw(&self, base: u64, events: Vec<Value>) -> Result<Committed, Failure> {
        self.client
            .borrow_mut()
            .commit_raw(&self.drive, base, events)
    }

    /// Asks `boom host` to end, and returns once it has gone.
    pub fn end(&self, folder: &Path) {
        self.client.borrow_mut().end(folder);
    }
}

impl Db for Hosted {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        Ok(self.client.borrow_mut().read(&self.drive, sql, binds)?.0)
    }
}
