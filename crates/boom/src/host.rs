//! `boom host`, boom's resident
//! (boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers):
//! the one process of a host that leads boom's store for each drive that
//! a command asks of it, each opened through `weir-resident`, and synced
//! with the drive's object while an account's `host.toml` names the
//! drive (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//! For such a drive it sends each file that a commit's events list to
//! the cloud before it commits them, and the files of each event that
//! waits to push, until the cloud holds them
//! (boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits),
//! and fetches each file that the store lists and the machine lacks,
//! keeping it once its bytes match its size and fingerprint
//! (boom-host-fetches-each-file-that-a-drive-lacks-and-keeps-it-once-its-bytes-match).
//! A drive that no account holds, whatever its id, syncs with nothing:
//! boom host sends none of its files and fetches none, and they stay in
//! the drive's own `files.sqlite`
//! (a-host-with-no-account-keeps-each-of-its-drives-on-the-host).
//!
//! It listens on `host.sock` in the folder of boom's stores, and speaks
//! JSON lines: a `hello` with boom's version first, then `read`, SQL that
//! reads the tables of a drive's store, which it refuses where a
//! statement writes; `commit`, events at the base the command read,
//! which it commits only where the store's last event is still that base;
//! `look`, whether the store takes events at a commit, which a command
//! asks before a person's key signs, and which commits nothing;
//! `arrive`, a wait of a stated time for the Boom of a drive that this
//! computer joined to come from the cloud ([`crate::arrival`]), and while it
//! is not whole here, each other ask on that drive's store is not run;
//! and `end`, an ask to end or, with `take_over`, to take over. One
//! `boom host` runs for each folder: it holds `host.lock` while it runs.
//! It ends once no ask has come for ten minutes, none is in hand and none
//! of its stores holds an event that waits to sync, when a command's ask to end or to
//! take over passes, and when it is stopped, and it shuts each store
//! before it exits. One that the computer's service manager started, `boom
//! host --managed`, says so in its `hello`, does not end for being idle, and
//! takes the place of one that a command started ([`crate::managed`]).
//!
//! Its run is weir-resident's, with the folder that `--store` names as
//! the resident's state folder: it keeps the newest version that has run
//! as `boom host` in `resident/newest` there, starts none older than it,
//! answers each ask to end or to take over by weir-resident's rule, and
//! ends with weir-resident's one line of why
//! (an-older-client-never-ends-a-newer-resident,
//! a-resident-writes-why-it-ends,
//! one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership). A
//! command reaches it by weir-resident's reach: a newer command has it
//! take over, and an older one, or one of no version, uses it as it is.
//!
//! A send asks the cloud, on a sync token of the drive's store, for an
//! upload of each file that boom host has not sent since it started,
//! [`FILES_PER_ASK`] at a time, puts each file that the cloud does not
//! hold with the bytes that `files.sqlite` keeps, and stops at the first
//! failure. The asks take turns at the host, and no send runs in a turn
//! (a-call-that-can-wait-never-holds-a-queue): a commit with a file to send
//! is checked in one turn, sends with none held, and is committed in a
//! later one, where the store's last event is still its base and no event
//! stopped its tables meanwhile ([`commit`]). So a slow send holds up no
//! other ask, of the same drive or of another. A commit's sends run within
//! [`SEND_BOUND`], and a commit within [`SEND_AGAIN_AFTER`] of a failed
//! send of its drive sends nothing, so a machine that cannot reach the
//! cloud pays for one failed connection a minute. Where the cloud refuses the ask for the sync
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
//! The socket, its `hello` and the reading of each ask stay boom's, as
//! weir-resident leaves them to each tool.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::future::Future;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use livestore_sync_cf::transport;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixListener;
use tokio::sync::OnceCell;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{
    file_downloads, file_uploads, read_attachment, CallError, CallLabels, FileDownload, FileUpload,
    HostKey, KeyError, KeyName, KeyStore, StoreFile, SyncToken, FILES_PER_ASK,
};
use weir_bounded::Halt;
use weir_resident::children::Children;
use weir_resident::health::{CloudSync, SyncHealth};
use weir_resident::run::{Ask, Run, Why};
use weir_resident::store::OpenStore;
use weir_resident::sync::{Attached, AttachedTokens, Backend};
use weir_resident::tasks::{Clock, Tasks};
use weir_resident::version::Reach;
use weir_resident::wake::{Held, Serves, Unwoken, Wake};

use crate::arrival::{Arrival, Arrived, Lacks};
use crate::beginning::{self, Beginning, Gated};
use crate::db::{Db, Row, SqlValue, Stopped};
use crate::elsewhere::Mark;
use crate::files::Files;
use crate::fit::{self, Bodies};
use crate::host_log::{Heard, Say};
use crate::store::{Leading, STORE};
use crate::Failure;

/// The socket that `boom host` listens on, in the folder of boom's stores.
pub const SOCKET: &str = "host.sock";

/// The socket that a command that holds a drive's store alone answers
/// the reads of other commands on, in the store's folder
/// (a-command-that-holds-booms-store-alone-answers-its-reads).
pub const READS: &str = "reads.sock";

/// The socket of `boom host` for the folder of boom's stores `folder`.
pub fn socket(folder: &Path) -> PathBuf {
    folder.join(SOCKET)
}

/// The lock that one `boom host` holds in the folder of boom's stores.
pub const LOCK: &str = "host.lock";

/// The resident's name, as its run's lines name it.
pub const NAME: &str = "boom host";

/// How long `boom host` waits for an ask before it ends, where none of its
/// stores holds an event that waits to sync.
pub const IDLE: Duration = Duration::from_secs(10 * 60);

/// How often `boom host` looks whether it is idle.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// How often `boom host` looks at an arrival that a command waits for.
const ARRIVAL_LOOK: Duration = Duration::from_millis(50);

/// How long a command waits for an answer of `boom host`, and for a
/// `boom host` it starts to answer, or one it asks to end to go.
const WAIT: Duration = Duration::from_secs(30);

/// How often a command looks again at a `boom host` it waits for.
const LOOK_AGAIN: Duration = Duration::from_millis(25);

/// How often a command that waits for the `boom host` that it woke looks
/// whether that one runs still, which can ask the service manager.
const RUNS_LOOK: Duration = Duration::from_millis(250);

/// How long a `boom host` that starts asks again for its folder's lock
/// before it says that another runs. A command holds the lock for an
/// instant only, where it looks whether the folder is free or keeps the
/// log of the `boom host` before, and a `boom host` holds it while it runs.
const LOCK_WAIT: Duration = Duration::from_secs(1);

/// How long a command whose `boom host` ended waits for the next one, once
/// no process holds the folder's lock: the one that takes its place takes
/// the lock well within it ([`crate::managed`]).
const NEXT_WITHIN: Duration = Duration::from_secs(1);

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

/// Who a boom is, as a `hello` names it: the version of the package that
/// installed it, none where the package names none, the tree id of the
/// files it was built from, and the build that made it
/// (a-tool-reads-its-version-from-the-package-that-installed-it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// The package's version, weir-resident's, which orders by SemVer
    /// precedence.
    pub version: Option<crate::version::Version>,
    /// The tree id of the files that the program was built from, which a
    /// `hello` names as `revision`, the word that each boom reads.
    pub revision: String,
    /// The build that made the binary.
    pub build: String,
}

impl Identity {
    /// This process's own: the version beside its executable, and the
    /// revision and the build that its build gave it.
    pub fn own() -> Identity {
        Identity {
            version: crate::version::own(),
            revision: crate::version::tree().to_owned(),
            build: crate::version::build().to_owned(),
        }
    }

    /// The version as a `hello` names it: the empty string for none.
    pub fn word(&self) -> String {
        self.version
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_default()
    }

    /// The three as a `hello` and its answer name them, after `fields`.
    pub fn hello(&self, fields: Value) -> Value {
        let mut hello = fields;
        hello["version"] = json!(self.word());
        hello["revision"] = json!(self.revision);
        hello["build"] = json!(self.build);
        hello
    }
}

impl Default for Identity {
    fn default() -> Identity {
        Identity::own()
    }
}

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
/// weir's store runs its program for a read as a child of boom host, to
/// the read's limit or the halt of the ask, whichever comes first
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
/// The children are owned at the first read, with their records in the
/// folder of boom's stores.
pub struct HostCredentials {
    state: PathBuf,
    tasks: Tasks,
    children: OnceCell<Children>,
}

impl HostCredentials {
    /// The credential store of a boom host whose state folder, the folder
    /// of boom's stores, is `state`.
    pub fn new(state: &Path) -> HostCredentials {
        HostCredentials {
            state: state.to_path_buf(),
            tasks: Tasks::new(),
            children: OnceCell::new(),
        }
    }

    /// weir's store of host keys for this operating system.
    async fn store(&self, halt: &Halt) -> Result<Box<dyn KeyStore>, KeyError> {
        let children = self
            .children
            .get_or_try_init(|| Children::own(&self.state, &self.tasks, 1))
            .await
            .map_err(|error| KeyError::Store {
                run: "the credential store's program".to_owned(),
                why: format!(
                    "boom host could not own its children in {}: {error}",
                    self.state.display()
                ),
            })?;
        weir_attach::credential_store(Arc::new(children.clone()), halt).await
    }
}

impl KeyStore for HostCredentials {
    /// Keeps `key` under `name`, blocking its thread of the runtime while
    /// weir finds the store.
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        let halt = Halt::default();
        let store = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(self.store(&halt))
        })?;
        store.keep(name, key)
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(async move { self.store(halt).await?.read(name, halt).await })
    }
}

/// Where the host's attachments lie, as sluice finds them: flume's
/// accounts folder, each account's `host.toml` in a folder of its own
/// (a-hosts-attachment-lies-in-flumes-configuration-folder), with the
/// store of the host's key and the calls' labels. Only an account's
/// `host.toml` attaches a drive: the host's own `host.toml`, beside the
/// accounts folder, lists the drives that no account holds, and attaches
/// none (a-host-with-no-account-keeps-each-of-its-drives-on-the-host).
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
    /// store, whose children's records lie in `state`, the folder of
    /// boom's stores.
    pub fn at(folder: &Path, state: &Path) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys: Arc::new(HostCredentials::new(state)),
            labels: host_calls(),
        }
    }

    /// The account's `host.toml` that names `drive`: the first of the
    /// accounts, in the order of their folders, that reads and names it
    /// with boom's store among its stores, as weir syncs a store
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive);
    /// none for a drive that no account holds. Every drive is alike, so
    /// boom keeps no rule of its own on which drive never syncs
    /// (a-drive-is-the-same-with-or-without-the-cloud,
    /// a-rule-two-tools-apply-has-one-owner). It reads only the
    /// `host.toml` of each folder under the accounts folder, never the
    /// host's own.
    pub fn naming(&self, drive: &str) -> Option<PathBuf> {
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
                if attachment.syncs(STORE, drive))
            })
    }

    /// Whether an upstream orders `drive`'s entries, so one that it does not
    /// hold can still move: an account's `host.toml` names the drive, or,
    /// for a store that ever synced (`synced`), one does not read, so
    /// nothing says that the drive left its account.
    pub fn orders(&self, drive: &str, synced: bool) -> bool {
        self.naming(drive).is_some() || (synced && !self.unread().is_empty())
    }

    /// Each account's `host.toml` that does not read, in the order of the
    /// accounts' folders.
    pub fn unread(&self) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        let mut unread: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .map(|folder| folder.join(HOST_TOML))
            .filter(|path| read_attachment(path).is_err())
            .collect();
        unread.sort();
        unread
    }

    /// The `host.toml` that names `drive` with its bytes, which tell one
    /// attachment of the drive from the next.
    fn attachment(&self, drive: &str) -> Option<(PathBuf, Vec<u8>)> {
        let path = self.naming(drive)?;
        let bytes = std::fs::read(&path).ok()?;
        Some((path, bytes))
    }

    /// What attaches `drive`'s store, where an account's `host.toml`
    /// names it.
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

/// What `boom host` said of a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Looked {
    /// The store takes the events.
    Takes,
    /// The `boom host` is of a boom before the look, and answers none.
    Unasked,
}

/// How a `boom host` starts its refusal of an ask that it does not know.
const ANSWERS: &str = "boom host answers hello, read,";

/// boom's stores that `boom host` leads, by drive, and the sends and the
/// fetches of each drive whose store syncs with the cloud.
pub struct Host {
    folder: PathBuf,
    accounts: Option<Accounts>,
    stores: HashMap<String, OpenStore>,
    clouds: HashMap<String, Arc<Cloud>>,
    /// The attachment that each store opened with, none for no backend.
    attachments: HashMap<String, Option<(PathBuf, Vec<u8>)>>,
    /// The drives whose store is marked as arriving ([`crate::arrival`]).
    arriving: HashSet<String>,
    /// How the first entry of each open store stands with the cloud.
    beginnings: HashMap<String, Beginning>,
    waits: Waits,
    tasks: TaskTracker,
    stop: CancellationToken,
    say: Say,
    heard: Heard,
    identity: Identity,
    speaks: crate::store::Speaks,
    managed: bool,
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
            attachments: HashMap::new(),
            arriving: HashSet::new(),
            beginnings: HashMap::new(),
            waits: Waits::default(),
            tasks: tasks.clone(),
            stop: stop.clone(),
            say: crate::host_log::nowhere(),
            heard: Heard::default(),
            identity: Identity::own(),
            speaks: crate::store::Speaks::default(),
            managed: false,
        }
    }

    /// Says that the computer's service manager started this `boom host`
    /// and starts it again each time it ends: it then never ends for being
    /// idle, and leads each store that syncs from its start, so it sends the
    /// events that the one before it had not sent
    /// (the-service-manager-starts-each-resident).
    pub fn set_managed(&mut self) {
        self.managed = true;
    }

    /// Opens each store offering the events of `speaks`, in place of each
    /// event of the pinned set: the seam where a test's cloud speaks fewer.
    pub fn set_speaks(&mut self, speaks: crate::store::Speaks) {
        self.speaks = speaks;
    }

    /// Answers each `hello` as `identity`, in place of this process's
    /// own: the seam where a test's host is of a version.
    pub fn set_identity(&mut self, identity: Identity) {
        self.identity = identity;
    }

    /// Says each line of the host's work through `say`, in place of
    /// nowhere.
    pub fn set_say(&mut self, say: Say) {
        self.say = say;
    }

    /// Says what changed in the sync of each store since the last look,
    /// each store whose tables stopped since then, each change of the place
    /// where a drive's rules are signed, and each failure of a drive's sends
    /// and fetches since then.
    pub fn say_what_changed(&mut self) {
        let now = tokio::time::Instant::now();
        let mut lines = Vec::new();
        for (drive, open) in &self.stores {
            lines.extend(self.heard.sync(drive, &open.health(), now));
            // A look that cannot read the tables says nothing of a stop.
            if let Ok(stopped) = Leading::of(open).and_then(|leading| leading.stopped()) {
                lines.extend(self.heard.stop(drive, stopped));
            }
            let mark = Mark::of(&crate::store::Location::new(&self.folder, drive));
            lines.extend(self.heard.mark(drive, mark));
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
    /// host runs: with the backend of the account's `host.toml` that
    /// names the drive, and none for a drive that no account holds. A store
    /// of an attached drive that holds no event is marked as arriving before
    /// its first pull ([`crate::arrival`]), and one that never synced goes
    /// to the cloud only once the cloud's log begins with its first entry
    /// ([`crate::beginning`]).
    pub async fn store(&mut self, drive: &str) -> Result<&OpenStore, Failure> {
        if let Err(failure) = self.open(drive).await {
            (self.say)(&format!(
                "the store of the drive {drive} did not open: {}",
                words(&failure)
            ));
            return Err(failure);
        }
        Ok(&self.stores[drive])
    }

    /// Opens the store of `drive` as [`Host::store`] does, where it is not
    /// open, and leaves it to its caller to say why it did not open.
    async fn open(&mut self, drive: &str) -> Result<(), Failure> {
        if !self.stores.contains_key(drive) {
            let mut opening = crate::store::opening(&self.folder, drive, self.speaks.0);
            let attached = self
                .accounts
                .as_ref()
                .and_then(|accounts| accounts.attached(drive));
            let beginning = Beginning::unlooked();
            opening.attached = attached.clone().map(|attached| Attached {
                tokens: Arc::new(Gated::new(attached.tokens, beginning.clone())),
                ..attached
            });
            let attachment = self
                .accounts
                .as_ref()
                .and_then(|accounts| accounts.attachment(drive));
            let location = crate::store::Location::new(&self.folder, drive);
            if !location.arriving()
                && attached.is_some()
                && crate::arrival::log_is_empty(&location.event_log()) == Some(true)
            {
                crate::arrival::mark(&location)?;
            }
            let open = weir_resident::store::open(opening, &self.tasks, self.stop.child_token())
                .await
                .map_err(|error| Failure::not_run(error.to_string()))?;
            (self.say)(&match open.backend() {
                // boom gives no sync of its own, so its store syncs only
                // as host.toml names, but a store given one syncs alike.
                Backend::Cloud {
                    origin,
                    host: principal,
                }
                | Backend::Given { origin, principal } => format!(
                    "the store of the drive {drive} opened, synced with the cloud at {} as {principal}",
                    origin.as_str()
                ),
                Backend::None => format!(
                    "the store of the drive {drive} opened with no backend: nothing of it leaves this machine"
                ),
            });
            beginning.look(&open)?;
            let attached_now = attached.is_some();
            if let (Backend::Cloud { .. }, Some(attached)) = (open.backend(), attached) {
                let files = Files::at(&crate::store::Location::new(&self.folder, drive).store());
                self.clouds.insert(
                    drive.to_owned(),
                    Arc::new(Cloud::new(open.id(), attached, files)),
                );
            }
            // A log that could not be read before its opening is looked at
            // again here.
            if attached_now && !location.arriving() && head_of(&open) == 0 {
                crate::arrival::mark(&location)?;
            }
            if location.arriving() {
                self.arriving.insert(drive.to_owned());
            }
            self.attachments.insert(drive.to_owned(), attachment);
            self.beginnings.insert(drive.to_owned(), beginning);
            self.stores.insert(drive.to_owned(), open);
        }
        Ok(())
    }

    /// Opens each store of the folder whose drive an account's `host.toml`
    /// names, where it is not open, and opens again each store whose
    /// attachment is another than it opened with. A `boom host` that ends
    /// when idle takes both up at its next start, and a managed one has none.
    /// A store that a command holds alone is opened at a later call.
    async fn lead_synced(&mut self) {
        let Some(accounts) = self.accounts.clone() else {
            return;
        };
        // An account's file that does not read says nothing of its drives.
        if !accounts.unread().is_empty() {
            return;
        }
        let prefix = format!("{STORE}_");
        let mut drives: BTreeSet<String> = self.stores.keys().cloned().collect();
        if let Ok(entries) = std::fs::read_dir(self.folder.join("stores")) {
            drives.extend(entries.filter_map(|entry| {
                let name = entry.ok()?.file_name().into_string().ok()?;
                let drive = name.strip_prefix(&prefix)?.to_owned();
                accounts.naming(&drive).is_some().then_some(drive)
            }));
        }
        for drive in drives {
            let attachment = accounts.attachment(&drive);
            if self.stores.contains_key(&drive) && self.attachments.get(&drive) != Some(&attachment)
            {
                self.close(&drive).await;
            }
            if let Err(failure) = self.open(&drive).await {
                let now = tokio::time::Instant::now();
                let line = self.heard.failed(&drive, "opening", &words(&failure), now);
                if let Some(line) = line {
                    (self.say)(&line);
                }
            }
        }
    }

    /// What this computer holds of the Boom of `drive`, its store opened
    /// where it is not. A store with no entry, or with a part of its log, is
    /// opened again where the drive's attachment is another than it opened
    /// with, so a computer that is attached again waits out no refusal of
    /// the attachment before.
    pub async fn arrival(&mut self, drive: &str) -> Result<Arrival, Failure> {
        self.store(drive).await?;
        self.set_aside_refused().await?;
        let head = head_of(self.store(drive).await?);
        if head > 0 && !self.arriving.contains(drive) {
            return Ok(Arrival::Whole);
        }
        let attachment = self
            .accounts
            .as_ref()
            .and_then(|accounts| accounts.attachment(drive));
        if self.attachments.get(drive) != Some(&attachment) {
            self.close(drive).await;
            self.store(drive).await?;
        }
        self.arrived(drive)
    }

    /// Shuts the store of `drive` and forgets it, so the next ask opens it
    /// anew.
    async fn close(&mut self, drive: &str) {
        self.clouds.remove(drive);
        self.arriving.remove(drive);
        self.attachments.remove(drive);
        self.beginnings.remove(drive);
        if let Some(open) = self.stores.remove(drive) {
            let _ = open.shut().await;
        }
    }

    /// Sets each store aside whose own first entry the cloud refused, as
    /// another begins the drive's log, and opens the drive's Boom in its
    /// place, which then arrives (a-drives-boom-begins-once).
    async fn set_aside_refused(&mut self) -> Result<(), Failure> {
        let refused: Vec<String> = self
            .beginnings
            .iter()
            .filter(|(_, beginning)| beginning.is_another())
            .map(|(drive, _)| drive.clone())
            .collect();
        for drive in refused {
            self.close(&drive).await;
            let location = crate::store::Location::new(&self.folder, &drive);
            let aside = beginning::set_aside(&location, time::OffsetDateTime::now_utc())?;
            (self.say)(&format!(
                "the cloud's log of the drive {drive} begins with another first entry than this computer's store, which is set aside whole in {}",
                aside.display()
            ));
            self.store(&drive).await?;
        }
        Ok(())
    }

    /// The sync of the store of `drive`, where the cloud has not said yet
    /// whether its log begins with the store's first entry, or said since the
    /// last look that it does not, so the store is still to be set aside.
    fn unsaid(&self, drive: &str) -> Option<CloudSync> {
        self.beginnings
            .get(drive)
            .filter(|beginning| beginning.is_unsaid() || beginning.is_another())?;
        match self.stores.get(drive)?.health() {
            SyncHealth::Cloud(sync) => Some(sync),
            SyncHealth::NoBackend => None,
        }
    }

    /// What this computer holds of the Boom of `drive`, whose store is
    /// open. Once the store holds every event that the cloud held, it takes
    /// the store's mark away.
    fn arrived(&mut self, drive: &str) -> Result<Arrival, Failure> {
        let open = &self.stores[drive];
        let head = head_of(open);
        let marked = self.arriving.contains(drive);
        let arrival = match (open.health(), open.backend()) {
            (
                SyncHealth::Cloud(sync),
                Backend::Cloud { origin, .. } | Backend::Given { origin, .. },
            ) => {
                if head > 0 && (!marked || sync.caught_up) {
                    Arrival::Whole
                } else if head == 0 && sync.caught_up && sync.connected {
                    // The mark stays: the cloud's log may take an entry yet.
                    return Ok(Arrival::Empty);
                } else {
                    return Ok(Arrival::Arriving {
                        origin: origin.as_str().to_owned(),
                        sync: Box::new(sync),
                    });
                }
            }
            _ if head == 0 => Arrival::Empty,
            _ if marked => {
                return Err(crate::arrival::part_left(&crate::store::Location::new(
                    &self.folder,
                    drive,
                )))
            }
            _ => Arrival::Whole,
        };
        if marked {
            crate::arrival::unmark(&crate::store::Location::new(&self.folder, drive))?;
            self.arriving.remove(drive);
            if arrival == Arrival::Whole {
                (self.say)(&format!(
                    "the Boom of the drive {drive} arrived whole, to entry {head}"
                ));
            }
        }
        Ok(arrival)
    }

    /// Takes the mark away from each store whose Boom arrived since the
    /// last look.
    pub fn see_arrivals(&mut self) {
        let drives: Vec<String> = self.arriving.iter().cloned().collect();
        for drive in drives {
            if self.stores.contains_key(&drive) {
                // A mark that stays is looked at again at the next look.
                let _ = self.arrived(&drive);
            }
        }
    }

    /// Not run, saying how far it is, while the Boom of `drive` is still
    /// arriving, so no command of any version reads a part of a log or
    /// writes a first entry of its own.
    async fn goes_on(&mut self, drive: &str) -> Result<(), Failure> {
        match self.arrival(drive).await? {
            Arrival::Whole | Arrival::Empty => Ok(()),
            Arrival::Arriving { sync, origin } => Err(Failure::not_run(crate::arrival::words(
                drive, &sync, &origin,
            ))),
        }
    }

    /// The backend of `drive`'s store, where the host holds it.
    pub fn backend(&self, drive: &str) -> Option<Backend> {
        self.stores.get(drive).map(|open| open.backend().clone())
    }

    /// The reads of `drive`'s store.
    async fn leading(&mut self, drive: &str) -> Result<Leading, Failure> {
        Leading::of(self.store(drive).await?)
            .map_err(|_| Failure::not_run(format!("the store of the drive {drive} is shut")))
    }

    /// The rows that `sql`, a statement that reads, gives on `drive`'s
    /// tables, with the number of the newest event that the store's
    /// orderer had fixed: refused where the statement writes.
    pub async fn read(
        &mut self,
        drive: &str,
        sql: &str,
        binds: &[SqlValue],
    ) -> Result<Answered, Failure> {
        let backend = self.store(drive).await?.backend().clone();
        let leading = self.leading(drive).await?;
        let mut answered = read_tables(&leading, sql, binds)?;
        let last = answered.fixed;
        answered.fixed = match backend {
            Backend::None => last,
            Backend::Cloud { .. } | Backend::Given { .. } => {
                let upstream = leading.log().sync_state().borrow().upstream_head.global;
                u64::try_from(upstream).unwrap_or(0).min(last)
            }
        };
        Ok(answered)
    }

    /// The number of the last settled entry of `drive`'s store
    /// ([`Leading::settled`]).
    async fn settled(&mut self, drive: &str) -> Result<u64, Failure> {
        let synced = !matches!(self.store(drive).await?.backend(), Backend::None);
        let leading = self.leading(drive).await?;
        leading.settled(|ever| {
            synced
                || self
                    .accounts
                    .as_ref()
                    .is_some_and(|accounts| accounts.orders(drive, ever))
        })
    }

    /// The store of `drive`, where it takes a commit at `base` now: its last
    /// event, where that is no longer `base`. Refused where the drive's
    /// rules are signed in another place, whatever boom the command is of
    /// ([`crate::elsewhere`]), and not run where the store's tables stopped,
    /// naming the event that stopped them.
    async fn at_base(&mut self, drive: &str, base: u64) -> Result<Option<Committed>, Failure> {
        self.takes_a_write(drive)?;
        let leading = self.leading(drive).await?;
        if let Some(stopped) = leading.stopped()? {
            return Err(Failure::not_run(stopped.words()));
        }
        let last = crate::store::head_entry(&leading)?.0;
        Ok((last != base).then_some(Committed::Moved(last)))
    }

    /// Refused where the rules of `drive` are signed in another place. It
    /// reads the drive's file at each ask, so a file that is laid down,
    /// changed or taken away while the host holds the store counts at once.
    fn takes_a_write(&self, drive: &str) -> Result<(), Failure> {
        crate::elsewhere::takes_a_write(&crate::store::Location::new(&self.folder, drive))
    }

    /// The first step of a commit ([`commit`]): `events` as LiveStore takes
    /// them, with the send that they wait on, or that the store moved.
    async fn checked(
        &mut self,
        drive: &str,
        base: u64,
        events: Vec<(String, Value)>,
    ) -> Result<Checked, Failure> {
        if let Some(moved) = self.at_base(drive, base).await? {
            return Ok(Checked::Answered(moved));
        }
        let files = Files::at(&crate::store::Location::new(&self.folder, drive).store());
        let listed = listed_files(events.iter().map(|(_, args)| args));
        if let Some(fingerprint) = files.first_unkept(listed.iter().map(String::as_str))? {
            return Err(Failure::refused(format!(
                "an event lists the file {fingerprint}, which this machine does not keep beside the store"
            )));
        }
        let checkers = self.store(drive).await?.checkers();
        let inputs = events
            .into_iter()
            .map(|(name, args)| {
                crate::entry::may_commit(&name, args["signed"].as_str().unwrap_or_default())
                    .map_err(Failure::refused)?;
                fit::check_args(&name, &args, Bodies::New, checkers).map_err(Failure::refused)?;
                crate::ledger::raw(&name, args)
                    .ok_or_else(|| Failure::refused(format!("{name} is none of boom's events")))
            })
            .collect::<Result<Vec<_>, Failure>>()?;
        let send = self.clouds.get(drive).and_then(|cloud| {
            let files = cloud.unsent(&listed);
            (!files.is_empty() && cloud.may_send(&self.waits)).then(|| CommitSend {
                cloud: cloud.clone(),
                files,
                bound: self.waits.bound,
            })
        });
        Ok(Checked::ToCommit(inputs, send))
    }

    /// The last step of a commit: writes `inputs` to `drive`'s store, and
    /// gives its last event.
    async fn write(
        &mut self,
        drive: &str,
        inputs: Vec<livestore_schema::EventInput>,
    ) -> Result<Committed, Failure> {
        self.store(drive)
            .await?
            .commit(inputs)
            .await
            .map_err(crate::store::commit_failure)?;
        let leading = self.leading(drive).await?;
        Ok(Committed::Committed(crate::store::head_entry(&leading)?.0))
    }

    /// Whether `drive`'s store takes `events` at a commit, as the cloud
    /// speaks the store: refused, with the commit's words and what to do,
    /// where it does not, or where the drive's rules are signed in another
    /// place. It commits and sends nothing, and holds the
    /// events to no base, since the store may move while a person's key
    /// signs.
    pub async fn look(&mut self, drive: &str, events: &[(String, Value)]) -> Result<(), Failure> {
        self.takes_a_write(drive)?;
        let speaks = self.speaks;
        crate::store::takes(self.store(drive).await?, &speaks.0, events)
    }

    /// Starts a send of the files of the events that wait to push, for
    /// each drive whose store syncs with the cloud, where an event lists a
    /// file that the cloud has neither answered as held nor taken, the
    /// drive's last failed send is at least the wait between sends old,
    /// and no such send of the drive runs. Each runs on the host's tasks
    /// under its stop, with no bound, and records how it ended.
    pub fn send_waiting(&self) {
        for (drive, cloud) in &self.clouds {
            let Some(log) = self.stores.get(drive).and_then(OpenStore::log) else {
                continue;
            };
            let listed = {
                let state = log.sync_state();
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
            let Some(Ok(tables)) = self.stores.get(drive).map(Leading::of) else {
                continue;
            };
            if !cloud.may_fetch(&self.waits) {
                continue;
            }
            let listed = {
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
    /// its object, or is connected to it and still pulls its first log.
    pub fn waits_to_sync(&self) -> bool {
        let pulls = self.arriving.iter().any(|drive| {
            self.stores.get(drive).is_some_and(|open| {
                matches!(open.health(), SyncHealth::Cloud(sync) if sync.connected && !sync.caught_up)
            })
        });
        pulls
            || self.stores.values().any(|open| {
                matches!(open.backend(), Backend::Cloud { .. })
                    && open
                        .log()
                        .is_some_and(|log| !log.sync_state().borrow().pending.is_empty())
            })
    }

    /// Shuts each store, so its locks are free.
    pub async fn shut(&mut self) {
        for (_, open) in self.stores.drain() {
            let _ = open.shut().await;
        }
    }
}

/// The number of the last event of the log of `open`, 0 for none.
fn head_of(open: &OpenStore) -> i64 {
    open.log()
        .map_or(0, |log| log.sync_state().borrow().local_head.global)
}

/// Waits up to `within` for the Boom of `drive` to be whole here, and holds
/// the host only for each look
/// (a-call-that-can-wait-never-holds-a-queue). It ends at once where the
/// cloud says that its log is empty, refuses the drive to this computer, or
/// could not be reached since the ask came. A store that never synced is
/// whole, and the wait on it is for the cloud's word on its first entry
/// ([`crate::beginning`]).
async fn arrive(
    host: &tokio::sync::Mutex<Host>,
    drive: &str,
    within: Duration,
) -> Result<Arrival, Failure> {
    let began = time::OffsetDateTime::now_utc();
    let until = tokio::time::Instant::now() + within.min(crate::arrival::LONGEST);
    loop {
        let (arrival, unsaid) = {
            let mut host = host.lock().await;
            (host.arrival(drive).await?, host.unsaid(drive))
        };
        let sync = match (&arrival, &unsaid) {
            (Arrival::Arriving { sync, .. }, _) => sync.as_ref(),
            (_, Some(sync)) => sync,
            _ => return Ok(arrival),
        };
        let unreached = !sync.connected
            && sync
                .last_error
                .as_ref()
                .is_some_and(|failure| failure.at >= began);
        if sync.token_refusal.is_some() || unreached || tokio::time::Instant::now() >= until {
            return Ok(arrival);
        }
        tokio::time::sleep(ARRIVAL_LOOK).await;
    }
}

/// Leads each store that syncs while a managed `boom host` runs
/// ([`Host::lead_synced`]), looking again each time that the wait between
/// sends has passed, until `ended`.
async fn lead_synced(host: Arc<tokio::sync::Mutex<Host>>, ended: CancellationToken) {
    let between = host.lock().await.waits.between;
    while !ended.is_cancelled() {
        host.lock().await.lead_synced().await;
        tokio::select! {
            () = ended.cancelled() => {}
            () = tokio::time::sleep(between) => {}
        }
    }
}

/// What the first step of a commit found.
enum Checked {
    /// The commit's answer: the store moved.
    Answered(Committed),
    /// The events to write, and the send that they wait on, where a file
    /// that they list is to be sent.
    ToCommit(Vec<livestore_schema::EventInput>, Option<CommitSend>),
}

/// A commit's send of the files that its events list, which holds the
/// drive's state and never the host.
struct CommitSend {
    cloud: Arc<Cloud>,
    files: Vec<String>,
    bound: Duration,
}

impl CommitSend {
    /// Sends the files within the bound, and records how it ended.
    async fn run(self) {
        let halt = Halt::default();
        let sent = tokio::time::timeout(self.bound, self.cloud.send(&self.files, &halt))
            .await
            .unwrap_or_else(|_| {
                Err(weir_bounded::stopped(
                    "the sends of a commit",
                    "the cloud",
                    self.bound,
                ))
            });
        self.cloud.ended(&sent);
    }
}

/// Commits `events`, each its name and its arguments, to the store of
/// `drive` that `host` leads, where its last event is still `base`: the
/// store moved otherwise, and nothing is committed. Not run where the
/// store's tables stopped, naming the event that stopped them. Refused, and
/// nothing committed, where an event is none that boom commits
/// ([`crate::entry::may_commit`]), does not pass the check of a new entry
/// ([`crate::fit`]) or lists a file that this machine does not keep beside
/// the store.
///
/// For a store that syncs with the cloud, it first sends each file that the
/// events list and the host has not sent, so the store pushes each event
/// after its files. It holds the host for no part of that send, so each
/// other ask is answered meanwhile
/// (a-call-that-can-wait-never-holds-a-queue): it takes the host again for
/// the write, and looks again at the stop and at the base, right before it.
/// A commit with nothing to send holds the host once.
///
/// The first entry of a store that syncs with the cloud goes to the cloud
/// before this machine's store holds it ([`offer_first`]).
pub async fn commit(
    host: &tokio::sync::Mutex<Host>,
    drive: &str,
    base: u64,
    events: Vec<(String, Value)>,
) -> Result<Committed, Failure> {
    let mut held = host.lock().await;
    let (inputs, send) = match held.checked(drive, base, events).await? {
        Checked::Answered(answered) => return Ok(answered),
        Checked::ToCommit(inputs, send) => (inputs, send),
    };
    let first = base == 0 && held.clouds.contains_key(drive);
    if send.is_none() && !first {
        return held.write(drive, inputs).await;
    }
    drop(held);
    if let Some(send) = send {
        send.run().await;
    }
    let (base, inputs) = if first {
        let mut inputs = inputs.into_iter();
        let Some(input) = inputs.next() else {
            return Ok(Committed::Committed(0));
        };
        if let Some(moved) = offer_first(host, drive, input).await? {
            return Ok(moved);
        }
        (1, inputs.collect())
    } else {
        (base, inputs)
    };
    let mut held = host.lock().await;
    if inputs.is_empty() {
        let leading = held.leading(drive).await?;
        return Ok(Committed::Committed(crate::store::head_entry(&leading)?.0));
    }
    if let Some(moved) = held.at_base(drive, base).await? {
        return Ok(moved);
    }
    held.write(drive, inputs).await
}

/// Writes `input` as the first entry of the log of `drive`, whose store
/// syncs with the cloud: it offers the entry to the cloud as its log's
/// first, and this machine's store takes it from there. The cloud takes one
/// first entry, so where another computer's came first, this one is in no
/// log, and the store has moved to the other's. LiveStore's own push would
/// write it after the other's instead
/// (a-drives-boom-begins-once).
///
/// None once the store holds it, where the store moved otherwise. The log
/// tells which, and not the answer to the offer, which may be lost once the
/// cloud took it. It holds the host only for each look.
async fn offer_first(
    host: &tokio::sync::Mutex<Host>,
    drive: &str,
    input: livestore_schema::EventInput,
) -> Result<Option<Committed>, Failure> {
    let until = tokio::time::Instant::now() + crate::arrival::LONGEST;
    let (name, args) = input.into_parts();
    let signed = args["signed"].clone();
    let (cloud, url, event) = {
        let mut held = host.lock().await;
        held.look(drive, &[(name.clone(), args.clone())]).await?;
        let open = held.store(drive).await?;
        let (Backend::Cloud { origin, .. } | Backend::Given { origin, .. }) = open.backend() else {
            return Err(Failure::not_run(format!(
                "the store of the drive {drive} does not sync with the cloud any more: run the command again"
            )));
        };
        let url = weir_resident::sync::url_of(origin)
            .map_err(|error| Failure::not_run(error.to_string()))?;
        let event = transport::GlobalEvent {
            name,
            args,
            seq_num: 1,
            parent_seq_num: 0,
            client_id: open.client_id().to_owned(),
            session_id: weir_resident::store::SESSION.to_owned(),
        };
        (held.clouds[drive].clone(), url, event)
    };
    let offered = tokio::time::timeout(crate::arrival::WAIT, cloud.offer(url.as_str(), event))
        .await
        .unwrap_or(Offered::Unanswered);
    loop {
        let mut held = host.lock().await;
        let arrival = held.arrival(drive).await?;
        if arrival == Arrival::Whole {
            let leading = held.leading(drive).await?;
            let first = leading
                .rows("SELECT signed FROM acts WHERE seq = 1", &[])?
                .into_iter()
                .next()
                .map(|row| row.get::<String>(0))
                .transpose()?;
            if first.as_deref() == signed.as_str() {
                return Ok(None);
            }
            return Ok(Some(Committed::Moved(
                crate::store::head_entry(&leading)?.0,
            )));
        }
        drop(held);
        let waits = offered != Offered::Unanswered
            || matches!(&arrival, Arrival::Arriving { sync, .. } if Lacks::of(sync) == Lacks::Coming);
        if !waits {
            return Err(Failure::refused(crate::arrival::UNREACHED));
        }
        if tokio::time::Instant::now() >= until {
            return Err(Failure::not_run(format!(
                "the cloud holds the first entry of the drive {drive}, and it has not come to this computer yet: run the command again in a moment"
            )));
        }
        tokio::time::sleep(ARRIVAL_LOOK).await;
    }
}

/// What the cloud answered to the offer of a log's first entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Offered {
    /// It took the entry.
    Taken,
    /// Its log has a first entry already.
    Another,
    /// Nothing, or not whether it took the entry.
    Unanswered,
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

    /// Offers `event` to the cloud as the first event of the store's log, on
    /// a socket of its own to `url`, the address of the store's sync.
    async fn offer(self: Arc<Self>, url: &str, event: transport::GlobalEvent) -> Offered {
        let Ok(token) = self.token(&Halt::default()).await else {
            return Offered::Unanswered;
        };
        let Ok(client) = beginning::socket(url, &self.store_id, token.token()).await else {
            return Offered::Unanswered;
        };
        let pushed = client.push(vec![event], None).await;
        client.close();
        match pushed {
            Ok(()) => Offered::Taken,
            Err(transport::SyncError::ServerAhead { .. }) => Offered::Another,
            Err(_) => Offered::Unanswered,
        }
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

/// The rows that `sql`, a statement that reads, gives on the tables of
/// `leading`, with the number of the last event that they hold and the event
/// that stopped them: refused where the statement writes. It reads the last
/// event before the rows, so it never names one that the rows lack.
pub(crate) fn read_tables(
    leading: &Leading,
    sql: &str,
    binds: &[SqlValue],
) -> Result<Answered, Failure> {
    let fixed = crate::store::head_entry(leading)?.0;
    Ok(Answered {
        rows: leading.rows(sql, binds)?,
        fixed,
        settled: None,
        stopped: leading.stopped()?,
    })
}

/// What a `read` asks of a drive's tables.
pub(crate) struct Reading {
    /// The statement, which reads.
    pub(crate) sql: String,
    /// Its binds.
    pub(crate) binds: Vec<SqlValue>,
    /// Whether it asks for the last settled entry too.
    pub(crate) settled: bool,
}

/// What a read of a drive's tables gives.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    /// The rows.
    pub rows: Vec<Row>,
    /// The newest event that the store's orderer had fixed, among those
    /// that the tables hold.
    pub fixed: u64,
    /// The last settled entry, read before the rows, where the read asks
    /// for it.
    pub settled: Option<u64>,
    /// The event that stopped the tables, where one did.
    pub stopped: Option<Stopped>,
}

/// The answer to `ask` where it is a `hello` or a `read`, as `boom host`
/// and a command that holds a store alone both give it: a `hello` with
/// the version, the revision and the build of `identity`, and for a `read`
/// the rows, the newest fixed event and the event that stopped the tables,
/// that `read` gives for the ask's drive, statement and binds, and
/// `settled`, the last settled entry, where the ask holds `settled`. None
/// for any other ask.
pub(crate) async fn hello_or_read<Read, Fut>(
    ask: &Value,
    identity: &Identity,
    read: Read,
) -> Option<Value>
where
    Read: FnOnce(String, Reading) -> Fut,
    Fut: std::future::Future<Output = Result<Answered, Failure>>,
{
    match ask["ask"].as_str() {
        Some("hello") => Some(identity.hello(json!({"answer": "hello"}))),
        Some("read") => {
            let drive = ask["drive"]
                .as_str()
                .unwrap_or(crate::store::LOCAL)
                .to_owned();
            let reading = Reading {
                sql: ask["sql"].as_str().unwrap_or_default().to_owned(),
                binds: serde_json::from_value(ask["binds"].clone()).unwrap_or_default(),
                settled: ask["settled"].as_bool().unwrap_or(false),
            };
            Some(match read(drive, reading).await {
                Ok(answered) => {
                    let mut answer = json!({
                        "answer": "rows",
                        "rows": answered.rows.into_iter().map(|row| Value::Array(row.0)).collect::<Vec<_>>(),
                        "fixed": answered.fixed,
                        "stopped": answered.stopped,
                    });
                    if let Some(settled) = answered.settled {
                        answer["settled"] = json!(settled);
                    }
                    answer
                }
                Err(failure) => failed(failure),
            })
        }
        _ => None,
    }
}

/// The answer that gives `failure`: refused, or failed where the ask was
/// not run.
pub(crate) fn failed(failure: Failure) -> Value {
    match failure {
        Failure::Refused(why) => json!({"answer": "refused", "reason": why}),
        Failure::NotRun(why) => json!({"answer": "failed", "reason": why}),
    }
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

/// Takes the lock of the folder `folder` with no wait: not run where
/// another holds it.
pub fn lock(folder: &Path) -> Result<File, Failure> {
    lock_within(folder, Duration::ZERO)
}

/// Takes the lock of the folder `folder`, so one `boom host` runs for it,
/// asking again for up to `within` where another holds it: not run where
/// one holds it still.
fn lock_within(folder: &Path, within: Duration) -> Result<File, Failure> {
    let file = lock_file(folder)?;
    let until = std::time::Instant::now() + within;
    while !try_lock(&file, folder)? {
        if std::time::Instant::now() >= until {
            return Err(Failure::not_run(format!(
                "a boom host runs for the folder {}",
                folder.display()
            )));
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    Ok(file)
}

/// The lock's file of the folder `folder`, open and not locked, with the
/// folder made where it is not.
pub(crate) fn lock_file(folder: &Path) -> Result<File, Failure> {
    std::fs::create_dir_all(folder).map_err(|error| {
        Failure::not_run(format!(
            "the folder {} could not be made: {error}",
            folder.display()
        ))
    })?;
    let path = folder.join(LOCK);
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|error| {
            Failure::not_run(format!(
                "the lock {} could not be opened: {error}",
                path.display()
            ))
        })
}

/// Whether `file`, the lock's file of the folder `folder`, is locked now by
/// this process: false where another holds the lock.
pub(crate) fn try_lock(file: &File, folder: &Path) -> Result<bool, Failure> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(Failure::not_run(format!(
            "the lock {} could not be taken: {error}",
            folder.join(LOCK).display()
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

/// The asks of `boom host`: how many are in hand, and when the last came
/// or was answered. A send holds no turn at the host, so this count is what
/// keeps the host from ending as idle before it answers a commit that sends.
struct Asks {
    in_hand: usize,
    last: tokio::time::Instant,
}

type Asked = Arc<std::sync::Mutex<Asks>>;

/// One ask in hand, from its line to its answer's.
struct InHand(Asked);

impl InHand {
    fn of(asked: &Asked) -> InHand {
        let mut asks = asked.lock().unwrap_or_else(PoisonError::into_inner);
        asks.in_hand += 1;
        asks.last = tokio::time::Instant::now();
        drop(asks);
        InHand(asked.clone())
    }
}

impl Drop for InHand {
    fn drop(&mut self) {
        let mut asks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asks.in_hand -= 1;
        asks.last = tokio::time::Instant::now();
    }
}

/// The [`Why`] of the ask to end or to take over that passed, which a
/// connection keeps for the serve to end the run with.
type Passed = Arc<std::sync::Mutex<Option<Why>>>;

/// The run that each connection answers its asks to end by. Its log
/// writes from one thread at a time.
type Shared = Arc<std::sync::Mutex<Run>>;

/// Where `boom host` writes its lines, its run's among them: its standard
/// error, which the command that starts it gives `host.log`, or what a
/// test gives. Each write is whole, so lines of two writers never mix.
#[derive(Clone)]
pub struct Log(Arc<std::sync::Mutex<Box<dyn Write + Send>>>);

impl Log {
    /// The process's standard error.
    pub fn stderr() -> Log {
        Log::to(std::io::stderr())
    }

    /// `writer`, as a test gives it.
    pub fn to(writer: impl Write + Send + 'static) -> Log {
        Log(Arc::new(std::sync::Mutex::new(Box::new(writer))))
    }

    /// Says each line of the host's work on this log, after its time in
    /// UTC and `boom host:`.
    pub fn say(&self) -> Say {
        let log = self.clone();
        Arc::new(move |words| {
            let line = crate::host_log::line(time::OffsetDateTime::now_utc(), words);
            let mut writer = log.writer();
            let _ = writer
                .write_all(line.as_bytes())
                .and_then(|()| writer.flush());
        })
    }

    fn writer(&self) -> MutexGuard<'_, Box<dyn Write + Send>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.writer().write(bytes)
    }

    fn write_all(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.writer().write_all(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.writer().flush()
    }
}

/// Who `boom host` is and where it writes its lines: the version, the
/// revision and the build that its `hello` and its run name, and its log.
/// [`Resident::own`] is this process's own on its standard error; a test
/// gives a host its version and its log here, as [`Identity`] is a
/// command's seam.
#[derive(Clone)]
pub struct Resident {
    /// Who the host is.
    pub identity: Identity,
    /// Where it writes its lines.
    pub log: Log,
    /// Whether the computer's service manager started it
    /// ([`crate::managed`]).
    pub managed: bool,
}

impl Resident {
    /// This process's own, on its standard error.
    pub fn own() -> Resident {
        Resident {
            identity: Identity::own(),
            log: Log::stderr(),
            managed: false,
        }
    }

    /// The run of this resident in the state folder `folder`, which the
    /// caller holds the lock of: weir-resident's start, which refuses a
    /// host older than the newest version that has run there, writing
    /// why to the log, and raises the record otherwise
    /// (an-older-client-never-ends-a-newer-resident). Not run, with
    /// weir-resident's words, where it refuses.
    pub fn start(&self, folder: &Path) -> Result<Run, Failure> {
        Run::start(
            folder,
            NAME,
            &self.identity.word(),
            Clock::system(),
            Box::new(self.log.clone()),
        )
        .map_err(|error| Failure::not_run(error.to_string()))
    }
}

/// Serves `host` on `listener` as the run `run` until it is stopped, a
/// command's ask to end or to take over passes, or, where no service manager
/// started it, no ask has come for `idle`, none is in hand and none of its
/// stores holds an event that waits to sync; then
/// shuts each store and ends the run with its one line of why
/// (a-resident-writes-why-it-ends). At each look it starts the sends of
/// the files of the events that wait to push ([`Host::send_waiting`]) and
/// the fetches of the files that each drive lacks
/// ([`Host::fetch_lacking`]).
pub async fn serve(
    host: Host,
    run: Run,
    listener: UnixListener,
    idle: Duration,
    stop: CancellationToken,
) -> Result<(), Failure> {
    serve_while(host, run, listener, idle, stop, Host::waits_to_sync).await
}

/// Serves `host` as [`serve`] does, with `waits` telling whether one of
/// its stores holds an event that waits to sync: the seam where a test
/// stands in for the object that takes the event.
///
/// The run ends with the [`Why`] of its end: [`Why::Idle`] with `idle`; a
/// [`Why::Signal`] with the number of the signal that came, an interrupt
/// or a termination; the `Why` of an ask to end or to take over that
/// passed; or, where its caller cancels `stop` with no signal, as a
/// test's caller does, [`Why::Error`] with words that say so. boom says
/// none of its own words of an end.
pub async fn serve_while(
    host: Host,
    run: Run,
    listener: UnixListener,
    idle: Duration,
    stop: CancellationToken,
    waits: impl Fn(&Host) -> bool,
) -> Result<(), Failure> {
    let managed = host.managed;
    let host = Arc::new(tokio::sync::Mutex::new(host));
    let run: Shared = Arc::new(std::sync::Mutex::new(run));
    let asked: Asked = Arc::new(std::sync::Mutex::new(Asks {
        in_hand: 0,
        last: tokio::time::Instant::now(),
    }));
    let passed: Passed = Arc::default();
    let ended = stop.child_token();
    let connections = TaskTracker::new();
    if managed {
        connections.spawn(lead_synced(host.clone(), ended.clone()));
    }
    let mut look = tokio::time::interval(LOOK_EVERY);
    let signal = stopped();
    tokio::pin!(signal);
    let why = loop {
        tokio::select! {
            () = ended.cancelled() => break None,
            number = &mut signal => break Some(Why::Signal(number)),
            accepted = listener.accept() => {
                if let Ok((stream, _)) = accepted {
                    connections.spawn(connection(
                        host.clone(),
                        stream,
                        asked.clone(),
                        ended.clone(),
                        run.clone(),
                        passed.clone(),
                        managed,
                    ));
                }
            }
            _ = look.tick() => {
                // A command holds the host while it reads and while it
                // writes: this look then starts no send and no fetch.
                if let Ok(mut host) = host.try_lock() {
                    if let Err(Failure::Refused(why) | Failure::NotRun(why)) =
                        host.set_aside_refused().await
                    {
                        (host.say)(&why);
                    }
                    host.see_arrivals();
                    host.send_waiting();
                    host.fetch_lacking();
                    host.say_what_changed();
                }
                let is_idle = {
                    let asks = asked.lock().unwrap_or_else(PoisonError::into_inner);
                    asks.in_hand == 0 && asks.last.elapsed() >= idle
                };
                if is_idle && !managed && !waits(&*host.lock().await) {
                    break Some(Why::Idle(idle));
                }
            }
        }
    };
    let why = why
        .or_else(|| passed.lock().unwrap_or_else(PoisonError::into_inner).take())
        .unwrap_or_else(|| Why::Error("its caller stopped it with no signal".to_owned()));
    begin_end(&run);
    ended.cancel();
    connections.close();
    connections.wait().await;
    host.lock().await.shut().await;
    if let Some(run) =
        Arc::into_inner(run).map(|run| run.into_inner().unwrap_or_else(PoisonError::into_inner))
    {
        // Where the log does not take the line, the run's mark stays, and
        // the next start says that this run ended with no line.
        let _ = run.end(why);
    }
    Ok(())
}

/// Names this process in `resident/ending` as one that ends, before it
/// answers no more: it still finishes the asks in hand, and a wake in that
/// time waits for its end and starts the next one, and never takes it for a
/// `boom host` that runs.
fn begin_end(run: &Shared) {
    // Where the file does not take it, the run ends all the same, and its
    // end writes the file again.
    let _ = run
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .begin_end();
}

/// Answers the asks of one connection, one line each, until it closes or
/// an ask to end or to take over passes. The client's process id is read
/// from the socket's peer credentials, and the version of an ask that
/// names none is the version that the connection's `hello` named.
async fn connection(
    host: Arc<tokio::sync::Mutex<Host>>,
    stream: tokio::net::UnixStream,
    asked: Asked,
    ended: CancellationToken,
    run: Shared,
    passed: Passed,
    managed: bool,
) {
    let pid = stream
        .peer_cred()
        .ok()
        .and_then(|cred| cred.pid())
        .and_then(|pid| u32::try_from(pid).ok())
        .unwrap_or(0);
    let (read, mut write) = stream.into_split();
    let mut lines = tokio::io::BufReader::new(read).lines();
    let mut hello: Option<String> = None;
    loop {
        let line = tokio::select! {
            () = ended.cancelled() => return,
            line = lines.next_line() => line,
        };
        let Ok(Some(line)) = line else {
            return;
        };
        let _in_hand = InHand::of(&asked);
        let (answer, why) = match serde_json::from_str::<Value>(&line) {
            Ok(ask) if ask["ask"] == "end" => {
                let run = run.lock().unwrap_or_else(PoisonError::into_inner);
                end(&run, managed, &ask, hello.as_deref(), pid)
            }
            Ok(ask) => {
                if ask["ask"] == "hello" {
                    hello = Some(ask["version"].as_str().unwrap_or_default().to_owned());
                }
                (answer(&host, &ask).await, None)
            }
            Err(_) => (failed(Failure::refused("an ask is one JSON object")), None),
        };
        let mut text = answer.to_string();
        text.push('\n');
        if write.write_all(text.as_bytes()).await.is_err() {
            return;
        }
        if let Some(why) = why {
            *passed.lock().unwrap_or_else(PoisonError::into_inner) = Some(why);
            begin_end(&run);
            ended.cancel();
            return;
        }
    }
}

/// The answer of the run `run` to the ask `end` of a client of the process
/// id `pid`: with `take_over`, an ask to take over, and else an ask to
/// end, of the version that the ask names, else the version that the
/// connection's `hello` named, `hello`. weir-resident's run passes or
/// refuses it (an-older-client-never-ends-a-newer-resident): a pass
/// answers `ending`, with the [`Why`] that the run ends with, and a
/// refusal answers why, and the host runs on.
///
/// An ask that names `managed` comes from a `boom host` that the service
/// manager started. It ends one that a command started and that is not
/// newer, and one that a service manager started, which is `managed`, only
/// where that one is older, so no two of one version end each other.
fn end(
    run: &Run,
    managed: bool,
    ask: &Value,
    hello: Option<&str>,
    pid: u32,
) -> (Value, Option<Why>) {
    let version = ask["version"]
        .as_str()
        .or(hello)
        .unwrap_or_default()
        .to_owned();
    let by_service = ask["managed"].as_bool() == Some(true);
    let ask = if ask["take_over"].as_bool() == Some(true) || (managed && by_service) {
        Ask::TakeOver { version }
    } else {
        Ask::End { version, pid }
    };
    match run.answer(&ask) {
        Ok(why) => (json!({"answer": "ending"}), Some(why)),
        Err(refused) => (failed(Failure::refused(refused.to_string())), None),
    }
}

/// The events that the ask `ask` gives, each its name and its arguments.
fn events_of(ask: &Value) -> Vec<(String, Value)> {
    ask["events"]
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
        .unwrap_or_default()
}

/// The answer to the ask `ask` that is not `end`.
async fn answer(host: &tokio::sync::Mutex<Host>, ask: &Value) -> Value {
    let (identity, managed) = {
        let host = host.lock().await;
        (host.identity.clone(), host.managed)
    };
    let read = |drive: String, asks: Reading| async move {
        let mut host = host.lock().await;
        host.goes_on(&drive).await?;
        let settled = match asks.settled {
            true => Some(host.settled(&drive).await?),
            false => None,
        };
        let answered = host.read(&drive, &asks.sql, &asks.binds).await?;
        Ok(Answered {
            settled,
            ..answered
        })
    };
    if let Some(mut answer) = hello_or_read(ask, &identity, read).await {
        if managed && ask["ask"] == "hello" {
            answer["managed"] = json!(true);
        }
        return answer;
    }
    let drive = ask["drive"]
        .as_str()
        .unwrap_or(crate::store::LOCAL)
        .to_owned();
    match ask["ask"].as_str() {
        Some("commit") => {
            let base = ask["base"].as_u64().unwrap_or(0);
            if let Err(failure) = host.lock().await.goes_on(&drive).await {
                return failed(failure);
            }
            match commit(host, &drive, base, events_of(ask)).await {
                Ok(Committed::Committed(last)) => json!({"answer": "committed", "last": last}),
                Ok(Committed::Moved(last)) => json!({"answer": "moved", "last": last}),
                Err(failure) => failed(failure),
            }
        }
        Some("look") => {
            let mut host = host.lock().await;
            let looked = match host.goes_on(&drive).await {
                Ok(()) => host.look(&drive, &events_of(ask)).await,
                still => still,
            };
            match looked {
                Ok(()) => json!({"answer": "takes"}),
                Err(failure) => failed(failure),
            }
        }
        Some("arrive") => {
            let within = Duration::from_millis(ask["within_ms"].as_u64().unwrap_or(0));
            match arrive(host, &drive, within).await {
                Ok(Arrival::Whole) => json!({"answer": "whole"}),
                Ok(Arrival::Empty) => json!({"answer": "empty"}),
                Ok(Arrival::Arriving { sync, origin }) => json!({
                    "answer": "lacks",
                    "why": Lacks::of(&sync).word(),
                    "words": crate::arrival::words(&drive, &sync, &origin),
                }),
                Err(failure) => failed(failure),
            }
        }
        _ => failed(Failure::refused(format!(
            "{ANSWERS} look, arrive, commit and end"
        ))),
    }
}

/// `boom host --store <folder>`: leads boom's stores of the folder until
/// it ends, attached through `accounts`. Not run where another `boom host`
/// runs for the folder, or where it is older than the newest version that
/// has run as `boom host` there.
pub fn run(folder: &Path, accounts: Option<Accounts>) -> Result<(), Failure> {
    run_with_waits(folder, accounts, Waits::default())
}

/// `boom host` as [`run`] runs it, its sends waiting `waits`.
pub fn run_with_waits(
    folder: &Path,
    accounts: Option<Accounts>,
    waits: Waits,
) -> Result<(), Failure> {
    run_as(folder, accounts, waits, &Resident::own())
}

/// `boom host` as [`run_with_waits`] runs it, as the resident `resident`:
/// its version and its log, the seam where a test's host is of a version.
/// It asks for the folder's lock for up to [`LOCK_WAIT`], so a command that
/// holds the lock for an instant does not keep it from starting.
/// Once it holds the folder's lock, it starts weir-resident's run with the
/// folder as its state folder, which refuses a host older than the newest
/// version that has run there, writing why, and binds no socket then
/// (an-older-client-never-ends-a-newer-resident). Where it fails after the
/// run's start, the run ends with the failure's words.
pub fn run_as(
    folder: &Path,
    accounts: Option<Accounts>,
    waits: Waits,
    resident: &Resident,
) -> Result<(), Failure> {
    let lock = lock_within(folder, LOCK_WAIT)?;
    run_on(lock, folder, accounts, waits, resident)
}

/// `boom host` as [`run_as`] runs it, once it holds the folder's lock,
/// `lock`, which it lets go as it ends.
pub(crate) fn run_on(
    lock: File,
    folder: &Path,
    accounts: Option<Accounts>,
    waits: Waits,
    resident: &Resident,
) -> Result<(), Failure> {
    let runtime = weir_resident::tasks::runtime(64)
        .map_err(|error| Failure::not_run(format!("no runtime could be made: {error}")))?;
    let answered = runtime.block_on(async {
        let run = resident.start(folder)?;
        let listener = match bind(folder) {
            Ok(listener) => listener,
            Err(failure) => {
                let _ = run.end(Why::Error(words(&failure)));
                return Err(failure);
            }
        };
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let say = resident.log.say();
        say(&first_line(&resident.identity, folder));
        let mut host = Host::new(folder, accounts, &tasks, &stop);
        host.set_identity(resident.identity.clone());
        host.set_waits(waits);
        host.set_say(say);
        if resident.managed {
            host.set_managed();
        }
        let served = serve(host, run, listener, IDLE, stop.clone()).await;
        stop.cancel();
        tasks.close();
        tasks.wait().await;
        served
    });
    let _ = std::fs::remove_file(socket(folder));
    let _ = lock.unlock();
    drop(lock);
    answered
}

/// Returns once the process is told to stop, with the number of the
/// signal that told it: an interrupt or a termination. Never, where the
/// signals cannot be listened for.
async fn stopped() -> i32 {
    use tokio::signal::unix::{signal, SignalKind};
    let (interrupt, terminate) = (SignalKind::interrupt(), SignalKind::terminate());
    let (Ok(mut interrupted), Ok(mut terminated)) = (signal(interrupt), signal(terminate)) else {
        return std::future::pending().await;
    };
    tokio::select! {
        _ = interrupted.recv() => interrupt.as_raw_value(),
        _ = terminated.recv() => terminate.as_raw_value(),
    }
}

/// The first line of `boom host`'s log: its version, `of no version`
/// where its package names none, its tree and its folder.
pub fn first_line(identity: &Identity, folder: &Path) -> String {
    let version = identity
        .version
        .as_ref()
        .map_or_else(|| "of no version".to_owned(), ToString::to_string);
    format!(
        "boom host {version}, tree {}, leads the stores of {}",
        identity.revision,
        folder.display()
    )
}

/// A command's connection to `boom host`, or to the command that holds a
/// store alone.
pub struct Client {
    reader: BufReader<std::os::unix::net::UnixStream>,
    writer: std::os::unix::net::UnixStream,
    /// Who answers: `boom host`, or the command that holds the store.
    answerer: &'static str,
    /// Whether the connection was lost: an ask that could not be written,
    /// or whose answer did not come.
    lost: bool,
    /// Whether the other end closed the connection. A `boom host` answers
    /// each ask that it has begun before it closes one, and an answer that
    /// only did not come in time leaves this false.
    closed: bool,
    /// Whether the `hello` said that a service manager started the
    /// `boom host`.
    managed: bool,
}

/// What a command found at the socket of `boom host`.
pub enum Found {
    /// A `boom host` to use as it is, with what the command says of it, if
    /// anything.
    Answers(Client, Option<String>),
    /// None, and the command may start one.
    Silent,
    /// None, since the older one that a command started has ended at this
    /// command's ask. The command starts one in its place, a read too
    /// (the-service-manager-starts-each-resident).
    Ended,
    /// None, and the command starts none, for the reason in these words: the
    /// one that ended at its ask was started by the service manager, which
    /// started no other in time (the-service-manager-starts-each-resident).
    StartsNone(String),
    /// The command may not open the socket, as these words say, so one may
    /// run, and the command starts none.
    ShutOff(String),
}

/// What a socket answered to a `hello`.
pub enum Greeted {
    /// A process of the command's version and revision, on this
    /// connection.
    Answers(Client),
    /// A process of any other version or revision, on this connection,
    /// with the version that its `hello` named, empty for none.
    Another(Client, String),
    /// No process answered.
    Silent,
}

impl Client {
    /// The process that answers the socket `socket` to a command of
    /// `identity`: `boom host` on `host.sock`, or the command that holds a
    /// store alone on its `reads.sock`. A `boom host` of another version
    /// or revision is reached by weir-resident's reach, against the newest
    /// version that has run as `boom host` in the socket's folder: a
    /// command newer than it, and not older than that newest, asks it one
    /// time to take over, and none answers once it has gone; any other
    /// command uses it as it is, and asks it nothing that ends it
    /// (an-older-client-never-ends-a-newer-resident). A `boom host` that
    /// refuses the take-over runs on, and answers as it is. A holder
    /// answers only where it is of the command's version and revision, and
    /// is a command and no resident, so it is asked nothing more otherwise.
    pub fn connect(socket: &Path, identity: &Identity) -> Option<Client> {
        match Client::find(socket, identity) {
            Found::Answers(client, _) => Some(client),
            Found::Silent | Found::Ended | Found::StartsNone(_) | Found::ShutOff(_) => None,
        }
    }

    /// What answers the socket `socket`, as [`Client::connect`] reaches it.
    /// Where the `boom host` that took the connection ends before it answers
    /// the `hello`, the command waits for the one that takes its place
    /// ([`crate::managed`]).
    pub fn find(socket: &Path, identity: &Identity) -> Found {
        Client::find_within(socket, identity, WAIT)
    }

    /// [`Client::find`], waiting up to `within` for the `boom host` that
    /// follows one that ended.
    pub fn find_within(socket: &Path, identity: &Identity, within: Duration) -> Found {
        let until = std::time::Instant::now() + within;
        let folder = socket.parent().filter(|_| is_hosts(socket));
        loop {
            let (greeted, closed) = Client::greeted(socket, identity);
            return match (greeted, folder) {
                (Greeted::Answers(client), _) => Found::Answers(client, None),
                (Greeted::Another(client, theirs), Some(folder)) => {
                    client.reached(folder, identity, &theirs, until)
                }
                (Greeted::Silent, Some(folder)) if closed && follows(folder, until) => continue,
                (Greeted::Silent, Some(_)) => {
                    shut_off(socket).map_or(Found::Silent, Found::ShutOff)
                }
                (Greeted::Another(..) | Greeted::Silent, _) => Found::Silent,
            };
        }
    }

    /// This connection to the `boom host` of the folder `folder`, whose
    /// `hello` named the version `theirs`, as a command of `identity`
    /// reaches it: used as it is, or asked one time to take over. Once it
    /// has gone, the one that a service manager starts next is waited for
    /// until `until` where a service manager started it, and one that took
    /// its place already is used, and asked nothing that ends it. Where that
    /// one is older too, the command says so with both versions, whether or
    /// not it says that a service manager started it: an older boom host
    /// never says that.
    fn reached(
        mut self,
        folder: &Path,
        identity: &Identity,
        theirs: &str,
        until: std::time::Instant,
    ) -> Found {
        let own = identity.word();
        let older = |theirs: &str| {
            weir_resident::version::reach(folder, &own, Some(theirs)) == Reach::TakeOver
        };
        if !older(theirs) {
            return Found::Answers(self, None);
        }
        let before = socket_file(folder);
        let asked = self.ask(&json!({"ask": "end", "version": own, "take_over": true}));
        if asked.is_err() && !self.lost {
            return Found::Answers(self, None);
        }
        let managed = self.managed;
        drop(self);
        gone(folder, before);
        loop {
            let (next, version) = match Client::greet(&socket(folder), identity) {
                Greeted::Answers(next) => return Found::Answers(next, None),
                Greeted::Another(next, version) => (next, version),
                Greeted::Silent if managed && std::time::Instant::now() < until => {
                    std::thread::sleep(LOOK_AGAIN);
                    continue;
                }
                Greeted::Silent if managed => {
                    return Found::StartsNone(format!(
                        "boom starts no boom host: the service manager started {}, which ended for this boom {own}, and it started no other in time: look at the service, and update it where it starts an older boom",
                        crate::managed::named(theirs)
                    ))
                }
                Greeted::Silent => return Found::Ended,
            };
            let words = next.older(folder, &own, &version);
            return Found::Answers(next, words);
        }
    }

    /// The `boom host` that answers the socket of `folder` once a command of
    /// `identity` woke one, with what the command says of it, if anything. It
    /// is used as it is, and asked nothing that ends it, whatever its version.
    pub(crate) fn woken(folder: &Path, identity: &Identity) -> Option<(Client, Option<String>)> {
        match Client::greet(&socket(folder), identity) {
            Greeted::Answers(client) => Some((client, None)),
            Greeted::Another(client, theirs) => {
                let words = client.older(folder, &identity.word(), &theirs);
                Some((client, words))
            }
            Greeted::Silent => None,
        }
    }

    /// What a command of the version `own` says of this connection's `boom
    /// host` of the version `theirs`, where that one is the older and is used
    /// as it is.
    fn older(&self, folder: &Path, own: &str, theirs: &str) -> Option<String> {
        let reach = weir_resident::version::reach(folder, own, Some(theirs));
        let theirs = crate::managed::named(theirs);
        (reach == Reach::TakeOver).then(|| match self.managed {
            true => format!(
                "the service manager starts {theirs}, which is older than this boom {own}: update the service"
            ),
            false => format!(
                "{theirs} runs here, which is older than this boom {own}: where a service starts it, update the service"
            ),
        })
    }

    /// What the process at `socket` answers to a `hello` of `identity`,
    /// with nothing more asked of it.
    pub fn greet(socket: &Path, identity: &Identity) -> Greeted {
        Client::greeted(socket, identity).0
    }

    /// [`Client::greet`], with whether a process took the connection and
    /// closed it with no answer, as one that ends does.
    fn greeted(socket: &Path, identity: &Identity) -> (Greeted, bool) {
        let Some(mut client) = Client::reach(socket) else {
            return (Greeted::Silent, false);
        };
        let hello = match client.ask(&identity.hello(json!({"ask": "hello"}))) {
            Ok(hello) => hello,
            Err(_) => return (Greeted::Silent, client.closed),
        };
        client.managed = hello["managed"] == true;
        let word = hello["version"].as_str().unwrap_or_default();
        let greeted = if word == identity.word() && hello["revision"] == identity.revision.as_str()
        {
            Greeted::Answers(client)
        } else {
            Greeted::Another(client, word.to_owned())
        };
        (greeted, false)
    }

    /// Whether the connection was lost, as where the process that answered
    /// it ended.
    pub fn lost(&self) -> bool {
        self.lost
    }

    /// The socket `socket`, where something answers it.
    fn reach(socket: &Path) -> Option<Client> {
        let stream = std::os::unix::net::UnixStream::connect(socket).ok()?;
        match stream.set_read_timeout(Some(WAIT)) {
            // macOS takes no limit on a stream whose other end has closed,
            // and no read of one waits.
            Err(error) if error.kind() == ErrorKind::InvalidInput => {}
            set => set.ok()?,
        }
        let reader = BufReader::new(stream.try_clone().ok()?);
        Some(Client {
            reader,
            writer: stream,
            answerer: if is_hosts(socket) {
                "boom host"
            } else {
                "the command that holds the store"
            },
            lost: false,
            closed: false,
            managed: false,
        })
    }

    /// The answer to `ask`.
    fn ask(&mut self, ask: &Value) -> Result<Value, Failure> {
        let answerer = self.answerer;
        let lost =
            |error: std::io::Error| Failure::not_run(format!("{answerer} did not answer: {error}"));
        let mut text = ask.to_string();
        text.push('\n');
        let mut line = String::new();
        let read = self
            .writer
            .write_all(text.as_bytes())
            .and_then(|()| self.reader.read_line(&mut line));
        let read = match read {
            Ok(read) => read,
            Err(error) => {
                self.lost = true;
                self.closed = matches!(
                    error.kind(),
                    ErrorKind::BrokenPipe | ErrorKind::ConnectionReset | ErrorKind::NotConnected
                );
                return Err(lost(error));
            }
        };
        if read == 0 {
            self.lost = true;
            self.closed = true;
            return Err(Failure::not_run(format!("{answerer} closed its socket")));
        }
        let answer: Value = serde_json::from_str(&line).map_err(|error| {
            Failure::not_run(format!("{answerer}'s answer is not JSON: {error}"))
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

    /// What `sql` reads of `drive`'s tables, through `boom host`.
    pub fn read(
        &mut self,
        drive: &str,
        sql: &str,
        binds: &[SqlValue],
    ) -> Result<Answered, Failure> {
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
        Ok(Answered {
            rows,
            fixed: answer["fixed"].as_u64().unwrap_or(0),
            settled: answer["settled"].as_u64(),
            stopped: serde_json::from_value(answer["stopped"].clone()).unwrap_or_default(),
        })
    }

    /// The number of the last settled entry of `drive`'s store. A boom that
    /// gives none answers with the newest event that the store's orderer
    /// had fixed.
    pub fn settled(&mut self, drive: &str) -> Result<u64, Failure> {
        let answer = self.ask(&json!({
            "ask": "read",
            "drive": drive,
            "sql": "SELECT 1",
            "binds": [],
            "settled": true,
        }))?;
        Ok(answer["settled"]
            .as_u64()
            .or_else(|| answer["fixed"].as_u64())
            .unwrap_or(0))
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
                "{} gave no answer to a commit: {answer}",
                self.answerer
            ))),
        }
    }

    /// Asks `boom host` whether `drive`'s store takes `events`, each its
    /// name and its arguments, at a commit: refused, with its words, where
    /// it does not.
    pub fn look(&mut self, drive: &str, events: &[(String, Value)]) -> Result<Looked, Failure> {
        let events: Vec<Value> = events
            .iter()
            .map(|(name, args)| json!({"name": name, "args": args}))
            .collect();
        match self.ask(&json!({"ask": "look", "drive": drive, "events": events})) {
            Ok(answer) if answer["answer"] == "takes" => Ok(Looked::Takes),
            Ok(answer) => Err(Failure::not_run(format!(
                "{} gave no answer to a look: {answer}",
                self.answerer
            ))),
            Err(Failure::Refused(why)) if why.starts_with(ANSWERS) => Ok(Looked::Unasked),
            Err(failure) => Err(failure),
        }
    }

    /// Waits up to `within` for the Boom of `drive` to come from the cloud
    /// through `boom host`: whether the store then holds the whole log, or
    /// its source is empty too, and how far it is or what stops it where it
    /// is neither.
    pub fn arrive(&mut self, drive: &str, within: Duration) -> Result<Arrived, Failure> {
        let within = u64::try_from(within.as_millis()).unwrap_or(u64::MAX);
        match self.ask(&json!({"ask": "arrive", "drive": drive, "within_ms": within})) {
            Ok(answer) if answer["answer"] == "whole" => Ok(Arrived::Whole),
            Ok(answer) if answer["answer"] == "empty" => Ok(Arrived::Empty),
            Ok(answer) => match (
                Lacks::named(answer["why"].as_str().unwrap_or_default()),
                answer["words"].as_str(),
            ) {
                (Some(lacks), Some(words)) => Ok(Arrived::Not(lacks, words.to_owned())),
                _ => Err(Failure::not_run(format!(
                    "{} gave no answer to an arrival: {answer}",
                    self.answerer
                ))),
            },
            Err(Failure::Refused(why)) if why.starts_with(ANSWERS) => {
                Err(Failure::not_run(format!(
                    "the Boom of the drive {drive} is not whole on this computer yet, and the boom host that runs is of an older boom, which cannot say how far it is: run the command again once that boom host has ended, ten minutes after its last command"
                )))
            }
            Err(failure) => Err(failure),
        }
    }

    /// Asks `boom host` of the folder `folder` to end, as a command of
    /// `identity`, and returns once it has let its socket go. Refused,
    /// with its words, where `boom host` refuses the ask: it runs on
    /// (an-older-client-never-ends-a-newer-resident).
    pub fn end(&mut self, folder: &Path, identity: &Identity) -> Result<(), Failure> {
        let before = socket_file(folder);
        if let Err(Failure::Refused(why)) =
            self.ask(&json!({"ask": "end", "version": identity.word()}))
        {
            return Err(Failure::Refused(why));
        }
        let _ = self.writer.shutdown(std::net::Shutdown::Both);
        gone(folder, before);
        Ok(())
    }

    /// Closes the connection, as before a wait on the person: the
    /// process that answered it no longer serves this command, and the
    /// connection asks nothing more.
    pub fn let_go(&mut self) {
        let _ = self.writer.shutdown(std::net::Shutdown::Both);
        self.lost = true;
    }
}

/// Whether `socket` is the socket of `boom host`, `host.sock`.
fn is_hosts(socket: &Path) -> bool {
    socket.file_name() == Some(std::ffi::OsStr::new(SOCKET))
}

/// Which file the socket of the folder `folder` is, none where it is not
/// there: each `boom host` binds a file of its own.
fn socket_file(folder: &Path) -> Option<(u64, i64, i64)> {
    use std::os::unix::fs::MetadataExt;
    let file = std::fs::metadata(socket(folder)).ok()?;
    Some((file.ino(), file.ctime(), file.ctime_nsec()))
}

/// Returns once the `boom host` of the folder `folder` whose socket was the
/// file `before` has gone: none answers the socket and none holds the lock,
/// or another has bound a socket of its own. Returns after [`WAIT`] too.
fn gone(folder: &Path, before: Option<(u64, i64, i64)>) {
    let until = std::time::Instant::now() + WAIT;
    while std::time::Instant::now() < until {
        let now = socket_file(folder);
        if now.is_some() && now != before {
            return;
        }
        if std::os::unix::net::UnixStream::connect(socket(folder)).is_err() && lock_is_free(folder)
        {
            return;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}

/// Whether a `boom host` answers the socket of the folder `folder` after
/// one there closed a connection: false once no process has held the
/// folder's lock for [`NEXT_WITHIN`], or at `until`.
fn follows(folder: &Path, until: std::time::Instant) -> bool {
    let mut free: Option<std::time::Instant> = None;
    loop {
        if std::os::unix::net::UnixStream::connect(socket(folder)).is_ok() {
            return true;
        }
        let now = std::time::Instant::now();
        if now >= until {
            return false;
        }
        if !lock_is_free(folder) {
            free = None;
        } else if now.duration_since(*free.get_or_insert(now)) >= NEXT_WITHIN {
            return false;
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

/// The variables that `boom host` needs beside those that weir gives any
/// resident: the configuration folder of its waker. Its own folder and the
/// accounts folder, whose `host.toml` files say which drives sync, with which
/// cloud and key, are its arguments, so it reads the ones that the command
/// reads. Its calls take no proxy and trust the roots that boom is built with,
/// so no variable of either counts.
pub const NEEDS: &[&str] = &["XDG_CONFIG_HOME"];

/// What came of a wake of `boom host`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Woken {
    /// A `boom host` answers, with what the command says of it, if anything.
    Answers(Option<String>),
    /// None started, for the reason in these words. The command goes on as
    /// where none answers.
    StartsNone(String),
}

/// Wakes `boom host` for the folder `folder` and the accounts folder
/// `accounts`, the program of this process, and returns once it answers or
/// after [`WAIT`].
pub fn start_process(folder: &Path, accounts: Option<&Path>) -> Result<Woken, Failure> {
    let program = std::env::current_exe()
        .map_err(|error| Failure::not_run(format!("boom cannot name its own program: {error}")))?;
    start_process_of(&program, folder, accounts)
}

/// Wakes `boom host --store <folder> --accounts <accounts>` from the program
/// `program`, as [`wake`] does, for the computer or for the run whose scratch
/// holds the folder ([`serves`]).
pub fn start_process_of(
    program: &Path,
    folder: &Path,
    accounts: Option<&Path>,
) -> Result<Woken, Failure> {
    let log = crate::host_log::take(folder)?;
    drop(log);
    let home = account_home();
    let serves = serves(folder, &std::env::temp_dir(), home.as_deref());
    wake(program, folder, accounts, serves)
}

/// The home folder of the user's account, as the system names it, whatever
/// `HOME` says: a test's `HOME` can lie in its temporary folder.
fn account_home() -> Option<PathBuf> {
    let user = nix::unistd::User::from_uid(nix::unistd::getuid());
    Some(user.ok()??.dir)
}

/// Whom the `boom host` of the folder `folder` serves: the run whose
/// temporary folder `temporary` holds it, as a test's, and else the computer
/// (a-resident-that-the-service-manager-runs-belongs-to-the-host). A temporary
/// folder that holds `home`, the home folder of the user's account, is no
/// run's.
pub fn serves(folder: &Path, temporary: &Path, home: Option<&Path>) -> Serves {
    let home = home.and_then(|home| home.canonicalize().ok());
    let within = match (folder.canonicalize(), temporary.canonicalize()) {
        (Ok(folder), Ok(temporary)) => {
            temporary.parent().is_some()
                && folder.starts_with(&temporary)
                && !home.is_some_and(|home| home.starts_with(&temporary))
        }
        _ => false,
    };
    if within {
        Serves::Run
    } else {
        Serves::Computer
    }
}

/// Wakes `boom host --store <folder> --accounts <accounts>` from the program
/// `program` by weir-resident's wake, and returns once it answers, or once it
/// has ended with no other in its place, with its last words. One that serves the
/// computer is started by the user's service manager, so it is no child of
/// this command and holds nothing of it but what [`NEEDS`] says. One that
/// still ends is waited for, and the next one started. Its output goes to
/// its log in the folder, `host.log`; the log before it is kept as
/// `host.log.1` ([`crate::host_log::take`]). Where weir starts none, boom
/// starts none in its place
/// (a-resident-that-the-service-manager-runs-belongs-to-the-host).
pub fn wake(
    program: &Path,
    folder: &Path,
    accounts: Option<&Path>,
    serves: Serves,
) -> Result<Woken, Failure> {
    // The host starts in the home folder, where a relative path is another.
    let whole = |path: &Path| {
        std::path::absolute(path).map_err(|error| {
            Failure::not_run(format!(
                "the folder {} has no whole path: {error}",
                path.display()
            ))
        })
    };
    let folder = whole(folder)?;
    let accounts = accounts.map(whole).transpose()?;
    let mut args = vec!["host".as_ref(), "--store".as_ref(), folder.as_os_str()];
    if let Some(accounts) = &accounts {
        args.extend(["--accounts".as_ref(), accounts.as_os_str()]);
    }
    let woken = weir_resident::wake::wake(&Wake {
        name: NAME,
        program,
        args: &args,
        state: &folder,
        log: Path::new(crate::host_log::LOG),
        needs: NEEDS,
        serves,
        children: weir_resident::wake::Children::EndWithIt,
    });
    match woken {
        // Where the look fails, the wait has its bound still.
        Ok(mut woken) => match answers_while(&folder, || woken.runs().unwrap_or(true))? {
            true => Ok(Woken::Answers(match woken.held() {
                Held::NoManager(why) => Some(unmanaged(why)),
                Held::Service(service) => with_no_screen(service),
                Held::Run => None,
            })),
            false => Ok(Woken::StartsNone(ended_at_once(&folder))),
        },
        // Another command, or the service of `--managed`, started one.
        Err(_) if std::os::unix::net::UnixStream::connect(socket(&folder)).is_ok() => {
            Ok(Woken::Answers(None))
        }
        Err(why) => Ok(Woken::StartsNone(unwoken(&why))),
    }
}

/// What a command says of a `boom host` that no service manager started,
/// since the user has none, as `why` says.
fn unmanaged(why: &str) -> String {
    format!(
        "boom host runs as a process of this command's, since {why}: where it ends with what ran the command, the next command that writes starts it again"
    )
}

/// What a command says of the `boom host` that launchd started as `service`,
/// where nobody was signed in at the screen, as over SSH: it runs in the user's
/// domain and not in that of the screen, where the keychain does not open by
/// itself, and it stays there while an event waits, also once the person signs
/// in. None for any other service.
pub fn with_no_screen(service: &str) -> Option<String> {
    service.starts_with("user/").then(|| {
        format!(
            "boom host started with nobody signed in at the screen, where the keychain may not open, so it may send and receive nothing: once you are signed in there, end it with `launchctl bootout {service}`, and the next command that writes starts it again"
        )
    })
}

/// Why a woken `boom host` of the folder `folder` answers nobody: it has
/// ended, with the last line of its log.
fn ended_at_once(folder: &Path) -> String {
    let log = folder.join(crate::host_log::LOG);
    let said = crate::host_log::last_words(&log)
        .map(|last| format!(", and its last words are: {last}"))
        .unwrap_or_default();
    format!(
        "boom starts no boom host: the one that it woke ended before it answered{said} ({})",
        log.display()
    )
}

/// Why no `boom host` started, and what to do, for a command to say.
pub(crate) fn unwoken(why: &Unwoken) -> String {
    match why {
        Unwoken::Refused(why) => format!(
            "boom starts no boom host: the service manager refuses to start it for this command, as it does in a sandbox: start it outside of the sandbox with `boom host` ({why})"
        ),
        Unwoken::Failed(error) => format!(
            "boom starts no boom host: the service manager could not start it: start it with `boom host` ({error})"
        ),
    }
}

/// Why a command cannot tell whether a `boom host` runs at the socket
/// `socket`, and what to do: the system does not let it open the socket, or a
/// sandbox laid a device over it. None where nothing answers there, or where
/// something does.
fn shut_off(socket: &Path) -> Option<String> {
    let error = refused_by_the_system(socket)?;
    Some(format!(
        "boom starts no boom host: this command may not open the socket of the one that may run, {}, {OUTSIDE} ({error})",
        socket.display()
    ))
}

/// What a command does that may not open the socket of `boom host`.
const OUTSIDE: &str =
    "as in a sandbox: run the command outside of the sandbox, or let the sandbox open that socket";

/// The error with which the system keeps this command from the socket
/// `socket`, where it does.
fn refused_by_the_system(socket: &Path) -> Option<std::io::Error> {
    use std::os::unix::fs::FileTypeExt;
    let error = std::os::unix::net::UnixStream::connect(socket).err()?;
    let covered = std::fs::metadata(socket).is_ok_and(|file| file.file_type().is_char_device());
    (covered || error.kind() == ErrorKind::PermissionDenied).then_some(error)
}

/// Why a command that finds the store at `store` held cannot have it, and
/// waits for nothing: a `boom host` runs for the folder `folder`, and the
/// command may not open its socket. None where none runs there, or where the
/// socket opens.
pub(crate) fn held_out_of_reach(folder: &Path, store: &Path) -> Option<String> {
    let socket = socket(folder);
    let error = refused_by_the_system(&socket)?;
    let runs = match File::open(folder.join(LOCK)) {
        Ok(_) => !lock_is_free(folder),
        Err(error) => error.kind() != ErrorKind::NotFound,
    };
    runs.then(|| {
        format!(
            "boom host holds the store at {}, and this command may not open its socket, {}, {OUTSIDE} ({error})",
            store.display(),
            socket.display()
        )
    })
}

/// Returns once a `boom host` of the folder `folder` answers its socket,
/// or not run after [`WAIT`].
pub fn answers(folder: &Path) -> Result<(), Failure> {
    answers_while(folder, || true).map(|_| ())
}

/// Whether a `boom host` of the folder `folder` answers its socket: false once
/// the one that was woken has ended, as `runs` says, and no other holds the
/// folder's lock, or not run after [`WAIT`].
fn answers_while(folder: &Path, mut runs: impl FnMut() -> bool) -> Result<bool, Failure> {
    let until = std::time::Instant::now() + WAIT;
    let mut look = std::time::Instant::now();
    while std::time::Instant::now() < until {
        // Read before the socket, so one that answered and ended counts.
        let ended = look.elapsed() >= RUNS_LOOK && {
            look = std::time::Instant::now();
            !runs() && lock_is_free(folder)
        };
        if std::os::unix::net::UnixStream::connect(socket(folder)).is_ok() {
            return Ok(true);
        }
        if ended {
            return Ok(false);
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    Err(Failure::not_run(format!(
        "boom host did not answer at {} within {} seconds",
        socket(folder).display(),
        WAIT.as_secs()
    )))
}

/// The reads of a drive's store through `boom host`, or through the
/// command that holds it alone.
///
/// Where the `boom host` ends in the middle of a command and another takes
/// its place, the command goes on through that one: an ask whose answer did
/// not come is asked again, and a commit only where the log does not hold
/// its events, so none is lost and none is written twice.
pub struct Hosted {
    client: std::cell::RefCell<Client>,
    drive: String,
    /// The folder of `boom host` and who the command is: none for a command
    /// that holds the store alone, which no other follows.
    place: Option<(PathBuf, Identity)>,
}

impl Hosted {
    /// The reads of `drive`'s store through `client`, a command that holds
    /// it alone.
    pub fn new(client: Client, drive: &str) -> Hosted {
        Hosted {
            client: std::cell::RefCell::new(client),
            drive: drive.to_owned(),
            place: None,
        }
    }

    /// The reads of `drive`'s store through `client`, the `boom host` of
    /// the folder `folder`, and through each that takes its place, by a
    /// command of `identity`.
    pub fn of_host(client: Client, drive: &str, folder: &Path, identity: &Identity) -> Hosted {
        Hosted {
            place: Some((folder.to_owned(), identity.clone())),
            ..Hosted::new(client, drive)
        }
    }

    /// Whether the `boom host` closed the connection and another took its
    /// place, on whose connection the command then is. It asks the next one
    /// nothing that ends it.
    fn moved_on(&self) -> bool {
        let Some((folder, identity)) = &self.place else {
            return false;
        };
        if !self.client.borrow().closed {
            return false;
        }
        let until = std::time::Instant::now() + WAIT;
        while follows(folder, until) {
            if let Greeted::Answers(next) | Greeted::Another(next, _) =
                Client::greet(&socket(folder), identity)
            {
                *self.client.borrow_mut() = next;
                return true;
            }
        }
        false
    }

    /// What `ask`, which writes nothing, gives: asked again where another
    /// `boom host` took the place of the one asked.
    fn asked<T>(&self, ask: impl Fn(&mut Client) -> Result<T, Failure>) -> Result<T, Failure> {
        let asked = ask(&mut self.client.borrow_mut());
        if asked.is_err() && self.moved_on() {
            return ask(&mut self.client.borrow_mut());
        }
        asked
    }

    /// The number of the newest event that the store's orderer had fixed.
    pub fn fixed(&self) -> Result<u64, Failure> {
        Ok(self
            .asked(|client| client.read(&self.drive, "SELECT 1", &[]))?
            .fixed)
    }

    /// The number of the store's last settled entry ([`Client::settled`]).
    pub fn settled(&self) -> Result<u64, Failure> {
        self.asked(|client| client.settled(&self.drive))
    }

    /// Whether the store takes `events` at a commit ([`Client::look`]).
    pub fn look(&self, events: &[(String, Value)]) -> Result<Looked, Failure> {
        self.asked(|client| client.look(&self.drive, events))
    }

    /// Commits `events` at `base`.
    pub fn commit(&self, base: u64, events: &[crate::entry::Event]) -> Result<Committed, Failure> {
        let events = events
            .iter()
            .map(|event| json!({"name": event.name, "args": event.args()}))
            .collect();
        self.commit_raw(base, events)
    }

    /// Commits `events`, each its name and its arguments as they are, at
    /// `base`.
    pub fn commit_raw(&self, base: u64, events: Vec<Value>) -> Result<Committed, Failure> {
        let committed = self
            .client
            .borrow_mut()
            .commit_raw(&self.drive, base, events.clone());
        if committed.is_ok() || !self.moved_on() {
            return committed;
        }
        if let Some(last) = self.holds(base, &events)? {
            return Ok(Committed::Committed(last));
        }
        self.client
            .borrow_mut()
            .commit_raw(&self.drive, base, events)
    }

    /// The number of the last of `events` in the log, where it holds each
    /// of them after the entry `base`.
    fn holds(&self, base: u64, events: &[Value]) -> Result<Option<u64>, Failure> {
        let after = self.client.borrow_mut().read(
            &self.drive,
            "SELECT signed, seq FROM acts WHERE seq > ? ORDER BY seq",
            &crate::binds![base],
        )?;
        let mut held = HashMap::new();
        for row in &after.rows {
            held.insert(row.get::<String>(0)?, row.get::<u64>(1)?);
        }
        let numbers: Option<Vec<u64>> = events
            .iter()
            .map(|event| held.get(event["args"]["signed"].as_str()?).copied())
            .collect();
        Ok(numbers.and_then(|numbers| numbers.into_iter().max()))
    }

    /// Asks `boom host` to end, as a command of `identity`, and returns
    /// once it has gone: refused, with its words, where it refuses
    /// ([`Client::end`]).
    pub fn end(&self, folder: &Path, identity: &Identity) -> Result<(), Failure> {
        self.client.borrow_mut().end(folder, identity)
    }

    /// Closes the connection ([`Client::let_go`]).
    pub fn let_go(&self) {
        self.client.borrow_mut().let_go();
    }

    /// Whether the connection was lost, as where the process that answered
    /// it ended.
    pub fn lost(&self) -> bool {
        self.client.borrow().lost()
    }
}

impl Db for Hosted {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        Ok(self
            .asked(|client| client.read(&self.drive, sql, binds))?
            .rows)
    }

    fn stopped(&self) -> Result<Option<Stopped>, Failure> {
        Ok(self
            .asked(|client| client.read(&self.drive, "SELECT 1", &[]))?
            .stopped)
    }
}
