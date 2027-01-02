//! The store: a drive's ledger, kept as the drive's LiveStore store
//! `boom_<drive>`, opened through `weir-resident`
//! (booms-ledger-is-the-drives-boom-store;
//! a-tool-opens-its-store-for-a-drive-through-weir-resident).
//!
//! Each entry is an event of the store, which holds its signed part as
//! written, its signature and the blobs that it names first
//! (booms-event-holds-the-signed-part-as-written-and-its-new-blobs). The
//! views, persons, claims, versions, each entry's judgment and the rest,
//! are the store's tables, which LiveStore's
//! materializers make from the events by boom's judge
//! ([`boom_judge::tables::materialize_entry`]), in the transaction that
//! stores each event.
//! A command answers from the tables, read through [`Db`], and reads no
//! event of the log.
//!
//! A command opens the drive's store alone, with no backend, for its own
//! length, and waits while another holds it
//! (boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers).
//! While it holds the store, it answers the reads of the other commands
//! of its version on `reads.sock` in the store's folder, from a thread of
//! its own (a-command-that-holds-booms-store-alone-answers-its-reads).
//! Its write judges its entries against the tables before it commits
//! them, at the base it read, as the materializers will judge them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_instance::Checkers;
use weir_resident::check::{check, Spoken, Unfit};
use weir_resident::store::{Build, CommitError, Folders, OpenError, OpenStore, Opening};
use weir_resident::sync::Backend;

pub use boom_judge::context::accepted_globs;
// The judge's reads and writes of the store's tables, at their paths in
// boom.
pub use boom_judge::tables::{
    blob, count_read, count_rows, entries_read, from_json, head_at, head_entry, held_blob, held_to,
    last_signed, load_change, load_claims, load_state, load_state_for, named_file, notes_scope,
    notes_state, proposed_names, read_body_of, read_layout, record_of, repositories, rows_read,
    versions_read, view_state, Scope,
};

use crate::arrival::{Arrived, Lacks};
use crate::binds;
use crate::claim::{Binding, Kind, Origin, Proposal};
use crate::db::{Db, Row as DbRow, Stopped};
use crate::entry::{self, Actor, Blob, Entry, Event, File};
use crate::files::Files;
use crate::fit::{self, Bodies};
use crate::judge::{self, Claim, Proof, State, Verdict, Version};
use crate::ledger::{self, Logged};
use crate::relationship::Relationship;
use crate::sign::{self, Signer, Touch};
use crate::Failure;

/// The store's name: a drive's boom store is `boom_<drive>`.
pub const STORE: &str = "boom";

/// The drive that a command uses where none is named
/// (boom-takes-its-drive-from-drive-boom-drive-or-local). It is a drive
/// like any other: its store syncs where an account's `host.toml` names
/// it and lists the store, as weir says of every drive
/// (a-drive-is-the-same-with-or-without-the-cloud).
pub const LOCAL: &str = "local";

/// The opening of the store of `drive` in the folder of boom's stores
/// `folder`, speaking `spoken`, with no backend until its caller attaches
/// one. The folder is both weir-resident's data folder and its state
/// folder, so each store, made new or made before and whatever its
/// backend, lies in `stores/boom_<drive>/` of the folder that `--store`
/// names, where boom keeps its `files.sqlite` and `reads.sock` beside it
/// (a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder).
/// This departs from a-history-that-only-its-host-holds-lives-in-the-data-folder,
/// which makes a store with the cloud as its backend in the state folder,
/// for boom's paths under `--store` would lose a copy made elsewhere. Its
/// build is boom's tree id and build, so each build of other files of boom fills
/// its tables from the log at its first opening
/// (every-copy-of-a-stores-tables-names-the-build-that-filled-them). It
/// says what each field of its events holds ([`ledger::fields`]).
pub fn opening(folder: &Path, drive: &str, spoken: weir_resident::check::Spoken) -> Opening {
    let folders = Folders {
        data: folder.to_path_buf(),
        state: folder.to_path_buf(),
    };
    let mut opening = Opening::new(
        &folders,
        STORE,
        drive,
        ledger::schema(),
        spoken,
        Build::new(crate::version::tree(), crate::version::build()),
    );
    opening.fields = ledger::fields();
    opening
}

/// How long a command waits for a store that another process holds.
pub const WAIT: Duration = Duration::from_secs(30);

/// How long a command waits between two looks at a store that another
/// process holds.
const LOOK_EVERY: Duration = Duration::from_millis(25);

/// The ledger file that boom kept before a drive's store, which
/// `boom import ledger` moves.
pub const OLD_LEDGER: &str = "boom.sqlite";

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

/// What starts `boom host` for a folder of boom's stores, given the
/// accounts folder of the host's attachments, and returns once it answers,
/// or with why none started: by default weir-resident's wake of this program
/// ([`crate::host::start_process`]).
#[derive(Clone, Copy)]
pub struct Starter(pub fn(&Path, Option<&Path>) -> Result<crate::host::Woken, Failure>);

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

/// Wakes `boom host`, the program of this process, for the folder `folder`
/// and the accounts folder that this command reads.
pub fn start_host(folder: &Path, accounts: Option<&Path>) -> Result<crate::host::Woken, Failure> {
    crate::host::start_process(folder, accounts)
}

/// The events of boom's store that each store opens offering, against
/// which weir checks each event before it commits it: [`ledger::SPOKEN`],
/// each event of the pinned set, unless a test gives fewer.
#[derive(Debug, Clone, Copy)]
pub struct Speaks(pub weir_resident::check::Spoken);

impl Default for Speaks {
    fn default() -> Speaks {
        Speaks(ledger::SPOKEN)
    }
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

/// How long a person's act waits for `boom host` to push what it is on,
/// where the cloud does not hold that yet: 5 seconds, unless a test names
/// another time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PushWait(pub Duration);

impl Default for PushWait {
    fn default() -> PushWait {
        PushWait(Duration::from_secs(5))
    }
}

/// How long a command waits for the first pull of the Boom of a drive that
/// this computer joined: [`crate::arrival::WAIT`], unless a test names
/// another time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArrivalWait(pub Duration);

impl Default for ArrivalWait {
    fn default() -> ArrivalWait {
        ArrivalWait(crate::arrival::WAIT)
    }
}

/// Where a drive's store is: the folder of boom's stores, which
/// `--store` names, and the drive; with the accounts folder, whose
/// accounts' `host.toml` files name the drives that sync, and what starts
/// `boom host`.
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
    /// How long a person's act waits for the push of what it is on.
    pub push_wait: PushWait,
    /// How long a command waits for the first pull of the drive's Boom.
    pub arrival_wait: ArrivalWait,
    /// The events that the store opens offering.
    pub speaks: Speaks,
    /// Who the command is, as its `hello` to `boom host` or to the holder
    /// of the store names it.
    pub identity: crate::host::Identity,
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
            push_wait: PushWait::default(),
            arrival_wait: ArrivalWait::default(),
            speaks: Speaks::default(),
            identity: crate::host::Identity::own(),
        }
    }

    /// Whether an account's `host.toml` names the drive, whose store
    /// syncs with its object (a-store-syncs-with-its-object-while-host-toml-names-its-drive);
    /// a drive that no account holds is not attached, and a write to it
    /// starts no `boom host`
    /// (a-host-with-no-account-keeps-each-of-its-drives-on-the-host).
    pub fn attached(&self) -> bool {
        self.accounts.as_ref().is_some_and(|folder| {
            crate::host::Accounts::at(folder, &self.folder)
                .naming(&self.drive)
                .is_some()
        })
    }

    /// Whether the drive's store has an upstream, whose order can still
    /// move an entry that it does not hold
    /// ([`crate::host::Accounts::orders`]). `synced` says whether the store
    /// ever synced.
    fn ordered(&self, synced: bool) -> bool {
        self.accounts.as_ref().is_some_and(|folder| {
            crate::host::Accounts::at(folder, &self.folder).orders(&self.drive, synced)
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
    pub fn made(&self) -> bool {
        self.event_log().is_file()
    }

    /// The event log of the drive's store.
    pub fn event_log(&self) -> PathBuf {
        self.store()
            .join(weir_resident::store::EVENT_LOG_LOCK.trim_end_matches(".lock"))
    }

    /// Whether `boom host` marked the drive's store as one whose Boom is
    /// still arriving ([`crate::arrival`]).
    pub fn arriving(&self) -> bool {
        self.store().join(crate::arrival::ARRIVING).is_file()
    }

    /// Whether the drive's store can hold its whole log: it is made, and
    /// its Boom is not still arriving.
    fn settled_here(&self) -> bool {
        self.made() && !self.arriving()
    }

    /// Why nothing says whether an account holds the drive: each account's
    /// `host.toml` that does not read, where none that reads names it
    /// (a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it).
    fn untold(&self) -> Option<String> {
        let unread = crate::host::Accounts::at(self.accounts.as_ref()?, &self.folder).unread();
        if unread.is_empty() || self.attached() {
            return None;
        }
        let unread: Vec<String> = unread
            .iter()
            .map(|path| path.display().to_string())
            .collect();
        Some(format!(
            "boom cannot tell whether an account holds the drive {}, since this does not read: {}",
            self.drive,
            unread.join(", ")
        ))
    }

    /// Waits up to the command's wait for the Boom of the drive, which an
    /// account's `host.toml` names, to come from the cloud through `boom
    /// host`, which it starts where none answers: whether the store then
    /// holds the whole log, or both are empty, and in one line how far it is
    /// or what stops it where it is neither.
    fn arrive(&self) -> Result<Arrived, Failure> {
        let host = crate::host::socket(&self.folder);
        let mut client = match crate::host::Client::find(&host, &self.identity) {
            crate::host::Found::Answers(client, _) => client,
            crate::host::Found::StartsNone(words) | crate::host::Found::ShutOff(words) => {
                return Err(self.brought_by_none(&words))
            }
            crate::host::Found::Silent | crate::host::Found::Ended => {
                if let Some(refused) = starts_none(self) {
                    return Err(Failure::not_run(format!(
                        "the Boom of the drive {} is not whole on this computer yet, and boom starts no boom host to bring it: {refused}",
                        self.drive
                    )));
                }
                match started(self)? {
                    Started::Answers(client) => client,
                    Started::None(words) => return Err(self.brought_by_none(&words)),
                }
            }
        };
        client.arrive(&self.drive, self.arrival_wait.0)
    }

    /// The failure of a command that waits for the drive's Boom, where no
    /// `boom host` answers and boom starts none, as `words` say.
    fn brought_by_none(&self, words: &str) -> Failure {
        Failure::not_run(format!(
            "the Boom of the drive {} is not whole on this computer yet, and no boom host brings it: {words}",
            self.drive
        ))
    }

    /// Returns once the drive's store, which holds no entry or whose Boom
    /// is still arriving, holds the whole log. Where no account holds the
    /// drive, or the cloud's log is empty too, there is no store to read:
    /// not run, naming what makes one.
    fn brought(&self) -> Result<(), Failure> {
        if self.attached() {
            return match self.arrive()? {
                Arrived::Whole => Ok(()),
                Arrived::Empty => Err(self.none()),
                Arrived::Not(_, words) => Err(Failure::not_run(words)),
            };
        }
        if self.holds_a_part() {
            return Err(crate::arrival::part_left(self));
        }
        match self.untold() {
            Some(untold) => Err(Failure::not_run(untold)),
            None => Err(self.none()),
        }
    }

    /// Whether the store holds an entry, or may, of a Boom that is still
    /// arriving.
    fn holds_a_part(&self) -> bool {
        self.arriving() && crate::arrival::log_is_empty(&self.event_log()) != Some(true)
    }

    /// Whether `command`, `boom init` or `boom import ledger`, may write
    /// the drive's first entry, or finds a store that holds its whole log.
    /// For a drive that an account's `host.toml` names, it reads the drive's
    /// store from the cloud first, and lets a first entry be written only
    /// where the cloud says that the log is empty, since a second one would
    /// begin another log
    /// (a-drives-boom-begins-once). Refused first where the drive's rules
    /// are signed in another place ([`crate::elsewhere`]).
    pub fn may_begin(&self, command: &str) -> Result<(), Failure> {
        crate::elsewhere::takes_a_write(self)?;
        let refused = |why: Failure| {
            let (Failure::Refused(why) | Failure::NotRun(why)) = why;
            Failure::refused(format!(
                "{command} writes no first entry for the drive {} unless its log is known to be empty: {why}",
                self.drive
            ))
        };
        if self.attached() {
            let holds = self.settled_here() && Store::at(self, false)?.is_some();
            if holds && crate::arrival::never_synced(&self.event_log()) == Some(false) {
                return Ok(());
            }
            // A store that never synced waits for the cloud's word on its
            // first entry, and stays as it is where the cloud gives none.
            let arrived = match self.arrive() {
                Err(_) if holds && self.settled_here() => return Ok(()),
                arrived => arrived.map_err(refused)?,
            };
            return match arrived {
                Arrived::Whole | Arrived::Empty => Ok(()),
                Arrived::Not(Lacks::Unanswered, _) => {
                    Err(Failure::refused(crate::arrival::UNREACHED))
                }
                Arrived::Not(Lacks::Coming, words) => Err(Failure::not_run(words)),
                Arrived::Not(Lacks::Refused, words) => Err(refused(Failure::not_run(words))),
            };
        }
        if self.holds_a_part() {
            return Err(refused(crate::arrival::part_left(self)));
        }
        if let Some(untold) = self.untold() {
            let holds = crate::arrival::log_is_empty(&self.event_log()) != Some(true);
            return if holds {
                Ok(())
            } else {
                Err(refused(Failure::not_run(untold)))
            };
        }
        crate::arrival::unmark(self)
    }

    /// The store of the drive `drive` in the same folder.
    pub fn of_drive(&self, drive: &str) -> Location {
        Location {
            drive: drive.to_owned(),
            ..self.clone()
        }
    }

    /// The stores of the other drives that the folder holds, each made,
    /// in the order of their drives' ids.
    pub fn others(&self) -> Vec<Location> {
        let prefix = format!("{STORE}_");
        let Ok(folders) = std::fs::read_dir(self.folder.join(weir_resident::store::STORES)) else {
            return Vec::new();
        };
        let mut drives: Vec<String> = folders
            .filter_map(Result::ok)
            .filter_map(|folder| {
                let name = folder.file_name();
                let drive = name.to_str()?.strip_prefix(&prefix)?;
                (drive != self.drive && weir_drive_id::DriveId::new(drive).is_ok())
                    .then(|| drive.to_owned())
            })
            .collect();
        drives.sort();
        drives
            .iter()
            .map(|drive| self.of_drive(drive))
            .filter(Location::settled_here)
            .collect()
    }

    /// The act hash of the first entry of the drive's store, reading that
    /// entry alone: none where the store holds no entry.
    pub fn first_act(&self) -> Result<Option<String>, Failure> {
        let mut store = Store {
            location: self.clone(),
            access: held(self, false)?,
            touch: Touch::default(),
        };
        let first = store.read(|db| row_at(db, 1))?;
        Ok(first.map(|row| entry::act_hash(&row.signed)))
    }

    /// The store of another drive of the folder whose first entry is the
    /// entry with the act hash `first`, which holds the entries of the
    /// ledger that begins with that entry
    /// (a-link-is-the-hash-of-the-signed-part-it-names). It reads only the
    /// first entry of each store. Not run, naming the store, where no
    /// store holds that entry and one does not read.
    pub fn holder(&self, first: &str) -> Result<Option<Location>, Failure> {
        holder_among(&self.others(), first)
    }

    /// Why there is no store: none made for the drive, which it names,
    /// with the stores of the other drives that the folder holds and the
    /// one of them that holds the entries of the ledger file beside them.
    /// It names the command that moves that file into the store where the
    /// file is and no store of the folder holds its entries, and
    /// otherwise the command that makes one
    /// (boom-import-ledger-moves-an-old-ledger-whole-into-one-drives-store).
    fn none(&self) -> Failure {
        let old = self.old_ledger();
        let others = self.others();
        let mut after = String::new();
        if !others.is_empty() {
            let drives: Vec<&str> = others.iter().map(|other| other.drive.as_str()).collect();
            after.push_str(&format!(
                " The folder holds the store of each of these drives, which BOOM_DRIVE=<drive> reads: {}.",
                drives.join(", ")
            ));
        }
        let moves = old.is_file()
            && match Location::holder_of_file(&old, &others) {
                Ok(None) => true,
                Ok(Some(holder)) => {
                    after.push_str(&format!(
                        " The store of the drive {} holds the entries of {}.",
                        holder.drive,
                        old.display()
                    ));
                    false
                }
                Err(Failure::Refused(why) | Failure::NotRun(why)) => {
                    after.push_str(&format!(" {}.", why.trim_end_matches('.')));
                    false
                }
            };
        let then = if moves {
            format!(
                "boom import ledger {} moves that file into the store",
                old.display()
            )
        } else {
            "boom init makes one".to_owned()
        };
        Failure::not_run(format!(
            "no store at {} for the drive {}: {then}.{after}",
            self.store().display(),
            self.drive
        ))
    }

    /// The store of `others` that holds the entries of the ledger file
    /// `file`, by its first entry; none where `others` is empty or the
    /// file has no first entry that reads, which no store then holds.
    fn holder_of_file(file: &Path, others: &[Location]) -> Result<Option<Location>, Failure> {
        if others.is_empty() {
            return Ok(None);
        }
        match crate::ledger_file::first_act(file) {
            Ok(Some(first)) => holder_among(others, &first),
            Ok(None) | Err(_) => Ok(None),
        }
    }
}

/// The store of `others` whose first entry has the act hash `first`,
/// reading only the first entry of each; not run, naming the store, where
/// none of them holds it and one does not read.
fn holder_among(others: &[Location], first: &str) -> Result<Option<Location>, Failure> {
    let mut unread = None;
    for other in others {
        match other.first_act() {
            Ok(Some(act)) if act == first => return Ok(Some(other.clone())),
            Ok(_) => {}
            Err(Failure::Refused(why) | Failure::NotRun(why)) => {
                unread.get_or_insert((other, why));
            }
        }
    }
    match unread {
        Some((other, why)) => Err(Failure::not_run(format!(
            "the store of the drive {} at {} did not read: {why}",
            other.drive,
            other.store().display()
        ))),
        None => Ok(None),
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
    weir_drive_id::DriveId::new(&drive).map_err(|error| Failure::refused(error.to_string()))?;
    Ok(Location {
        folder,
        drive,
        accounts: crate::host::accounts_folder(env.xdg_config_home.as_deref(), home),
        start: env.start_host,
        wait: env.store_wait,
        push_wait: env.push_wait,
        arrival_wait: env.arrival_wait,
        speaks: env.store_speaks,
        identity: env.identity.clone(),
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
/// runtime its LiveStore store runs on, its tasks, the store until its
/// end, and the thread that answers the reads of other commands while it
/// holds the store.
struct Alone {
    runtime: tokio::runtime::Runtime,
    tasks: TaskTracker,
    stop: CancellationToken,
    open: Option<OpenStore>,
    answering: Option<Answering>,
}

impl Alone {
    /// Opens the store at `location` alone, waiting up to [`WAIT`] while
    /// another process holds it; where that process is `boom host`, it
    /// answers instead. Where the command reads and does not write
    /// (`writes` false), the command that holds the store alone answers
    /// instead where it is of this boom's version and revision; one of
    /// another version or revision is asked nothing more.
    fn open(location: &Location, writes: bool) -> Result<Way, Failure> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| Failure::not_run(format!("no runtime could be made: {error}")))?;
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let until = Instant::now() + location.wait.0;
        let reads = location.store().join(crate::host::READS);
        let mut ask_holder = !writes;
        loop {
            let opening = opening(&location.folder, &location.drive, location.speaks.0);
            let opened = runtime.block_on(weir_resident::store::open(
                opening,
                &tasks,
                stop.child_token(),
            ));
            match opened {
                Ok(open) => {
                    let answering = Leading::of(&open).ok().and_then(|leading| {
                        Answering::start(location, leading, stop.child_token())
                    });
                    return Ok(Way::Alone(Box::new(Alone {
                        runtime,
                        tasks,
                        stop,
                        open: Some(open),
                        answering,
                    })));
                }
                Err(OpenError::Held(_)) if Instant::now() < until => {
                    if let Some(client) = crate::host::Client::connect(
                        &crate::host::socket(&location.folder),
                        &location.identity,
                    ) {
                        return Ok(Way::Host(client));
                    }
                    if ask_holder {
                        match crate::host::Client::greet(&reads, &location.identity) {
                            crate::host::Greeted::Answers(client) => {
                                return Ok(Way::Holder(client))
                            }
                            crate::host::Greeted::Another(..) => ask_holder = false,
                            crate::host::Greeted::Silent => {}
                        }
                    }
                    if let Some(why) =
                        crate::host::held_out_of_reach(&location.folder, &location.store())
                    {
                        return Err(Failure::not_run(why));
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

    fn leading(&self) -> Result<Leading, Failure> {
        Leading::of(self.store())
    }

    /// Commits `events`, whose bodies are `bodies`: refused, and nothing
    /// committed, where one is none that boom commits
    /// ([`entry::may_commit`]) or does not pass the check of a new entry
    /// ([`fit::check`]).
    fn commit(&self, events: &[Event], bodies: Bodies) -> Result<(), Failure> {
        let checkers = self.store().checkers();
        let inputs = events
            .iter()
            .map(|event| {
                entry::may_commit(&event.name, &event.signed)?;
                fit::check(event, bodies, checkers)?;
                event.input(checkers)
            })
            .collect::<Result<Vec<_>, String>>()
            .map_err(Failure::refused)?;
        self.commit_inputs(inputs)
    }

    fn commit_inputs(&self, inputs: Vec<livestore_schema::EventInput>) -> Result<(), Failure> {
        self.runtime
            .block_on(self.store().commit(inputs))
            .map_err(commit_failure)
    }
}

/// The failure of a commit that weir-resident refused: a refusal, with
/// weir's words, where an event does not fit the store as the cloud speaks
/// it, and not run otherwise.
pub(crate) fn commit_failure(error: CommitError) -> Failure {
    match error {
        CommitError::Unfit { .. } => Failure::refused(error.to_string()),
        error => Failure::not_run(error.to_string()),
    }
}

/// The armor of a signature that a key has not made yet, in the place of
/// the signature in an event that a look holds to its store: shorter than
/// any signature, so no look refuses for its size an event that a commit
/// takes.
const TO_BE_SIGNED: &str = "-----BEGIN SSH SIGNATURE-----\n-----END SSH SIGNATURE-----\n";

/// Whether the open store `open`, which speaks `spoken`, takes `events` at
/// a commit, as the cloud speaks the store: the check of a new entry and
/// weir's check of each, with nothing committed. Refused with the words of
/// the commit's refusal and what to do.
pub(crate) fn takes(
    open: &OpenStore,
    spoken: &Spoken,
    events: &[(String, serde_json::Value)],
) -> Result<(), Failure> {
    let principal = match open.backend() {
        Backend::Cloud { host, .. } => Some(host.as_str()),
        Backend::Given { principal, .. } => Some(principal.as_str()),
        Backend::None => None,
    };
    fits(
        spoken,
        open.checkers(),
        open.id(),
        open.client_id(),
        principal,
        events,
    )
}

/// [`takes`] of the store at `location` that this process has not opened:
/// it checks each event as this boom's own opening would, with no
/// principal and no client id.
fn takes_unopened(
    location: &Location,
    events: &[(String, serde_json::Value)],
) -> Result<(), Failure> {
    let id = format!("{STORE}_{}", location.drive);
    fits(
        &location.speaks.0,
        crate::checkers::own(),
        &id,
        "",
        None,
        events,
    )
}

/// Whether the store that `boom init` makes at `location` takes its first
/// entry, whose signed part is `signed`, before the first owner's key signs
/// it. It makes nothing.
pub fn takes_first(location: &Location, signed: &str) -> Result<(), Failure> {
    let event = Event::of(signed, Some(TO_BE_SIGNED), &[]);
    let args = event.args();
    takes_unopened(location, &[(event.name, args)])
}

/// The check of a new entry ([`fit::words`]) of each of `events`, then
/// weir's, as the store `store` speaks `spoken`.
fn fits(
    spoken: &Spoken,
    checkers: &dyn Checkers,
    store: &str,
    client_id: &str,
    principal: Option<&str>,
    events: &[(String, serde_json::Value)],
) -> Result<(), Failure> {
    let fields = ledger::fields();
    for (at, (name, args)) in events.iter().enumerate() {
        entry::may_commit(name, &Event::signed_of(args)).map_err(Failure::refused)?;
        fit::words(name, args, Bodies::New, checkers).map_err(Failure::refused)?;
        check(spoken, &fields, None, client_id, principal, name, args).map_err(|why| {
            let todo = match &why {
                Unfit::Oversize { .. } => "write less in the act, or name fewer versions in it",
                Unfit::Secret { .. } | Unfit::Path { .. } | Unfit::Own { .. } => {
                    "take out of the act what its field may not hold"
                }
                Unfit::Unspoken
                | Unfit::OtherStore { .. }
                | Unfit::Schema(_)
                | Unfit::Maker { .. } => "update boom on this machine, and then act again",
            };
            let refused = CommitError::Unfit {
                store: store.to_owned(),
                at: at + 1,
                event: name.clone(),
                why,
            };
            Failure::refused(format!("{refused}. No key was asked to sign: {todo}"))
        })?;
    }
    Ok(())
}

impl Drop for Alone {
    /// Stops the answers to other commands' reads first, then shuts the
    /// store and waits for its tasks, so its locks are free once the
    /// command lets it go.
    fn drop(&mut self) {
        drop(self.answering.take());
        if let Some(open) = self.open.take() {
            let _ = self.runtime.block_on(open.shut());
            drop(open);
        }
        self.stop.cancel();
        self.tasks.close();
        self.runtime.block_on(self.tasks.wait());
    }
}

/// The thread that answers the reads of other commands on `reads.sock`
/// while this process holds the store alone: its stop, and the socket
/// that it removes when it ends.
struct Answering {
    stop: CancellationToken,
    thread: Option<std::thread::JoinHandle<()>>,
    socket: PathBuf,
}

impl Answering {
    /// Binds `reads.sock` in the folder of the store at `location`, in
    /// place of one that a holder before left, and starts the thread that
    /// answers on it from the reads of `leading` until `stop`. None where
    /// the socket cannot be bound: the command then answers no read, and
    /// a reader waits for the store as it would without it.
    fn start(location: &Location, leading: Leading, stop: CancellationToken) -> Option<Answering> {
        let socket = location.store().join(crate::host::READS);
        // This process holds the store's lock, so no live holder owns a
        // socket left here.
        let _ = std::fs::remove_file(&socket);
        let listener = std::os::unix::net::UnixListener::bind(&socket).ok()?;
        listener.set_nonblocking(true).ok()?;
        let of = location.clone();
        let stopping = stop.clone();
        let thread = std::thread::Builder::new()
            .name("boom-reads".to_owned())
            .spawn(move || answer_reads(listener, leading, of, stopping));
        match thread {
            Ok(thread) => Some(Answering {
                stop,
                thread: Some(thread),
                socket,
            }),
            Err(_) => {
                let _ = std::fs::remove_file(&socket);
                None
            }
        }
    }
}

impl Drop for Answering {
    /// Stops the thread, waits for it, and removes the socket, so the
    /// thread's hold on the store's databases is gone before the store shuts.
    fn drop(&mut self) {
        self.stop.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// The thread that answers on `listener`: a runtime of its own, with a
/// task for each connection, until `stop`.
fn answer_reads(
    listener: std::os::unix::net::UnixListener,
    leading: Leading,
    location: Location,
    stop: CancellationToken,
) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    runtime.block_on(async move {
        let Ok(listener) = tokio::net::UnixListener::from_std(listener) else {
            return;
        };
        let leading = std::sync::Arc::new(leading);
        let location = std::sync::Arc::new(location);
        let connections = TaskTracker::new();
        loop {
            tokio::select! {
                () = stop.cancelled() => break,
                accepted = listener.accept() => {
                    if let Ok((stream, _)) = accepted {
                        connections.spawn(reads_connection(
                            stream,
                            leading.clone(),
                            location.clone(),
                            stop.clone(),
                        ));
                    }
                }
            }
        }
        connections.close();
        connections.wait().await;
    });
}

/// Answers the asks of one connection to `reads.sock`, one line each,
/// until it closes or `stop`.
async fn reads_connection(
    stream: tokio::net::UnixStream,
    leading: std::sync::Arc<Leading>,
    location: std::sync::Arc<Location>,
    stop: CancellationToken,
) {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
    let (read, mut write) = stream.into_split();
    let mut lines = tokio::io::BufReader::new(read).lines();
    loop {
        let line = tokio::select! {
            () = stop.cancelled() => return,
            line = lines.next_line() => line,
        };
        let Ok(Some(line)) = line else {
            return;
        };
        let mut text = holders_answer(&leading, &location, &line).await.to_string();
        text.push('\n');
        if write.write_all(text.as_bytes()).await.is_err() {
            return;
        }
    }
}

/// The answer of the command that holds the store at `location` alone to
/// the ask `line`: a `hello`, and a `read` of the tables of its drive, as
/// `boom host` answers them, with the log's last event as the newest fixed,
/// for a store held alone has no backend. Every other ask is refused, as is a
/// read of another drive: the holder commits only its own entries.
async fn holders_answer(leading: &Leading, location: &Location, line: &str) -> serde_json::Value {
    let drive = &location.drive;
    let Ok(ask) = serde_json::from_str::<serde_json::Value>(line) else {
        return crate::host::failed(Failure::refused("an ask is one JSON object"));
    };
    let read = |asked: String, asks: crate::host::Reading| async move {
        if asked != *drive {
            return Err(Failure::refused(format!(
                "the command that holds the store of the drive {drive} reads no other drive, and this read names {asked}"
            )));
        }
        let settled = asks
            .settled
            .then(|| leading.settled(|synced| location.ordered(synced)))
            .transpose()?;
        let answered = crate::host::read_tables(leading, &asks.sql, &asks.binds)?;
        Ok(crate::host::Answered {
            settled,
            ..answered
        })
    };
    crate::host::hello_or_read(&ask, &crate::host::Identity::own(), read)
        .await
        .unwrap_or_else(|| {
            crate::host::failed(Failure::refused(
                "the command that holds the store answers hello and read, and no other ask",
            ))
        })
}

thread_local! {
    /// The stores this thread holds alone, by their folders: a command
    /// that opens its store again while it holds it shares the one it
    /// holds, as one process leads a store.
    static HELD: std::cell::RefCell<std::collections::HashMap<PathBuf, std::rc::Weak<Alone>>> =
        std::cell::RefCell::default();
}

thread_local! {
    /// What a command of this thread says on its standard error, while
    /// [`saying`] keeps it for the command's answer: none where the thread
    /// keeps nothing, and its words are written at once.
    static SAID: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// The event that stopped the tables that a command of this thread
    /// answers from, since [`saying`].
    static STALE: std::cell::RefCell<Option<Stopped>> = const { std::cell::RefCell::new(None) };
}

/// Keeps what the commands of this thread say on their standard error,
/// for [`said`] to give, as `boom`'s command line does for each command.
pub fn saying() {
    SAID.with(|said| *said.borrow_mut() = Some(String::new()));
    STALE.with(|stale| stale.borrow_mut().take());
}

/// The event that stopped the tables that the commands of this thread
/// answered from since [`saying`], where one did, and keeps it no more.
pub(crate) fn stale() -> Option<Stopped> {
    STALE.with(|stale| stale.borrow_mut().take())
}

/// What the commands of this thread said on their standard error since
/// [`saying`], each line ended, and keeps nothing more.
pub fn said() -> String {
    SAID.with(|said| said.borrow_mut().take())
        .unwrap_or_default()
}

/// Says `words` on the command's standard error, as one line: kept for
/// its answer where this thread keeps them ([`saying`]), and else written
/// at once.
fn say(words: &str) {
    let kept = SAID.with(|said| {
        said.borrow_mut()
            .as_mut()
            .map(|said| {
                said.push_str(words);
                said.push('\n');
            })
            .is_some()
    });
    if !kept {
        eprintln!("{words}");
    }
}

/// Says `words` as [`say`] does, unless the command said them already, as
/// where it opens its store again: its kept words hold them, or, where the
/// thread keeps none, the process said them, as `boom page` does at its
/// first request.
fn say_once(words: &str) {
    static UNKEPT: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let said = SAID.with(|said| match said.borrow().as_ref() {
        Some(said) => said.lines().any(|line| line == words),
        None => !UNKEPT
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(words.to_owned()),
    });
    if !said {
        say(words);
    }
}

/// How a command reaches its store: alone, through `boom host`, or
/// through the command that holds it alone.
enum Way {
    Alone(Box<Alone>),
    Host(crate::host::Client),
    Holder(crate::host::Client),
}

/// How a command holds its store: alone, shared by each opening of this
/// thread, through `boom host`, or, to read it, through the command that
/// holds it alone, which no other opening shares; or not at all, where it
/// let the store go while a person's key signed and the key did not sign.
#[derive(Clone)]
enum Access {
    Alone(std::rc::Rc<Alone>),
    Host(std::rc::Rc<crate::host::Hosted>),
    Holder(std::rc::Rc<Holder>),
    LetGo,
}

/// Why a store let go while a person's key signed reads nothing.
fn let_go() -> Failure {
    Failure::not_run("the store was let go while a person's key signed, and the key did not sign")
}

impl Access {
    /// The store's reads.
    fn reads(&self) -> Result<Reads<'_>, Failure> {
        Ok(match self {
            Access::Alone(alone) => Reads::Leading(alone.leading()?),
            Access::Host(hosted) => Reads::Hosted(hosted),
            Access::Holder(holder) => Reads::Holder(holder),
            Access::LetGo => return Err(let_go()),
        })
    }

    /// The number of the newest event that the store's orderer had fixed:
    /// the log's last with no backend.
    fn fixed(&self) -> Result<u64, Failure> {
        match self {
            Access::Alone(_) => Ok(head_entry(&self.reads()?)?.0),
            Access::Host(hosted) => hosted.fixed(),
            Access::Holder(holder) => holder.fixed(),
            Access::LetGo => Err(let_go()),
        }
    }

    /// The number of the last settled entry of the store at `location`
    /// ([`Leading::settled`]).
    fn settled(&self, location: &Location) -> Result<u64, Failure> {
        match self {
            Access::Alone(alone) => alone.leading()?.settled(|synced| location.ordered(synced)),
            Access::Host(hosted) => hosted.settled(),
            Access::Holder(holder) => holder.settled(),
            Access::LetGo => Err(let_go()),
        }
    }
}

/// The store at `location` that this thread holds alone already, where
/// it holds it.
fn kept(location: &Location) -> Option<Access> {
    let folder = location.store();
    HELD.with(|held| held.borrow().get(&folder).and_then(std::rc::Weak::upgrade))
        .map(Access::Alone)
}

/// The store at `location`: the one this thread holds alone already, else
/// the one that `boom host` leads where it answers, else the store
/// opened alone, or for a read, read through the command that holds it
/// alone. For a write to a drive that an account's `host.toml` names,
/// where no `boom host` answers, and for a read of one that had an older `boom
/// host` end, it starts one, unless weir-resident's
/// reach says that this boom starts none, as one older than the newest
/// version that has run as `boom host` in the folder, or of no version
/// where that version is recorded: it then says why on the command's
/// standard error and opens the store alone, so its events wait on the
/// machine for the next `boom host` to send
/// (an-older-client-never-ends-a-newer-resident). It says why and goes on so
/// too where the service manager started the one that ended at its ask
/// (the-service-manager-starts-each-resident), where the command may not open
/// the socket of `boom host`, and where the service manager starts none for
/// it, as in a sandbox
/// (a-resident-that-the-service-manager-runs-belongs-to-the-host). Where none
/// runs then, its line says that the drive syncs nothing meanwhile. Besides
/// the two, only a command that waits for a drive's Boom to come from the
/// cloud starts `boom host` ([`Location::arrive`]).
fn held(location: &Location, writes: bool) -> Result<Access, Failure> {
    if let Some(kept) = kept(location) {
        return Ok(kept);
    }
    let host = crate::host::socket(&location.folder);
    let ended = match crate::host::Client::find(&host, &location.identity) {
        crate::host::Found::Answers(client, words) => {
            if let Some(words) = words {
                say_once(&words);
            }
            return Ok(hosted(client, location));
        }
        crate::host::Found::ShutOff(words) => {
            if writes && location.attached() {
                say_once(&words);
            }
            return alone(location, writes);
        }
        crate::host::Found::StartsNone(words) => {
            if location.attached() {
                say_once(&syncs_nothing(location, &words));
            }
            return alone(location, writes);
        }
        crate::host::Found::Ended => true,
        crate::host::Found::Silent => false,
    };
    if (writes || ended) && location.attached() {
        if let Some(refused) = starts_none(location) {
            let words = format!("boom starts no boom host: {refused}");
            say(&syncs_nothing(location, &words));
            return alone(location, writes);
        }
        match started(location) {
            Ok(Started::Answers(client)) => return Ok(hosted(client, location)),
            Ok(Started::None(words)) => say_once(&syncs_nothing(location, &words)),
            // A read needs no `boom host`: it says why none runs, and answers.
            Err(Failure::NotRun(why) | Failure::Refused(why)) if !writes => {
                say_once(&syncs_nothing(location, &why));
            }
            Err(failure) => return Err(failure),
        }
    }
    alone(location, writes)
}

/// `words`, which say why no `boom host` runs for the drive at `location`,
/// with what follows from it.
fn syncs_nothing(location: &Location, words: &str) -> String {
    format!(
        "{words}; the drive {} sends and receives nothing until a boom host runs",
        location.drive
    )
}

/// Why this boom starts no `boom host` for the store at `location`, where
/// weir-resident's reach says that it starts none.
fn starts_none(location: &Location) -> Option<String> {
    match weir_resident::version::reach(&location.folder, &location.identity.word(), None) {
        weir_resident::version::Reach::StartNone(refused) => Some(refused.to_string()),
        _ => None,
    }
}

/// What came of the start of a `boom host`.
enum Started {
    /// It answers, on this connection.
    Answers(crate::host::Client),
    /// None started, for the reason in these words.
    None(String),
}

/// The `boom host` of the store at `location`, started now.
fn started(location: &Location) -> Result<Started, Failure> {
    match (location.start.0)(&location.folder, location.accounts.as_deref())? {
        crate::host::Woken::Answers(words) => {
            if let Some(words) = words {
                say_once(&words);
            }
        }
        crate::host::Woken::StartsNone(words) => return Ok(Started::None(words)),
    }
    let Some((client, words)) = crate::host::Client::woken(&location.folder, &location.identity)
    else {
        return Err(Failure::not_run(format!(
            "boom host did not answer at {}",
            location.folder.display()
        )));
    };
    if let Some(words) = words {
        say_once(&words);
    }
    Ok(Started::Answers(client))
}

fn hosted(client: crate::host::Client, location: &Location) -> Access {
    Access::Host(std::rc::Rc::new(crate::host::Hosted::of_host(
        client,
        &location.drive,
        &location.folder,
        &location.identity,
    )))
}

/// The store at `location` opened alone, or through `boom host` where one
/// answers while it waits, or for a read that does not write, through the
/// command that holds it alone.
fn alone(location: &Location, writes: bool) -> Result<Access, Failure> {
    let folder = location.store();
    match Alone::open(location, writes)? {
        Way::Host(client) => Ok(hosted(client, location)),
        Way::Holder(client) => Ok(Access::Holder(std::rc::Rc::new(Holder {
            location: location.clone(),
            hosted: crate::host::Hosted::new(client, &location.drive),
            again: std::cell::RefCell::new(None),
        }))),
        Way::Alone(alone) => {
            let alone = std::rc::Rc::<Alone>::from(alone);
            HELD.with(|held| {
                let mut held = held.borrow_mut();
                held.retain(|_, kept| kept.strong_count() > 0);
                held.insert(folder, std::rc::Rc::downgrade(&alone));
            });
            Ok(Access::Alone(alone))
        }
    }
}

/// The reads of a store through the command that holds it alone. Where
/// that command lets the store go while this one reads, the next read
/// opens the store again, as a read opens it, and reads there from then
/// on, as a read that waited for the store would.
struct Holder {
    location: Location,
    hosted: crate::host::Hosted,
    again: std::cell::RefCell<Option<Access>>,
}

impl Holder {
    /// The store opened again after the holder let it go: the one opened
    /// already, else one opened now where the holder's connection was
    /// lost; none while the holder answers.
    fn again(&self) -> Result<Option<Access>, Failure> {
        if let Some(again) = self.again.borrow().as_ref() {
            return Ok(Some(again.clone()));
        }
        if !self.hosted.lost() {
            return Ok(None);
        }
        let again = held(&self.location, false)?;
        *self.again.borrow_mut() = Some(again.clone());
        Ok(Some(again))
    }

    /// The number of the newest event that the store's orderer had fixed.
    fn fixed(&self) -> Result<u64, Failure> {
        if self.again()?.is_none() {
            let fixed = self.hosted.fixed();
            if !self.hosted.lost() {
                return fixed;
            }
        }
        self.again()?
            .expect("the store is opened again once the holder is lost")
            .fixed()
    }

    /// The number of the store's last settled entry.
    fn settled(&self) -> Result<u64, Failure> {
        if self.again()?.is_none() {
            let settled = self.hosted.settled();
            if !self.hosted.lost() {
                return settled;
            }
        }
        self.again()?
            .expect("the store is opened again once the holder is lost")
            .settled(&self.location)
    }

    fn rows(&self, sql: &str, binds: &[crate::db::SqlValue]) -> Result<Vec<DbRow>, Failure> {
        if self.again()?.is_none() {
            let rows = self.hosted.rows(sql, binds);
            if !self.hosted.lost() {
                return rows;
            }
        }
        let again = self
            .again()?
            .expect("the store is opened again once the holder is lost");
        let rows = again.reads()?.uncounted(sql, binds);
        rows
    }

    fn stopped(&self) -> Result<Option<Stopped>, Failure> {
        if self.again()?.is_none() {
            let stopped = self.hosted.stopped();
            if !self.hosted.lost() {
                return stopped;
            }
        }
        let again = self
            .again()?
            .expect("the store is opened again once the holder is lost");
        let stopped = again.reads()?.stopped();
        stopped
    }
}

/// The store's reads, alone, through `boom host`, or through the command
/// that holds it alone.
enum Reads<'a> {
    Leading(Leading),
    Hosted(&'a crate::host::Hosted),
    Holder(&'a Holder),
}

impl Reads<'_> {
    /// The rows of `sql`, not counted.
    fn uncounted(&self, sql: &str, binds: &[crate::db::SqlValue]) -> Result<Vec<DbRow>, Failure> {
        match self {
            Reads::Leading(leading) => leading.rows(sql, binds),
            Reads::Hosted(hosted) => hosted.rows(sql, binds),
            Reads::Holder(holder) => holder.rows(sql, binds),
        }
    }
}

impl Db for Reads<'_> {
    fn rows(&self, sql: &str, binds: &[crate::db::SqlValue]) -> Result<Vec<DbRow>, Failure> {
        let rows = self.uncounted(sql, binds)?;
        count_rows(rows.len());
        Ok(rows)
    }

    fn stopped(&self) -> Result<Option<Stopped>, Failure> {
        match self {
            Reads::Leading(leading) => leading.stopped(),
            Reads::Hosted(hosted) => hosted.stopped(),
            Reads::Holder(holder) => holder.stopped(),
        }
    }
}

/// The reads of an open store that this process leads, alone or as
/// `boom host`: its tables and its log, as weir-resident gives them to read.
/// They are two reads with no lock over both, so what is told by both reads
/// the tables first. What holds them past the store's shut keeps its
/// databases open.
pub(crate) struct Leading {
    tables: weir_resident::queues::Tables,
    log: weir_resident::log::Log,
}

impl Leading {
    /// The reads of `open`: not run once its shut has begun.
    pub(crate) fn of(open: &OpenStore) -> Result<Leading, Failure> {
        match (open.tables(), open.log()) {
            (Some(tables), Some(log)) => Ok(Leading { tables, log }),
            _ => Err(Failure::not_run("the store is shut")),
        }
    }

    /// The store's log, and the state of its sync.
    pub(crate) fn log(&self) -> &weir_resident::log::Log {
        &self.log
    }

    /// The number of the last settled entry that the tables hold: one that
    /// the store's upstream holds, so its number never moves
    /// (a-reader-keeps-its-own-position). `ordered` says whether the store
    /// has an upstream, given whether it ever synced; with none, each entry
    /// is settled.
    ///
    /// LiveStore keeps the upstream's head in the event log's file, so a
    /// store opened with no sync knows what was settled at its last one.
    /// The tables follow the log a moment later: where the upstream just
    /// took a number for another entry, the tables can still hold a local
    /// one there. So an entry counts only where the log holds the same one,
    /// and with it each entry before it, as the upstream's come in order.
    pub(crate) fn settled(&self, ordered: impl FnOnce(bool) -> bool) -> Result<u64, Failure> {
        let upstream = self.log.sync_state().borrow().upstream_head.global;
        let upstream = u64::try_from(upstream).unwrap_or(0);
        let last = head_entry(self)?.0;
        if !ordered(upstream > 0) {
            return Ok(last);
        }
        let mut settled = upstream.min(last);
        while settled > 0 && !self.as_logged(settled)? {
            settled -= 1;
        }
        Ok(settled)
    }

    /// Whether the tables hold at `number` the entry that the log holds
    /// there, by its leaf in the tree.
    fn as_logged(&self, number: u64) -> Result<bool, Failure> {
        let held: Option<String> = self
            .row("SELECT leaf FROM tree WHERE number = ?", &binds![number])?
            .map(|row| row.get(0))
            .transpose()?;
        let logged = self
            .log
            .rows(
                "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId \
                 FROM eventlog WHERE seqNumClient = 0 AND seqNumGlobal = ?",
                &binds![number],
            )
            .map_err(unread)?
            .into_iter()
            .next()
            .map(logged)
            .transpose()?;
        Ok(logged.is_some_and(|event| held == Some(leaf_of(&event))))
    }
}

/// The event that `row` of the event log holds: its number, its parent's,
/// its name, its arguments, its client and its session, in that order.
fn logged(row: serde_json::Map<String, serde_json::Value>) -> Result<Logged, Failure> {
    let row = crate::db::row_of_object(serde_json::Value::Object(row));
    let number = row.get::<u64>(0)?;
    Ok(Logged {
        number,
        parent: row.get(1)?,
        name: row.get(2)?,
        client: row.get(4)?,
        session: row.get(5)?,
        args: serde_json::from_str(&row.get::<String>(3)?).map_err(|error| {
            Failure::not_run(format!("the store's event {number} does not read: {error}"))
        })?,
    })
}

/// The leaf of `event` in the store's tree.
fn leaf_of(event: &Logged) -> String {
    crate::tree::leaf(&crate::tree::Placed {
        number: event.number,
        parent: event.parent,
        name: &event.name,
        client: &event.client,
        session: &event.session,
        args: &event.args,
    })
}

/// Why weir-resident gave no rows, as [`crate::db::sqlite`] says it.
fn unread(error: String) -> Failure {
    Failure::not_run(format!("the store could not be read or written: {error}"))
}

impl Db for Leading {
    /// The rows of `sql`: refused where the statement writes, which weir's
    /// read of the tables would run.
    fn rows(&self, sql: &str, binds: &[crate::db::SqlValue]) -> Result<Vec<DbRow>, Failure> {
        let sql = crate::db::that_reads(sql)?;
        let rows = self.tables.rows(&sql, binds).map_err(unread)?;
        Ok(rows
            .into_iter()
            .map(|row| crate::db::row_of_object(serde_json::Value::Object(row)))
            .collect())
    }

    /// The event that stopped the tables: the log's next after the last
    /// that the tables' tree holds, where the judge neither reads nor skips
    /// it, or does not know the rule set of its entry
    /// ([`ledger::stop_at`]). It reads the tables' last event first, so
    /// where the tables took more events since, the event that it finds is
    /// one of those, and no stop.
    fn stopped(&self) -> Result<Option<Stopped>, Failure> {
        let last = head_entry(self)?.0;
        let next = self
            .log
            .rows(
                "SELECT seqNumGlobal, name, argsJson FROM eventlog \
                 WHERE seqNumGlobal > ? AND seqNumClient = 0 ORDER BY seqNumGlobal LIMIT 1",
                &binds![last],
            )
            .map_err(unread)?
            .into_iter()
            .next();
        let Some(next) = next else {
            return Ok(None);
        };
        let next = crate::db::row_of_object(serde_json::Value::Object(next));
        let number: u64 = next.get(0)?;
        let args = serde_json::from_str(&next.get::<String>(2)?).map_err(|error| {
            Failure::not_run(format!("the store's event {number} does not read: {error}"))
        })?;
        Ok(ledger::stop_at(number, &next.get::<String>(1)?, &args))
    }
}

/// What an append writes at the base that it read, before its commit.
struct Planned<'a> {
    /// The store's last entry when it was judged.
    base: u64,
    /// The last entry once its events are committed.
    seq: u64,
    /// What each entry writes, in order.
    written: Vec<Written>,
    /// The state after them.
    state: State,
    /// The event of each entry that counts.
    events: Vec<Event>,
    /// The files given with them, by fingerprint.
    kept: BTreeMap<String, &'a [u8]>,
}

/// A store, open.
pub struct Store {
    location: Location,
    access: Access,
    /// The wait of each signature that a person's key makes on this
    /// store: no bound, unless the command bounds it.
    touch: Touch,
}

/// How many times a command commits through `boom host` at a base that
/// moved before it gives up. Each try commits only at the base it read.
const TRIES: usize = 32;

impl Store {
    /// The made store at `location`, opened as [`held`] opens it: none
    /// where it holds no entry.
    fn at(location: &Location, writes: bool) -> Result<Option<Store>, Failure> {
        let store = Store {
            location: location.clone(),
            access: held(location, writes)?,
            touch: Touch::default(),
        };
        let empty = store.stopped()?.is_none() && store.last()? == 0;
        Ok((!empty).then_some(store))
    }

    /// The store at `location` with its whole log: where it holds no entry,
    /// or its Boom is still arriving, once it came from the cloud
    /// ([`Location::brought`]).
    ///
    /// Where `boom host` set a store of this computer's aside for it, it says
    /// once where that one lies ([`crate::beginning`]).
    fn whole(location: &Location, writes: bool) -> Result<Store, Failure> {
        let store = Store::whole_or_not(location, writes);
        if let Some(words) = crate::beginning::untold(location) {
            say(&words);
        }
        store
    }

    fn whole_or_not(location: &Location, writes: bool) -> Result<Store, Failure> {
        if location.settled_here() {
            if let Some(store) = Store::at(location, writes)? {
                return Ok(store);
            }
        }
        location.brought()?;
        Store::at(location, writes)?.ok_or_else(|| location.none())
    }

    /// Opens the drive's store at `location`, writing no entry. Where it
    /// holds none, or a part of its log, and an account's `host.toml` names
    /// the drive, `boom host` makes the store and brings its Boom from the
    /// cloud, and the command waits for it a short time: not run, saying
    /// how far it is, where it is not whole by then. Not run for any other
    /// drive with no entry, naming `boom init`, or `boom import ledger` for
    /// a ledger file beside it. Where its tables stopped, it
    /// answers from them as they stand, and says once on the command's
    /// standard error that they are stale.
    pub fn open(location: &Location) -> Result<Store, Failure> {
        Store::whole(location, false)?.says_its_stop()
    }

    /// The store, which says once on the command's standard error that its
    /// tables are stale, where they stopped.
    fn says_its_stop(self) -> Result<Store, Failure> {
        if let Some(stopped) = self.stopped()? {
            say_once(&format!("boom: {}", stopped.words()));
            STALE.with(|stale| *stale.borrow_mut() = Some(stopped));
        }
        Ok(self)
    }

    /// Opens the drive's store at `location` to write it, making nothing:
    /// [`Store::open`], which starts `boom host` where no `boom host`
    /// answers and an account's `host.toml` names the drive. Refused where
    /// the drive's rules are signed in another place, before anything is
    /// opened ([`crate::elsewhere`]), and not run where the store's tables
    /// stopped, so a write is refused before it asks for a person's key.
    pub fn open_to_write(location: &Location) -> Result<Store, Failure> {
        crate::elsewhere::takes_a_write(location)?;
        Store::open_unstopped(location)
    }

    /// Opens the drive's store as [`Store::open_to_write`] does, for an
    /// answer that a person's act follows and that writes nothing itself: it
    /// answers where the drive's rules are signed in another place too.
    pub fn open_unstopped(location: &Location) -> Result<Store, Failure> {
        let store = Store::whole(location, true)?;
        store.not_stopped()?;
        Ok(store)
    }

    /// Makes the drive's store at `location`, with the folders above it,
    /// for `boom init`: none where it holds an entry, and refused where the
    /// drive's first entry is not its to write ([`Location::may_begin`]),
    /// which it looks at again since a person's key signed meanwhile.
    pub fn create(location: &Location) -> Result<Option<Store>, Failure> {
        location.may_begin("boom init")?;
        let store = Store {
            location: location.clone(),
            access: held(location, true)?,
            touch: Touch::default(),
        };
        store.goes_on()?;
        if store.last()? > 0 {
            return Ok(None);
        }
        Ok(Some(store))
    }

    /// Opens the drive's store at `location`, made where it is not,
    /// whatever it holds.
    pub fn create_or_open(location: &Location) -> Result<Store, Failure> {
        Ok(Store {
            location: location.clone(),
            access: held(location, false)?,
            touch: Touch::default(),
        })
    }

    /// The store held alone: where `boom host` leads it, the host is asked
    /// to end first, with the command's version, for a command that reads
    /// the log's events or builds the tables again; not run, with its
    /// words, where `boom host` refuses, as it refuses a command older than
    /// the newest version that has run as it, or of no version
    /// (an-older-client-never-ends-a-newer-resident). Where the command
    /// read through the command that holds the store alone, it waits for
    /// the store as a write waits.
    fn alone(&mut self) -> Result<std::rc::Rc<Alone>, Failure> {
        if let Access::Holder(_) | Access::LetGo = &self.access {
            self.access = match kept(&self.location) {
                Some(kept) => kept,
                None => alone(&self.location, true)?,
            };
        }
        if let Access::Host(hosted) = &self.access {
            hosted
                .end(&self.location.folder, &self.location.identity)
                .map_err(|failure| match failure {
                    Failure::Refused(why) | Failure::NotRun(why) => Failure::not_run(why),
                })?;
            self.access = alone(&self.location, true)?;
            if let Access::Host(_) = self.access {
                return Err(Failure::not_run(format!(
                    "boom host of {} did not end",
                    self.location.folder.display()
                )));
            }
        }
        match &self.access {
            Access::Alone(alone) => Ok(alone.clone()),
            Access::Host(_) | Access::Holder(_) | Access::LetGo => {
                unreachable!("the store is held alone")
            }
        }
    }

    /// The signature by `signer`, a person's key, of the entry whose signed
    /// part is `signed`, which the entry's event takes with `blobs`. The key
    /// waits on the person for as long as they take, or to the bound of
    /// the command's wait ([`Store::waits_with`]). The event is held first
    /// to the check of a new entry ([`fit::words`]), so no act that its
    /// commit would refuse asks for a key
    /// (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).
    /// Before the key asks for the person, the command closes its
    /// connection to `boom host`, or to the command that holds the store alone, or lets go of the store
    /// that it holds alone, and once the key has signed, it opens the
    /// store again as a write opens it. So `boom host` may end while the
    /// person signs, for any cause, each other command writes meanwhile,
    /// and the act still commits at the base that it then reads
    /// (a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs).
    /// A store held alone that another opening of this thread shares is
    /// held on. A signature that comes after the wait's bound is refused,
    /// and nothing is opened again. Where the store's tables stopped, or
    /// the store would not take the act ([`Store::look`]), the act is
    /// refused, and the key is asked nothing. The signer tells the person
    /// `told`, where it holds words, once the store takes the act and
    /// before the key asks for them.
    pub fn sign(
        &mut self,
        signer: &dyn Signer,
        told: &str,
        signed: &str,
        blobs: &[&[u8]],
    ) -> Result<String, Failure> {
        if let Access::LetGo = &self.access {
            self.access = held(&self.location, true)?;
        }
        self.goes_on()?;
        self.look(signer.public_key(), signed, blobs)?;
        if !told.is_empty() {
            signer.tell(told);
        }
        let message = signed.as_bytes();
        match &self.access {
            Access::Alone(alone) if std::rc::Rc::strong_count(alone) > 1 => {
                self.touch.begin()?;
                let signature = sign::sign(signer, message)?;
                self.touch.end()?;
                return Ok(signature);
            }
            Access::Alone(_) | Access::LetGo => self.access = Access::LetGo,
            Access::Host(hosted) => hosted.let_go(),
            Access::Holder(holder) => holder.hosted.let_go(),
        }
        self.touch.begin()?;
        let signature = sign::sign(signer, message)?;
        self.touch.end()?;
        self.access = held(&self.location, true)?;
        Ok(signature)
    }

    /// The bodies of `blobs` that the entry whose signed part is `signed`
    /// is the first to name, which its event would carry.
    fn carried_first(&self, signed: &str, blobs: &[&[u8]]) -> Result<Vec<Blob>, Failure> {
        if blobs.is_empty() {
            return Ok(Vec::new());
        }
        let named = Entry::parse(signed)
            .map_err(Failure::Refused)?
            .bodies_named();
        let db = self.db()?;
        let mut carried = Vec::new();
        for bytes in blobs {
            let fingerprint = crate::sha256_hex(bytes);
            if named.contains(&fingerprint) && !held_blob(&db, &fingerprint)? {
                carried.push(Blob::of(bytes));
            }
        }
        Ok(carried)
    }

    /// Looks whether the store takes the entry whose signed part is
    /// `signed`, with `blobs`, once the key `key` has signed it, and writes
    /// nothing: it judges the entry against the tables as
    /// [`Store::append`] will, and holds its event to the check of a new
    /// entry and to what the store that commits it takes, as the cloud
    /// speaks it. Refused where the append
    /// would refuse it as the store stands, with the append's words and
    /// what to do. What changes after the look is judged at the append. An
    /// act that names a last signed act of its person that is not their
    /// last now is held to its event and its new bodies alone, since its caller writes it
    /// again at the append.
    fn look(&self, key: &ssh_key::PublicKey, signed: &str, blobs: &[&[u8]]) -> Result<(), Failure> {
        let entry = Entry::parse(signed).map_err(Failure::Refused)?;
        let append = Append {
            signed,
            signature: None,
            blobs,
        };
        let events = match self.plan(&[append], std::slice::from_ref(&entry), Some(key)) {
            Err(Failure::Refused(why)) if why.contains("signers_last_act") => {
                vec![Event::of(
                    signed,
                    Some(TO_BE_SIGNED),
                    &self.carried_first(signed, blobs)?,
                )]
            }
            planned => planned?.events,
        };
        if events.is_empty() {
            return Ok(());
        }
        let events: Vec<(String, serde_json::Value)> = events
            .into_iter()
            .map(|event| {
                let args = event.args();
                (event.name, args)
            })
            .collect();
        match &self.access {
            Access::Alone(alone) => takes(alone.store(), &self.location.speaks.0, &events),
            Access::Host(hosted) => {
                // A secret is refused here, whatever boom host answers.
                for (name, args) in &events {
                    fit::words(name, args, Bodies::New, crate::checkers::own())
                        .map_err(Failure::refused)?;
                }
                match hosted.look(&events)? {
                    crate::host::Looked::Takes => Ok(()),
                    crate::host::Looked::Unasked => takes_unopened(&self.location, &events),
                }
            }
            // Another command holds the store: this one commits to it as
            // it opens it, once the key has signed.
            Access::Holder(_) => takes_unopened(&self.location, &events),
            Access::LetGo => Err(let_go()),
        }
    }

    /// Bounds each signature that a person's key makes on this store from
    /// now on by `touch`, which the command reads while the key waits.
    pub fn waits_with(&mut self, touch: Touch) {
        self.touch = touch;
    }

    /// The store opened as a write opens it, where the command read it
    /// through the command that holds it alone: a write waits for the
    /// store, and judges its entries at the base that it then reads. Not
    /// run where the store's tables stopped.
    fn writable(&mut self) -> Result<(), Failure> {
        if let Access::Holder(_) | Access::LetGo = &self.access {
            self.access = held(&self.location, true)?;
        }
        self.goes_on()
    }

    /// Whether the store takes a write now, which each write asks and no
    /// read: refused where the drive's rules are signed in another place
    /// ([`crate::elsewhere`]), and not run where the store's tables stopped.
    fn goes_on(&self) -> Result<(), Failure> {
        crate::elsewhere::takes_a_write(&self.location)?;
        self.not_stopped()
    }

    /// Not run where the store's tables stopped, naming the event that
    /// stopped them: each write is judged against the tables.
    fn not_stopped(&self) -> Result<(), Failure> {
        match self.stopped()? {
            Some(stopped) => Err(Failure::not_run(stopped.words())),
            None => Ok(()),
        }
    }

    /// The event that stopped the store's tables, where one did.
    pub fn stopped(&self) -> Result<Option<Stopped>, Failure> {
        self.db()?.stopped()
    }

    /// The backend of the store where this process holds it alone: none,
    /// for a command opens a store alone with no backend where no
    /// `boom host` answers; and nothing where `boom host` holds it.
    pub fn backend(&self) -> Option<weir_resident::sync::Backend> {
        match &self.access {
            Access::Alone(alone) => Some(alone.store().backend().clone()),
            Access::Host(_) | Access::Holder(_) | Access::LetGo => None,
        }
    }

    /// Where the store is.
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// The store's reads.
    fn db(&self) -> Result<Reads<'_>, Failure> {
        self.access.reads()
    }

    /// The number of the newest event that the store's orderer had fixed:
    /// the log's last with no backend.
    pub fn fixed(&self) -> Result<u64, Failure> {
        self.access.fixed()
    }

    /// The number of the store's last settled entry, which its upstream
    /// holds: the last that the tables hold, in a store with no upstream.
    /// An answer that gives a reader its next position reads it before the
    /// tables, and gives no entry after it.
    pub fn settled(&self) -> Result<u64, Failure> {
        self.access.settled(&self.location)
    }

    /// The number of the last event that the tables hold, 0 for an empty
    /// log: the log's last, where no event stopped them.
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
    /// where the machine keeps no such file.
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

    /// Appends the entry `signed` with its signature as the store's first:
    /// none, and nothing of it in a log, where another entry came first.
    pub fn append_first(
        &mut self,
        signed: &str,
        signature: &str,
    ) -> Result<Option<(Written, State)>, Failure> {
        let entries = [Append {
            signed,
            signature: Some(signature),
            blobs: &[],
        }];
        let parsed = [Entry::parse(signed).map_err(Failure::Refused)?];
        self.writable()?;
        match self.append_at_base(&entries, &parsed) {
            Ok(None) => Ok(None),
            Ok(Some((written, state))) => Ok(Some((
                *written.first().expect("one entry is one written"),
                state,
            ))),
            // The judge refuses it on a state that another's first entry
            // made since the store was opened.
            Err(failure) => {
                let first = self.read(log_entries)?.into_iter().next();
                match first {
                    Some(first) if first.row.signed != signed => Ok(None),
                    _ => Err(failure),
                }
            }
        }
    }

    /// Not run where a first entry for a drive that an account's `host.toml`
    /// names, a commit at `base` 0, would go to a store held alone, which
    /// asks no cloud whether the drive has one.
    fn asks_the_cloud(&self, base: u64) -> Result<(), Failure> {
        if base > 0 || !self.location.attached() {
            return Ok(());
        }
        Err(Failure::not_run(format!(
            "the first entry of the drive {} goes to the cloud through boom host, and none answers: run the command again",
            self.location.drive
        )))
    }

    /// Appends `entries`, each with its signature and blobs, in one
    /// commit at the base it read: it judges each entry against the state
    /// the tables and the entries before it hold, as the materializers
    /// will, and commits the event of each that counts. A refusal of any
    /// commits nothing; a repeat adds nothing. It refuses too a person's
    /// act on what they had not read ([`boom_judge::act::had_read`]), as
    /// where another person moved the intent while the key waited. Answers
    /// what each wrote, in order, and the state after them.
    pub fn append_all(&mut self, entries: &[Append<'_>]) -> Result<(Vec<Written>, State), Failure> {
        let parsed = entries
            .iter()
            .map(|append| Entry::parse(append.signed).map_err(Failure::Refused))
            .collect::<Result<Vec<_>, _>>()?;
        self.writable()?;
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
        let Planned {
            base,
            seq,
            written,
            state,
            events,
            kept,
        } = self.plan(entries, parsed, None)?;
        if !events.is_empty() {
            // Each file lies beside the store before the event that lists
            // it.
            let files = self.files();
            files.keep(kept.values().copied())?;
            match &self.access {
                Access::Alone(alone) => {
                    self.asks_the_cloud(base)?;
                    files.hold_each(&events)?;
                    alone.commit(&events, Bodies::New)?;
                }
                Access::Host(hosted) => {
                    if let crate::host::Committed::Moved(_) = hosted.commit(base, &events)? {
                        return Ok(None);
                    }
                }
                Access::Holder(_) | Access::LetGo => {
                    unreachable!("a write opens the store as a write opens it")
                }
            }
            self.check_counted(base, seq)?;
        }
        Ok(Some((written, state)))
    }

    /// What an append of `entries`, parsed as `parsed`, writes at the base
    /// that it reads now, judged and not committed. Where `to_sign` gives a
    /// key, each entry is judged as one that the key signs next, and its
    /// event carries [`TO_BE_SIGNED`] in the place of the signature.
    fn plan<'a>(
        &self,
        entries: &[Append<'a>],
        parsed: &[Entry],
        to_sign: Option<&ssh_key::PublicKey>,
    ) -> Result<Planned<'a>, Failure> {
        let db = self.db()?;
        // The base comes first, so an event that the store takes between the
        // two reads moves it past the base, and nothing is judged on a state
        // that the base does not hold.
        let base = head_entry(&db)?.0;
        let signed = entries.iter().map(|append| append.signed);
        let mut state = load_state_for(&db, &Scope::of(parsed.iter().zip(signed)))?;
        let mut seq = base;
        let mut written = Vec::with_capacity(entries.len());
        let mut events: Vec<Event> = Vec::new();
        let mut carried: BTreeSet<String> = BTreeSet::new();
        let mut listed: BTreeSet<String> = BTreeSet::new();
        let mut kept: BTreeMap<String, &'a [u8]> = BTreeMap::new();
        let files = self.files();
        for (append, entry) in entries.iter().zip(parsed) {
            state.next = seq + 1;
            let signer = judge::signed_by(&state, entry, append.signed, append.signature);
            let proof = to_sign.map_or(Proof::of(append.signature), Proof::ToBeSigned);
            read_layout(&db, &mut state, entry, append.blobs);
            match judge::judge(&state, entry, append.signed, proof) {
                Verdict::Counts => {
                    boom_judge::act::had_read(&state, entry).map_err(Failure::Refused)?;
                }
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
            let mut given: BTreeMap<String, &'a [u8]> = BTreeMap::new();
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
            let signature = to_sign.map_or(append.signature, |_| Some(TO_BE_SIGNED));
            events.push(Event::of(append.signed, signature, &blobs).listing(&first));
            written.push(Written::Entry(seq));
        }
        Ok(Planned {
            base,
            seq,
            written,
            state,
            events,
            kept,
        })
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
    /// materializers, as another program commits them: for a test.
    pub fn commit_events(&mut self, events: &[Event]) -> Result<(), Failure> {
        self.writable()?;
        match &self.access {
            Access::Alone(alone) => {
                self.files().hold_each(events)?;
                alone.commit(events, Bodies::New)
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
            Access::Holder(_) | Access::LetGo => {
                unreachable!("a write opens the store as a write opens it")
            }
        }
    }

    /// Commits `events`, a move's from an old ledger, as they are where the
    /// store's last event is still `base`: not run where it moved, and
    /// nothing committed. The bodies that they carry are old, so none is held
    /// to the check of a new body. `boom host` holds each body to it, so
    /// where one of `events` carries a body that would not pass, the store is
    /// held alone.
    pub fn commit_at(&mut self, base: u64, events: &[Event]) -> Result<(), Failure> {
        self.writable()?;
        let first = base == 0 && self.location.attached();
        if first && events.len() > 1 {
            // The cloud takes the first entry by itself, through boom host,
            // whatever the bodies of the others need.
            self.commit_at(0, &events[..1])?;
            return self.commit_at(1, &events[1..]);
        }
        if !events.iter().all(fit::bodies_pass) {
            self.alone()?;
        }
        let moved = |last: u64| {
            if first {
                return Failure::refused(format!(
                    "the drive {} has its Boom in the cloud already, and another computer wrote its first entry: a ledger moves into an empty store alone, and nothing was moved",
                    self.location.drive
                ));
            }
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
                self.asks_the_cloud(base)?;
                self.files().hold_each(events)?;
                alone.commit(events, Bodies::Moved)
            }
            Access::Host(hosted) => match hosted.commit(base, events)? {
                crate::host::Committed::Committed(_) => Ok(()),
                crate::host::Committed::Moved(last) => Err(moved(last)),
            },
            Access::Holder(_) | Access::LetGo => {
                unreachable!("a write opens the store as a write opens it")
            }
        }
    }

    /// Commits `inputs` as they are, held to nothing of boom's and only to
    /// weir's check of the store as the cloud speaks it: for a test, where
    /// the sync would bring an event that no command commits.
    pub fn commit_inputs(
        &mut self,
        inputs: Vec<livestore_schema::EventInput>,
    ) -> Result<(), Failure> {
        self.alone()?.commit_inputs(inputs)
    }

    /// The log's events, in order, as the store's event log holds them.
    pub fn events(&mut self) -> Result<Vec<Logged>, Failure> {
        let rows = self
            .alone()?
            .leading()?
            .log()
            .rows(
                "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId \
                 FROM eventlog WHERE seqNumClient = 0 ORDER BY seqNumGlobal, seqNumClient",
                &[],
            )
            .map_err(unread)?;
        count_read(rows.len());
        rows.into_iter().map(logged).collect()
    }

    /// Checks the log against the store's tree, replays the whole log in
    /// memory and compares each table with the replay, building the
    /// tables again where one differs, and naming each that did. Where
    /// the tree does not hold, not run, naming the first
    /// entry whose leaf differs, and nothing written. Where an event
    /// stopped the tables, it checks the entries before it alone. Not run
    /// where another opening of this process shares the store, which it could
    /// not shut.
    pub fn verify(&mut self) -> Result<Verified, Failure> {
        self.verify_then(|| Ok(()))
    }

    /// [`Store::verify`], which calls `removed` once it took the tables away
    /// and before it opens the store again: the seam where a test ends it.
    ///
    /// LiveStore builds a store's tables from its log where the store's
    /// folder holds no complete file of them. So tables that differ are built
    /// again by taking their file away while the store is shut, and opening
    /// the store. A stop at any point leaves the log whole, and the next
    /// opening builds what lacks.
    pub fn verify_then(
        &mut self,
        removed: impl FnOnce() -> Result<(), Failure>,
    ) -> Result<Verified, Failure> {
        let alone = self.alone()?;
        // This store holds it once, and `alone` here once more.
        if std::rc::Rc::strong_count(&alone) > 2 {
            return Err(Failure::not_run(format!(
                "the store at {} is open elsewhere in this process, so boom verify did not run",
                self.location
            )));
        }
        let events = self.events()?;
        let db = alone.leading()?;
        let replayed = ledger::replay(&events)?;
        let leaves = |db: &dyn Db| -> Result<Vec<(u64, String)>, Failure> {
            db.rows("SELECT number, leaf FROM tree ORDER BY number", &[])?
                .into_iter()
                .map(|row| Ok((row.get::<u64>(0)?, row.get::<String>(1)?)))
                .collect()
        };
        // A tree table that does not read is built again with the others.
        let kept = leaves(&db).or_else(|_| leaves(&replayed))?;
        let made = head_entry(&replayed)?.0.max(kept.len() as u64);
        let before = &events[..events.len().min(made as usize)];
        check_tree(&self.location, before, &kept)?;
        check_signed_heads(&self.location, &replayed)?;
        let mut rebuilt = Vec::new();
        for table in ledger::table_names() {
            // A table that does not read, as one dropped, differs.
            let held = ledger::rows_of(&db, table).ok();
            if held != Some(ledger::rows_of(&replayed, table)?) {
                rebuilt.push(table.to_owned());
            }
        }
        drop(db);
        drop(alone);
        if !rebuilt.is_empty() {
            // The last hold on the store goes with it, which shuts it.
            self.access = Access::LetGo;
            remove_tables(&self.location)?;
            removed()?;
            self.access = held(&self.location, false)?;
        }
        let db = self.db()?;
        let (seq, head) = head_entry(&db)?;
        Ok(Verified {
            seq,
            head,
            rebuilt,
            stopped: db.stopped()?,
        })
    }
}

/// Removes the files of the tables of the store at `location`, which this
/// process let go, and names no file of its log. It holds the lock of the
/// store's folder meanwhile, so no command opens the store between the
/// removal of one file and of the next; not run where another process holds
/// the store past the command's wait for it.
fn remove_tables(location: &Location) -> Result<(), Failure> {
    let folder = location.store();
    let failed = |error: std::io::Error| {
        Failure::not_run(format!(
            "the tables of the store at {location} could not be taken away: {error}"
        ))
    };
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(folder.join(weir_resident::store::LEADER_LOCK))
        .map_err(failed)?;
    let until = Instant::now() + location.wait.0;
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock) if Instant::now() < until => {
                std::thread::sleep(LOOK_EVERY);
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(Failure::not_run(format!(
                    "the store at {location} is held by another process, so its tables were not built again"
                )))
            }
            Err(std::fs::TryLockError::Error(error)) => return Err(failed(error)),
        }
    }
    for entry in std::fs::read_dir(&folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        if is_of_the_tables(&entry.file_name().to_string_lossy()) {
            std::fs::remove_file(entry.path()).map_err(failed)?;
        }
    }
    Ok(())
}

/// Whether `name`, a file of a store's folder, is LiveStore's database of the
/// store's tables, `state<hash>.db`, or a file that SQLite keeps beside it.
fn is_of_the_tables(name: &str) -> bool {
    let database = ["-journal", "-wal", "-shm"]
        .iter()
        .find_map(|side| name.strip_suffix(side))
        .unwrap_or(name);
    database.starts_with("state") && database.ends_with(".db")
}

/// Checks each event's leaf against the one the store's tree keeps at its
/// number: not run, naming the first entry where they differ, or where
/// the log and the tree do not hold the same numbers, so a changed or
/// removed entry is found.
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
        let leaf = leaf_of(event);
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
/// naming the act and the entry it read up to.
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
/// entry, the repositories it registers, and the claims that it asks
/// for, as `boom terms check` and the session's hooks read them.
#[derive(Debug, Clone)]
pub struct ReadOnly {
    /// The log's last entry, `(number, tree head)`; `(0, the head of no
    /// leaves)` for an empty log.
    pub head: (u64, String),
    /// The event that stopped the store's tables, where one did.
    pub stopped: Option<Stopped>,
    /// The repositories the store registers.
    pub repositories: Vec<judge::Repository>,
    /// A state that holds each claim that the reader asks for, and maybe
    /// other claims.
    pub state: State,
}

/// The claims that a reader that writes nothing asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    /// Each accepted term, and each accepted context, by whose globs a
    /// file's terms are found.
    Terms,
    /// Each claim that has an accepted version.
    Accepted,
}

/// Reads the accepted terms and contexts of the store at `location`:
/// [`read_only`] of them.
pub fn read_terms(location: &Location) -> Result<ReadOnly, Failure> {
    read_only(location, Wanted::Terms, |_, read| Ok(read))
}

/// Reads the store at `location` and commits nothing, and answers with
/// `answer` on its reads, which can also read the blobs.
pub fn read_only<T>(
    location: &Location,
    wanted: Wanted,
    answer: impl FnOnce(&dyn Db, ReadOnly) -> Result<T, Failure>,
) -> Result<T, Failure> {
    read_of(Store::open(location)?, wanted, answer)
}

/// [`read_only`] for a session's hook, which waits for no Boom to come from
/// the cloud and starts no `boom host`: none where the store of a drive
/// that an account's `host.toml` names holds no entry yet, or a part of its
/// log.
pub fn read_now<T>(
    location: &Location,
    wanted: Wanted,
    answer: impl FnOnce(&dyn Db, ReadOnly) -> Result<Option<T>, Failure>,
) -> Result<Option<T>, Failure> {
    if !location.settled_here() {
        return Ok(None);
    }
    match Store::at(location, false)? {
        Some(store) => read_of(store.says_its_stop()?, wanted, answer),
        None if location.attached() => Ok(None),
        None => Err(location.none()),
    }
}

/// The answer of `answer` on the reads of `store`.
fn read_of<T>(
    mut store: Store,
    wanted: Wanted,
    answer: impl FnOnce(&dyn Db, ReadOnly) -> Result<T, Failure>,
) -> Result<T, Failure> {
    store.read(|db| {
        let mut state = State::default();
        let filter = match wanted {
            Wanted::Terms => "WHERE kind IN ('term', 'context') AND standing IS NOT NULL",
            Wanted::Accepted => "WHERE standing IS NOT NULL",
        };
        load_claims(db, &mut state, filter, &[])?;
        let read = ReadOnly {
            head: head_entry(db)?,
            stopped: db.stopped()?,
            repositories: repositories(db)?,
            state,
        };
        answer(db, read)
    })
}

/// What `boom verify` found: the last entry that it checked, the tree's
/// head there, the event that stopped the tables, and the tables it built
/// again because their rows differed from the replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    /// The number of the last entry checked, 0 for an empty log.
    pub seq: u64,
    /// The tree's head at it.
    pub head: String,
    /// The tables whose rows differed, in the tables' order.
    pub rebuilt: Vec<String>,
    /// The event that stopped the tables, which was not checked, nor any
    /// after it: none where the whole log was.
    pub stopped: Option<Stopped>,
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
/// larger than a body holds, naming its size and the limit.
pub fn bodies_fit(entry: &Entry, blobs: &[&[u8]]) -> Result<(), Failure> {
    let bodies = entry.bodies_named();
    for bytes in blobs {
        if bodies.contains(&crate::sha256_hex(bytes)) {
            entry::body_fits(bytes).map_err(Failure::Refused)?;
        }
    }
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
/// name and the column of what a term binds, empty for each other claim.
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

/// The names of the intents that the version `name@version` serves, in its
/// order; none where the tables hold no such version.
pub fn intents_of(db: &dyn Db, name: &str, version: &str) -> Result<Vec<String>, Failure> {
    db.rows(
        "SELECT intent FROM claim_intents WHERE name = ? AND version = ? ORDER BY position",
        &binds![name, version],
    )?
    .into_iter()
    .map(|row| row.get(0))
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
/// order of their names, for `boom show` of a context.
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

/// The relationships whose accepted version names the context `context`,
/// whole, and no other claim, for `boom show` of a context.
pub fn relating_to(db: &dyn Db, context: &str) -> Result<State, Failure> {
    let mut state = State::default();
    load_claims(
        db,
        &mut state,
        "WHERE EXISTS (SELECT 1 FROM edges WHERE edges.name = claims.name \
         AND edges.version = claims.standing AND edges.edge = 'relates' \
         AND edges.target_name = ?)",
        &binds![context],
    )?;
    Ok(state)
}

/// A version whose `source` or `changes` names a claim, as the tables
/// hold it, for `boom show` to give the claims that rest on a claim.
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

/// How a link to a version of a claim stands now: whether it is out of
/// date, and why
/// (a-claims-links-form-a-graph-and-a-link-behind-its-targets-newest-version-is-out-of-date).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The claim that the link names.
    pub name: String,
    /// The version that the link meant.
    pub meant: String,
    /// The accepted version of the claim, where it has one.
    pub accepted: Option<String>,
    /// Whether the claim left force: it has no accepted version, and a
    /// version of it stood.
    pub left_force: bool,
    /// Whether a person deprecated the claim, where it left force: nothing
    /// took its place.
    pub deprecated: bool,
    /// The version, `<name>@<version>`, whose accept took the claim out of
    /// force, where it left force by one.
    pub superseded_by: Option<String>,
}

impl Link {
    /// Whether the link is out of date: another version of the claim is
    /// accepted, or the claim left force.
    pub fn out_of_date(&self) -> bool {
        self.why().is_some()
    }

    /// Why the link is out of date, in words; none where it is not.
    pub fn why(&self) -> Option<String> {
        match (&self.accepted, &self.superseded_by) {
            (Some(accepted), _) if *accepted == self.meant => None,
            (Some(accepted), _) => Some(format!("{}@{accepted} is accepted", self.name)),
            (None, _) if !self.left_force => None,
            (None, _) if self.deprecated => Some(format!("{} is deprecated", self.name)),
            (None, Some(by)) => Some(format!("{by} superseded {}", self.name)),
            (None, None) => Some(format!("{} left force", self.name)),
        }
    }

    /// Its mark as a line of a command ends: `, out of date: <why>`, or
    /// nothing.
    pub fn words(&self) -> String {
        self.why()
            .map(|why| format!(", out of date: {why}"))
            .unwrap_or_default()
    }
}

/// How a link to the version `meant` of the claim `name` stands now, as
/// the tables hold the claim: every mark of a link to a claim is made
/// here. A draft that a newer draft superseded never stood, and neither
/// did a version from history, so a claim of these alone left no force.
pub fn link(db: &dyn Db, name: &str, meant: &str) -> Result<Link, Failure> {
    let accepted: Option<String> = db
        .row(
            "SELECT c.standing FROM versions v \
             JOIN claims c ON c.name = v.name AND c.term = v.term \
             WHERE v.name = ? AND v.version = ?",
            &binds![name, meant],
        )?
        .map(|row| row.get::<Option<String>>(0))
        .transpose()?
        .flatten();
    // The version of the claim that stood last, with its status, where none
    // stands now.
    let last: Option<(String, String)> = if accepted.is_some() {
        None
    } else {
        db.row(
            "SELECT s.version, s.status FROM versions v \
             JOIN versions s ON s.name = v.name AND s.term = v.term \
             WHERE v.name = ? AND v.version = ? \
             AND s.status IN ('superseded', 'deprecated') AND s.decided_in IS NOT NULL \
             AND json_extract(s.proposal, '$.history') IS NULL \
             ORDER BY s.decided_in DESC LIMIT 1",
            &binds![name, meant],
        )?
        .map(|row| Ok::<_, Failure>((row.get(0)?, row.get(1)?)))
        .transpose()?
    };
    let deprecated = last
        .as_ref()
        .is_some_and(|(_, status)| *status == judge::Status::Deprecated.as_str());
    let superseded_by = match &last {
        Some((last, _)) if !deprecated => db
            .row(
                "SELECT e.name || '@' || e.version FROM edges e \
                 JOIN versions s ON s.name = e.name AND s.version = e.version \
                 WHERE e.edge = 'supersedes' AND e.target_name = ? AND e.target_version = ? \
                 AND s.decided_in IS NOT NULL \
                 AND s.status IN ('accepted', 'superseded', 'deprecated') \
                 ORDER BY s.decided_in LIMIT 1",
                &binds![name, last],
            )?
            .map(|row| row.get(0))
            .transpose()?,
        _ => None,
    };
    Ok(Link {
        name: name.to_owned(),
        meant: meant.to_owned(),
        accepted,
        left_force: last.is_some(),
        deprecated,
        superseded_by,
    })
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
    // A file of a change's folder, by the last part of its path.
    let path: Option<String> = db
        .row(
            "SELECT path FROM change_files WHERE sha256 = ? ORDER BY act_hash, path LIMIT 1",
            &binds![fingerprint],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    Ok(path.map(|path| path.rsplit('/').next().unwrap_or(&path).to_owned()))
}

/// A version whose edge `supersedes` names a version of a claim, as the
/// tables hold it, so the person reads what a supersession takes out of
/// force.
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

/// What a signed act of `person` names of the log now: the log's last
/// event and the tree's head there, and `person`'s last signed act.
pub fn reading(db: &dyn Db, person: &str) -> Result<entry::Read, Failure> {
    let (number, head) = head_entry(db)?;
    Ok(entry::Read {
        read_up_to: entry::ReadUpTo { number, head },
        signers_last_act: last_signed(db, person)?,
    })
}

/// Each claim that has an accepted version, with its versions, for a
/// reader that asks the state more than one question.
pub fn accepted_state(db: &dyn Db) -> Result<State, Failure> {
    let mut state = State::default();
    load_claims(db, &mut state, "WHERE standing IS NOT NULL", &[])?;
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
    Ok(accepted_state(db)?
        .standing_for(repository, contexts)
        .into_iter()
        .map(|(claim, version)| {
            let mut claim = claim.clone();
            claim.versions.clear();
            (claim, version.clone())
        })
        .collect())
}

/// The text of the body whose fingerprint is `fingerprint`, or none.
pub fn body_text(db: &dyn Db, fingerprint: Option<&str>) -> Result<Option<String>, Failure> {
    fingerprint
        .map(|fingerprint| {
            String::from_utf8(blob(db, fingerprint)?)
                .map_err(|_| Failure::not_run(format!("the blob {fingerprint} is not text")))
        })
        .transpose()
}

/// A version that a person accepted to stand, as [`rules_changed_in`]
/// reads it.
struct Stood {
    name: String,
    /// The column of what a term binds.
    term: String,
    version: String,
    kind: String,
    /// What it binds: as [`Version::binds`] reads its two lists.
    repositories: Vec<String>,
    contexts: Vec<String>,
    /// Whether it is the accepted version of its claim now.
    stands: bool,
    /// The entry that put it in force.
    came: u64,
    /// The entry of the accept of another claim's version that took it out
    /// of force, where one did.
    superseded: Option<u64>,
}

impl Stood {
    fn binds(&self, repository: &str, contexts: &[String]) -> bool {
        (self.repositories.is_empty() && self.contexts.is_empty())
            || self.repositories.iter().any(|name| name == repository)
            || crate::context::names(&self.contexts)
                .iter()
                .any(|name| contexts.iter().any(|context| context == name))
    }
}

/// Each version of a wider term that a person's accept moved to a context,
/// by its word and its version, with the entry of that accept: the first
/// version accepted of a line of a context's term whose bases end in it
/// ([`State::moved_from`]).
fn moved_in(db: &dyn Db) -> Result<BTreeMap<(String, String), u64>, Failure> {
    /// A version of a context's term: its word, what it binds, its
    /// fingerprint.
    type Of = (String, String, String);
    /// Its base, and the entry of its accept.
    type Line = (Option<String>, Option<u64>);
    let mut lines: BTreeMap<Of, Line> = BTreeMap::new();
    for row in db.rows(
        "SELECT name, term, version, base, \
           CASE WHEN status IN ('accepted', 'superseded', 'deprecated') THEN decided_in END \
         FROM versions WHERE term LIKE 'context:%'",
        &[],
    )? {
        lines.insert(
            (row.get(0)?, row.get(1)?, row.get(2)?),
            (row.get(3)?, row.get(4)?),
        );
    }
    let mut moved = BTreeMap::new();
    for ((name, term, _), (base, accepted)) in &lines {
        let Some(accepted) = accepted else {
            continue;
        };
        let mut base = base.clone();
        while let Some(at) = base {
            match lines.get(&(name.clone(), term.clone(), at.clone())) {
                // A version accepted before it moved the term already.
                Some((_, Some(_))) => break,
                Some((before, None)) => base = before.clone(),
                None => {
                    moved.insert((name.clone(), at), *accepted);
                    break;
                }
            }
        }
    }
    Ok(moved)
}

/// The newest entry that put in force, or took out of force, a version
/// whose claim the text of `boom rules` for `repository` gives: a claim of
/// a kind of `kinds` that binds the whole system, `repository` or a context
/// of `contexts`, the contexts of `repository` now. 0 where none was ever
/// in force.
///
/// A version comes in force by its accept. It leaves by the accept of the
/// version that stood next in its claim, of the version of another claim
/// that supersedes it, or of the term of a context that it moved to, or by
/// a person's act that deprecates it. A
/// term of the whole system that a term of `repository` stands over is not
/// in the text, and neither is a term of a context, so each counts for
/// nothing.
pub fn rules_changed_in(
    db: &dyn Db,
    repository: &str,
    contexts: &[String],
    kinds: &[Kind],
) -> Result<u64, Failure> {
    // A draft that a newer draft superseded has no entry that decided it,
    // and a version from history never stood: see `Version::stood`.
    let stood = db
        .rows(
            "SELECT v.name, v.term, v.repositories, v.contexts, v.status, v.decided_in, \
               (SELECT MIN(s.decided_in) FROM edges e \
                JOIN versions s ON s.name = e.name AND s.version = e.version \
                WHERE e.edge = 'supersedes' AND e.target_name = v.name \
                AND e.target_version = v.version AND s.decided_in IS NOT NULL \
                AND s.status IN ('accepted', 'superseded', 'deprecated')), \
               json_extract(v.proposal, '$.kind'), v.version \
             FROM versions v \
             WHERE v.status IN ('accepted', 'superseded', 'deprecated') \
             AND v.decided_in IS NOT NULL \
             AND json_extract(v.proposal, '$.history') IS NULL \
             ORDER BY v.name, v.term, v.decided_in, v.proposed_in",
            &[],
        )?
        .into_iter()
        .map(|row| {
            let repositories: String = row.get(2)?;
            let contexts: String = row.get(3)?;
            let status: String = row.get(4)?;
            Ok(Stood {
                name: row.get(0)?,
                term: row.get(1)?,
                repositories: from_json(&repositories)?,
                contexts: from_json(&contexts)?,
                stands: status == judge::Status::Accepted.as_str(),
                came: row.get(5)?,
                superseded: row.get(6)?,
                kind: row.get(7)?,
                version: row.get(8)?,
            })
        })
        .collect::<Result<Vec<Stood>, Failure>>()?;
    let moved = moved_in(db)?;
    let deprecated = deprecations(db)?;
    // The words that have a term of the repository's own: only a term has
    // a repository in `term`.
    let own: BTreeSet<&str> = stood
        .iter()
        .filter(|version| version.stands && version.term == repository)
        .map(|version| version.name.as_str())
        .collect();
    let mut newest = 0;
    for (at, version) in stood.iter().enumerate() {
        let stood_over = version.kind == Kind::Term.as_str()
            && version.term.is_empty()
            && own.contains(version.name.as_str());
        let given = kinds.iter().any(|kind| kind.as_str() == version.kind);
        let of_context = Binding::read(&version.term).context().is_some();
        if stood_over || of_context || !given || !version.binds(repository, contexts) {
            continue;
        }
        let next = stood
            .get(at + 1)
            .filter(|next| next.name == version.name && next.term == version.term)
            .map(|next| next.came);
        let at = (version.name.clone(), version.version.clone());
        let moved = moved.get(&at).copied();
        let deprecated = deprecated.get(&at).map(|act| act.entry);
        let left = version
            .superseded
            .or(moved)
            .or(deprecated)
            .or(next)
            .unwrap_or(0);
        newest = newest.max(version.came).max(left);
    }
    Ok(newest)
}

/// Each version that waits on a person, with its claim: for
/// `Some(repository)`, those that bind that repository, a context named
/// in `contexts`, or the whole system; for `None`, every one. The oldest
/// first.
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
    /// What a term binds; the whole system for the other kinds, whose
    /// versions say what they bind.
    pub binding: Binding,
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
    /// The claims it rests on, each `<name>@<version>`.
    pub source: Vec<String>,
    /// The claims a decision changes, each `<name>@<version>`.
    pub changes: Vec<String>,
    /// The files and commits it came from.
    pub origin: Vec<Origin>,
    /// The claims a narrative includes, each `<name>@<version>`.
    pub includes: Vec<String>,
    /// The notes a version of a narrative answers, with its answers.
    pub answers: Vec<crate::claim::Answer>,
    /// The images a version of a narrative names, each the SHA-256 of its
    /// bytes, in the order of its body.
    pub images: Vec<String>,
    /// The globs of a context version.
    pub paths: Vec<String>,
    /// The testing tier that a context's version gives.
    pub testing_tier: Option<crate::tier::TestingTier>,
    /// The planning tier that a context's version gives.
    pub planning_tier: Option<crate::tier::PlanningTier>,
    /// The view of an outline.
    pub view: Option<String>,
    /// The narratives an outline holds, each `<name>@<version>`, in order.
    pub narratives: Vec<String>,
    /// The version of another claim that forced it, `<name>@<version>`.
    pub cause: Option<String>,
    /// The accepted version of each other claim that it supersedes, with
    /// its reason, in the order that it names them.
    pub supersedes: Vec<crate::claim::Supersession>,
    /// The intent versions it came from, each `<name>@<version>`, in
    /// order.
    pub intents: Vec<String>,
    /// How the two contexts of a relationship relate.
    pub relationship: Option<Relationship>,
    /// The correlation id of the entry that proposed it, where it names
    /// one.
    pub correlation: Option<String>,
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
    /// The act that took it out of force with nothing in its place, where
    /// a person deprecated it.
    pub deprecated: Option<Deprecation>,
}

/// A person's act that deprecates a version, as `boom show` gives it
/// (boom-supersede-retires-an-accepted-claim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deprecation {
    /// The person.
    pub by: String,
    /// The entry of the act.
    pub entry: u64,
    /// When the person made it, in Unix seconds.
    pub at: u64,
    /// Why, one line.
    pub reason: String,
}

/// Each version that a person deprecated, by its claim's name and the
/// version, with the act that did. The row of the version keeps its accept,
/// so the act is read from the log's signed acts.
pub fn deprecations(db: &dyn Db) -> Result<BTreeMap<(String, String), Deprecation>, Failure> {
    let mut found = BTreeMap::new();
    for row in db.rows(
        "SELECT seq, signed FROM acts WHERE act = 'deprecated' AND counted = 1 ORDER BY seq",
        &[],
    )? {
        let number: u64 = row.get(0)?;
        let signed: String = row.get(1)?;
        let parsed = Entry::parse(&signed).map_err(Failure::NotRun)?;
        if let (Actor::Person(by), entry::Act::Deprecated { versions, reason }) =
            (parsed.actor, parsed.act)
        {
            let act = Deprecation {
                by,
                entry: number,
                at: parsed.at,
                reason,
            };
            for named in versions {
                found.insert((named.name, named.version), act.clone());
            }
        }
    }
    Ok(found)
}

/// A version, accepted or waiting, that names a claim: what a person reads
/// of a claim before they take it out of force.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedBy {
    /// How it names the claim: an edge of `edges`, `binds` for a version
    /// that binds the context, or `amends` for a version of the claim itself
    /// that waits.
    pub how: String,
    /// The kind of its claim.
    pub kind: String,
    /// Its claim.
    pub name: String,
    /// The version.
    pub version: String,
    /// Its status.
    pub status: String,
}

impl NamedBy {
    /// What it does to the claim, in words.
    pub fn does(&self) -> &str {
        match self.how.as_str() {
            "source" => "names it as its source",
            "changes" => "changes it",
            "includes" => "includes it",
            "narratives" => "holds it",
            "cause" => "names it as its cause",
            "supersedes" => "supersedes it",
            "relates" => "relates it to another context",
            "crosses" => "names it as a term that crosses",
            "binds" => "binds it",
            "amends" => "amends it",
            other => other,
        }
    }

    /// It in one line: its kind, `<name>@<version>`, its status and what it
    /// does.
    pub fn words(&self) -> String {
        format!(
            "{} {}@{}, {}, {}",
            self.kind,
            self.name,
            self.version,
            self.status,
            self.does()
        )
    }
}

/// Each version, accepted or waiting, that names a version of the claim
/// that `name@version` is of, in the order of the claims' names, then their
/// versions.
pub fn named_by(db: &dyn Db, name: &str, version: &str) -> Result<Vec<NamedBy>, Failure> {
    db.rows(
        "SELECT DISTINCT e.edge AS how, c.kind AS kind, v.name AS name, v.version AS version, \
           v.status AS status \
         FROM versions o JOIN versions t ON t.name = o.name AND t.term = o.term \
         JOIN edges e ON e.target_name = t.name AND e.target_version = t.version \
         JOIN versions v ON v.name = e.name AND v.version = e.version \
         JOIN claims c ON c.name = v.name AND c.term = v.term \
         WHERE o.name = ? AND o.version = ? AND v.status IN ('accepted', 'proposed') \
         UNION ALL \
         SELECT 'binds', c.kind, v.name, v.version, v.status \
         FROM versions o JOIN claims k ON k.name = o.name AND k.term = o.term \
         JOIN bindings b ON b.context = k.name \
         JOIN versions v ON v.name = b.name AND v.version = b.version \
         JOIN claims c ON c.name = v.name AND c.term = v.term \
         WHERE o.name = ? AND o.version = ? AND k.kind = 'context' \
         AND v.status IN ('accepted', 'proposed') \
         UNION ALL \
         SELECT 'amends', c.kind, v.name, v.version, v.status \
         FROM versions o JOIN versions v ON v.name = o.name AND v.term = o.term \
         JOIN claims c ON c.name = v.name AND c.term = v.term \
         WHERE o.name = ? AND o.version = ? AND v.status = 'proposed' \
         ORDER BY name, version, how",
        &binds![name, version, name, version, name, version],
    )?
    .into_iter()
    .map(|row| {
        Ok(NamedBy {
            how: row.get(0)?,
            kind: row.get(1)?,
            name: row.get(2)?,
            version: row.get(3)?,
            status: row.get(4)?,
        })
    })
    .collect()
}

/// The claims named `name`: none, one, or for a word with several terms
/// one for each: that of the whole system, then of each repository, then
/// of each context, each in the order of their names.
pub fn claim_views(db: &dyn Db, name: &str) -> Result<Vec<ClaimView>, Failure> {
    let found = db.rows(
        "SELECT term, kind, standing FROM claims WHERE name = ?",
        &binds![name],
    )?;
    let mut views = Vec::with_capacity(found.len());
    for row in found {
        let term: String = row.get(0)?;
        views.push(ClaimView {
            name: name.to_owned(),
            versions: version_views(db, name, &term)?,
            binding: Binding::read(&term),
            kind: row.get(1)?,
            standing: row.get(2)?,
        });
    }
    views.sort_by(|one, other| one.binding.cmp(&other.binding));
    Ok(views)
}

fn version_views(db: &dyn Db, name: &str, term: &str) -> Result<Vec<VersionView>, Failure> {
    let rows = db.rows(
        "SELECT version, base, statement, scenarios, body, proposer, proposed_in, status, \
         decided_by, decided_in, reason, repositories, contexts, proposal, correlation \
         FROM versions \
         WHERE name = ? AND term = ? ORDER BY proposed_in",
        &binds![name, term],
    )?;
    let mut versions = Vec::with_capacity(rows.len());
    let mut deprecated: Option<BTreeMap<(String, String), Deprecation>> = None;
    for row in rows {
        let version: String = row.get(0)?;
        let status: String = row.get(7)?;
        if status == judge::Status::Deprecated.as_str() && deprecated.is_none() {
            deprecated = Some(deprecations(db)?);
        }
        let act = deprecated
            .as_ref()
            .and_then(|acts| acts.get(&(name.to_owned(), version.clone())))
            .cloned();
        let scenarios: String = row.get(3)?;
        let proposer: String = row.get(5)?;
        let repositories: String = row.get(11)?;
        let contexts: String = row.get(12)?;
        let proposal: String = row.get(13)?;
        let proposal = from_json::<Proposal>(&proposal)?;
        let supersedes = proposal.supersessions().to_vec();
        versions.push(VersionView {
            version,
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
            testing_tier: proposal.testing_tier,
            planning_tier: proposal.planning_tier,
            view: proposal.view,
            narratives: proposal.narratives,
            cause: proposal.cause,
            supersedes,
            intents: proposal.intents,
            relationship: proposal.relationship,
            correlation: row.get(14)?,
            repositories: from_json(&repositories)?,
            contexts: from_json(&contexts)?,
            proposer: from_json(&proposer)?,
            proposed_in: row.get(6)?,
            status,
            decided_by: row.get(8)?,
            decided_in: row.get(9)?,
            reason: row.get(10)?,
            deprecated: act,
        });
    }
    Ok(versions)
}

/// A version as the list of its correlation id gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correlated {
    /// Its claim's name.
    pub name: String,
    /// The version.
    pub version: String,
    /// Its claim's kind.
    pub kind: Kind,
    /// Its statement.
    pub statement: String,
    /// Its status.
    pub status: String,
    /// Who proposed it.
    pub proposer: Actor,
    /// The entry that proposed it.
    pub proposed_in: u64,
}

/// Each version of the correlation id `id`, of every status, in the order
/// proposed, read through the index of `versions`.
pub fn versions_of_correlation(db: &dyn Db, id: &str) -> Result<Vec<Correlated>, Failure> {
    db.rows(
        "SELECT versions.name, versions.version, claims.kind, versions.statement, \
         versions.status, versions.proposer, versions.proposed_in FROM versions \
         JOIN claims ON claims.name = versions.name AND claims.term = versions.term \
         WHERE versions.correlation = ? ORDER BY versions.proposed_in",
        &binds![id],
    )?
    .into_iter()
    .map(|row| {
        let kind: String = row.get(2)?;
        let proposer: String = row.get(5)?;
        Ok(Correlated {
            name: row.get(0)?,
            version: row.get(1)?,
            kind: serde_json::from_value(serde_json::Value::String(kind))
                .map_err(|error| Failure::not_run(format!("a view could not be read: {error}")))?,
            statement: row.get(3)?,
            status: row.get(4)?,
            proposer: from_json(&proposer)?,
            proposed_in: row.get(6)?,
        })
    })
    .collect()
}

/// The signed part of the entry numbered `seq`, where there is one.
pub fn signed_at(db: &dyn Db, seq: u64) -> Result<Option<String>, Failure> {
    Ok(row_at(db, seq)?.map(|row| row.signed))
}
