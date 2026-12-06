//! The store: a drive's ledger, kept as the drive's LiveStore store
//! `boom_<drive>`, opened through `weir-resident` (record-store, "A
//! store for each drive on the machine";
//! booms-ledger-is-the-drives-boom-store;
//! a-tool-opens-its-store-for-a-drive-through-weir-resident).
//!
//! Each entry is an event of the store, which holds its signed part as
//! written, its signature and the blobs that it names first
//! (ledger-events). The views, persons, claims, versions, each entry's
//! judgment and the rest, are the store's tables, which LiveStore's
//! materializers make from the events by boom's judge
//! ([`materialize_entry`]), in the transaction that stores each event.
//! A command answers from the tables, read through [`Db`], and reads no
//! event of the log.
//!
//! A command opens the drive's store alone, with no backend, for its own
//! length, and waits while another holds it
//! (boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers).
//! Its write judges its entries against the tables before it commits
//! them, at the base it read, as the materializers will judge them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;
use std::time::{Duration, Instant};

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::store::{OpenError, OpenStore, Opening};

use crate::binds;
use crate::claim::{Kind, Origin, Proposal};
use crate::db::{Db, Row as DbRow, Writes};
use crate::entry::{self, Act, Actor, Blob, Entry, Event, File};
use crate::files::Files;
use crate::judge::{self, Claim, Judgment, Person, Proof, State, Status, Verdict, Version};
use crate::ledger::{self, Logged};
use crate::Failure;

/// The store's name: a drive's boom store is `boom_<drive>`.
pub const STORE: &str = "boom";

/// The drive whose store never syncs, and the one a command uses where
/// none is named (boom-takes-its-drive-from-drive-boom-drive-or-local).
pub const LOCAL: &str = weir_resident::store::LOCAL;

/// How long a command waits for a store that another process holds.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a command waits between two looks at a store that another
/// process holds.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// The ledger file that boom kept before a drive's store, which
/// `boom import ledger` moves.
pub const OLD_LEDGER: &str = "boom.sqlite";

thread_local! {
    static ENTRIES_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static VERSIONS_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static ROWS_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The number of rows this thread has read from a store's tables, of
/// every table, for a test to count what one command reads.
pub fn rows_read() -> u64 {
    ROWS_READ.with(std::cell::Cell::get)
}

/// The number of versions this thread has read from a store's tables,
/// for a test to count what one command loads.
pub fn versions_read() -> u64 {
    VERSIONS_READ.with(std::cell::Cell::get)
}

/// The number of the log's events this thread has read from a store, for
/// a test to count what one command reads.
pub fn entries_read() -> u64 {
    ENTRIES_READ.with(std::cell::Cell::get)
}

/// How many times a command found each store held by another process
/// and waited, by the store's folder.
static WAITED: std::sync::Mutex<BTreeMap<PathBuf, u64>> = std::sync::Mutex::new(BTreeMap::new());

fn waited_on(location: &Location) {
    *WAITED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(location.store())
        .or_default() += 1;
}

/// How many times a command found the store at `location` held by
/// another process and waited for it, for a test to see a wait.
pub fn waits_on(location: &Location) -> u64 {
    WAITED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&location.store())
        .copied()
        .unwrap_or(0)
}

fn count_read(entries: usize) {
    ENTRIES_READ.with(|read| read.set(read.get() + entries as u64));
}

/// What starts `boom host` for a folder of boom's stores, given the
/// accounts folder of the host's attachments, and returns once it
/// answers: by default this program, as its own process.
#[derive(Clone, Copy)]
pub struct Starter(pub fn(&Path, Option<&Path>) -> Result<(), Failure>);

impl Default for Starter {
    fn default() -> Starter {
        Starter(start_host)
    }
}

impl fmt::Debug for Starter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Starter")
    }
}

/// Starts `boom host` as its own process: the program of this process.
pub fn start_host(folder: &Path, _accounts: Option<&Path>) -> Result<(), Failure> {
    crate::host::start_process(folder)
}

/// How long a command waits for a store that another process holds:
/// [`WAIT`], unless a test names less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wait(pub Duration);

impl Default for Wait {
    fn default() -> Wait {
        Wait(WAIT)
    }
}

/// Where a drive's store is: the folder of boom's stores, which
/// `--store` names, and the drive; with the accounts folder whose
/// `host.toml` names the drives that sync, and what starts `boom host`.
#[derive(Debug, Clone)]
pub struct Location {
    /// The folder of boom's stores, which holds `stores/`.
    pub folder: PathBuf,
    /// The drive's id.
    pub drive: String,
    /// flume's accounts folder, each account's `host.toml` in it; none
    /// where no configuration folder is named.
    pub accounts: Option<PathBuf>,
    /// What starts `boom host`.
    pub start: Starter,
    /// How long a command waits for the store while another process
    /// holds it.
    pub wait: Wait,
}

impl Location {
    /// The store of the drive `drive` in the folder `folder`, attached
    /// through no accounts.
    pub fn new(folder: &Path, drive: &str) -> Location {
        Location {
            folder: folder.to_path_buf(),
            drive: drive.to_owned(),
            accounts: None,
            start: Starter::default(),
            wait: Wait::default(),
        }
    }

    /// Whether a `host.toml` of the accounts names the drive, whose store
    /// syncs with its object (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn attached(&self) -> bool {
        self.accounts.as_ref().is_some_and(|folder| {
            crate::host::Accounts::at(folder)
                .naming(&self.drive)
                .is_some()
        })
    }

    /// The folder of the drive's store, `stores/boom_<drive>/`.
    pub fn store(&self) -> PathBuf {
        self.folder
            .join(weir_resident::store::STORES)
            .join(format!("{STORE}_{}", self.drive))
    }

    /// The ledger file that boom kept before, beside the stores.
    pub fn old_ledger(&self) -> PathBuf {
        self.folder.join(OLD_LEDGER)
    }

    /// Whether the drive's store has been made: its folder holds an
    /// event log.
    fn made(&self) -> bool {
        self.store()
            .join(weir_resident::store::EVENT_LOG_LOCK.trim_end_matches(".lock"))
            .is_file()
    }

    /// Why there is no store: none made, with the command that makes it,
    /// or the one that moves the ledger file beside it where one is.
    fn none(&self) -> Failure {
        let old = self.old_ledger();
        if old.is_file() {
            Failure::not_run(format!(
                "no store at {}: boom import ledger {} moves that file into the store",
                self.store().display(),
                old.display()
            ))
        } else {
            Failure::not_run(format!(
                "no store at {}: boom init makes one",
                self.store().display()
            ))
        }
    }
}

impl Location {
    /// The store's folder, as words name it.
    pub fn display(&self) -> &Location {
        self
    }

    /// Whether the drive's store has been made.
    pub fn exists(&self) -> bool {
        self.made()
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.store().display())
    }
}

/// The folder of boom's stores: the one `--store` names, else `boom/`
/// under `$XDG_DATA_HOME`, else under `$HOME/.local/share/`; and the
/// drive: `--drive`, else `BOOM_DRIVE`, else `local`.
pub fn resolve(
    named: Option<&Path>,
    drive: Option<&str>,
    env: &crate::cli::Env,
) -> Result<Location, Failure> {
    let boom_drive = env.boom_drive.as_deref();
    let xdg_data_home = env.xdg_data_home.as_deref();
    let home = env.home.as_deref();
    fn set(path: Option<&Path>) -> Option<&Path> {
        path.filter(|path| !path.as_os_str().is_empty())
    }
    let folder = if let Some(named) = set(named) {
        named.to_owned()
    } else if let Some(data) = set(xdg_data_home) {
        data.join("boom")
    } else if let Some(home) = set(home) {
        home.join(".local/share/boom")
    } else {
        return Err(Failure::not_run(
            "no store is named: --store, XDG_DATA_HOME and HOME are all unset",
        ));
    };
    let drive = drive
        .filter(|drive| !drive.is_empty())
        .or(boom_drive.filter(|drive| !drive.is_empty()))
        .unwrap_or(LOCAL)
        .to_owned();
    weir_resident::store::DriveId::new(&drive)
        .map_err(|error| Failure::refused(error.to_string()))?;
    Ok(Location {
        folder,
        drive,
        accounts: crate::host::accounts_folder(env.xdg_config_home.as_deref(), home),
        start: env.start_host,
        wait: env.store_wait,
    })
}

/// One entry of the log, as the store's tables keep it: its number, its
/// signed part as written, its signature, and its leaf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its number, from 1, its event's number in the log.
    pub seq: u64,
    /// Its signed part, as signed.
    pub signed: String,
    /// Its armored signature, where it has one.
    pub signature: Option<String>,
    /// Its leaf in the store's tree.
    pub leaf: String,
}

/// What an append did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Written {
    /// It appended the entry numbered here.
    Entry(u64),
    /// It appended nothing: the entry repeats the one numbered here.
    Repeats(u64),
}

impl Written {
    /// The entry that holds the act: the one appended, or the one it
    /// repeats.
    pub fn seq(self) -> u64 {
        match self {
            Written::Entry(seq) | Written::Repeats(seq) => seq,
        }
    }
}

/// The drive's store held alone by this process, with no backend: the
/// runtime its LiveStore store runs on, its tasks, and the store until
/// its end.
struct Alone {
    runtime: tokio::runtime::Runtime,
    tasks: TaskTracker,
    stop: CancellationToken,
    open: Option<OpenStore>,
}

impl Alone {
    /// Opens the store at `location` alone, waiting up to [`WAIT`] while
    /// another process holds it; where that process is `boom host`, it
    /// answers instead.
    fn open(location: &Location) -> Result<Way, Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| Failure::not_run(format!("no runtime could be made: {error}")))?;
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let schema = ledger::schema();
        let until = Instant::now() + location.wait.0;
        loop {
            let opening = Opening::new(&location.folder, STORE, &location.drive, schema.clone());
            let opened = runtime.block_on(weir_resident::store::open(
                opening,
                &tasks,
                stop.child_token(),
            ));
            match opened {
                Ok(open) => {
                    return Ok(Way::Alone(Alone {
                        runtime,
                        tasks,
                        stop,
                        open: Some(open),
                    }))
                }
                Err(OpenError::Held(_)) if Instant::now() < until => {
                    if let Some(client) = crate::host::Client::connect(&location.folder) {
                        return Ok(Way::Host(client));
                    }
                    waited_on(location);
                    std::thread::sleep(LOOK_EVERY);
                }
                Err(OpenError::Held(folder)) => {
                    return Err(Failure::not_run(format!(
                    "the store at {} is held by another process, and boom waited {} seconds for it",
                    folder.display(),
                    location.wait.0.as_secs()
                )))
                }
                Err(error) => return Err(Failure::not_run(error.to_string())),
            }
        }
    }

    fn store(&self) -> &OpenStore {
        self.open.as_ref().expect("the store is open until its end")
    }

    fn leader(&self) -> Result<livestore_sync::Leader, Failure> {
        self.store()
            .leader()
            .ok_or_else(|| Failure::not_run("the store is shut"))
    }

    fn commit(&self, events: &[Event]) -> Result<(), Failure> {
        let inputs = events
            .iter()
            .map(Event::input)
            .collect::<Result<Vec<_>, String>>()
            .map_err(Failure::refused)?;
        self.commit_inputs(inputs)
    }

    fn commit_inputs(&self, inputs: Vec<livestore_schema::EventInput>) -> Result<(), Failure> {
        self.runtime
            .block_on(self.store().commit(inputs))
            .map_err(|error| Failure::not_run(error.to_string()))
    }
}

impl Drop for Alone {
    /// Shuts the store and waits for its tasks, so its locks are free
    /// once the command lets it go.
    fn drop(&mut self) {
        if let Some(open) = self.open.take() {
            let _ = self.runtime.block_on(open.shut());
            drop(open);
        }
        self.stop.cancel();
        self.tasks.close();
        self.runtime.block_on(self.tasks.wait());
    }
}

thread_local! {
    /// The stores this thread holds alone, by their folders: a command
    /// that opens its store again while it holds it shares the one it
    /// holds, as one process leads a store.
    static HELD: std::cell::RefCell<std::collections::HashMap<PathBuf, std::rc::Weak<Alone>>> =
        std::cell::RefCell::default();
}

/// How a command reaches its store: alone, or through `boom host`.
enum Way {
    Alone(Alone),
    Host(crate::host::Client),
}

/// How a command holds its store: alone, shared by each opening of this
/// thread, or through `boom host`.
#[derive(Clone)]
enum Access {
    Alone(std::rc::Rc<Alone>),
    Host(std::rc::Rc<crate::host::Hosted>),
}

/// The store at `location`: the one this thread holds alone already, else
/// the one that `boom host` leads where it answers, else the store
/// opened alone. For a write to a drive that a `host.toml` names, where no
/// `boom host` answers, it starts one (boom-host, "Only a write to a
/// drive that host.toml names starts boom host").
fn held(location: &Location, writes: bool) -> Result<Access, Failure> {
    let folder = location.store();
    let kept = HELD.with(|held| held.borrow().get(&folder).and_then(std::rc::Weak::upgrade));
    if let Some(alone) = kept {
        return Ok(Access::Alone(alone));
    }
    if let Some(client) = crate::host::Client::connect(&location.folder) {
        return Ok(hosted(client, location));
    }
    if writes && location.attached() {
        (location.start.0)(&location.folder, location.accounts.as_deref())?;
        let client = crate::host::Client::connect(&location.folder).ok_or_else(|| {
            Failure::not_run(format!(
                "boom host did not answer at {}",
                location.folder.display()
            ))
        })?;
        return Ok(hosted(client, location));
    }
    alone(location)
}

fn hosted(client: crate::host::Client, location: &Location) -> Access {
    Access::Host(std::rc::Rc::new(crate::host::Hosted::new(
        client,
        &location.drive,
    )))
}

/// The store at `location` opened alone, or through `boom host` where one
/// answers while it waits.
fn alone(location: &Location) -> Result<Access, Failure> {
    let folder = location.store();
    match Alone::open(location)? {
        Way::Host(client) => Ok(hosted(client, location)),
        Way::Alone(alone) => {
            let alone = std::rc::Rc::new(alone);
            HELD.with(|held| {
                let mut held = held.borrow_mut();
                held.retain(|_, kept| kept.strong_count() > 0);
                held.insert(folder, std::rc::Rc::downgrade(&alone));
            });
            Ok(Access::Alone(alone))
        }
    }
}

/// The store's reads, alone or through `boom host`.
enum Reads<'a> {
    Leading(Leading),
    Hosted(&'a crate::host::Hosted),
}

impl Db for Reads<'_> {
    fn rows(&self, sql: &str, binds: &[crate::db::SqlValue]) -> Result<Vec<DbRow>, Failure> {
        let rows = match self {
            Reads::Leading(leading) => leading.rows(sql, binds),
            Reads::Hosted(hosted) => hosted.rows(sql, binds),
        }?;
        ROWS_READ.with(|read| read.set(read.get() + rows.len() as u64));
        Ok(rows)
    }
}

/// The reads of a store held alone: the tables of the store's leader.
struct Leading(livestore_sync::Leader);

impl Db for Leading {
    fn rows(&self, sql: &str, binds: &[crate::db::SqlValue]) -> Result<Vec<DbRow>, Failure> {
        let db = self.0.db().lock().unwrap_or_else(PoisonError::into_inner);
        db.state_conn().rows(sql, binds)
    }
}

/// A store, open.
pub struct Store {
    location: Location,
    access: Access,
}

/// How many times a command commits through `boom host` at a base that
/// moved before it gives up (boom-host, "A commit through boom host holds
/// at the base it read").
const TRIES: usize = 32;

impl Store {
    /// Opens the drive's store at `location`, making nothing: not run
    /// where it holds no event, naming `boom init`, or `boom import
    /// ledger` for a ledger file beside it.
    pub fn open(location: &Location) -> Result<Store, Failure> {
        if !location.made() {
            return Err(location.none());
        }
        let store = Store {
            location: location.clone(),
            access: held(location, false)?,
        };
        if store.last()? == 0 {
            return Err(location.none());
        }
        Ok(store)
    }

    /// Opens the drive's store at `location` to write it, making nothing:
    /// [`Store::open`], which starts `boom host` where no `boom host`
    /// answers and a `host.toml` names the drive.
    pub fn open_to_write(location: &Location) -> Result<Store, Failure> {
        if !location.made() {
            return Err(location.none());
        }
        let store = Store {
            location: location.clone(),
            access: held(location, true)?,
        };
        if store.last()? == 0 {
            return Err(location.none());
        }
        Ok(store)
    }

    /// Makes the drive's store at `location`, with the folders above it,
    /// for `boom init` and `boom import ledger`: refused where it holds an
    /// entry.
    pub fn create(location: &Location) -> Result<Store, Failure> {
        let store = Store {
            location: location.clone(),
            access: held(location, true)?,
        };
        if store.last()? > 0 {
            return Err(Failure::refused(format!("the store at {location} exists")));
        }
        Ok(store)
    }

    /// Opens the drive's store at `location`, made where it is not,
    /// whatever it holds.
    pub fn create_or_open(location: &Location) -> Result<Store, Failure> {
        Ok(Store {
            location: location.clone(),
            access: held(location, false)?,
        })
    }

    /// The store held alone: where `boom host` leads it, the host is asked
    /// to end first, for a command that reads the log's events or builds
    /// the tables again.
    fn alone(&mut self) -> Result<std::rc::Rc<Alone>, Failure> {
        if let Access::Host(hosted) = &self.access {
            hosted.end(&self.location.folder);
            self.access = alone(&self.location)?;
            if let Access::Host(_) = self.access {
                return Err(Failure::not_run(format!(
                    "boom host of {} did not end",
                    self.location.folder.display()
                )));
            }
        }
        match &self.access {
            Access::Alone(alone) => Ok(alone.clone()),
            Access::Host(_) => unreachable!("the store is held alone"),
        }
    }

    /// The backend of the store where this process holds it alone: none,
    /// for a command opens a store alone with no backend (boom-host, "A
    /// command opens the store alone where no boom host answers"); and
    /// nothing where `boom host` holds it.
    pub fn backend(&self) -> Option<weir_resident::sync::Backend> {
        match &self.access {
            Access::Alone(alone) => Some(alone.store().backend().clone()),
            Access::Host(_) => None,
        }
    }

    /// Where the store is.
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// The store's reads.
    fn db(&self) -> Result<Reads<'_>, Failure> {
        Ok(match &self.access {
            Access::Alone(alone) => Reads::Leading(Leading(alone.leader()?)),
            Access::Host(hosted) => Reads::Hosted(hosted),
        })
    }

    /// The number of the newest event that the store's orderer had fixed:
    /// the log's last with no backend.
    fn fixed(&self) -> Result<u64, Failure> {
        match &self.access {
            Access::Alone(_) => self.last(),
            Access::Host(hosted) => hosted.fixed(),
        }
    }

    /// The number of the log's last event, 0 for an empty log.
    pub fn last(&self) -> Result<u64, Failure> {
        Ok(head_entry(&self.db()?)?.0)
    }

    /// Answers from the store's tables with `answer`.
    pub fn read<T>(
        &mut self,
        answer: impl FnOnce(&dyn Db) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let db = self.db()?;
        answer(&db)
    }

    /// What a signed act of `person` names of the log now: the newest
    /// event that the store's orderer had fixed and the tree's head there,
    /// and `person`'s last signed act.
    pub fn reading(&mut self, person: &str) -> Result<entry::Read, Failure> {
        let fixed = self.fixed()?;
        self.read(|db| {
            let head = head_at(db, fixed)?.ok_or_else(|| {
                Failure::not_run(format!("the store's tree holds no head at entry {fixed}"))
            })?;
            Ok(entry::Read {
                read_up_to: entry::ReadUpTo {
                    number: fixed,
                    head,
                },
                signers_last_act: last_signed(db, person)?,
            })
        })
    }

    /// The files that this machine keeps beside the drive's store.
    pub fn files(&self) -> Files {
        Files::at(&self.location.store())
    }

    /// The bytes of the file `fingerprint`: from the files that this
    /// machine keeps beside the store, else from the table `blobs`, where
    /// an older boom's event carried it, each checked against it. Refused
    /// where the machine keeps no such file (ledger-events, "A machine
    /// keeps each file beside the store" and "An event of an older boom
    /// carries each blob").
    pub fn file(&mut self, fingerprint: &str) -> Result<Vec<u8>, Failure> {
        if let Some(bytes) = self.files().bytes(fingerprint)? {
            return Ok(bytes);
        }
        let carried = self.read(|db| {
            if held_blob(db, fingerprint)? {
                blob(db, fingerprint).map(Some)
            } else {
                Ok(None)
            }
        })?;
        carried.ok_or_else(|| {
            Failure::refused(format!(
                "the file {fingerprint} is not kept on this machine"
            ))
        })
    }

    /// Whether this machine keeps the file `fingerprint`, beside the
    /// store or in the table `blobs`.
    pub fn keeps_file(&mut self, fingerprint: &str) -> Result<bool, Failure> {
        if self.files().size(fingerprint)?.is_some() {
            return Ok(true);
        }
        self.read(|db| held_blob(db, fingerprint))
    }

    /// The whole state the log's entries build, read from the tables.
    pub fn state(&mut self) -> Result<State, Failure> {
        self.read(load_state)
    }

    /// The part of the state `scope` names, read from the tables.
    pub fn state_for(&mut self, scope: &Scope) -> Result<State, Failure> {
        self.read(|db| load_state_for(db, scope))
    }

    /// Appends the entry whose signed part is `signed`, with its
    /// signature, and `blobs`, the body and the files it names:
    /// [`Store::append_all`] of one. Answers what it wrote and the state
    /// after it.
    pub fn append(
        &mut self,
        signed: &str,
        signature: Option<&str>,
        blobs: &[&[u8]],
    ) -> Result<(Written, State), Failure> {
        let (written, state) = self.append_all(&[Append {
            signed,
            signature,
            blobs,
        }])?;
        let written = *written.first().expect("one entry is one written");
        Ok((written, state))
    }

    /// Appends `entries`, each with its signature and blobs, in one
    /// commit at the base it read: it judges each entry against the state
    /// the tables and the entries before it hold, as the materializers
    /// will, and commits the event of each that counts. A refusal of any
    /// commits nothing; a repeat adds nothing. Answers what each wrote, in
    /// order, and the state after them.
    pub fn append_all(&mut self, entries: &[Append<'_>]) -> Result<(Vec<Written>, State), Failure> {
        let parsed = entries
            .iter()
            .map(|append| Entry::parse(append.signed).map_err(Failure::Refused))
            .collect::<Result<Vec<_>, _>>()?;
        for _ in 0..TRIES {
            if let Some(appended) = self.append_at_base(entries, &parsed)? {
                return Ok(appended);
            }
        }
        Err(Failure::not_run(format!(
            "the store at {} moved under each of {TRIES} commits",
            self.location
        )))
    }

    /// One try of [`Store::append_all`]: none where the store moved past
    /// the base it read before the commit.
    #[allow(clippy::type_complexity)]
    fn append_at_base(
        &mut self,
        entries: &[Append<'_>],
        parsed: &[Entry],
    ) -> Result<Option<(Vec<Written>, State)>, Failure> {
        let db = self.db()?;
        let mut state = load_state_for(&db, &Scope::of(parsed))?;
        let base = head_entry(&db)?.0;
        let mut seq = base;
        let mut written = Vec::with_capacity(entries.len());
        let mut events: Vec<Event> = Vec::new();
        let mut carried: BTreeSet<String> = BTreeSet::new();
        let mut listed: BTreeSet<String> = BTreeSet::new();
        let mut kept: BTreeMap<String, &[u8]> = BTreeMap::new();
        let files = self.files();
        for (append, entry) in entries.iter().zip(parsed) {
            state.next = seq + 1;
            let signer = judge::signed_by(&state, entry, append.signed, append.signature);
            match judge::judge(&state, entry, append.signed, Proof::of(append.signature)) {
                Verdict::Counts => {}
                Verdict::Refused(why) => return Err(Failure::Refused(why)),
                Verdict::Repeats(repeated) => {
                    written.push(Written::Repeats(repeated));
                    continue;
                }
            }
            seq += 1;
            bodies_fit(entry, append.blobs)?;
            let bodies = entry.bodies_named();
            let named_files = entry.files_named();
            let mut blobs = Vec::new();
            let mut given: BTreeMap<String, &[u8]> = BTreeMap::new();
            for bytes in append.blobs {
                let fingerprint = crate::sha256_hex(bytes);
                if named_files.contains(&fingerprint) {
                    given.insert(fingerprint, bytes);
                    continue;
                }
                if !bodies.contains(&fingerprint)
                    || carried.contains(&fingerprint)
                    || held_blob(&db, &fingerprint)?
                {
                    continue;
                }
                carried.insert(fingerprint);
                blobs.push(Blob::of(bytes));
            }
            let mut first: Vec<File> = Vec::new();
            for fingerprint in &named_files {
                if listed.contains(fingerprint) || named_file(&db, fingerprint)? {
                    continue;
                }
                let size = match given.get(fingerprint) {
                    Some(bytes) => bytes.len() as u64,
                    None => files.size(fingerprint)?.ok_or_else(|| {
                        Failure::refused(format!(
                            "the entry names the file {fingerprint}, which no event names and this machine does not keep"
                        ))
                    })?,
                };
                listed.insert(fingerprint.clone());
                first.push(File {
                    fingerprint: fingerprint.clone(),
                    size,
                });
            }
            kept.extend(given);
            let pending: Vec<Blob> = events
                .iter()
                .flat_map(|event| event.blobs.iter().cloned())
                .chain(blobs.iter().cloned())
                .collect();
            judge::apply(&mut state, seq, append.signed, entry);
            if let Some(person) = signer {
                state
                    .signed_last
                    .insert(person, entry::act_hash(append.signed));
            }
            read_body_of(&db, &mut state, entry, &pending);
            events.push(Event::of(append.signed, append.signature, &blobs).listing(&first));
            written.push(Written::Entry(seq));
        }
        drop(db);
        if !events.is_empty() {
            // Each file lies beside the store before the event that lists
            // it (ledger-events, "A machine keeps each file beside the
            // store").
            files.keep(kept.values().copied())?;
            match &self.access {
                Access::Alone(alone) => {
                    files.hold_each(&events)?;
                    alone.commit(&events)?;
                }
                Access::Host(hosted) => {
                    if let crate::host::Committed::Moved(_) = hosted.commit(base, &events)? {
                        return Ok(None);
                    }
                }
            }
            self.check_counted(base, seq)?;
        }
        Ok(Some((written, state)))
    }

    /// Checks that each entry after `base`, to `last`, counted, as the
    /// command judged it before it committed it.
    fn check_counted(&self, base: u64, last: u64) -> Result<(), Failure> {
        let db = self.db()?;
        for row in db.rows(
            "SELECT seq, counted, reason FROM judgments WHERE seq > ? AND seq <= ? ORDER BY seq",
            &binds![base, last],
        )? {
            if !row.get::<bool>(1)? {
                return Err(Failure::not_run(format!(
                    "the store counted entry {} for nothing: {}",
                    row.get::<u64>(0)?,
                    row.get::<Option<String>>(2)?.unwrap_or_default()
                )));
            }
        }
        Ok(())
    }

    /// Commits `events` as they are, judged by no one but the store's
    /// materializers, as another program commits them: for a move of an
    /// old ledger, and for a test.
    pub fn commit_events(&mut self, events: &[Event]) -> Result<(), Failure> {
        match &self.access {
            Access::Alone(alone) => {
                self.files().hold_each(events)?;
                alone.commit(events)
            }
            Access::Host(hosted) => {
                for _ in 0..TRIES {
                    if let crate::host::Committed::Committed(_) =
                        hosted.commit(self.last()?, events)?
                    {
                        return Ok(());
                    }
                }
                Err(Failure::not_run("the store moved under each commit"))
            }
        }
    }

    /// Commits `events` as they are where the store's last event is still
    /// `base`: not run where it moved, and nothing committed.
    pub fn commit_at(&mut self, base: u64, events: &[Event]) -> Result<(), Failure> {
        let moved = |last: u64| {
            Failure::not_run(format!(
                "the store at {} moved: its last entry is {last}, not {base}",
                self.location
            ))
        };
        match &self.access {
            Access::Alone(alone) => {
                let last = self.last()?;
                if last != base {
                    return Err(moved(last));
                }
                self.files().hold_each(events)?;
                alone.commit(events)
            }
            Access::Host(hosted) => match hosted.commit(base, events)? {
                crate::host::Committed::Committed(_) => Ok(()),
                crate::host::Committed::Moved(last) => Err(moved(last)),
            },
        }
    }

    /// Commits `inputs` as they are, whatever they hold, as another
    /// program that does not hold to boom's schema commits them: for a
    /// test.
    pub fn commit_inputs(
        &mut self,
        inputs: Vec<livestore_schema::EventInput>,
    ) -> Result<(), Failure> {
        self.alone()?.commit_inputs(inputs)
    }

    /// The log's events, in order, as the store's event log holds them.
    pub fn events(&mut self) -> Result<Vec<Logged>, Failure> {
        let leader = self.alone()?.leader()?;
        let db = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
        let conn = db.eventlog_conn();
        let mut statement = conn.prepare(
            "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId \
             FROM eventlog WHERE seqNumClient = 0 ORDER BY seqNumGlobal, seqNumClient",
        )?;
        let events = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        count_read(events.len());
        events
            .into_iter()
            .map(|(number, parent, name, args, client, session)| {
                Ok(Logged {
                    number: u64::try_from(number).unwrap_or(0),
                    parent: u64::try_from(parent).unwrap_or(0),
                    name,
                    client,
                    session,
                    args: serde_json::from_str(&args).map_err(|error| {
                        Failure::not_run(format!(
                            "the store's event {number} does not read: {error}"
                        ))
                    })?,
                })
            })
            .collect()
    }

    /// Checks the log against the store's tree, replays the whole log in
    /// memory and compares each table with the replay, building the
    /// tables again where one differs, and naming each that did
    /// (record-store, "boom verify checks the log and rebuilds the
    /// views"). Where the tree does not hold, not run, naming the first
    /// entry whose leaf differs, and nothing written.
    pub fn verify(&mut self) -> Result<Verified, Failure> {
        let alone = self.alone()?;
        let events = self.events()?;
        let db = Leading(alone.leader()?);
        let replayed = ledger::replay(&events)?;
        let leaves = |db: &dyn Db| -> Result<Vec<(u64, String)>, Failure> {
            db.rows("SELECT number, leaf FROM tree ORDER BY number", &[])?
                .into_iter()
                .map(|row| Ok((row.get::<u64>(0)?, row.get::<String>(1)?)))
                .collect()
        };
        // A tree table that does not read is built again with the others.
        let kept = leaves(&db).or_else(|_| leaves(&replayed))?;
        check_tree(&self.location, &events, &kept)?;
        check_signed_heads(&self.location, &replayed)?;
        let mut rebuilt = Vec::new();
        for table in ledger::table_names() {
            // A table that does not read, as one dropped, differs.
            let held = ledger::rows_of(&db, table).ok();
            if held != Some(ledger::rows_of(&replayed, table)?) {
                rebuilt.push(table.to_owned());
            }
        }
        if !rebuilt.is_empty() {
            let leader = alone.leader()?;
            let held = leader.db().lock().unwrap_or_else(PoisonError::into_inner);
            held.rebuild_state().map_err(|error| {
                Failure::not_run(format!("the tables could not be built again: {error}"))
            })?;
        }
        let (seq, head) = head_entry(&db)?;
        Ok(Verified { seq, head, rebuilt })
    }
}

/// Checks each event's leaf against the one the store's tree keeps at its
/// number: not run, naming the first entry where they differ, or where
/// the log and the tree do not hold the same numbers (record-log, "A
/// changed or removed entry is found").
fn check_tree(
    location: &Location,
    events: &[Logged],
    kept: &[(u64, String)],
) -> Result<(), Failure> {
    let altered = |seq: u64, what: &str| {
        Failure::not_run(format!(
            "the store at {location} is altered: entry {seq} {what}"
        ))
    };
    for (at, event) in events.iter().enumerate() {
        let number = at as u64 + 1;
        if event.number != number {
            return Err(altered(number, "is missing from the log, or out of order"));
        }
        let leaf = crate::tree::leaf(&crate::tree::Placed {
            number: event.number,
            parent: event.parent,
            name: &event.name,
            client: &event.client,
            session: &event.session,
            args: &event.args,
        });
        match kept.get(at) {
            Some((seq, kept)) if *seq == number && *kept == leaf => {}
            _ => {
                return Err(altered(
                    number,
                    "does not match its leaf in the store's tree",
                ))
            }
        }
    }
    if kept.len() > events.len() {
        return Err(altered(
            events.len() as u64 + 1,
            "is missing from the log: the store's tree holds its leaf",
        ));
    }
    Ok(())
}

/// Checks the head that each act a person signed names in its
/// `read_up_to` against the tree that the log gives there. The tree in
/// the store's tables is built again from the log where the tables are
/// lost, so a changed event and lost tables leave the two in step; a
/// signed act still holds the head its signer read, and where the log
/// does not give it, the log is not the one the signer read: not run,
/// naming the act and the entry it read up to (record-log, "A changed or
/// removed entry is found").
fn check_signed_heads(location: &Location, replayed: &dyn Db) -> Result<(), Failure> {
    let heads: BTreeMap<u64, String> = replayed
        .rows("SELECT number, head FROM tree", &[])?
        .into_iter()
        .map(|row| Ok((row.get::<u64>(0)?, row.get::<String>(1)?)))
        .collect::<Result<_, Failure>>()?;
    for row in replayed.rows(
        "SELECT seq, signer, signed FROM acts WHERE signer IS NOT NULL ORDER BY seq",
        &[],
    )? {
        let seq = row.get::<u64>(0)?;
        let signed: serde_json::Value =
            serde_json::from_str(&row.get::<String>(2)?).unwrap_or_default();
        let Ok(read) = serde_json::from_value::<entry::ReadUpTo>(signed["read_up_to"].clone())
        else {
            continue;
        };
        if read.number >= seq {
            continue;
        }
        let given = if read.number == 0 {
            crate::tree::EMPTY
        } else {
            heads.get(&read.number).map_or("", String::as_str)
        };
        if given != read.head {
            return Err(Failure::not_run(format!(
                "the store at {location} is altered: entry {seq}, signed by {}, read the log up to entry {} with a tree head that the log does not give there",
                row.get::<String>(1)?,
                read.number
            )));
        }
    }
    Ok(())
}

/// What a reader that writes nothing reads from a store: the log's last
/// entry, the repositories it registers, and the claims that it asks for
/// (term-check; session-context).
#[derive(Debug, Clone)]
pub struct ReadOnly {
    /// The log's last entry, `(number, tree head)`; `(0, the head of no
    /// leaves)` for an empty log.
    pub head: (u64, String),
    /// The repositories the store registers.
    pub repositories: Vec<judge::Repository>,
    /// A state that holds each claim that the reader asks for, and maybe
    /// other claims.
    pub state: State,
}

/// The claims that a reader that writes nothing asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// Each claim whose accepted version is a term.
    Terms,
    /// Each claim that has an accepted version.
    Accepted,
}

/// Reads the accepted terms of the store at `location`: [`read_only`] of
/// the terms.
pub fn read_terms(location: &Location) -> Result<ReadOnly, Failure> {
    read_only(location, Wanted::Terms, |_, read| Ok(read))
}

/// Reads the store at `location` and commits nothing, and answers with
/// `answer` on its reads, which can also read the blobs (term-check;
/// session-context).
pub fn read_only<T>(
    location: &Location,
    wanted: Wanted,
    answer: impl FnOnce(&dyn Db, ReadOnly) -> Result<T, Failure>,
) -> Result<T, Failure> {
    let mut store = Store::open(location)?;
    store.read(|db| {
        let mut state = State::default();
        let filter = match wanted {
            Wanted::Terms => "WHERE kind = 'term' AND standing IS NOT NULL",
            Wanted::Accepted => "WHERE standing IS NOT NULL",
        };
        load_claims(db, &mut state, filter, &[])?;
        let read = ReadOnly {
            head: head_entry(db)?,
            repositories: repositories(db)?,
            state,
        };
        answer(db, read)
    })
}

/// The part of the state a command needs: every person, the claims it
/// names, and, for an import, every claim with a version that came in
/// from a file. A command loads only these rows from the tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scope {
    /// The claims named.
    pub names: BTreeSet<String>,
    /// Whether every claim with an imported version is needed too.
    pub imported: bool,
    /// The notes named, by their names, which an answer names
    /// (narrative-notes).
    pub notes: BTreeSet<String>,
    /// Whether every outline is needed too, which the judge reads for the
    /// one design book of a store (views).
    pub outlines: bool,
    /// The act hashes the entries link, and the act hash of each entry
    /// of another tool, which the judge finds among the counted entries
    /// (record-log, "A link names an entry that the log holds").
    pub acts: BTreeSet<String>,
    /// The change records named, each by its repository and its name
    /// (change-records).
    pub changes: BTreeSet<(String, String)>,
    /// The entries that the signed acts name in their `read_up_to`, by
    /// number, whose heads the judge reads (persons-acts).
    pub reads: BTreeSet<u64>,
    /// The persons whose acts are judged, whose last signed acts the
    /// judge reads (persons-acts).
    pub signers: BTreeSet<String>,
}

impl Scope {
    /// The claims `names` names.
    pub fn names<I: IntoIterator<Item = S>, S: Into<String>>(names: I) -> Scope {
        Scope {
            names: names.into_iter().map(Into::into).collect(),
            ..Scope::default()
        }
    }

    /// What judging `entries` needs.
    pub fn of<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Scope {
        let mut scope = Scope::default();
        for entry in entries {
            scope.acts.extend(entry.act.links().iter().cloned());
            if let Some(read) = &entry.read {
                scope.reads.insert(read.read_up_to.number);
            }
            if let Actor::Person(person) = &entry.actor {
                scope.signers.insert(person.clone());
            }
            match &entry.act {
                Act::Registered { .. } => {}
                Act::Other { .. } => {
                    scope.acts.insert(entry::act_hash(&entry.signed_part()));
                }
                Act::Recorded { change, .. } => {
                    scope
                        .changes
                        .insert((change.repository.clone(), change.name.clone()));
                    scope.names.extend(
                        change
                            .covers
                            .iter()
                            .filter_map(|covered| covered.split_once('@'))
                            .map(|(name, _)| name.to_owned()),
                    );
                }
                Act::Approved { covers, .. } => {
                    scope.names.extend(
                        covers
                            .iter()
                            .filter_map(|covered| covered.split_once('@'))
                            .map(|(name, _)| name.to_owned()),
                    );
                }
                Act::Proposed {
                    claim,
                    imported,
                    attach,
                } => {
                    scope.names.insert(claim.name.clone());
                    scope.imported |= imported.is_some();
                    scope.outlines |= claim.kind == Kind::Outline;
                    // The claims its edges and its contexts name, for the
                    // judge to find the versions they meant (claim-edges;
                    // context-claims).
                    scope
                        .notes
                        .extend(claim.answers.iter().map(|answer| answer.note.clone()));
                    scope.names.extend(
                        claim
                            .source
                            .iter()
                            .chain(&claim.changes)
                            .chain(&claim.includes)
                            .chain(&claim.narratives)
                            .chain(&claim.cause)
                            .chain(claim.supersedes.as_ref().map(|s| &s.claim))
                            .chain(crate::judge::contexts(attach.as_ref()))
                            .filter_map(|edge| edge.split_once('@'))
                            .map(|(name, _)| name.to_owned()),
                    );
                }
                Act::Accepted { versions }
                | Act::Rejected { versions, .. }
                | Act::Withdrawn { versions, .. } => {
                    scope
                        .names
                        .extend(versions.iter().map(|named| named.name.clone()));
                }
                Act::Noted { name, .. } => {
                    scope.names.insert(name.clone());
                }
                Act::Repository { .. } => {}
            }
        }
        scope
    }
}

/// What `boom verify` found: the log's last entry, the tree's head
/// there, and the tables it built again because their rows differed from
/// the replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// The log's last entry's number, 0 for an empty log.
    pub seq: u64,
    /// The tree's head at it.
    pub head: String,
    /// The tables whose rows differed, in the tables' order.
    pub rebuilt: Vec<String>,
}

/// An entry to append: its signed part, its signature where it has
/// one, and the bytes of what it names: its body, carried by its event,
/// and its files, kept beside the store.
#[derive(Debug, Clone, Copy)]
pub struct Append<'a> {
    /// Its signed part, as signed.
    pub signed: &'a str,
    /// Its armored signature.
    pub signature: Option<&'a str>,
    /// The bytes of its body and of the files it names.
    pub blobs: &'a [&'a [u8]],
}

/// Refuses `blobs` where the body that `entry` names is among them and
/// larger than a body holds, naming its size and the limit (record-store,
/// "Long text stored once by its fingerprint").
pub fn bodies_fit(entry: &Entry, blobs: &[&[u8]]) -> Result<(), Failure> {
    let bodies = entry.bodies_named();
    for bytes in blobs {
        if bodies.contains(&crate::sha256_hex(bytes)) {
            entry::body_fits(bytes).map_err(Failure::Refused)?;
        }
    }
    Ok(())
}

/// The first of `named` that neither `carried` nor the store holds,
/// where there is one: as a blob, or, where `files`, as a file that an
/// event before lists.
fn missing(
    db: &dyn Db,
    named: Vec<String>,
    carried: &[Blob],
    files: bool,
) -> Result<Option<String>, Failure> {
    for named in named {
        let held = carried.iter().any(|blob| blob.fingerprint == named)
            || held_blob(db, &named)?
            || (files && listed_file(db, &named)?);
        if !held {
            return Ok(Some(named));
        }
    }
    Ok(None)
}

/// Whether the store holds the blob named `fingerprint`.
pub(crate) fn held_blob(db: &dyn Db, fingerprint: &str) -> Result<bool, Failure> {
    Ok(db
        .row(
            "SELECT 1 FROM blobs WHERE fingerprint = ?",
            &binds![fingerprint],
        )?
        .is_some())
}

/// Whether an event lists the file `fingerprint`.
fn listed_file(db: &dyn Db, fingerprint: &str) -> Result<bool, Failure> {
    Ok(db
        .row(
            "SELECT 1 FROM files WHERE fingerprint = ?",
            &binds![fingerprint],
        )?
        .is_some())
}

/// Whether an event before names the file `fingerprint`: lists it, or,
/// as an older boom's event, carries it (ledger-events, "An event lists
/// the files that its entry names first").
pub(crate) fn named_file(db: &dyn Db, fingerprint: &str) -> Result<bool, Failure> {
    Ok(listed_file(db, fingerprint)? || held_blob(db, fingerprint)?)
}

/// Why the files that `listed` gives differ from the files that `entry`
/// names and that no event before names, where they do (ledger-events,
/// "An event whose files differ from its entry's counts for nothing").
fn files_differ(db: &dyn Db, entry: &Entry, listed: &[File]) -> Result<Option<String>, Failure> {
    let named = entry.files_named();
    for file in listed {
        if !named.contains(&file.fingerprint) {
            continue;
        }
        if named_file(db, &file.fingerprint)? {
            return Ok(Some(format!(
                "its event lists the file {}, which an event before it names",
                file.fingerprint
            )));
        }
    }
    for fingerprint in named {
        if !listed.iter().any(|file| file.fingerprint == fingerprint)
            && !named_file(db, &fingerprint)?
        {
            return Ok(Some(format!(
                "it names the file {fingerprint}, which its event does not list and no event before it names"
            )));
        }
    }
    Ok(None)
}

/// The statements that judge the entry of `event`, read against `db`,
/// and write what it changes: its judgment, its act, the blobs it
/// carries, the files it lists and, where it counts, the rows it
/// touches. An event that does not hold to its schema, whose name is not
/// its act's, whose blob does not hash or is no body of its version,
/// whose files differ from its entry's, or whose entry names a body that
/// no event carries, counts for nothing (ledger-events).
pub(crate) fn materialize_entry(
    event: &Logged,
    db: &dyn Db,
    writes: &mut Writes,
) -> Result<(), Failure> {
    let seq = event.number;
    let refuse = |writes: &mut Writes, signed: &str, signature: Option<&str>, why: String| {
        write_judgment(
            writes,
            seq,
            &Judgment {
                counted: false,
                reason: Some(why),
            },
        );
        write_act(writes, seq, signed, None, false, None, signature);
    };
    let read = match Event::read(&event.name, &event.args) {
        Ok(read) => read,
        Err(why) => {
            let signed = Event::signed_of(&event.args);
            refuse(writes, &signed, None, why);
            return Ok(());
        }
    };
    let signature = read.signature.as_deref();
    let entry = match Entry::parse(&read.signed) {
        Ok(entry) => entry,
        Err(why) => {
            refuse(writes, &read.signed, signature, why);
            return Ok(());
        }
    };
    if let Err(why) = read.check(&entry) {
        refuse(writes, &read.signed, signature, why);
        return Ok(());
    }
    // The files that the event lists, where they are those that its
    // entry names first, as the blobs it carries, whether or not the
    // judge counts it (ledger-events, "An event lists the files that its
    // entry names first").
    let differ = match &read.files {
        Some(listed) => files_differ(db, &entry, listed)?,
        None => None,
    };
    if differ.is_none() {
        for file in read.files.iter().flatten() {
            writes.exec(
                "INSERT OR IGNORE INTO files (fingerprint, size) VALUES (?, ?)",
                binds![file.fingerprint.as_str(), file.size],
            );
        }
    }
    for blob in &read.blobs {
        use base64::Engine as _;
        writes.exec(
            "INSERT OR IGNORE INTO blobs (fingerprint, bytes) VALUES (?, ?)",
            binds![
                blob.fingerprint.as_str(),
                base64::engine::general_purpose::STANDARD.encode(&blob.bytes)
            ],
        );
    }
    let mut state = load_state_for(db, &Scope::of([&entry]))?;
    let signer = judge::signed_by(&state, &entry, &read.signed, signature);
    let mut judgment = judge::step(&mut state, seq, &read.signed, signature);
    if let (true, Some(why)) = (judgment.counted, differ) {
        judgment = Judgment {
            counted: false,
            reason: Some(why),
        };
    }
    if judgment.counted {
        // An event that lists its files carries its bodies; an older
        // boom's event carries each blob (ledger-events, "An event of an
        // older boom carries each blob").
        let named = match &read.files {
            Some(_) => entry.bodies_named(),
            None => entry.blobs_named(),
        };
        if let Some(named) = missing(db, named, &read.blobs, read.files.is_none())? {
            judgment = Judgment {
                counted: false,
                reason: Some(format!(
                    "it names the blob {named}, which neither its event nor an event before it carries"
                )),
            };
        }
    }
    if judgment.counted {
        read_body_of(db, &mut state, &entry, &read.blobs);
        write_touched(writes, &state, &entry)?;
        if changes_the_book(&state, &entry) {
            write_book(writes, &book_state(db, &state)?);
        }
    }
    write_judgment(writes, seq, &judgment);
    write_act(
        writes,
        seq,
        &read.signed,
        Some(&entry),
        judgment.counted,
        signer.as_deref(),
        signature,
    );
    Ok(())
}

/// Writes the rows an entry that counts touched.
fn write_touched(writes: &mut Writes, state: &State, entry: &Entry) -> Result<(), Failure> {
    match &entry.act {
        // Their rows are written with the entry's act (write_act).
        Act::Other { .. } | Act::Approved { .. } | Act::Recorded { .. } => {}
        Act::Registered { person, .. } => write_person(writes, &state.persons[person]),
        Act::Proposed { claim, .. } => {
            write_claim(writes, holding(state, &claim.name, &claim.version));
        }
        Act::Accepted { versions } => {
            for named in versions {
                write_claim(writes, holding(state, &named.name, &named.version));
                // The claim that the accept took out of force (claim-versions).
                if let Some(superseded) = judge::superseded_by(state, &named.name, &named.version) {
                    write_claim(writes, superseded);
                }
            }
        }
        Act::Rejected { versions, .. } | Act::Withdrawn { versions, .. } => {
            for named in versions {
                write_claim(writes, holding(state, &named.name, &named.version));
            }
        }
        Act::Repository { name, .. } => write_repository(writes, &state.repositories[name]),
        Act::Noted {
            name,
            version,
            paragraph,
            words,
            ..
        } => {
            let person = match &entry.actor {
                Actor::Person(person) => person.as_str(),
                Actor::Agent { .. } => "",
            };
            let note = crate::narrative::note_name(name, version, *paragraph, words, person);
            write_note(writes, &state.notes[&note]);
        }
    }
    Ok(())
}

/// Writes the act of the entry numbered `seq`, whose signed part as
/// stored is `signed`: its act hash, whether it counts, the person whose
/// key signed it, its signed part and its signature; and, where it
/// counts, each of its links, its approval and its change record
/// (lineage, "The views of the links").
fn write_act(
    writes: &mut Writes,
    seq: u64,
    signed: &str,
    entry: Option<&Entry>,
    counted: bool,
    signer: Option<&str>,
    signature: Option<&str>,
) {
    let act = entry.map_or_else(
        || {
            serde_json::from_str::<serde_json::Value>(signed)
                .ok()
                .and_then(|value| value.get("act")?.as_str().map(str::to_owned))
                .unwrap_or_default()
        },
        |entry| entry.act.name().to_owned(),
    );
    writes.exec(
        "INSERT OR REPLACE INTO acts (seq, act_hash, act, counted, signer, signed, signature) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        binds![
            seq,
            entry::act_hash(signed),
            act,
            counted,
            signer,
            signed,
            signature
        ],
    );
    if let Some(entry) = entry.filter(|_| counted) {
        if let Act::Approved { plan, covers, .. } = &entry.act {
            writes.exec(
                "INSERT OR REPLACE INTO approvals (act_hash, seq, plan, covers) VALUES (?, ?, ?, ?)",
                binds![entry::act_hash(signed), seq, plan, to_json(covers)],
            );
        }
        if let Act::Recorded { change, .. } = &entry.act {
            writes.exec(
                "INSERT OR REPLACE INTO changes (act_hash, seq, repository, name, version, base) \
                 VALUES (?, ?, ?, ?, ?, ?)",
                binds![
                    entry::act_hash(signed),
                    seq,
                    &change.repository,
                    &change.name,
                    &change.version,
                    &change.base
                ],
            );
            for file in &change.files {
                writes.exec(
                    "INSERT OR REPLACE INTO change_files (act_hash, path, sha256) VALUES (?, ?, ?)",
                    binds![entry::act_hash(signed), &file.path, &file.sha256],
                );
            }
        }
        for (position, target) in entry.act.links().iter().enumerate() {
            writes.exec(
                "INSERT OR REPLACE INTO links (seq, position, target) VALUES (?, ?, ?)",
                binds![seq, position, target],
            );
        }
    }
}

/// Reads into `state` the counted entries whose act hash `filter`
/// selects, the first of each act hash.
fn load_acts(
    db: &dyn Db,
    state: &mut State,
    filter: &str,
    params: &[crate::db::SqlValue],
) -> Result<(), Failure> {
    let rows = db.rows(
        &format!("SELECT act_hash, seq, act FROM acts WHERE counted = 1 {filter} ORDER BY seq"),
        params,
    )?;
    for row in rows {
        let hash: String = row.get(0)?;
        let seq: u64 = row.get(1)?;
        let act: String = row.get(2)?;
        state.acts.entry(hash).or_insert(judge::Acted { seq, act });
    }
    Ok(())
}

/// Reads into `state` the change record `(repository, name)`, with each of
/// its versions and the version a counted landing links first; nothing
/// where the store holds none (change-records).
fn load_change(
    db: &dyn Db,
    state: &mut State,
    repository: &str,
    name: &str,
) -> Result<(), Failure> {
    let key = (repository.to_owned(), name.to_owned());
    if state.changes.contains_key(&key) {
        return Ok(());
    }
    let versions = db
        .rows(
            "SELECT act_hash, seq, version, base FROM changes WHERE repository = ? AND name = ? ORDER BY seq",
            &binds![repository, name],
        )?
        .into_iter()
        .map(|row| {
            Ok(judge::ChangeVersion {
                act_hash: row.get(0)?,
                seq: row.get(1)?,
                version: row.get(2)?,
                base: row.get(3)?,
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    if versions.is_empty() {
        return Ok(());
    }
    let landed: Option<String> = db
        .row(
            "SELECT changes.version FROM changes JOIN links ON links.target = changes.act_hash \
             JOIN acts ON acts.seq = links.seq \
             WHERE changes.repository = ? AND changes.name = ? AND acts.act = ? AND acts.counted = 1 \
             ORDER BY acts.seq LIMIT 1",
            &binds![repository, name, judge::LANDED],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    for version in &versions {
        state.recorded.insert(
            version.act_hash.clone(),
            (key.0.clone(), key.1.clone(), version.version.clone()),
        );
    }
    state.changes.insert(
        key,
        judge::ChangeRecord {
            repository: repository.to_owned(),
            name: name.to_owned(),
            versions,
            landed,
        },
    );
    Ok(())
}

/// The change record `(repository, name)` as the tables hold it, or none.
pub fn change_record(
    db: &dyn Db,
    repository: &str,
    name: &str,
) -> Result<Option<judge::ChangeRecord>, Failure> {
    let mut state = State::default();
    load_change(db, &mut state, repository, name)?;
    Ok(state
        .changes
        .remove(&(repository.to_owned(), name.to_owned())))
}

/// The change records whose versions `filter` selects, each by its
/// repository and its name.
fn change_names(
    db: &dyn Db,
    filter: &str,
    params: &[crate::db::SqlValue],
) -> Result<Vec<(String, String)>, Failure> {
    db.rows(
        &format!(
            "SELECT DISTINCT repository, name FROM changes {filter} ORDER BY repository, name"
        ),
        params,
    )?
    .into_iter()
    .map(|row| Ok((row.get(0)?, row.get(1)?)))
    .collect()
}

/// Reads every counted approval of a plan into `state` (plan-approvals).
fn load_approvals(db: &dyn Db, state: &mut State) -> Result<(), Failure> {
    for row in db.rows("SELECT act_hash, seq, plan, covers FROM approvals", &[])? {
        let hash: String = row.get(0)?;
        let covers: String = row.get(3)?;
        state.approvals.insert(
            hash,
            judge::Approval {
                seq: row.get(1)?,
                plan: row.get(2)?,
                covers: from_json(&covers)?,
            },
        );
    }
    Ok(())
}

fn write_note(writes: &mut Writes, note: &judge::Note) {
    writes.exec(
        "INSERT OR REPLACE INTO notes (name, narrative, version, paragraph, fingerprint, words, \
         person, at, noted_in) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        binds![
            &note.name,
            &note.narrative,
            &note.version,
            note.paragraph,
            &note.fingerprint,
            &note.words,
            &note.person,
            note.at,
            note.noted_in
        ],
    );
}

/// Reads into `state` the notes `filter` selects.
fn load_notes(
    db: &dyn Db,
    state: &mut State,
    filter: &str,
    params: &[crate::db::SqlValue],
) -> Result<(), Failure> {
    let rows = db.rows(
        &format!(
            "SELECT name, narrative, version, paragraph, fingerprint, words, person, at, noted_in \
             FROM notes {filter}"
        ),
        params,
    )?;
    for row in rows {
        let note = judge::Note {
            name: row.get(0)?,
            narrative: row.get(1)?,
            version: row.get(2)?,
            paragraph: row.get(3)?,
            fingerprint: row.get(4)?,
            words: row.get(5)?,
            person: row.get(6)?,
            at: row.get(7)?,
            noted_in: row.get(8)?,
        };
        state.notes.insert(note.name.clone(), note);
    }
    Ok(())
}

/// The claim of `state` that holds `name@version`, an entry that counts
/// named.
fn holding<'a>(state: &'a State, name: &str, version: &str) -> &'a Claim {
    state
        .holding(name, version)
        .expect("a counted entry's version is in the state")
}

/// Where `entry` proposes a version of a narrative, reads its body's
/// paragraphs into `state`, for the judge to check a note on it: from
/// `pending`, the blobs carried with it, or else the store's.
fn read_body_of(db: &dyn Db, state: &mut State, entry: &Entry, pending: &[Blob]) {
    if let Act::Proposed { claim, .. } = &entry.act {
        if claim.kind == Kind::Narrative {
            if let Some(body) = &claim.body {
                if let Some(blob) = pending.iter().find(|blob| &blob.fingerprint == body) {
                    if let Ok(text) = String::from_utf8(blob.bytes.clone()) {
                        state
                            .paragraphs
                            .insert(body.clone(), crate::narrative::fingerprints(&text));
                    }
                } else {
                    read_paragraphs(db, state, body);
                }
            }
        }
    }
}

/// Reads the paragraphs of the body `fingerprint` into `state`, where the
/// store holds it as text; a body it does not hold has none, and a note on
/// it is refused.
fn read_paragraphs(db: &dyn Db, state: &mut State, fingerprint: &str) {
    if state.paragraphs.contains_key(fingerprint) {
        return;
    }
    if let Some(text) = blob(db, fingerprint)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
    {
        state.paragraphs.insert(
            fingerprint.to_owned(),
            crate::narrative::fingerprints(&text),
        );
    }
}

/// Reads the paragraphs of each version of each narrative of `state`.
fn read_all_paragraphs(db: &dyn Db, state: &mut State) {
    let bodies: Vec<String> = state
        .claims
        .values()
        .filter(|claim| claim.kind == Kind::Narrative)
        .flat_map(|claim| claim.versions.iter())
        .filter_map(|version| version.proposal.body.clone())
        .collect();
    for body in bodies {
        read_paragraphs(db, state, &body);
    }
}

fn write_judgment(writes: &mut Writes, seq: u64, judgment: &Judgment) {
    writes.exec(
        "INSERT OR REPLACE INTO judgments (seq, counted, reason) VALUES (?, ?, ?)",
        binds![seq, judgment.counted, &judgment.reason],
    );
}

fn write_repository(writes: &mut Writes, repository: &judge::Repository) {
    writes.exec(
        "INSERT OR REPLACE INTO repositories (name, remote, session, set_by, set_in) VALUES (?, ?, ?, ?, ?)",
        binds![
            &repository.name,
            &repository.remote,
            repository.session,
            &repository.set_by,
            repository.set_in
        ],
    );
}

/// The repositories the tables hold, by name (repository-settings).
pub fn repositories(db: &dyn Db) -> Result<Vec<judge::Repository>, Failure> {
    db.rows(
        "SELECT name, remote, session, set_by, set_in FROM repositories ORDER BY name",
        &[],
    )?
    .into_iter()
    .map(|row| {
        Ok(judge::Repository {
            name: row.get(0)?,
            remote: row.get(1)?,
            session: row.get(2)?,
            set_by: row.get(3)?,
            set_in: row.get(4)?,
        })
    })
    .collect()
}

fn write_person(writes: &mut Writes, person: &Person) {
    writes.exec(
        "INSERT OR REPLACE INTO persons (name, key, owner, registered_in) VALUES (?, ?, ?, ?)",
        binds![
            &person.name,
            crate::sign::key_line(&person.key),
            person.owner,
            person.registered_in
        ],
    );
}

fn to_json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("a view's field is JSON")
}

fn write_claim(writes: &mut Writes, claim: &Claim) {
    let term = claim.repository.as_deref().unwrap_or_default();
    writes.exec(
        "DELETE FROM versions WHERE name = ? AND term = ?",
        binds![&claim.name, term],
    );
    for table in ["edges", "paths", "bindings"] {
        writes.exec(
            &format!("DELETE FROM {table} WHERE name = ? AND term = ?"),
            binds![&claim.name, term],
        );
    }
    writes.exec(
        "INSERT OR REPLACE INTO claims (name, term, kind, standing) VALUES (?, ?, ?, ?)",
        binds![&claim.name, term, claim.kind.as_str(), &claim.standing],
    );
    write_search(writes, claim, term);
    write_waiting(writes, claim, term);
    for version in &claim.versions {
        writes.exec(
            "INSERT INTO versions (name, term, version, base, statement, scenarios, body, \
             proposer, proposed_in, status, decided_by, decided_in, reason, repositories, \
             contexts, imported, proposal) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            binds![
                &claim.name,
                term,
                &version.proposal.version,
                &version.proposal.base,
                &version.proposal.statement,
                to_json(&version.proposal.scenarios),
                &version.proposal.body,
                to_json(&version.proposer),
                version.proposed_in,
                version.status.as_str(),
                &version.decided_by,
                version.decided_in,
                &version.reason,
                to_json(&version.repositories),
                to_json(&version.contexts),
                version.imported.as_ref().map(to_json),
                to_json(&version.proposal),
            ],
        );
        write_edges(writes, &claim.name, term, &version.proposal);
        write_scope(writes, &claim.name, term, version);
    }
}

/// The words of `claim` in `search` where it stands, which a search reads
/// (record-store, "The design book, search and what waits are tables").
fn write_search(writes: &mut Writes, claim: &Claim, term: &str) {
    writes.exec(
        "DELETE FROM search WHERE name = ? AND term = ?",
        binds![&claim.name, term],
    );
    let Some(version) = claim
        .standing
        .as_deref()
        .and_then(|standing| claim.version(standing))
    else {
        return;
    };
    let imported = version.imported.as_ref();
    writes.exec(
        "INSERT INTO search (name, term, version, legacy, statement, section, scenarios, body) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        binds![
            &claim.name,
            term,
            &version.proposal.version,
            imported.and_then(|imported| imported.legacy.as_deref()),
            &version.proposal.statement,
            imported.and_then(|imported| imported.section.as_deref()),
            to_json(&version.proposal.scenarios),
            &version.proposal.body,
        ],
    );
}

/// The versions of `claim` that wait on a person, in `waiting`, each with
/// its author and the entry that proposed it.
fn write_waiting(writes: &mut Writes, claim: &Claim, term: &str) {
    writes.exec(
        "DELETE FROM waiting WHERE name = ? AND term = ?",
        binds![&claim.name, term],
    );
    for version in claim
        .versions
        .iter()
        .filter(|version| version.status == Status::Proposed)
    {
        writes.exec(
            "INSERT INTO waiting (name, term, version, author, proposed_in) VALUES (?, ?, ?, ?, ?)",
            binds![
                &claim.name,
                term,
                &version.proposal.version,
                to_json(&version.proposer),
                version.proposed_in
            ],
        );
    }
}

/// The words of each claim that stands, from `search`, by its name and
/// its repository: its legacy id, its statement, its section, its
/// scenarios and the fingerprint of its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// An imported record's number or a rule's id.
    pub legacy: Option<String>,
    /// Its statement.
    pub statement: String,
    /// An imported rule's heading.
    pub section: Option<String>,
    /// Its scenarios.
    pub scenarios: Vec<String>,
    /// The fingerprint of its body.
    pub body: Option<String>,
}

/// The words of each claim that stands, as `search` holds them, by its
/// name and its repository's name, or none for one of no repository.
pub fn search_words(
    db: &dyn Db,
) -> Result<std::collections::BTreeMap<(String, String), Words>, Failure> {
    db.rows(
        "SELECT name, term, legacy, statement, section, scenarios, body FROM search",
        &[],
    )?
    .into_iter()
    .map(|row| {
        let scenarios: String = row.get(5)?;
        Ok((
            (row.get(0)?, row.get(1)?),
            Words {
                legacy: row.get(2)?,
                statement: row.get(3)?,
                section: row.get(4)?,
                scenarios: from_json(&scenarios)?,
                body: row.get(6)?,
            },
        ))
    })
    .collect()
}

/// The design book as `book` holds it.
pub fn book(db: &dyn Db) -> Result<crate::view::Book, Failure> {
    let rows = db.rows(
        "SELECT part, chapter, section, name, version, title, status, open_notes, held, body \
         FROM book ORDER BY position",
        &[],
    )?;
    let mut placed = Vec::with_capacity(rows.len());
    for row in rows {
        let status: String = row.get(6)?;
        placed.push(crate::view::Placed {
            part: row.get(0)?,
            chapter: row.get(1)?,
            section: row.get(2)?,
            name: row.get(3)?,
            version: row.get(4)?,
            title: row.get(5)?,
            status: Status::from_name(&status)
                .ok_or_else(|| Failure::not_run(format!("the book holds no status {status}")))?
                .as_str(),
            open_notes: usize::try_from(row.get::<u64>(7)?).unwrap_or(0),
            held: row.get(8)?,
            body: row.get(9)?,
        });
    }
    Ok(crate::view::Book::of_rows(placed))
}

/// Writes the design book of `state` into `book`, in place of its rows.
fn write_book(writes: &mut Writes, state: &State) {
    writes.exec("DELETE FROM book", Vec::new());
    for (position, row) in crate::view::book(state, None)
        .rows()
        .into_iter()
        .enumerate()
    {
        writes.exec(
            "INSERT INTO book (position, part, chapter, section, name, version, title, status, \
             open_notes, held, body) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            binds![
                position,
                row.part,
                row.chapter,
                row.section,
                row.name,
                row.version,
                row.title,
                row.status,
                row.open_notes,
                row.held,
                row.body
            ],
        );
    }
}

/// Whether a counted `entry` changes the design book: it proposes,
/// decides or withdraws a version of a narrative, a context or an
/// outline, or writes a note.
fn changes_the_book(state: &State, entry: &Entry) -> bool {
    let kinds = [Kind::Narrative, Kind::Context, Kind::Outline];
    match &entry.act {
        Act::Noted { .. } => true,
        act => act.targets().iter().any(|(name, version)| {
            state
                .holding(name, version)
                .is_some_and(|claim| kinds.contains(&claim.kind))
        }),
    }
}

/// The state the design book reads after `entry`: each narrative, context
/// and outline the tables hold, and every note, with those of `state`,
/// which the entry changed, in place of theirs.
fn book_state(db: &dyn Db, state: &State) -> Result<State, Failure> {
    let mut viewed = view_state(db)?;
    for (key, claim) in &state.claims {
        if matches!(claim.kind, Kind::Narrative | Kind::Context | Kind::Outline) {
            viewed.claims.insert(key.clone(), claim.clone());
        }
    }
    for (name, note) in &state.notes {
        viewed.notes.insert(name.clone(), note.clone());
    }
    Ok(viewed)
}

/// A row for each glob of a context version, with its repository and its
/// pattern, and a row for each context a version binds, with the version
/// of the context that the binding meant (context-claims).
fn write_scope(writes: &mut Writes, name: &str, term: &str, version: &Version) {
    for (position, glob) in version.proposal.paths.iter().enumerate() {
        let (repository, pattern) = glob.split_once(':').unwrap_or(("", glob));
        writes.exec(
            "INSERT INTO paths (name, term, version, position, repository, pattern) \
             VALUES (?, ?, ?, ?, ?, ?)",
            binds![
                name,
                term,
                &version.proposal.version,
                position,
                repository,
                pattern
            ],
        );
    }
    for stored in &version.contexts {
        let (context, meant) = stored.split_once('@').unwrap_or((stored, ""));
        writes.exec(
            "INSERT INTO bindings (name, term, version, context, context_version) \
             VALUES (?, ?, ?, ?, ?)",
            binds![name, term, &version.proposal.version, context, meant],
        );
    }
}

/// The contexts the version `name@version` binds, each
/// `<name>@<version>`; none where the tables hold no such version.
pub fn contexts_of(db: &dyn Db, name: &str, version: &str) -> Result<Vec<String>, Failure> {
    let contexts: Option<String> = db
        .row(
            "SELECT contexts FROM versions WHERE name = ? AND version = ?",
            &binds![name, version],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    contexts.as_deref().map_or(Ok(Vec::new()), from_json)
}

/// The globs of the accepted version of each context that name
/// `repository`, as `(name, version, pattern)`, in the order of the
/// contexts' names and then their globs.
pub fn accepted_globs(
    db: &dyn Db,
    repository: &str,
) -> Result<Vec<(String, String, String)>, Failure> {
    db.rows(
        "SELECT p.name, p.version, p.pattern FROM paths p \
         JOIN claims c ON c.name = p.name AND c.term = p.term AND c.standing = p.version \
         WHERE p.repository = ? ORDER BY p.name, p.position",
        &binds![repository],
    )?
    .into_iter()
    .map(|row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
    .collect()
}

/// The names of the contexts whose accepted version has a glob in
/// `repository`, sorted.
pub fn contexts_in(db: &dyn Db, repository: &str) -> Result<Vec<String>, Failure> {
    let mut names: Vec<String> = accepted_globs(db, repository)?
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    names.dedup();
    Ok(names)
}

/// A claim whose accepted version binds a context, as the tables hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    /// The claim.
    pub name: String,
    /// Its accepted version.
    pub version: String,
    /// The version of the context that the binding meant.
    pub meant: String,
}

/// Each claim whose accepted version binds the context `context`, in the
/// order of their names (context-claims, "boom show gives a context and a
/// binding").
pub fn bound_to(db: &dyn Db, context: &str) -> Result<Vec<Bound>, Failure> {
    db.rows(
        "SELECT b.name, b.version, b.context_version FROM bindings b \
         JOIN claims c ON c.name = b.name AND c.term = b.term AND c.standing = b.version \
         WHERE b.context = ? ORDER BY b.name, b.term",
        &binds![context],
    )?
    .into_iter()
    .map(|row| {
        Ok(Bound {
            name: row.get(0)?,
            version: row.get(1)?,
            meant: row.get(2)?,
        })
    })
    .collect()
}

/// A row for each edge of a version, in its order: each `source` and
/// `changes` with the claim and the version it meant, each `origin` with
/// its form and, for a file, its fingerprint (claim-edges), and the
/// version it supersedes (claim-versions). Its base is the `base` of its
/// row in `versions`.
fn write_edges(writes: &mut Writes, name: &str, term: &str, proposal: &Proposal) {
    let cause: Vec<String> = proposal.cause.iter().cloned().collect();
    let supersedes: Vec<String> = proposal
        .supersedes
        .iter()
        .map(|supersession| supersession.claim.clone())
        .collect();
    let insert =
        "INSERT INTO edges (name, term, version, edge, position, target_name, target_version, \
                  artifact, origin) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)";
    for (edge, edges) in [
        ("source", &proposal.source),
        ("changes", &proposal.changes),
        ("includes", &proposal.includes),
        ("narratives", &proposal.narratives),
        ("cause", &cause),
        ("supersedes", &supersedes),
    ] {
        for (position, stored) in edges.iter().enumerate() {
            let (target_name, target_version) = stored.split_once('@').unwrap_or((stored, ""));
            writes.exec(
                insert,
                binds![
                    name,
                    term,
                    &proposal.version,
                    edge,
                    position,
                    target_name,
                    target_version,
                    None::<String>,
                    None::<String>,
                ],
            );
        }
    }
    for (position, origin) in proposal.origin.iter().enumerate() {
        let artifact = match origin {
            Origin::File { fingerprint, .. } => Some(fingerprint.as_str()),
            Origin::Git { .. } | Origin::Elaboration { .. } => None,
        };
        writes.exec(
            insert,
            binds![
                name,
                term,
                &proposal.version,
                "origin",
                position,
                None::<String>,
                None::<String>,
                artifact,
                to_json(origin),
            ],
        );
    }
}

/// A version whose `source` or `changes` names a claim, as the tables
/// hold it (claim-edges, "boom show gives the claims that rest on a
/// claim").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resting {
    /// The edge: `source` or `changes`.
    pub edge: String,
    /// The claim whose version holds the edge.
    pub name: String,
    /// That version.
    pub version: String,
    /// The version of the named claim that the edge meant.
    pub meant: String,
}

/// Each edge `source` or `changes` to the claim `name` held by a version
/// that counts for its claim: its accepted version, or its newest where
/// none is accepted. In the order of the claims' names, then their
/// versions, then the edges.
pub fn resting_on(db: &dyn Db, name: &str) -> Result<Vec<Resting>, Failure> {
    db.rows(
        "SELECT e.edge, e.name, e.version, e.target_version FROM edges e \
         JOIN claims c ON c.name = e.name AND c.term = e.term \
         WHERE e.target_name = ? AND e.version = COALESCE(c.standing, \
           (SELECT v.version FROM versions v WHERE v.name = c.name AND v.term = c.term \
            ORDER BY v.proposed_in DESC LIMIT 1)) \
         ORDER BY e.name, e.term, e.edge DESC, e.position",
        &binds![name],
    )?
    .into_iter()
    .map(|row| {
        Ok(Resting {
            edge: row.get(0)?,
            name: row.get(1)?,
            version: row.get(2)?,
            meant: row.get(3)?,
        })
    })
    .collect()
}

/// A version as an edge meant it: its statement, and the accepted version
/// of its claim now, where one is; none where the tables hold no such
/// version.
pub fn meant(
    db: &dyn Db,
    name: &str,
    version: &str,
) -> Result<Option<(String, Option<String>)>, Failure> {
    db.row(
        "SELECT v.statement, c.standing FROM versions v \
         JOIN claims c ON c.name = v.name AND c.term = v.term \
         WHERE v.name = ? AND v.version = ?",
        &binds![name, version],
    )?
    .map(|row| Ok((row.get(0)?, row.get(1)?)))
    .transpose()
}

/// The name of the file an origin edge keeps under `fingerprint`, where
/// one does.
pub fn artifact_name(db: &dyn Db, fingerprint: &str) -> Result<Option<String>, Failure> {
    let origin: Option<String> = db
        .row(
            "SELECT origin FROM edges WHERE artifact = ? ORDER BY name, version, position LIMIT 1",
            &binds![fingerprint],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    if let Some(Origin::File { name, .. }) =
        origin.as_deref().map(from_json::<Origin>).transpose()?
    {
        return Ok(Some(name));
    }
    // A file of a change's folder, by the last part of its path
    // (change-records).
    let path: Option<String> = db
        .row(
            "SELECT path FROM change_files WHERE sha256 = ? ORDER BY act_hash, path LIMIT 1",
            &binds![fingerprint],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    Ok(path.map(|path| path.rsplit('/').next().unwrap_or(&path).to_owned()))
}

/// The name of each claim with a proposed version, as the tables hold it:
/// the claims that the batches that wait on a person start from
/// (narrative-page, "The batches that wait on a person").
pub fn proposed_names(db: &dyn Db) -> Result<BTreeSet<String>, Failure> {
    db.rows("SELECT DISTINCT name FROM waiting", &[])?
        .into_iter()
        .map(|row| row.get(0))
        .collect()
}

/// A version whose edge `supersedes` names a version of a claim, as the
/// tables hold it (claim-versions, "The person reads what a supersession
/// takes out of force").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Superseding {
    /// The claim whose version holds the edge.
    pub name: String,
    /// That version.
    pub version: String,
    /// Its status.
    pub status: String,
    /// The version of the named claim that the edge meant.
    pub meant: String,
}

/// Each version whose edge `supersedes` names a version of the claim
/// `name`, with its status, from the rows `supersedes` of `edges`: in the
/// order of the claims' names, then the order proposed.
pub fn superseding(db: &dyn Db, name: &str) -> Result<Vec<Superseding>, Failure> {
    db.rows(
        "SELECT e.name, e.version, v.status, e.target_version FROM edges e \
         JOIN versions v ON v.name = e.name AND v.version = e.version \
         WHERE e.edge = 'supersedes' AND e.target_name = ? \
         ORDER BY e.name, v.proposed_in",
        &binds![name],
    )?
    .into_iter()
    .map(|row| {
        Ok(Superseding {
            name: row.get(0)?,
            version: row.get(1)?,
            status: row.get(2)?,
            meant: row.get(3)?,
        })
    })
    .collect()
}

/// The name of each claim that a version of the claim `name` supersedes,
/// as the rows `supersedes` of `edges` hold them, sorted.
fn superseded_names(db: &dyn Db, name: &str) -> Result<Vec<String>, Failure> {
    db.rows(
        "SELECT DISTINCT target_name FROM edges WHERE edge = 'supersedes' AND name = ? \
         ORDER BY target_name",
        &binds![name],
    )?
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

/// Each version whose edge `cause` names `name@version`, as the tables
/// hold it, each `(name, version)`.
pub fn naming_cause(
    db: &dyn Db,
    name: &str,
    version: &str,
) -> Result<Vec<(String, String)>, Failure> {
    db.rows(
        "SELECT name, version FROM edges WHERE edge = 'cause' AND target_name = ? \
         AND target_version = ? ORDER BY name, version",
        &binds![name, version],
    )?
    .into_iter()
    .map(|row| Ok((row.get(0)?, row.get(1)?)))
    .collect()
}

/// The log's last entry, `(number, the tree's head there)`: `(0, the head
/// of no leaves)` for an empty log.
pub fn head_entry(db: &dyn Db) -> Result<(u64, String), Failure> {
    Ok(db
        .row(
            "SELECT number, head FROM tree ORDER BY number DESC LIMIT 1",
            &[],
        )?
        .map(|row| Ok::<_, Failure>((row.get(0)?, row.get(1)?)))
        .transpose()?
        .unwrap_or((0, crate::tree::EMPTY.to_owned())))
}

/// The tree's head at the entry numbered `seq`, where the tree holds it.
pub fn head_at(db: &dyn Db, seq: u64) -> Result<Option<String>, Failure> {
    if seq == 0 {
        return Ok(Some(crate::tree::EMPTY.to_owned()));
    }
    db.row("SELECT head FROM tree WHERE number = ?", &binds![seq])?
        .map(|row| row.get(0))
        .transpose()
}

/// The state the tables hold, built from `persons`, `claims` and
/// `versions` with no event of the log read
/// (an-agent-gets-a-repositorys-rules-from-boom-query-each-claim-attached-to-the-repositories-it-binds).
/// It is the state a replay of the log builds.
pub fn load_state(db: &dyn Db) -> Result<State, Failure> {
    let mut state = load_persons(db)?;
    load_claims(db, &mut state, "", &[])?;
    load_notes(db, &mut state, "", &[])?;
    load_acts(db, &mut state, "", &[])?;
    load_approvals(db, &mut state)?;
    for (repository, name) in change_names(db, "", &[])? {
        load_change(db, &mut state, &repository, &name)?;
    }
    read_all_paragraphs(db, &mut state);
    Ok(state)
}

/// The part of the state the tables hold that `scope` names: every
/// person, the claims it names with the claims their versions supersede,
/// and, where it asks, every claim with an imported version. No other
/// claim's rows are read.
pub fn load_state_for(db: &dyn Db, scope: &Scope) -> Result<State, Failure> {
    let mut state = load_persons(db)?;
    for name in &scope.names {
        load_claims(db, &mut state, "WHERE name = ?", &binds![name])?;
        // The claims its versions supersede, which an accept takes out of
        // force (claim-versions).
        for superseded in superseded_names(db, name)? {
            load_claims(db, &mut state, "WHERE name = ?", &binds![superseded])?;
        }
    }
    if scope.imported {
        load_claims(
            db,
            &mut state,
            "WHERE name IN (SELECT DISTINCT name FROM versions WHERE imported IS NOT NULL)",
            &[],
        )?;
    }
    if scope.outlines {
        load_claims(db, &mut state, "WHERE kind = 'outline'", &[])?;
    }
    // The notes on each narrative named, and each note an answer names
    // (narrative-notes). Only a narrative has notes.
    let narratives: Vec<String> = scope
        .names
        .iter()
        .filter(|name| {
            state
                .named(name)
                .iter()
                .any(|claim| claim.kind == Kind::Narrative)
        })
        .cloned()
        .collect();
    for name in &narratives {
        load_notes(db, &mut state, "WHERE narrative = ?", &binds![name])?;
    }
    for note in &scope.notes {
        load_notes(db, &mut state, "WHERE name = ?", &binds![note])?;
    }
    for act in &scope.acts {
        load_acts(db, &mut state, "AND act_hash = ?", &binds![act])?;
        // The change record of a version that an entry links, for a
        // landing to mark it landed.
        for (repository, name) in change_names(db, "WHERE act_hash = ?", &binds![act])? {
            load_change(db, &mut state, &repository, &name)?;
        }
    }
    for (repository, name) in &scope.changes {
        load_change(db, &mut state, repository, name)?;
    }
    load_approvals(db, &mut state)?;
    read_all_paragraphs(db, &mut state);
    for number in &scope.reads {
        if let Some(head) = head_at(db, *number)? {
            state.heads.insert(*number, head);
        }
    }
    for person in &scope.signers {
        if let Some(act) = last_signed(db, person)? {
            state.signed_last.insert(person.clone(), act);
        }
    }
    state.next = head_entry(db)?.0 + 1;
    Ok(state)
}

/// The act hash of `person`'s last signed act in the log, counted or
/// not, where they signed one (persons-acts, "A signed act names its
/// signer's last signed act").
pub fn last_signed(db: &dyn Db, person: &str) -> Result<Option<String>, Failure> {
    db.row(
        "SELECT act_hash FROM acts WHERE signer = ? ORDER BY seq DESC LIMIT 1",
        &binds![person],
    )?
    .map(|row| row.get(0))
    .transpose()
}

/// Gives `state` what `read`, the read of `person`'s act, is held to:
/// the tree's head that it names, `person`'s last signed act, and the
/// number its entry takes.
pub fn held_to(state: &mut State, person: &str, read: &entry::Read) {
    state
        .heads
        .insert(read.read_up_to.number, read.read_up_to.head.clone());
    match &read.signers_last_act {
        Some(act) => {
            state.signed_last.insert(person.to_owned(), act.clone());
        }
        None => {
            state.signed_last.remove(person);
        }
    }
    state.next = read.read_up_to.number + 1;
}

/// What a signed act of `person` names of the log now: the log's last
/// event and the tree's head there, and `person`'s last signed act.
pub fn reading(db: &dyn Db, person: &str) -> Result<entry::Read, Failure> {
    let (number, head) = head_entry(db)?;
    Ok(entry::Read {
        read_up_to: entry::ReadUpTo { number, head },
        signers_last_act: last_signed(db, person)?,
    })
}

/// What the views of a store read: each narrative, each context and each
/// outline with their versions, and every note; no other claim (views).
pub fn view_state(db: &dyn Db) -> Result<State, Failure> {
    let mut state = State::default();
    load_claims(
        db,
        &mut state,
        "WHERE kind IN ('narrative', 'context', 'outline')",
        &[],
    )?;
    load_notes(db, &mut state, "", &[])?;
    Ok(state)
}

/// Each claim's accepted version, with the claim, for `Some(repository)`
/// those that bind it, a context named in `contexts` or the whole system,
/// in the order of [`State::standing_for`]: no other version is read.
pub fn accepted_for(
    db: &dyn Db,
    repository: Option<&str>,
    contexts: &[String],
) -> Result<Vec<(Claim, Version)>, Failure> {
    let mut state = State::default();
    load_claims(db, &mut state, "WHERE standing IS NOT NULL", &[])?;
    // Only each claim's accepted version is read: load_claims reads the
    // versions of the claims it loads, which a join narrows to those.
    Ok(state
        .standing_for(repository, contexts)
        .into_iter()
        .map(|(claim, version)| {
            let mut claim = claim.clone();
            claim.versions.clear();
            (claim, version.clone())
        })
        .collect())
}

/// Each version that waits on a person, with its claim: for
/// `Some(repository)`, those that bind that repository, a context named
/// in `contexts`, or the whole system; for `None`, every one. The oldest
/// first (claim-search, "The versions that wait").
pub fn proposed_for(
    db: &dyn Db,
    repository: Option<&str>,
    contexts: &[String],
) -> Result<Vec<(Claim, Version)>, Failure> {
    let mut state = State::default();
    load_claims(
        db,
        &mut state,
        "WHERE EXISTS (SELECT 1 FROM waiting WHERE waiting.name = claims.name \
         AND waiting.term = claims.term)",
        &[],
    )?;
    let mut waiting: Vec<(Claim, Version)> = state
        .claims
        .values()
        .flat_map(|claim| {
            claim
                .versions
                .iter()
                .filter(|version| version.status == judge::Status::Proposed)
                .filter(|version| {
                    repository.is_none_or(|repository| version.binds(repository, contexts))
                })
                .map(move |version| {
                    let mut shown = claim.clone();
                    shown.versions.clear();
                    (shown, version.clone())
                })
        })
        .collect();
    waiting.sort_by_key(|(_, version)| version.proposed_in);
    Ok(waiting)
}

/// When the entry numbered `seq` was made, in Unix seconds, as its
/// maker's clock read: one entry read.
pub fn entry_at(db: &dyn Db, seq: u64) -> Result<u64, Failure> {
    let row = row_at(db, seq)?
        .ok_or_else(|| Failure::not_run(format!("the log holds no entry {seq}")))?;
    let entry = Entry::parse(&row.signed)
        .map_err(|why| Failure::not_run(format!("entry {seq} does not read: {why}")))?;
    Ok(entry.at)
}

fn load_persons(db: &dyn Db) -> Result<State, Failure> {
    let mut state = State::default();
    let rows = db.rows("SELECT name, key, owner, registered_in FROM persons", &[])?;
    let mut first: Option<(u64, String)> = None;
    for row in rows {
        let name: String = row.get(0)?;
        let key: String = row.get(1)?;
        let owner: bool = row.get(2)?;
        let registered_in: u64 = row.get(3)?;
        let key = ssh_key::PublicKey::from_openssh(&key)
            .map_err(|error| Failure::not_run(format!("a view could not be read: {error}")))?;
        if first.as_ref().is_none_or(|(seq, _)| registered_in < *seq) {
            first = Some((registered_in, name.clone()));
        }
        state.persons.insert(
            name.clone(),
            Person {
                name,
                key,
                owner,
                registered_in,
            },
        );
    }
    state.first_owner = first.map(|(_, name)| name);
    for repository in repositories(db)? {
        state
            .repositories
            .insert(repository.name.clone(), repository);
    }
    Ok(state)
}

/// Reads into `state` the claims `filter` selects from `claims`, with
/// their versions; with `WHERE standing IS NOT NULL`, each one's accepted
/// version alone.
fn load_claims(
    db: &dyn Db,
    state: &mut State,
    filter: &str,
    params: &[crate::db::SqlValue],
) -> Result<(), Failure> {
    let rows = db.rows(
        &format!("SELECT name, term, kind, standing FROM claims {filter}"),
        params,
    )?;
    let accepted_only = filter.contains("standing IS NOT NULL");
    for row in rows {
        let name: String = row.get(0)?;
        let term: String = row.get(1)?;
        let kind: String = row.get(2)?;
        let standing: Option<String> = row.get(3)?;
        let repository = Some(term.clone()).filter(|term| !term.is_empty());
        let key = judge::key(&name, repository.as_deref());
        if state.claims.contains_key(&key) {
            continue;
        }
        let kind: Kind = serde_json::from_value(serde_json::Value::String(kind))
            .map_err(|error| Failure::not_run(format!("a view could not be read: {error}")))?;
        let versions = if accepted_only {
            read_versions(
                db,
                "WHERE name = ? AND term = ? AND version = ?",
                &binds![&name, &term, standing.as_deref().unwrap_or_default()],
            )?
        } else {
            read_versions(db, "WHERE name = ? AND term = ?", &binds![&name, &term])?
        };
        state.claims.insert(
            key,
            Claim {
                name,
                kind,
                repository,
                standing,
                versions,
            },
        );
    }
    Ok(())
}

fn read_versions(
    db: &dyn Db,
    filter: &str,
    params: &[crate::db::SqlValue],
) -> Result<Vec<Version>, Failure> {
    let rows = db.rows(
        &format!(
            "SELECT proposer, proposed_in, status, decided_by, decided_in, reason, \
             repositories, contexts, imported, proposal FROM versions {filter} ORDER BY proposed_in"
        ),
        params,
    )?;
    VERSIONS_READ.with(|read| read.set(read.get() + rows.len() as u64));
    rows.into_iter()
        .map(|row| {
            let proposer: String = row.get(0)?;
            let status: String = row.get(2)?;
            let repositories: String = row.get(6)?;
            let contexts: String = row.get(7)?;
            let imported: Option<String> = row.get(8)?;
            let proposal: String = row.get(9)?;
            Ok(Version {
                proposal: from_json::<Proposal>(&proposal)?,
                repositories: from_json(&repositories)?,
                contexts: from_json(&contexts)?,
                proposer: from_json(&proposer)?,
                proposed_in: row.get(1)?,
                status: Status::from_name(&status).ok_or_else(|| {
                    Failure::not_run(format!("a view could not be read: no status {status}"))
                })?,
                decided_by: row.get(3)?,
                decided_in: row.get(4)?,
                reason: row.get(5)?,
                imported: imported.as_deref().map(from_json).transpose()?,
            })
        })
        .collect()
}

/// An entry of the log as `boom log` gives it: as the tables keep it,
/// with its judgment.
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// The entry as the tables keep it.
    pub row: Row,
    /// Whether it counts.
    pub counted: bool,
    /// Why it does not.
    pub reason: Option<String>,
}

/// The log's entries in order, each with its judgment and its leaf, as
/// the store's tables keep them.
pub fn log_entries(db: &dyn Db) -> Result<Vec<LogEntry>, Failure> {
    db.rows(
        "SELECT a.seq, a.signed, a.signature, t.leaf, j.counted, j.reason FROM acts a \
         LEFT JOIN judgments j ON j.seq = a.seq LEFT JOIN tree t ON t.number = a.seq \
         ORDER BY a.seq",
        &[],
    )?
    .into_iter()
    .map(|row| {
        Ok(LogEntry {
            row: Row {
                seq: row.get(0)?,
                signed: row.get(1)?,
                signature: row.get(2)?,
                leaf: row.get::<Option<String>>(3)?.unwrap_or_default(),
            },
            counted: row.get::<Option<bool>>(4)?.unwrap_or(false),
            reason: row.get::<Option<String>>(5)?,
        })
    })
    .collect()
}

/// The entry numbered `seq`, where there is one: one entry read.
pub fn row_at(db: &dyn Db, seq: u64) -> Result<Option<Row>, Failure> {
    let row = db
        .row(
            "SELECT a.seq, a.signed, a.signature, t.leaf FROM acts a \
             LEFT JOIN tree t ON t.number = a.seq WHERE a.seq = ?",
            &binds![seq],
        )?
        .map(|row| {
            Ok::<_, Failure>(Row {
                seq: row.get(0)?,
                signed: row.get(1)?,
                signature: row.get(2)?,
                leaf: row.get::<Option<String>>(3)?.unwrap_or_default(),
            })
        })
        .transpose()?;
    count_read(usize::from(row.is_some()));
    Ok(row)
}

/// A claim as the tables hold it.
#[derive(Debug, Clone)]
pub struct ClaimView {
    /// Its name.
    pub name: String,
    /// Its kind.
    pub kind: String,
    /// A term's repository; none for the other kinds.
    pub repository: Option<String>,
    /// Its standing version.
    pub standing: Option<String>,
    /// Its versions in the order proposed.
    pub versions: Vec<VersionView>,
}

/// A version as the tables hold it.
#[derive(Debug, Clone)]
pub struct VersionView {
    /// The version.
    pub version: String,
    /// The version it amends.
    pub base: Option<String>,
    /// Its statement.
    pub statement: String,
    /// Its scenarios.
    pub scenarios: Vec<String>,
    /// Its body's fingerprint.
    pub body: Option<String>,
    /// The old words a term's version replaces.
    pub replaces: Vec<String>,
    /// The claims it rests on, each `<name>@<version>` (claim-edges).
    pub source: Vec<String>,
    /// The claims a decision changes, each `<name>@<version>`.
    pub changes: Vec<String>,
    /// The files and commits it came from.
    pub origin: Vec<Origin>,
    /// The claims a narrative includes, each `<name>@<version>`
    /// (narratives).
    pub includes: Vec<String>,
    /// The notes a version of a narrative answers, with its answers
    /// (narrative-notes).
    pub answers: Vec<crate::claim::Answer>,
    /// The images a version of a narrative names, each the SHA-256 of its
    /// bytes, in the order of its body (narratives).
    pub images: Vec<String>,
    /// The globs of a context version (context-claims).
    pub paths: Vec<String>,
    /// The view of an outline (views).
    pub view: Option<String>,
    /// The narratives an outline holds, each `<name>@<version>`, in order
    /// (views).
    pub narratives: Vec<String>,
    /// The version of another claim that forced it, `<name>@<version>`
    /// (claim-edges, "A version names its cause").
    pub cause: Option<String>,
    /// The accepted version of another claim that it supersedes, with its
    /// reason (claim-versions).
    pub supersedes: Option<crate::claim::Supersession>,
    /// The repositories its proposal binds.
    pub repositories: Vec<String>,
    /// The contexts its proposal binds, each `<name>@<version>` of the
    /// version the binding meant. With no repository and no context, it
    /// binds the whole system.
    pub contexts: Vec<String>,
    /// Who proposed it.
    pub proposer: Actor,
    /// The entry that proposed it.
    pub proposed_in: u64,
    /// Its status.
    pub status: String,
    /// The person who accepted or rejected it.
    pub decided_by: Option<String>,
    /// The entry that accepted or rejected it.
    pub decided_in: Option<u64>,
    /// Why it was rejected.
    pub reason: Option<String>,
}

fn from_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, Failure> {
    serde_json::from_str(text)
        .map_err(|error| Failure::not_run(format!("a view could not be read: {error}")))
}

/// The claims named `name`: none, one, or for a word with a term in
/// several repositories one for each, in the order of their
/// repositories.
pub fn claim_views(db: &dyn Db, name: &str) -> Result<Vec<ClaimView>, Failure> {
    let found = db.rows(
        "SELECT term, kind, standing FROM claims WHERE name = ? ORDER BY term",
        &binds![name],
    )?;
    let mut views = Vec::with_capacity(found.len());
    for row in found {
        let term: String = row.get(0)?;
        views.push(ClaimView {
            name: name.to_owned(),
            versions: version_views(db, name, &term)?,
            repository: Some(term).filter(|term| !term.is_empty()),
            kind: row.get(1)?,
            standing: row.get(2)?,
        });
    }
    Ok(views)
}

fn version_views(db: &dyn Db, name: &str, term: &str) -> Result<Vec<VersionView>, Failure> {
    let rows = db.rows(
        "SELECT version, base, statement, scenarios, body, proposer, proposed_in, status, \
         decided_by, decided_in, reason, repositories, contexts, proposal FROM versions \
         WHERE name = ? AND term = ? ORDER BY proposed_in",
        &binds![name, term],
    )?;
    let mut versions = Vec::with_capacity(rows.len());
    for row in rows {
        let scenarios: String = row.get(3)?;
        let proposer: String = row.get(5)?;
        let repositories: String = row.get(11)?;
        let contexts: String = row.get(12)?;
        let proposal: String = row.get(13)?;
        let proposal = from_json::<Proposal>(&proposal)?;
        versions.push(VersionView {
            version: row.get(0)?,
            base: row.get(1)?,
            statement: row.get(2)?,
            scenarios: from_json(&scenarios)?,
            body: row.get(4)?,
            replaces: proposal.replaces,
            source: proposal.source,
            changes: proposal.changes,
            origin: proposal.origin,
            includes: proposal.includes,
            answers: proposal.answers,
            images: proposal.images,
            paths: proposal.paths,
            view: proposal.view,
            narratives: proposal.narratives,
            cause: proposal.cause,
            supersedes: proposal.supersedes,
            repositories: from_json(&repositories)?,
            contexts: from_json(&contexts)?,
            proposer: from_json(&proposer)?,
            proposed_in: row.get(6)?,
            status: row.get(7)?,
            decided_by: row.get(8)?,
            decided_in: row.get(9)?,
            reason: row.get(10)?,
        });
    }
    Ok(versions)
}

/// The signed part of the entry numbered `seq`, where there is one.
pub fn signed_at(db: &dyn Db, seq: u64) -> Result<Option<String>, Failure> {
    Ok(row_at(db, seq)?.map(|row| row.signed))
}

/// The bytes of the blob named `fingerprint`, checked against it: not
/// run where they do not hash to it, or there are none.
pub fn blob(db: &dyn Db, fingerprint: &str) -> Result<Vec<u8>, Failure> {
    use base64::Engine as _;
    let kept: Option<String> = db
        .row(
            "SELECT bytes FROM blobs WHERE fingerprint = ?",
            &binds![fingerprint],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    let bytes = kept.map(|kept| base64::engine::general_purpose::STANDARD.decode(kept));
    match bytes {
        Some(Ok(bytes)) if crate::sha256_hex(&bytes) == fingerprint => Ok(bytes),
        Some(_) => Err(Failure::not_run(format!(
            "the blob {fingerprint} is unreadable: its bytes no longer match its fingerprint"
        ))),
        None => Err(Failure::not_run(format!(
            "the blob {fingerprint} is unreadable: the store does not hold it"
        ))),
    }
}
