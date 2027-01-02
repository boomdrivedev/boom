//! The command line: its arguments, its answers as words or as one JSON
//! object, and its exit codes.
//!
//! An answer is printed as words on standard output, or, with `--json`,
//! as one JSON object naming its format on standard output with every
//! word on standard error. A command exits 0 for an answer, 2 for a
//! refusal and 3 where it could not run, and on 2 and 3 writes nothing.
//! No command reads its terminal.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser, Subcommand};
use serde_json::{json, Value};

use crate::act::{self, IntentMove, WrittenOfIntent};
use crate::claim::{Binding, History, Kind, Origin, Proposal};
use crate::db::{Db, Stopped};
use crate::elsewhere::Mark;
use crate::entry::{Act, Actor, Attach, Entry, Form, Imported, Named};
use crate::import::{self, Read, Record};
use crate::intent::{Intent, IntentState};
use crate::judge::{self, Proof, State, Verdict};
use crate::notes::{elaboration_json, selected_json, Shown};
use crate::relationship::{
    roles, Crossing, DownstreamRole, Parties, Pattern, Relationship, Side, UpstreamRole,
};
use crate::rules::Asked;
use crate::sign::{self, Key, Keys, Signer};
use crate::store::{self, Append, Location, Scope, Store, Written};
use crate::tier::{self, PlanningTier, TestingTier, Tier};
use crate::{batch, context, repository, settings, Failure};

/// What a command reads from its process: the folders a store's path
/// is resolved under, the working folder a repository is declared from,
/// and the clock an entry's time is read from.
#[derive(Debug, Clone, Default)]
pub struct Env {
    /// `XDG_DATA_HOME`, where it is set.
    pub xdg_data_home: Option<PathBuf>,
    /// `XDG_CONFIG_HOME`, where it is set: Boom's settings are under it.
    pub xdg_config_home: Option<PathBuf>,
    /// `XDG_STATE_HOME`, where it is set: the records of the sessions are
    /// under it.
    pub xdg_state_home: Option<PathBuf>,
    /// `HOME`, where it is set.
    pub home: Option<PathBuf>,
    /// The working folder, where it can be read.
    pub cwd: Option<PathBuf>,
    /// `BOOM_REPOSITORY`, the repository a launcher names for the
    /// session, where it is set.
    pub boom_repository: Option<String>,
    /// `BOOM_DRIVE`, the drive a launcher names for the session, where it
    /// is set (boom-takes-its-drive-from-drive-boom-drive-or-local).
    pub boom_drive: Option<String>,
    /// `BOOM_CORRELATION`, the correlation id that a launcher hands over
    /// for each version that the session proposes, as the process holds it
    /// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
    pub boom_correlation: Option<OsString>,
    /// What starts `boom host` for a write to a drive that a `host.toml`
    /// names: this program as its own process.
    pub start_host: store::Starter,
    /// How long a command waits for a store that another process holds.
    pub store_wait: store::Wait,
    /// How long a person's act waits for `boom host` to push what it is
    /// on.
    pub push_wait: store::PushWait,
    /// How long a command waits for the first pull of the Boom of a drive
    /// that this computer joined.
    pub arrival_wait: store::ArrivalWait,
    /// The versions of boom's store that a command opens it speaking.
    pub store_speaks: store::Speaks,
    /// The clock.
    pub clock: Clock,
    /// How long `boom wait` sleeps between two reads of the store.
    pub wait_poll: std::time::Duration,
    /// Who this boom is, as its `hello` names it: the version of its
    /// package, its tree and its build.
    pub identity: crate::host::Identity,
}

/// The clock an entry's `at` is read from.
#[derive(Debug, Clone, Copy, Default)]
pub enum Clock {
    /// The system's, in Unix seconds.
    #[default]
    System,
    /// A time a test names, in Unix seconds.
    Fixed(u64),
}

impl Clock {
    /// Now, in Unix seconds.
    pub fn now(self) -> u64 {
        match self {
            Clock::System => std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_secs())
                .unwrap_or(0),
            Clock::Fixed(at) => at,
        }
    }
}

/// The variable that gives the correlation id of each version that a
/// command proposes.
const CORRELATION: &str = "BOOM_CORRELATION";

impl Env {
    /// The correlation id of each version that a command proposes: what
    /// `BOOM_CORRELATION` holds; none where it is unset or empty. Text that
    /// is no Unicode or too long is refused and never dropped, since a
    /// version keeps for good the id that it was proposed with.
    fn correlation(&self) -> Result<Option<String>, Failure> {
        let Some(given) = self
            .boom_correlation
            .as_ref()
            .filter(|given| !given.is_empty())
        else {
            return Ok(None);
        };
        let id = given.to_str().ok_or_else(|| {
            Failure::refused(format!(
                "{CORRELATION} is no Unicode text: a correlation id has 1 to {} characters",
                judge::LONGEST_CORRELATION
            ))
        })?;
        judge::check_correlation(id)
            .map_err(|why| Failure::refused(format!("{CORRELATION}: {why}")))?;
        Ok(Some(id.to_owned()))
    }

    /// The process's own.
    pub fn from_process() -> Self {
        let var = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
        Env {
            xdg_data_home: var("XDG_DATA_HOME").map(PathBuf::from),
            xdg_config_home: var("XDG_CONFIG_HOME").map(PathBuf::from),
            xdg_state_home: var("XDG_STATE_HOME").map(PathBuf::from),
            home: var("HOME").map(PathBuf::from),
            cwd: std::env::current_dir().ok(),
            boom_repository: var(repository::LAUNCHER).and_then(|value| value.into_string().ok()),
            boom_drive: var("BOOM_DRIVE").and_then(|value| value.into_string().ok()),
            boom_correlation: var(CORRELATION),
            start_host: store::Starter::default(),
            store_wait: store::Wait::default(),
            push_wait: store::PushWait::default(),
            arrival_wait: store::ArrivalWait::default(),
            store_speaks: store::Speaks::default(),
            clock: Clock::System,
            wait_poll: WAIT_POLL,
            identity: crate::host::Identity::own(),
        }
    }
}

/// How long `boom wait` sleeps between two reads of the store, where no
/// test sets it.
pub const WAIT_POLL: std::time::Duration = std::time::Duration::from_secs(2);

/// What a command did: its exit code and what it printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// 0 for an answer, 2 for a refusal, 3 for not run.
    pub code: u8,
    /// Standard output.
    pub stdout: String,
    /// Standard error.
    pub stderr: String,
    /// Standard output as bytes, in place of `stdout`: an artifact whose
    /// bytes are not text, which `boom show --artifact` writes as they
    /// are.
    pub bytes: Option<Vec<u8>>,
}

#[derive(Parser, Debug)]
#[command(
    name = "boom",
    version = crate::version::line(),
    about = "boom keeps a store's claims in a log on the machine"
)]
struct Cli {
    /// The folder of boom's stores: by default `boom/` under
    /// `$XDG_DATA_HOME`, or under `~/.local/share`. A drive's store is
    /// `stores/boom_<drive>/` of it.
    #[arg(long, global = true, value_name = "FOLDER")]
    store: Option<PathBuf>,
    /// The drive whose store a command uses: by default `BOOM_DRIVE`, else
    /// `local`.
    #[arg(long, global = true, value_name = "ID")]
    drive: Option<String>,
    /// Answer as one JSON object on standard output, every word on
    /// standard error.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
#[allow(
    clippy::large_enum_variant,
    reason = "a process parses one command one time, so the size of the largest does not matter"
)]
enum Command {
    /// Make a store, its first entry registering its first owner with
    /// their security key, signed by it.
    Init {
        /// The first owner's name.
        #[arg(long)]
        person: String,
        /// The first owner's security key; its public half is `<key>.pub`.
        #[arg(long)]
        key: PathBuf,
    },
    /// Register a person with their security key, signed by an owner.
    Register {
        /// The person's name.
        person: String,
        /// The person's public key file.
        public_key_file: PathBuf,
        /// Register them as an owner.
        #[arg(long)]
        owner: bool,
        /// The registering owner's security key; by default the key of Boom's settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Add a key to a person or remove one, as an owner, signed with
    /// their security key, or show the persons' keys.
    Key {
        #[command(subcommand)]
        what: KeyCommand,
    },
    /// Propose a version of a claim: an agent's, naming its provenance,
    /// or a person's, signed with their key.
    Propose {
        /// The claim's kind.
        kind: Kind,
        /// The claim's name, kebab case.
        name: String,
        /// The claim in one line.
        statement: String,
        /// The version this one amends.
        #[arg(long, value_name = "VERSION")]
        amends: Option<String>,
        /// A file whose text is the version's body.
        #[arg(long, value_name = "FILE")]
        body: Option<PathBuf>,
        /// The agent's session or run.
        #[arg(long, value_name = "TEXT", conflicts_with = "key")]
        provenance: Option<String>,
        /// A person's security key, to propose as that person.
        #[arg(long)]
        key: Option<PathBuf>,
        /// A repository the version binds; any number of times. Naming
        /// no repository and no context, an amendment binds what its base
        /// binds, and a first version the repository of the session, else
        /// the whole system.
        #[arg(long = "repository", value_name = "NAME", conflicts_with = "system")]
        repositories: Vec<String>,
        /// A context the version binds, `<name>` or `<name>@<version>` of a
        /// context of the store; any number of times. A name stores the
        /// accepted version of the context, or its newest where none is
        /// accepted. A term binds one: the context that defines it. Words
        /// that several contexts share bind a context drawn for them. With
        /// `--amends`, an accepted term of a repository or of the whole
        /// system moves to the context.
        #[arg(long = "context", value_name = "CONTEXT", conflicts_with = "system")]
        contexts: Vec<String>,
        /// Bind the version to the whole system, every repository.
        #[arg(long)]
        system: bool,
        /// An old word that a term replaces; any number of times. Only a
        /// term replaces words.
        #[arg(long = "replaces", value_name = "WORD")]
        replaces: Vec<String>,
        /// A claim this version rests on, `<name>` or `<name>@<version>`
        /// of a claim of the store; any number of times. A name stores
        /// its accepted version, or its newest where none is accepted.
        #[arg(long = "source", value_name = "CLAIM")]
        source: Vec<String>,
        /// For a decision, a claim it changes, `<name>` or
        /// `<name>@<version>` of a claim of the store; any number of
        /// times.
        #[arg(long = "changes", value_name = "CLAIM")]
        changes: Vec<String>,
        /// Where this version came from: a file, which boom keeps by the
        /// fingerprint of its bytes, a file in a commit,
        /// `git:<repository>@<commit>:<path>`, or the elaboration that made
        /// it, `elaboration:<repository>/<name>`, one at most; any number of
        /// times.
        #[arg(long = "origin", value_name = "ORIGIN")]
        origin: Vec<String>,
        /// For a context, a glob it owns, `<repository>:<pattern>`, the
        /// pattern relative to the root of the repository; any number of
        /// times. Only a context owns globs.
        #[arg(long = "path", value_name = "GLOB")]
        paths: Vec<String>,
        /// For a context, its testing tier, which decides what each gate
        /// asks, from the lightest to the strictest. It never comes from
        /// the planning tier. A version that names none gives none, also
        /// where the version it amends gave one, and the policy file's
        /// tier then counts for its paths. Only a context gives a tier.
        #[arg(long, value_name = "TIER")]
        testing_tier: Option<TestingTier>,
        /// For a context, its planning tier, from the lightest to the
        /// strictest: no plan before a build, a plan that no person has to
        /// read, or a plan that a person reads first. It never comes from
        /// the testing tier. A version that names none gives none, also
        /// where the version it amends gave one, and the policy file's
        /// tier then counts for its paths. Only a context gives a tier.
        #[arg(long, value_name = "TIER")]
        planning_tier: Option<PlanningTier>,
        /// For a narrative, a claim it includes, `<name>` or
        /// `<name>@<version>` of a claim of the store; any number of times.
        /// A name stores its accepted version, or its newest where none is
        /// accepted.
        #[arg(long = "includes", value_name = "CLAIM")]
        includes: Vec<String>,
        /// The answer of this version to an open note of its claim,
        /// `<note>=<words>`, in one line; any number of times. A new
        /// version of any claim answers each open note of its claim.
        #[arg(long = "answers", value_name = "NOTE=WORDS")]
        answers: Vec<String>,
        /// For an outline, the view it computes: `book`, the design book.
        /// Its `--body` is one TOML text that says its layout: the templates
        /// of headings, the template of the drive and of a repository, and
        /// the narratives under each heading.
        #[arg(long, value_name = "VIEW")]
        view: Option<String>,
        /// For an outline, a narrative it holds, `<name>` or
        /// `<name>@<version>` of a narrative of the store; any number of
        /// times, in the view's order. A name stores its accepted version,
        /// or its newest where none is accepted. The narratives that
        /// `[pages]` of `--body` lists come after these, and are not given
        /// here again.
        #[arg(long = "narrative", value_name = "NARRATIVE")]
        narratives: Vec<String>,
        /// The claim whose change forced this version, `<name>` or
        /// `<name>@<version>` of another claim of the store; one at most.
        /// A name stores its accepted version, or its newest where none is
        /// accepted. `boom accept --cause` takes each version that names
        /// it.
        #[arg(long, value_name = "CLAIM")]
        cause: Option<String>,
        /// An intent version that the version came from, `<name>` or
        /// `<name>@<version>` of an intent of the store; any number of
        /// times. A name stores the intent's words, or its newest version
        /// where none of its versions is accepted. With none given, a
        /// version that amends another serves the intents that the other
        /// serves, each at its newest version, but one that a person ended.
        #[arg(long = "intent", value_name = "INTENT")]
        intents: Vec<String>,
        /// The version serves no intent, whatever the version that it
        /// amends serves.
        #[arg(long, conflicts_with = "intents")]
        no_intent: bool,
        #[command(flatten)]
        relating: Relating,
        /// The accepted version of another claim that this version
        /// supersedes, and why, `<name>@<version>=<reason>`, the reason in
        /// one line; any number of times, each claim one time. An
        /// invariant, a decision or an assumption supersedes claims of
        /// these three kinds. One accept takes each of them out of force,
        /// or none.
        #[arg(long = "supersedes", value_name = "CLAIM=REASON")]
        supersedes: Vec<String>,
    },
    /// Write a person's note on one paragraph of a version of any claim,
    /// its statement as paragraph 0: an entry with the person's name and no
    /// signature. No key is asked.
    Note {
        /// The version, `<name>@<version>`.
        target: String,
        /// The paragraph's number, as `boom show <name>@<version>
        /// --paragraphs` gives it: 0 for the statement.
        #[arg(long, value_name = "N")]
        paragraph: u64,
        /// The note's words.
        words: String,
        /// The words of the paragraph that the note is about, as the
        /// paragraph writes them, which it holds one time.
        #[arg(long, value_name = "WORDS")]
        selected: Option<String>,
        /// The person who writes, named here since no key signs a note; by
        /// default the one person the store registers.
        #[arg(long, value_name = "NAME")]
        person: Option<String>,
        /// Refused: only a person writes a note.
        #[arg(long, hide = true, value_name = "TEXT")]
        provenance: Option<String>,
    },
    /// Send every note of the person not yet sent, on versions that no
    /// round waits on, in one entry with the person's name and no
    /// signature, which changes no claim. With no note to send, it appends
    /// nothing.
    Send {
        /// The person who sends, named here since no key signs a send; by
        /// default the one person the store registers.
        #[arg(long, value_name = "NAME")]
        person: Option<String>,
    },
    /// Give each send after a reader's position, the oldest first, each
    /// with the notes it sent, and the log's last settled entry, which the
    /// reader saves as its next position. A send that the cloud does not
    /// hold yet comes once it does. It writes nothing.
    Sends {
        /// The reader's position, the number of the last entry it read; 0
        /// by default, for every send.
        #[arg(long, value_name = "ENTRY", default_value_t = 0, value_parser = entry_number)]
        after: u64,
    },
    /// An intent of the drive, apart from the claims: propose a version of
    /// one, answer a version that waits with an accept, a reject or a
    /// split, or mark one done, reopen it or cancel it.
    Intent {
        #[command(subcommand)]
        what: IntentCommand,
    },
    /// List the intents of the drive, apart from the claims, in the order
    /// of their first versions, each with its state, its words, the
    /// version that waits and the claims that name it. It writes nothing.
    Intents {
        /// Keep only the intents in this state: proposed, in_progress,
        /// done, canceled, rejected or split; any number of times.
        #[arg(long, value_name = "STATE", value_parser = intent_state)]
        state: Vec<String>,
    },
    /// Append an entry of a type that another tool owns, `<tool>.<type>`,
    /// with its links and its content: an agent's, or a registered
    /// person's with no signature. Boom judges its form, its actor and its
    /// links, and nothing else.
    Append {
        /// The type, `<tool>.<type>`, two kebab names joined by a dot.
        act: String,
        /// The act hash of an entry it links; any number of times.
        #[arg(long = "link", value_name = "ACT_HASH")]
        links: Vec<String>,
        /// A file of one JSON object, the entry's content; `{}` where
        /// absent.
        #[arg(long, value_name = "FILE")]
        content: Option<PathBuf>,
        /// The agent's session or run.
        #[arg(long, value_name = "TEXT")]
        provenance: Option<String>,
        /// A person the store registers, named here since no key signs
        /// the entry.
        #[arg(long, value_name = "NAME")]
        person: Option<String>,
    },
    /// Lead boom's store of each drive that a command of this host asks
    /// of it, from the folder that --store names, and sync each store
    /// whose drive a host.toml names: boom's resident. It ends once no
    /// command has asked for ten minutes and no event waits to sync.
    Host {
        /// The computer's service manager started this boom host, and starts
        /// it again each time it ends. It takes the place of one that a
        /// command started, and does not end for being idle. It exits 75 to
        /// be started again, and 0 where a newer boom host is to run.
        #[arg(long)]
        managed: bool,
        /// The accounts folder, whose accounts' host.toml files name the
        /// drives that sync: by default `flume/accounts/` under
        /// `$XDG_CONFIG_HOME`, or under `~/.config`. A command that starts
        /// boom host names the one that it reads.
        #[arg(long, value_name = "FOLDER")]
        accounts: Option<PathBuf>,
    },
    /// Serve the page of a narrative on 127.0.0.1, where a person reads it
    /// with the claims it includes and writes a note on a paragraph, and
    /// open it in the browser; with no name, the design book.
    Page {
        /// The narrative, `<name>` for its newest version or
        /// `<name>@<version>`.
        target: Option<String>,
        /// The view of an outline, `<name>` of an outline of the store, in
        /// place of a narrative.
        #[arg(long, value_name = "OUTLINE", conflicts_with = "target")]
        view: Option<String>,
        /// The page of a correlation id, in place of a narrative: each
        /// version that carries it, and the acts on those that wait
        /// together.
        #[arg(long, value_name = "ID", conflicts_with_all = ["target", "view"])]
        correlation: Option<String>,
        /// The port; by default a free one.
        #[arg(long, value_name = "PORT", default_value_t = 0)]
        port: u16,
        /// Print the URL and open no browser.
        #[arg(long)]
        no_open: bool,
        /// Stop after this many minutes with no request.
        #[arg(
            long,
            value_name = "MINUTES",
            default_value_t = 60,
            value_parser = clap::value_parser!(u64).range(1..)
        )]
        idle: u64,
        /// Refused: the key that signs says who writes on the page.
        #[arg(long, hide = true, value_name = "NAME")]
        person: Option<String>,
        /// How many seconds the page waits for a key's touch before it
        /// lets the signature go: 120, unless a test gives fewer.
        #[arg(
            long,
            hide = true,
            value_name = "SECONDS",
            default_value_t = crate::sign::TOUCH_FOR.as_secs(),
            value_parser = clap::value_parser!(u64).range(1..)
        )]
        touch_for: u64,
    },
    /// Sign the bytes on standard input with a person's key through their
    /// ssh-keygen, and print one JSON object: the signature, or why the
    /// key did not sign. boom page runs it as a process of its own, which
    /// it ends with each program that it started once it lets the
    /// signature go.
    #[command(hide = true)]
    Sign {
        /// The private key file; its public half is beside it, `<key>.pub`.
        key: PathBuf,
        /// The program that gives the key's passphrase.
        #[arg(long, value_name = "PROGRAM")]
        askpass: Option<PathBuf>,
        /// The ssh-keygen that signs.
        #[arg(long, value_name = "PROGRAM", default_value = "ssh-keygen")]
        program: PathBuf,
        /// The namespace of the signature.
        #[arg(long, default_value = crate::sign::NAMESPACE)]
        namespace: String,
    },
    /// Accept one or more versions, as a person, in one entry that their
    /// security key signs one time: every version, or none. A narrative
    /// takes each proposed version it includes; `--cause` takes a cause
    /// and each version that names it; `--correlation` takes each version
    /// of an elaboration; `--waiting` lists what waits on a
    /// person, and with `--key` takes each of it.
    Accept {
        /// The versions, each `<name>@<version>`.
        #[arg(
            value_name = "TARGET",
            required_unless_present_any = ["cause", "correlation", "waiting"],
            conflicts_with = "waiting"
        )]
        targets: Vec<String>,
        /// A cause, `<name>@<version>`: accept it, where it is proposed,
        /// with each version whose edge `cause` names it; any number of
        /// times.
        #[arg(long, value_name = "CAUSE", conflicts_with = "waiting")]
        cause: Vec<String>,
        /// A correlation id: accept each proposed version that carries it,
        /// and what each narrative among them includes; any number of
        /// times.
        #[arg(long, value_name = "ID", conflicts_with = "waiting")]
        correlation: Vec<String>,
        /// List each batch that waits on a person; with `--key`, accept
        /// each batch that Boom does not refuse, in one entry.
        #[arg(long)]
        waiting: bool,
        /// The accepting person's security key; by default the key of Boom's settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Reject one or more versions, with one reason, as a person, in one
    /// entry that their security key signs one time: every version, or
    /// none. `--send-back` ends the round with the notes the reject leaves
    /// open, `--drop` ends it with none.
    Reject {
        /// The versions, each `<name>@<version>`.
        #[arg(value_name = "TARGET", required = true)]
        targets: Vec<String>,
        /// Why they are rejected; a send back that names a note, and a
        /// drop, may give none.
        #[arg(long)]
        reason: Option<String>,
        /// Send the versions back with each note of their claims that the
        /// reject leaves open, which the reject names, and with each waiting
        /// narrative that includes one of them.
        #[arg(long, conflicts_with = "drop")]
        send_back: bool,
        /// Drop the versions: the reject names no note.
        #[arg(long)]
        drop: bool,
        /// The rejecting person's security key; by default the key of Boom's settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Wait until the person's round on a version, or on each version of
    /// one origin or of one correlation id, ends, and give each act that ended it with each note
    /// that a send back names. Exit 0 on an accept, 3 on a send back, 4 on
    /// a drop, a reject or a withdrawal, and 5 where --timeout ends first.
    /// It writes nothing.
    Wait {
        /// The version, `<name>@<version>`; where a newer draft supersedes
        /// it, the newest draft of its line.
        #[arg(value_name = "TARGET")]
        target: Option<String>,
        /// The origin whose versions it waits on, in place of a version:
        /// `elaboration:<repository>/<name>` or
        /// `git:<repository>@<commit>:<path>`.
        #[arg(long, value_name = "ORIGIN")]
        origin: Option<String>,
        /// The correlation id whose versions it waits on, in place of a
        /// version.
        #[arg(long, value_name = "ID")]
        correlation: Option<String>,
        /// How long it waits: a whole number with `s`, `m` or `h`, as
        /// `30s`, `9m` or `1h`; by default until the round ends.
        #[arg(long, value_name = "TIME")]
        timeout: Option<String>,
    },
    /// Give each act after a reader's position that closed a version of an
    /// origin or of a correlation id, the oldest first, as `boom wait` gives
    /// an act, with its notes whole; then the versions of it that wait now, and the
    /// log's last settled entry, which the reader saves as its next
    /// position. An act that the cloud does not hold yet comes once it does.
    /// It writes nothing and waits for nothing.
    Acts {
        /// The origin: `elaboration:<repository>/<name>` or
        /// `git:<repository>@<commit>:<path>`.
        #[arg(long, value_name = "ORIGIN")]
        origin: Option<String>,
        /// The correlation id, in place of an origin.
        #[arg(long, value_name = "ID")]
        correlation: Option<String>,
        /// The reader's position, the number of the last entry it read; 0
        /// by default, for every act.
        #[arg(long, value_name = "ENTRY", default_value_t = 0, value_parser = entry_number)]
        after: u64,
    },
    /// Walk the links from an entry: each entry it reaches back through
    /// its links, and each entry whose links reach it, forward.
    Lineage {
        /// An act hash of 12 characters or more, `<repository>:<name>` for
        /// the newest version of a change record, or
        /// `<repository>:<name>@<version>`.
        target: String,
    },
    /// Approve a plan, signed by the person's key: the plan by the SHA-256
    /// of its document, which boom keeps nothing of, the accepted claims it
    /// covers, each entry it took in that the log holds, and its outputs.
    Approve {
        /// The plan's document.
        plan: PathBuf,
        /// The act hash of an entry the plan took in, such as the end of
        /// an elaboration; any number of times.
        #[arg(long = "link", value_name = "ACT_HASH")]
        links: Vec<String>,
        /// An output, `git:<repository>@<commit>:<path>`; any number of
        /// times.
        #[arg(long = "output", value_name = "REFERENCE")]
        outputs: Vec<String>,
        /// A claim it covers, `<name>` for its accepted version or
        /// `<name>@<version>`; any number of times.
        #[arg(long = "covers", value_name = "CLAIM")]
        covers: Vec<String>,
        /// The approving person's security key; by default the key of Boom's settings.
        #[arg(long)]
        key: Option<PathBuf>,
        /// Refused: only a person approves a plan.
        #[arg(long, hide = true, value_name = "TEXT")]
        provenance: Option<String>,
    },
    /// Withdraw one or more proposed versions, as their author, with one
    /// reason and no signature, in one entry: every version, or none. An
    /// agent withdraws the versions an agent proposed, a person those
    /// the person proposed.
    Withdraw {
        /// The versions, each `<name>@<version>`.
        #[arg(value_name = "TARGET", required = true)]
        targets: Vec<String>,
        /// Why they are withdrawn.
        #[arg(long)]
        reason: Option<String>,
        /// The withdrawing agent's session or run.
        #[arg(long, value_name = "TEXT", conflicts_with = "person")]
        provenance: Option<String>,
        /// The withdrawing person, who proposed each version, named here
        /// since no key signs a withdrawal.
        #[arg(long, value_name = "NAME")]
        person: Option<String>,
        /// Refused: a withdrawal carries no signature.
        #[arg(long, hide = true)]
        key: Option<PathBuf>,
    },
    /// Take one or more accepted versions of claims of any kind out of
    /// force, with one reason and nothing in their place, as a person, in
    /// one entry that their security key signs one time: every version, or
    /// none. Each is `deprecated` from then on, and its claim has no
    /// accepted version and binds nothing. Before the key signs, boom gives
    /// each claim, the reason and each version that still names it. A
    /// context goes only with each relationship and each term that names
    /// it. No agent deprecates a claim.
    Deprecate {
        /// The accepted versions, each `<name>@<version>`.
        #[arg(value_name = "TARGET", required = true)]
        targets: Vec<String>,
        /// Why they leave force, in one line.
        #[arg(long, value_name = "TEXT")]
        reason: Option<String>,
        /// The person's security key; by default the key of Boom's settings.
        #[arg(long)]
        key: Option<PathBuf>,
        /// Refused: only a person deprecates a claim.
        #[arg(long, hide = true, value_name = "TEXT")]
        provenance: Option<String>,
    },
    /// Propose a version that supersedes the accepted version of a claim:
    /// an agent's, naming its provenance, or a person's, signed with their
    /// key. The version is a first version of a new claim, or a version of
    /// an accepted claim of the same kind that copies its words. The claim
    /// stays accepted until a person accepts the version.
    Supersede {
        /// The claim it supersedes, by its name.
        name: String,
        /// The claim whose version supersedes it: a name that no accepted
        /// claim has, or an accepted claim of the same kind.
        new_name: String,
        /// The version's statement, in one line. A new claim gives it; for
        /// an accepted claim, it replaces the statement that the version
        /// copies.
        statement: Option<String>,
        /// The kind of a new claim; by default the kind of the claim it
        /// supersedes.
        #[arg(long)]
        kind: Option<Kind>,
        /// A file whose text is the version's body; for an accepted claim,
        /// it replaces the body that the version copies.
        #[arg(long, value_name = "FILE")]
        body: Option<PathBuf>,
        /// Why it supersedes the claim, in one line. Each supersession
        /// gives its reason.
        #[arg(long, value_name = "TEXT")]
        reason: Option<String>,
        /// The answer of the version to an open note of `<new-name>`,
        /// `<note>=<words>`, in one line; any number of times. A version
        /// of an accepted claim answers each open note of that claim.
        #[arg(long = "answers", value_name = "NOTE=WORDS")]
        answers: Vec<String>,
        /// An intent version that the version came from, `<name>` or
        /// `<name>@<version>` of an intent of the store; any number of
        /// times. A name stores the intent's words, or its newest version
        /// where none of its versions is accepted. With none given, a
        /// version that amends another serves the intents that the other
        /// serves, each at its newest version, but one that a person ended.
        #[arg(long = "intent", value_name = "INTENT")]
        intents: Vec<String>,
        /// The version serves no intent, whatever the version that it
        /// amends serves.
        #[arg(long, conflicts_with = "intents")]
        no_intent: bool,
        /// The agent's session or run.
        #[arg(long, value_name = "TEXT", conflicts_with = "key")]
        provenance: Option<String>,
        /// A person's security key, to propose as that person.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Show a claim and its versions, or one version, `<name>@<version>`,
    /// or write the bytes of an artifact a version came from.
    Show {
        /// The claim's name, `<name>@<version>`, or the number of an
        /// entry of the log, for the version that the entry names.
        target: Option<String>,
        /// For a word with a term in several repositories, the term of
        /// this repository.
        #[arg(long, value_name = "NAME")]
        repository: Option<String>,
        /// Write the bytes of the artifact boom keeps under this
        /// fingerprint, which an `--origin` named, in place of a target.
        #[arg(long, value_name = "FINGERPRINT")]
        artifact: Option<String>,
        /// Give each paragraph of the version `<name>@<version>`, the
        /// statement first as paragraph 0, one line each: its number, its
        /// kind and its words, the numbers that `boom note --paragraph`
        /// takes.
        #[arg(long)]
        paragraphs: bool,
    },
    /// Show the log's entries in order, each with whether it counts.
    Log,
    /// Say whether this computer takes an entry for the drive: whether the
    /// drive's rules are signed in another place, as the file
    /// `signed-elsewhere/<drive>` in the folder of boom's stores says, and
    /// whether the computer holds a store of the drive. It opens no store.
    Status,
    /// Check each entry of the log against its leaf in the store's hash
    /// tree, and the tree's head that each signed act names, replay the
    /// whole log, and build the views again from it, naming each view
    /// that differed.
    Verify,
    /// Give every claim that stands for a repository, as the person
    /// accepted it: words an agent's harness can put in its context as
    /// they are.
    Query {
        /// The repository; by default the repository of the session:
        /// the one `BOOM_REPOSITORY` names, else the registered one whose
        /// remote matches the working folder's git remote.
        #[arg(long, value_name = "NAME")]
        repository: Option<String>,
        /// Answer nothing, and exit 0, where boom finds no repository of
        /// the session or its delivery at session start is off, as a
        /// harness's hook in every session asks.
        #[arg(long, conflicts_with = "repository")]
        if_declared: bool,
        /// A file, `<repository>:<path>`, for the claims that bind it: the
        /// whole system's, its repository's, and those of each context
        /// whose accepted globs match it; any number of times, each of one
        /// repository.
        #[arg(long = "path", value_name = "PATH")]
        paths: Vec<String>,
        /// An elaboration, `<repository>/<name>`, for the open notes on
        /// the versions that came from it, in place of the claims.
        #[arg(long, value_name = "ELABORATION")]
        elaboration: Option<String>,
        /// A correlation id, for each version that carries it and is not
        /// withdrawn, with the open notes on them, in place of the claims.
        #[arg(long, value_name = "ID")]
        correlation: Option<String>,
        /// With --correlation: the number of an entry, for the versions
        /// that a later entry proposed.
        #[arg(long, value_name = "ENTRY", value_parser = entry_number)]
        after: Option<u64>,
    },
    /// Print each accepted rule that binds a repository, one line each
    /// with its name and what it says, for an agent to start with: the
    /// whole system's, the repository's, then those of each of its
    /// contexts, and the decisions and the assumptions by name. It cuts
    /// nothing. One JSON object on standard input asks for less:
    /// `{"entry": {"of": "repository", "kinds": ["invariant"]}}` for those
    /// kinds alone, or `{"entry": {"of": "work", "kinds": ["invariant"]},
    /// "rules": ["<name>@<version>"]}` for each rule named, whole.
    Rules {
        /// The repository; by default the repository of the session:
        /// the one `BOOM_REPOSITORY` names, else the registered one whose
        /// remote matches the working folder's git remote.
        #[arg(long, value_name = "NAME")]
        repository: Option<String>,
    },
    /// Print what an agent reads before it writes a page of the design
    /// book: the headings of the whole system, or of a repository, with
    /// their descriptions, the accepted pages under each, the sections that
    /// no page covers, and the instructions.
    Outline {
        /// The repository; the whole system where none is named.
        #[arg(long, value_name = "NAME")]
        repository: Option<String>,
    },
    /// Find the claims that stand whose words hold every word searched,
    /// in a repository or every repository, the best matches first,
    /// with no index kept.
    Search {
        /// The words, each searched as written; `--` before a word that
        /// begins with `-`. With `--proposed`, none gives each version
        /// that waits.
        #[arg(required_unless_present = "proposed", value_name = "WORD")]
        words: Vec<String>,
        /// Search the versions that wait on a person, in place of the
        /// accepted ones, each with its author and its age.
        #[arg(long)]
        proposed: bool,
        /// The repository; by default the one the working folder's
        /// `.config/boom.toml` declares.
        #[arg(long, value_name = "NAME", conflicts_with = "all")]
        repository: Option<String>,
        /// Search every repository's claims.
        #[arg(long)]
        all: bool,
        /// How many of the best matches to give.
        #[arg(
            long,
            value_name = "N",
            default_value_t = 10,
            value_parser = clap::value_parser!(u64).range(1..)
        )]
        limit: u64,
    },
    /// Import a repository's decision records or rules once, proposing
    /// each in its file's own words with what its agent drafts.
    Import {
        #[command(subcommand)]
        what: ImportCommand,
    },
    /// Record a version of a change record, as an agent: no person
    /// accepts it.
    Record {
        #[command(subcommand)]
        what: RecordCommand,
    },
    /// Register a repository, change its settings, or show them: the
    /// settings an owner signs in the log.
    Repo {
        #[command(subcommand)]
        what: RepoCommand,
    },
    /// Check files, or the text an agent writes, against the accepted
    /// terms of their repositories.
    Terms {
        #[command(subcommand)]
        what: TermsCommand,
    },
    /// Serve boom's commands to an agent's program as tools, over the
    /// Model Context Protocol on standard input and output; none of them
    /// is a person's act.
    Mcp,
    /// Answer one event of Claude Code, read as JSON on standard input,
    /// with the JSON of Claude Code's hook output, or nothing: the claims
    /// that an agent's session gets, in layers.
    Hook {
        #[command(subcommand)]
        what: HookCommand,
    },
}

#[derive(Subcommand, Debug)]
enum HookCommand {
    /// Answer `SessionStart`: how to read the rules of the repository of
    /// the session, with `boom rules`, and again after a compaction. It
    /// gives no rule.
    SessionStart,
    /// Answer `PreToolUse` of `Write`, `Edit` or `MultiEdit`: stop a write
    /// that holds an old word, and stop the first edit of a file in a
    /// context to give the rules of the context.
    PreToolUse,
}

#[derive(Subcommand, Debug)]
enum TermsCommand {
    /// Name each old word of an accepted term in each file, with its line
    /// and the term that replaces it; exit 2 where one is found. It reads
    /// the store and writes nothing.
    Check {
        /// The files.
        #[arg(value_name = "FILE")]
        files: Vec<PathBuf>,
        /// The repository of every file; by default the repository of
        /// each file, as `boom query` finds the repository of a session
        /// from the folder of the file.
        #[arg(long, value_name = "NAME")]
        repository: Option<String>,
        /// Skip a file where boom finds no repository, and check nothing
        /// where there is no store, as a hook in every session asks.
        #[arg(long)]
        if_declared: bool,
        /// Read one Claude Code `PreToolUse` event from standard input and
        /// check the text that `Write`, `Edit` or `MultiEdit` writes, in
        /// place of files; say nothing where no old word is found.
        #[arg(long, conflicts_with = "files")]
        hook: bool,
    },
}

/// On or off.
#[derive(clap::ValueEnum, Clone, Copy, Debug)]
enum OnOff {
    /// On.
    On,
    /// Off.
    Off,
}

#[derive(Subcommand, Debug)]
enum RecordCommand {
    /// Record a version of a change record, `<repository>:<name>`, as an
    /// agent: each file of its folder kept by its fingerprint, the
    /// approval of its plan, its unit and its bolt, and the claims it
    /// covers. No person accepts it.
    Change {
        /// The change record, `<repository>:<name>`.
        change: String,
        /// The act hash of the `approved` entry of its plan.
        #[arg(long, value_name = "ACT_HASH")]
        approval: Option<String>,
        /// The unit's name in the approved plan.
        #[arg(long, value_name = "NAME")]
        unit: Option<String>,
        /// The bolt's name in the approved plan.
        #[arg(long, value_name = "NAME")]
        bolt: Option<String>,
        /// A claim it covers, `<name>` for the version the approval
        /// covers or `<name>@<version>`; any number of times.
        #[arg(long = "covers", value_name = "CLAIM")]
        covers: Vec<String>,
        /// The version this one amends: the newest version.
        #[arg(long, value_name = "VERSION")]
        amends: Option<String>,
        /// The change's folder; by default `openspec/changes/<name>` of
        /// the working folder.
        #[arg(long, value_name = "PATH")]
        folder: Option<PathBuf>,
        /// The commit the folder came from,
        /// `git:<repository>@<commit>:<path>`, kept out of the version.
        #[arg(long, value_name = "REFERENCE")]
        origin: Option<String>,
        /// The agent's session or run.
        #[arg(long, value_name = "TEXT")]
        provenance: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
enum RepoCommand {
    /// Register a repository and its remote, as an owner, signed with
    /// their security key; a session there gets its context when it
    /// starts, unless `--session off`.
    Add {
        /// The repository's name, kebab case.
        name: String,
        /// Its remote, as git names it.
        #[arg(long, value_name = "URL")]
        remote: String,
        /// Whether a session in it gets its context when it starts.
        #[arg(long, value_enum, default_value = "on")]
        session: OnOff,
        /// The owner's security key, a private key file; by default the
        /// key of Boom's settings.
        #[arg(long, value_name = "KEY")]
        key: Option<PathBuf>,
    },
    /// Change a registered repository's remote or its delivery at session
    /// start, as an owner, signed with their security key.
    Set {
        /// The repository's name.
        name: String,
        /// Its new remote.
        #[arg(long, value_name = "URL")]
        remote: Option<String>,
        /// Whether a session in it gets its context when it starts.
        #[arg(long, value_enum)]
        session: Option<OnOff>,
        /// The owner's security key, a private key file; by default the
        /// key of Boom's settings.
        #[arg(long, value_name = "KEY")]
        key: Option<PathBuf>,
    },
    /// Show the repositories the store registers, or one.
    Show {
        /// The repository's name; every one where none is given.
        name: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
enum KeyCommand {
    /// Add a security key to a registered person, as an owner, signed
    /// with their security key.
    Add {
        /// The person's name.
        person: String,
        /// The public key file of the key added.
        public_key_file: PathBuf,
        /// The owner's security key, a private key file; by default the
        /// key of Boom's settings.
        #[arg(long, value_name = "KEY")]
        key: Option<PathBuf>,
    },
    /// Remove a key from a person who holds another, as an owner, signed
    /// with their security key.
    Remove {
        /// The person's name.
        person: String,
        /// The key removed: its public key file, or its fingerprint,
        /// `SHA256:<base64>`, as `boom key show` gives it.
        #[arg(value_name = "KEY")]
        removed: String,
        /// The owner's security key, a private key file; by default the
        /// key of Boom's settings.
        #[arg(long, value_name = "KEY")]
        key: Option<PathBuf>,
    },
    /// Show each person's keys, held and removed, or one person's.
    Show {
        /// The person's name; every person where none is given.
        person: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
enum IntentCommand {
    /// Propose a version of an intent: an agent's, naming its provenance,
    /// which waits on a person's answer, or a person's, signed with their
    /// key, which is their accept.
    Propose {
        /// The intent's name, kebab case, its own for life.
        name: String,
        /// The intent in one line.
        subject: String,
        /// The version this one amends: the intent's newest version.
        #[arg(long, value_name = "VERSION")]
        amends: Option<String>,
        /// A file whose text is the rest of the intent's words.
        #[arg(long, value_name = "FILE")]
        body: Option<PathBuf>,
        /// The agent's session or run.
        #[arg(long, value_name = "TEXT", conflicts_with = "key")]
        provenance: Option<String>,
        /// A person's security key, to propose as that person.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Accept a version of an intent that waits, as a person, signed with
    /// their key: the version is the intent's words, and a proposed intent
    /// is in progress.
    Accept {
        /// The intent, `<name>` for its version that waits, or
        /// `<name>@<version>`.
        target: String,
        /// The person's security key; by default the key of Boom's
        /// settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Reject a version of an intent that waits, as a person, signed with
    /// their key: an intent with no accepted version is rejected.
    Reject {
        /// The intent, `<name>` for its version that waits, or
        /// `<name>@<version>`.
        target: String,
        /// The person's security key; by default the key of Boom's
        /// settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Split the version that waits of a proposed intent into two
    /// intents, as a person, signed with their key: the intent reads
    /// split, and each of the two is proposed.
    Split {
        /// The intent, `<name>@<version>` of its version that waits, or
        /// `<name>`.
        target: String,
        /// An intent that the split makes, `<name>=<subject>`, read at its
        /// first `=`; two times.
        #[arg(long = "into", value_name = "NAME=SUBJECT")]
        into: Vec<String>,
        /// The person's security key; by default the key of Boom's
        /// settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Mark an intent in progress done, as a person, signed with their
    /// key, naming its words.
    Done {
        /// The intent, `<name>` for its words, or `<name>@<version>`.
        target: String,
        /// The person's security key; by default the key of Boom's
        /// settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Reopen a done intent, as a person, signed with their key, naming
    /// its words: it is in progress again.
    Reopen {
        /// The intent, `<name>` for its words, or `<name>@<version>`.
        target: String,
        /// The person's security key; by default the key of Boom's
        /// settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Cancel an intent in progress, as a person, signed with their key,
    /// naming its words.
    Cancel {
        /// The intent, `<name>` for its words, or `<name>@<version>`.
        target: String,
        /// The person's security key; by default the key of Boom's
        /// settings.
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Show one intent: its state, each of its versions, each act on it
    /// and the claims that name it. It writes nothing.
    Show {
        /// The intent's name.
        name: String,
    },
    /// Give each act on the intents after a reader's position, the oldest
    /// first, and the log's last settled entry, which the reader saves as
    /// its next position. An act that the cloud does not hold yet comes once
    /// it does. It writes nothing.
    Acts {
        /// The reader's position, the number of the last entry it read; 0
        /// by default, for every act.
        #[arg(long, value_name = "ENTRY", default_value_t = 0, value_parser = entry_number)]
        after: u64,
    },
}

/// An intent's state as `--state` names it: one of the six states.
fn intent_state(given: &str) -> Result<String, String> {
    crate::intent::IntentState::from_name(given)
        .map(|state| state.as_str().to_owned())
        .ok_or_else(|| {
            format!(
                "an intent's state is one of proposed, in_progress, done, canceled, rejected and split: {given} is not"
            )
        })
}

#[derive(Subcommand, Debug)]
enum ImportCommand {
    /// Import a folder of MADR decision records.
    Adr {
        /// The folder.
        dir: PathBuf,
        #[command(flatten)]
        options: ImportOptions,
    },
    /// Import a rules page, each rule a bullet `**[<id>]**`.
    Rules {
        /// The page.
        page: PathBuf,
        #[command(flatten)]
        options: ImportOptions,
    },
    /// Move a ledger that boom kept in one SQLite file whole into the
    /// drive's store: each entry in order, at its number, with its signed
    /// part, its signature and the blobs it names, after the entries of
    /// the file that the store already holds. The file stays as it was.
    Ledger {
        /// The ledger file, such as `~/.local/share/boom/boom.sqlite`.
        file: PathBuf,
    },
}

#[derive(clap::Args, Debug)]
struct ImportOptions {
    /// The repository the records are of, kebab case.
    #[arg(long, value_name = "NAME")]
    repository: Option<String>,
    /// The drafts file, `boom-import-drafts/2`: each rule's name, and any
    /// record's other name, by its source.
    #[arg(long, value_name = "FILE")]
    drafts: Option<PathBuf>,
    /// The agent's session or run.
    #[arg(long, value_name = "TEXT")]
    provenance: Option<String>,
    /// Read and answer, writing nothing.
    #[arg(long)]
    dry_run: bool,
}

/// The command line's own definition, clap's reading of its commands
/// and arguments, which `boom mcp`'s tools are read from
/// (boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign).
pub(crate) fn definition() -> clap::Command {
    Cli::command()
}

/// An answer: one JSON object naming its format, and its words.
struct Answer {
    json: Value,
    words: String,
}

/// `answer`, read from the tables of `conn`, with the event that stopped
/// them as `stopped` in its JSON, or null.
fn with_stopped(conn: &dyn Db, mut answer: Answer) -> Result<Answer, Failure> {
    answer.json["stopped"] = json!(conn.stopped()?);
    Ok(answer)
}

/// Runs boom with `args`, the arguments after the program's name,
/// signing with `keys` and reading `env`.
pub fn run<I, A>(args: I, keys: &dyn Keys, env: &Env) -> Outcome
where
    I: IntoIterator<Item = A>,
    A: Into<OsString>,
{
    let mut input = std::io::stdin();
    let typed = std::io::IsTerminal::is_terminal(&input);
    run_told(args, keys, env, &mut input, typed).0
}

/// Runs boom as [`run`] does, with `input` as its standard input, which
/// only `boom terms check --hook`, `boom hook` and `boom rules` read.
pub fn run_with_input<I, A>(
    args: I,
    keys: &dyn Keys,
    env: &Env,
    input: &mut dyn std::io::Read,
) -> Outcome
where
    I: IntoIterator<Item = A>,
    A: Into<OsString>,
{
    run_told(args, keys, env, input, false).0
}

/// Runs boom as [`run_with_input`] does, and gives beside its outcome the
/// event that stopped the tables that it answered from, where one did.
/// With `typed`, `input` is a person's terminal, which gives a command
/// nothing until the person types: `boom rules`, which also answers with
/// no input, does not read it.
pub(crate) fn run_told<I, A>(
    args: I,
    keys: &dyn Keys,
    env: &Env,
    input: &mut dyn std::io::Read,
    typed: bool,
) -> (Outcome, Option<Stopped>)
where
    I: IntoIterator<Item = A>,
    A: Into<OsString>,
{
    // What the store says on the command's standard error, as where it
    // starts no boom host, comes before the answer's own words.
    store::saying();
    let mut outcome = run_given(args, keys, env, input, typed);
    outcome.stderr.insert_str(0, &store::said());
    (outcome, store::stale())
}

/// Runs boom as [`run_with_input`] does, with no words of the store's
/// before its answer's.
fn run_given<I, A>(
    args: I,
    keys: &dyn Keys,
    env: &Env,
    input: &mut dyn std::io::Read,
    typed: bool,
) -> Outcome
where
    I: IntoIterator<Item = A>,
    A: Into<OsString>,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let json = args.iter().any(|arg| arg == "--json");
    let argv = std::iter::once(OsString::from("boom")).chain(args);
    let cli = match Cli::try_parse_from(argv) {
        Ok(cli) => cli,
        Err(error) => {
            use clap::error::ErrorKind;
            let text = error.render().to_string();
            return match error.kind() {
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => Outcome {
                    bytes: None,
                    code: 0,
                    stdout: text,
                    stderr: String::new(),
                },
                ErrorKind::ArgumentConflict
                    if text.contains("--send-back") && text.contains("--drop") =>
                {
                    failed(
                        json,
                        Failure::Refused(format!(
                            "a reject drops or sends back, not both: {}",
                            text.trim_end()
                        )),
                    )
                }
                _ => failed(json, Failure::Refused(text.trim_end().to_owned())),
            };
        }
    };
    if let Command::Mcp = cli.command {
        // Each tool runs on the drive boom mcp was started with.
        let mut served = env.clone();
        if let Some(drive) = cli.drive.as_deref() {
            served.boom_drive = Some(drive.to_owned());
        }
        return mcp(cli.json, cli.store.as_deref(), &served);
    }
    if let Command::Host { managed, accounts } = &cli.command {
        if cli.json {
            return failed(
                false,
                Failure::refused("boom host takes no --json: it serves until it ends"),
            );
        }
        if cli.drive.is_some() {
            return failed(
                false,
                Failure::refused(
                    "boom host takes no --drive: it leads the store of each drive that a command asks of it",
                ),
            );
        }
        let served = store::resolve(cli.store.as_deref(), None, env).and_then(|location| {
            let accounts = accounts
                .as_deref()
                .or(location.accounts.as_deref())
                .map(|accounts| crate::host::Accounts::at(accounts, &location.folder));
            if *managed {
                return crate::managed::run(
                    &location.folder,
                    accounts,
                    crate::host::Waits::default(),
                    crate::managed::Wait::default(),
                    &crate::host::Resident::own(),
                )
                .map(crate::managed::Ended::code);
            }
            crate::host::run(&location.folder, accounts).map(|()| 0)
        });
        return match served {
            Ok(code) => Outcome {
                bytes: None,
                code,
                stdout: String::new(),
                stderr: String::new(),
            },
            Err(failure) => failed(false, failure),
        };
    }
    if let Command::Sign {
        key,
        askpass,
        program,
        namespace,
    } = &cli.command
    {
        let mut act = Vec::new();
        if let Err(error) = input.read_to_end(&mut act) {
            return failed(
                false,
                Failure::not_run(format!("boom sign could not read the act: {error}")),
            );
        }
        let key = crate::sign::Key {
            path: key.clone(),
            askpass: askpass.clone(),
        };
        let answer = crate::sign::sign_apart(program.clone(), &key, namespace, &act);
        return Outcome {
            bytes: None,
            code: 0,
            stdout: serde_json::to_string(&answer).unwrap_or_default(),
            stderr: String::new(),
        };
    }
    if let Command::Page {
        target,
        view,
        correlation,
        port,
        no_open,
        idle,
        person,
        touch_for,
    } = &cli.command
    {
        if cli.json {
            return failed(
                false,
                Failure::refused("boom page takes no --json: it serves a page until it stops"),
            );
        }
        if person.is_some() {
            return failed(
                false,
                Failure::refused(
                    "the key of Boom's settings says who writes on the page: boom page takes no --person",
                ),
            );
        }
        let path = store::resolve(cli.store.as_deref(), cli.drive.as_deref(), env);
        let options = crate::page::Options {
            target: target.clone(),
            view: view.clone(),
            correlation: correlation.clone(),
            port: *port,
            open: !*no_open,
            idle: *idle,
            touch_for: std::time::Duration::from_secs(*touch_for),
        };
        return match path.and_then(|path| crate::page::serve(&path, &options, env)) {
            Ok(()) => Outcome {
                bytes: None,
                code: 0,
                stdout: String::new(),
                stderr: String::new(),
            },
            Err(failure) => failed(false, failure),
        };
    }
    if let Command::Hook { what } = &cli.command {
        let path = store::resolve(cli.store.as_deref(), cli.drive.as_deref(), env);
        return hook(cli.json, what, path, env, input);
    }
    let path = store::resolve(cli.store.as_deref(), cli.drive.as_deref(), env);
    if let Command::Terms {
        what:
            TermsCommand::Check {
                files,
                repository,
                if_declared,
                hook,
            },
    } = cli.command
    {
        let check = TermsCheck {
            files,
            named: repository,
            if_declared,
            hook,
        };
        return terms_check(cli.json, path, &check, env, input);
    }
    if let Command::Show {
        target: None,
        repository: None,
        artifact: Some(fingerprint),
        ..
    } = &cli.command
    {
        return artifact(cli.json, path, fingerprint);
    }
    if let Command::Verify = &cli.command {
        return verify(cli.json, path);
    }
    if let Command::Wait {
        target,
        origin,
        correlation,
        timeout,
    } = &cli.command
    {
        let input = wait_input(
            target.as_deref(),
            origin.as_deref(),
            correlation.as_deref(),
            timeout.as_deref(),
        );
        return wait(cli.json, path, input, env);
    }
    let answer = match cli.command {
        Command::Rules { repository } => {
            let mut nothing = std::io::empty();
            let input = if typed { &mut nothing } else { input };
            rules(path, repository.as_deref(), env, input)
        }
        command => execute(command, path, keys, env),
    };
    match answer {
        Ok(answer) if cli.json => Outcome {
            bytes: None,
            code: 0,
            stdout: format!("{}\n", answer.json),
            stderr: format!(
                "{}{}{}",
                plan_word_warnings(&answer.json),
                advice_lines(&answer.json),
                answer.words
            ),
        },
        Ok(answer) => Outcome {
            bytes: None,
            code: 0,
            stderr: format!(
                "{}{}",
                plan_word_warnings(&answer.json),
                advice_lines(&answer.json)
            ),
            stdout: answer.words,
        },
        Err(failure) => failed(cli.json, failure),
    }
}

/// What `boom wait` waits on and the time it waits at most.
type WaitInput = (crate::round::Target, Option<std::time::Duration>);

/// What `boom wait` waits on, read from its arguments: one version, or
/// the versions of one origin or of one correlation id, and the time it
/// waits at most.
fn wait_input(
    target: Option<&str>,
    origin: Option<&str>,
    correlation: Option<&str>,
    timeout: Option<&str>,
) -> Result<WaitInput, Failure> {
    use crate::round::Target;
    let target = match (target, origin, correlation) {
        (None, None, None) => {
            return Err(Failure::refused(
                "boom wait names a version, <name>@<version>, --origin <origin> or --correlation <id>",
            ))
        }
        (Some(target), None, None) => {
            let (name, version) = version_target("wait", target)?;
            Target::Version(Named {
                name: name.to_owned(),
                version: version.to_owned(),
            })
        }
        (None, Some(origin), None) => Target::Origin(origin_input("wait", origin)?),
        (None, None, Some(id)) => Target::Correlation(correlation_input("wait", id)?),
        _ => {
            return Err(Failure::refused(
                "boom wait waits on a version, on --origin or on --correlation: one, and not two of them",
            ))
        }
    };
    let timeout = timeout.map(wait_time).transpose()?;
    Ok((target, timeout))
}

/// What `boom acts` reads the acts on: the versions of one origin, or of one
/// correlation id.
fn acts_input(
    origin: Option<&str>,
    correlation: Option<&str>,
) -> Result<crate::round::Target, Failure> {
    use crate::round::Target;
    match (origin, correlation) {
        (Some(origin), None) => Ok(Target::Origin(origin_input("acts", origin)?)),
        (None, Some(id)) => Ok(Target::Correlation(correlation_input("acts", id)?)),
        (None, None) => Err(Failure::refused(
            "boom acts names --origin <origin> or --correlation <id>",
        )),
        (Some(_), Some(_)) => Err(Failure::refused(
            "boom acts takes --origin or --correlation, and not both",
        )),
    }
}

/// The correlation id `id` whose versions `boom <command> --correlation`
/// reads.
fn correlation_input(command: &str, id: &str) -> Result<String, Failure> {
    judge::check_correlation(id)
        .map_err(|why| Failure::refused(format!("boom {command} --correlation: {why}")))?;
    Ok(id.to_owned())
}

/// The origin whose versions `boom <command> --origin` reads.
fn origin_input(command: &str, origin: &str) -> Result<Origin, Failure> {
    let parsed = if origin.starts_with(crate::claim::ELABORATION) {
        Origin::elaboration(origin)
    } else if origin.starts_with(crate::claim::GIT) {
        Origin::git(origin)
    } else {
        Err(format!(
            "boom {command} --origin names an elaboration, elaboration:<repository>/<name>, or a file in a commit, git:<repository>@<commit>:<path>: {origin} is neither"
        ))
    };
    parsed.map_err(Failure::Refused)
}

/// A time as `--timeout` gives it: a whole number with `s`, `m` or `h`.
fn wait_time(given: &str) -> Result<std::time::Duration, Failure> {
    let refused = || {
        Failure::refused(format!(
            "a timeout is a whole number with s, m or h, as 30s, 9m or 1h: {given} is not"
        ))
    };
    let unit = given.chars().last().ok_or_else(refused)?;
    let seconds = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        _ => return Err(refused()),
    };
    let number = &given[..given.len() - 1];
    if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
        return Err(refused());
    }
    let count: u64 = number.parse().map_err(|_| refused())?;
    count
        .checked_mul(seconds)
        .map(std::time::Duration::from_secs)
        .ok_or_else(refused)
}

/// The target of a round in words: `<name>@<version>`, the origin's or the
/// correlation id.
fn round_target_words(target: &crate::round::Target) -> String {
    match target {
        crate::round::Target::Version(named) => format!("{}@{}", named.name, named.version),
        crate::round::Target::Origin(origin) => origin.words(),
        crate::round::Target::Correlation(id) => id.clone(),
    }
}

/// An act of a round in words: what it did, who and its entry, then its
/// reason and each note that it names, each on its line.
fn round_act_words(act: &crate::round::RoundAct) -> String {
    let what = match act.act {
        crate::round::ActWord::SentBack => "sent back",
        crate::round::ActWord::Superseded => "superseded by a newer draft",
        other => other.as_str(),
    };
    let by = act
        .person
        .as_deref()
        .map(|person| format!(" by {person}"))
        .unwrap_or_default();
    let versions = named_words(&act.versions).join(", ");
    let mut words = format!("{what}{by} in entry {}: {versions}\n", act.entry);
    if let Some(reason) = &act.reason {
        words.push_str(&format!("  reason: {reason}\n"));
    }
    for note in &act.notes {
        words.push_str(&format!(
            "  note {} on {}@{}, paragraph {}: {}\n",
            note.note, note.claim, note.version, note.paragraph, note.words
        ));
        if let Some(selected) = &note.selected {
            words.push_str(&format!("  {}", selected_line(selected)));
        }
    }
    words
}

/// An act on proposed versions as JSON, the one form that `boom wait` and
/// `boom acts` give.
fn round_act_json(act: &crate::round::RoundAct) -> Value {
    json!({
        "act": act.act.as_str(),
        "entry": act.entry,
        "person": act.person,
        "at": act.at,
        "reason": act.reason,
        "versions": named_words(&act.versions),
        "notes": act.notes.iter().map(note_json).collect::<Vec<_>>(),
    })
}

/// Each of `versions` as `<name>@<version>`.
fn named_words(versions: &[Named]) -> Vec<String> {
    versions
        .iter()
        .map(|named| format!("{}@{}", named.name, named.version))
        .collect()
}

/// The answer of `boom wait`, `boom-wait/1`, with its exit code: 0, 3
/// or 4 from the end of the round, or 5 where it waits still.
fn wait_answer(json: bool, target: &crate::round::Target, round: &crate::round::Round) -> Outcome {
    use crate::round::{End, Round, Target};
    let target_words = round_target_words(target);
    let named = |is: bool| is.then_some(target_words.as_str());
    let version = named(matches!(target, Target::Version(_)));
    let origin = named(matches!(target, Target::Origin(_)));
    let correlation = named(matches!(target, Target::Correlation(_)));
    let (code, ended, acts, waiting, words) = match round {
        Round::Ended { ended, acts } => {
            let code = match ended {
                End::Accepted => 0,
                End::SentBack => 3,
                End::Dropped => 4,
            };
            let ended_words = match ended {
                End::SentBack => "sent back",
                other => other.as_str(),
            };
            let mut words = format!("Boom: the round on {target_words} ended: {ended_words}.\n");
            for act in acts {
                words.push_str(&round_act_words(act));
            }
            let listed: Vec<Value> = acts.iter().map(round_act_json).collect();
            (code, Some(ended.as_str()), listed, Vec::new(), words)
        }
        Round::Waits { waiting } => {
            let waiting = named_words(waiting);
            let words = if waiting.is_empty() {
                format!("Boom: the time ended, and no version of {target_words} is proposed yet.\n")
            } else {
                format!(
                    "Boom: the time ended, and the round on {target_words} goes on: {} {}.\n",
                    waiting.join(", "),
                    if waiting.len() == 1 { "waits" } else { "wait" }
                )
            };
            (5, None, Vec::new(), waiting, words)
        }
    };
    let object = json!({
        "format": "boom-wait/1",
        "version": version,
        "origin": origin,
        "correlation": correlation,
        "ended": ended,
        "acts": acts,
        "waiting": waiting,
    });
    if json {
        Outcome {
            bytes: None,
            code,
            stdout: format!("{object}\n"),
            stderr: words,
        }
    } else {
        Outcome {
            bytes: None,
            code,
            stdout: words,
            stderr: String::new(),
        }
    }
}

/// `boom wait`: reads the store until the person's round on a version,
/// or on each version of an origin or of a correlation id, ends, and gives
/// what ended it
/// (boom-wait-returns-when-the-persons-round-ends@c621cf291eae). It holds the store
/// only while it reads, and computes the round again only where the log
/// moved; a read that cannot run, after its first, is tried again at the
/// next. It writes nothing and starts no `boom host`.
fn wait(
    json: bool,
    path: Result<Location, Failure>,
    input: Result<WaitInput, Failure>,
    env: &Env,
) -> Outcome {
    let (target, timeout) = match input {
        Ok(input) => input,
        Err(failure) => return failed(json, failure),
    };
    let path = match path {
        Ok(path) => path,
        Err(failure) => return failed(json, failure),
    };
    let started = std::time::Instant::now();
    let mut head: Option<u64> = None;
    let mut round: Option<crate::round::Round> = None;
    let mut first = true;
    loop {
        let read = Store::open(&path).and_then(|mut store| {
            store.read(|conn| {
                let (number, _) = store::head_entry(conn)?;
                let stopped = conn.stopped()?;
                if head == Some(number) {
                    return Ok((number, stopped, None));
                }
                let round = crate::round::round(conn, &target)?;
                Ok((number, stopped, Some(round)))
            })
        });
        let mut stops = None;
        match read {
            Ok((number, stopped, computed)) => {
                head = Some(number);
                stops = stopped;
                if computed.is_some() {
                    round = computed;
                }
            }
            Err(Failure::NotRun(_)) if !first => {}
            Err(failure) => return failed(json, failure),
        }
        first = false;
        if let Some(ended @ crate::round::Round::Ended { .. }) = &round {
            return wait_answer(json, &target, ended);
        }
        // The end of the round may lie past the stop.
        if let Some(stopped) = stops {
            return failed(json, Failure::not_run(stopped.words()));
        }
        let left = timeout.map(|timeout| timeout.saturating_sub(started.elapsed()));
        if left == Some(std::time::Duration::ZERO) {
            let waits = round.unwrap_or(crate::round::Round::Waits {
                waiting: Vec::new(),
            });
            return wait_answer(json, &target, &waits);
        }
        std::thread::sleep(left.map_or(env.wait_poll, |left| left.min(env.wait_poll)));
    }
}

/// `boom mcp`
/// (boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign):
/// refused with `--json`, else serving the process's standard input and
/// output until its input ends.
fn mcp(json: bool, store: Option<&Path>, env: &Env) -> Outcome {
    if json {
        return failed(
            true,
            Failure::refused(
                "boom mcp answers in the protocol's messages, one a line, never one JSON object",
            ),
        );
    }
    crate::mcp::serve(
        std::io::stdin().lock(),
        std::io::stdout().lock(),
        store,
        env,
    );
    Outcome {
        bytes: None,
        code: 0,
        stdout: String::new(),
        stderr: String::new(),
    }
}

/// `boom hook <event>`: refused with `--json`, else the answer to the
/// event on standard input as one JSON object, or nothing.
fn hook(
    json: bool,
    what: &HookCommand,
    path: Result<Location, Failure>,
    env: &Env,
    input: &mut dyn std::io::Read,
) -> Outcome {
    if json {
        return failed(
            false,
            Failure::refused(
                "boom hook takes no --json: a hook always answers in the JSON of Claude Code",
            ),
        );
    }
    let mut event = String::new();
    let answered = input
        .read_to_string(&mut event)
        .map_err(|error| Failure::refused(format!("the hook's event cannot be read: {error}")))
        .and_then(|_| {
            serde_json::from_str::<Value>(&event)
                .map_err(|error| Failure::refused(format!("the hook's event is not JSON: {error}")))
        })
        .and_then(|event| match what {
            HookCommand::SessionStart => crate::hook::session_start(path, env, &event),
            HookCommand::PreToolUse => crate::hook::pre_tool_use(path, env, &event),
        });
    match answered {
        Ok(answer) => Outcome {
            bytes: None,
            code: 0,
            stdout: answer.map_or_else(String::new, |answer| format!("{answer}\n")),
            stderr: String::new(),
        },
        Err(failure) => failed(false, failure),
    }
}

/// `boom show --artifact <fingerprint>`: the bytes of the artifact as
/// they are; with `--json`, one object with its name and its bytes, as
/// `text` where they are UTF-8 and as `base64` where they are not.
fn artifact(json: bool, path: Result<Location, Failure>, fingerprint: &str) -> Outcome {
    let read = path.and_then(|path| {
        let mut store = Store::open(&path)?;
        let name = store.read(|conn| {
            store::artifact_name(conn, fingerprint)?.ok_or_else(|| {
                Failure::refused(format!(
                    "no artifact has the fingerprint {fingerprint}: boom keeps the files that an --origin names, and the files of each change record"
                ))
            })
        })?;
        Ok((name, store.file(fingerprint)?, store.stopped()?))
    });
    let (name, bytes, stopped) = match read {
        Ok(read) => read,
        Err(failure) => return failed(json, failure),
    };
    let size = bytes.len();
    let words = format!("artifact {name}, sha256 {fingerprint}, {size} bytes\n");
    let text = String::from_utf8(bytes);
    if json {
        let (text, base64) = match &text {
            Ok(text) => (Some(text.clone()), None),
            Err(raw) => (None, Some(base64(raw.as_bytes()))),
        };
        let object = json!({
            "format": "boom-show/4",
            "artifact": fingerprint,
            "name": name,
            "size": size,
            "stopped": stopped,
            "text": text,
            "base64": base64,
        });
        return Outcome {
            code: 0,
            stdout: format!("{object}\n"),
            stderr: words,
            bytes: None,
        };
    }
    match text {
        Ok(text) => Outcome {
            code: 0,
            stdout: text,
            stderr: String::new(),
            bytes: None,
        },
        Err(raw) => Outcome {
            code: 0,
            stdout: String::new(),
            stderr: String::new(),
            bytes: Some(raw.into_bytes()),
        },
    }
}

/// `bytes` in standard Base64, with padding.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut written = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let joined = chunk.iter().enumerate().fold(0u32, |joined, (at, byte)| {
            joined | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..4 {
            if at <= chunk.len() {
                written.push(char::from(
                    ALPHABET[(joined >> (18 - 6 * at)) as usize & 63],
                ));
            } else {
                written.push('=');
            }
        }
    }
    written
}

/// A failure's outcome: its words on standard error and, with `json`,
/// its `boom-refused/1` or `boom-not-run/1` object on standard output.
pub(crate) fn failed(json: bool, failure: Failure) -> Outcome {
    let (code, words, object) = match &failure {
        Failure::Refused(why) => (
            2,
            format!("boom: refused: {why}\n"),
            json!({"format": "boom-refused/1", "refused": {"reason": why}}),
        ),
        Failure::NotRun(why) => (
            3,
            format!("boom: not run: {why}\n"),
            json!({"format": "boom-not-run/1", "not_run": {"reason": why}}),
        ),
    };
    Outcome {
        bytes: None,
        code,
        stdout: if json {
            format!("{object}\n")
        } else {
            String::new()
        },
        stderr: words,
    }
}

/// Runs `command` on the store at `path`, which a command resolves only
/// where it opens the store.
fn execute(
    command: Command,
    path: Result<Location, Failure>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    match command {
        Command::Init { person, key } => init(&path?, &person, &given_key(&key, env), keys, env),
        Command::Register {
            person,
            public_key_file,
            owner,
            key,
        } => register(
            &path?,
            &person,
            &public_key_file,
            owner,
            person_key(key.as_deref(), env)?.as_ref(),
            keys,
            env,
        ),
        Command::Key { what } => match what {
            KeyCommand::Add {
                person,
                public_key_file,
                key,
            } => key_add(
                &path?,
                &person,
                &public_key_file,
                person_key(key.as_deref(), env)?.as_ref(),
                keys,
                env,
            ),
            KeyCommand::Remove {
                person,
                removed,
                key,
            } => key_remove(
                &path?,
                &person,
                &removed,
                person_key(key.as_deref(), env)?.as_ref(),
                keys,
                env,
            ),
            KeyCommand::Show { person } => key_show(&path?, person.as_deref()),
        },
        Command::Intent { what } => intent_command(&path?, what, keys, env),
        Command::Intents { state } => intents_list(&path?, &state),
        Command::Propose {
            kind,
            name,
            statement,
            amends,
            body,
            provenance,
            key,
            repositories,
            contexts,
            system,
            replaces,
            source,
            changes,
            origin,
            paths,
            testing_tier,
            planning_tier,
            includes,
            answers,
            view,
            narratives,
            cause,
            intents,
            no_intent,
            relating,
            supersedes,
        } => propose(
            &path?,
            Proposed {
                kind,
                name,
                statement,
                amends,
                body,
                provenance,
                repositories,
                contexts,
                system,
                replaces,
                source,
                changes,
                origin,
                paths,
                testing_tier,
                planning_tier,
                includes,
                answers,
                view,
                narratives,
                cause,
                intents,
                no_intent,
                relating,
                supersedes: supersedes
                    .iter()
                    .map(|given| {
                        crate::claim::Supersession::parse(given).map_err(Failure::Refused)
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                kept_body: None,
                kept_statement: false,
            },
            key.as_deref().map(|key| given_key(key, env)).as_ref(),
            keys,
            env,
        ),
        Command::Supersede {
            name,
            new_name,
            statement,
            kind,
            body,
            reason,
            answers,
            intents,
            no_intent,
            provenance,
            key,
        } => supersede(
            &path?,
            Superseding {
                name,
                new_name,
                statement,
                kind,
                body,
                reason,
                answers,
                intents,
                no_intent,
                provenance,
            },
            key.as_deref().map(|key| given_key(key, env)).as_ref(),
            keys,
            env,
        ),
        Command::Note {
            target,
            paragraph,
            words,
            selected,
            person,
            provenance,
        } => {
            if provenance.is_some() {
                return Err(Failure::refused(
                    "only a person writes a note: boom note takes no --provenance",
                ));
            }
            note(
                &path?,
                &target,
                (paragraph, selected.as_deref()),
                &words,
                person.as_deref(),
                env.clock.now(),
            )
        }
        Command::Send { person } => {
            let mut store = Store::open_to_write(&path?)?;
            Ok(sending_answer(&send(
                &mut store,
                person.as_deref(),
                env.clock.now(),
            )?))
        }
        Command::Sends { after } => sends(&path?, after),
        Command::Acts {
            origin,
            correlation,
            after,
        } => {
            let target = acts_input(origin.as_deref(), correlation.as_deref())?;
            acts(&path?, &target, after)
        }
        Command::Page { .. } => unreachable!("boom page serves before a command answers"),
        Command::Sign { .. } => unreachable!("boom sign answers before a command answers"),
        Command::Wait { .. } => unreachable!("boom wait answers before a command answers"),
        Command::Host { .. } => unreachable!("boom host serves before a command answers"),
        Command::Accept {
            targets,
            cause,
            correlation,
            waiting,
            key,
        } => {
            if waiting {
                let key = key.as_deref().map(|key| given_key(key, env));
                accept_waiting(&path?, key.as_ref(), keys, env)
            } else {
                accept(
                    &path?,
                    &Accepting {
                        targets: &targets,
                        causes: &cause,
                        correlations: &correlation,
                    },
                    person_key(key.as_deref(), env)?.as_ref(),
                    keys,
                    env,
                )
            }
        }
        Command::Reject {
            targets,
            reason,
            send_back,
            drop,
            key,
        } => reject(
            &path?,
            &targets,
            reason,
            Ending::of(send_back, drop),
            person_key(key.as_deref(), env)?.as_ref(),
            keys,
            env,
        ),
        Command::Approve {
            plan,
            links,
            outputs,
            covers,
            key,
            provenance,
        } => {
            if provenance.is_some() {
                return Err(Failure::refused(
                    "only a person approves a plan: boom approve takes the person's --key and no --provenance",
                ));
            }
            let given = Approval {
                links: &links,
                outputs: &outputs,
                covers: &covers,
            };
            approve(
                &path?,
                &plan,
                &given,
                person_key(key.as_deref(), env)?.as_ref(),
                keys,
                env,
            )
        }
        Command::Withdraw {
            targets,
            reason,
            provenance,
            person,
            key,
        } => {
            if key.is_some() {
                return Err(Failure::refused(
                    "a withdrawal carries no signature: boom withdraw takes no --key",
                ));
            }
            withdraw(&path?, &targets, reason, provenance, person, env)
        }
        Command::Deprecate {
            targets,
            reason,
            key,
            provenance,
        } => {
            if provenance.is_some() {
                return Err(Failure::refused(
                    "only a person deprecates a claim: boom deprecate takes the person's --key and no --provenance",
                ));
            }
            deprecate(
                &path?,
                &targets,
                reason,
                person_key(key.as_deref(), env)?.as_ref(),
                keys,
                env,
            )
        }
        Command::Show {
            target,
            repository,
            artifact,
            paragraphs,
        } => match (target, artifact) {
            (Some(target), None) => show(&path?, &target, repository.as_deref(), paragraphs),
            (Some(_), Some(_)) => Err(Failure::refused(
                "boom show takes a target or an artifact, and not both",
            )),
            (None, Some(_)) => Err(Failure::refused(
                "boom show --artifact takes no --repository: an artifact is named by its fingerprint alone",
            )),
            (None, None) => Err(Failure::refused(
                "boom show takes a target, <name>, <name>@<version> or the number of an entry, or --artifact <fingerprint>",
            )),
        },
        Command::Log => log(&path?),
        Command::Status => Ok(status(&path?)),
        Command::Lineage { target } => {
            let mut store = Store::open(&path?)?;
            store.read(|conn| {
                let (json, words) = crate::lineage::walk(conn, &target)?;
                with_stopped(conn, Answer { json, words })
            })
        }
        Command::Append {
            act,
            links,
            content,
            provenance,
            person,
        } => append(
            &path?,
            &act,
            &links,
            content.as_deref(),
            provenance,
            person,
            env,
        ),
        Command::Verify => unreachable!("boom verify answers before a command answers"),
        Command::Query {
            repository,
            if_declared,
            paths,
            elaboration,
            correlation,
            after,
        } => {
            let beside = [
                (elaboration.is_some(), "--elaboration"),
                (repository.is_some(), "--repository"),
                (!paths.is_empty(), "--path"),
                (if_declared, "--if-declared"),
            ];
            match (correlation, elaboration) {
                (Some(id), _) => correlated(path, &id, after, &beside),
                (None, _) if after.is_some() => Err(Failure::refused(
                    "boom query takes --after with --correlation alone: --after keeps the versions of a correlation id that a later entry proposed",
                )),
                (None, Some(elaboration)) => {
                    elaboration_notes(path, &elaboration, repository.is_some(), if_declared, &paths)
                }
                (None, None) => query(path, repository.as_deref(), if_declared, &paths, env),
            }
        }
        Command::Outline { repository } => outline(&path?, repository.as_deref()),
        Command::Rules { .. } => unreachable!("boom rules answers before a command answers"),
        Command::Search {
            words,
            proposed,
            repository,
            all,
            limit,
        } => search(
            &path?,
            &words,
            proposed,
            repository.as_deref(),
            all,
            limit,
            env,
        ),
        Command::Mcp => unreachable!("boom mcp is served before a store's path is resolved"),
        Command::Hook { .. } => unreachable!("boom hook answers before a store is opened"),
        Command::Terms { .. } => {
            unreachable!("boom terms check is run before a command answers")
        }
        Command::Record {
            what:
                RecordCommand::Change {
                    change,
                    approval,
                    unit,
                    bolt,
                    covers,
                    amends,
                    folder,
                    origin,
                    provenance,
                },
        } => {
            let given = Recording {
                approval,
                unit,
                bolt,
                covers,
                amends,
                folder,
                origin,
                provenance,
            };
            record_change(&path?, &change, given, env)
        }
        Command::Repo { what } => match what {
            RepoCommand::Add {
                name,
                remote,
                session,
                key,
            } => repo_add(
                &path?,
                &name,
                &remote,
                matches!(session, OnOff::On),
                person_key(key.as_deref(), env)?.as_ref(),
                keys,
                env,
            ),
            RepoCommand::Set {
                name,
                remote,
                session,
                key,
            } => repo_set(
                &path?,
                &name,
                remote.as_deref(),
                session.map(|session| matches!(session, OnOff::On)),
                person_key(key.as_deref(), env)?.as_ref(),
                keys,
                env,
            ),
            RepoCommand::Show { name } => repo_show(&path?, name.as_deref()),
        },
        Command::Import { what } => match what {
            ImportCommand::Adr { dir, options } => import(&path?, Form::Madr, &dir, options, env),
            ImportCommand::Ledger { file } => import_ledger(&path?, &file),
            ImportCommand::Rules { page, options } => {
                import(&path?, Form::Rules, &page, options, env)
            }
        },
    }
}

/// Judges an entry against the store before anything is signed, signs
/// it where it is a person's, and appends it: a repeat answered with
/// nothing appended.
fn write(
    store: &mut Store,
    scope: &Scope,
    signer: Option<&dyn Signer>,
    blobs: &[&[u8]],
    build: impl FnOnce(&State) -> Result<Entry, Failure>,
) -> Result<(Written, State), Failure> {
    write_told(store, scope, signer, blobs, |state| {
        build(state).map(|entry| (entry, String::new()))
    })
}

/// What boom says of a person's act on a proposal that the cloud does not
/// hold yet.
const NOT_IN_THE_CLOUD: &str = "This proposal is not in the cloud yet.";

/// How long an act that waits for a push sleeps between two looks at the
/// store.
const PUSH_POLL: std::time::Duration = std::time::Duration::from_millis(50);

/// What `attempt` gives once the store's orderer has fixed what a person's
/// act is on, so that how far the person had read covers it
/// ([`act::had_read`]): it tries again while the act is refused for that,
/// as while `boom host` pushes the proposal, for `wait` at most. The
/// refusal then says that the proposal is not in the cloud, or, of an
/// intent that another person moved, the judge's words. `attempt` reads
/// the newest fixed event before it reads the tables, so that an entry at
/// or before that event keeps its number and its words
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed).
fn once_pushed<T>(
    wait: store::PushWait,
    mut attempt: impl FnMut() -> Result<T, Failure>,
) -> Result<T, Failure> {
    let until = std::time::Instant::now() + wait.0;
    loop {
        match attempt() {
            Err(Failure::Refused(why))
                if why.contains(act::UNREAD_VERSION) || why.contains(act::UNREAD_MOVE) =>
            {
                if std::time::Instant::now() >= until {
                    return Err(Failure::refused(if why.contains(act::UNREAD_VERSION) {
                        NOT_IN_THE_CLOUD.to_owned()
                    } else {
                        why
                    }));
                }
                std::thread::sleep(PUSH_POLL);
            }
            done => return done,
        }
    }
}

/// Waits until the person of `entry`, their act that names how far they had
/// read, had read what it is on ([`once_pushed`]), and gives the state that
/// `scope` names and `entry` read again; `state` and `entry` as they are
/// where the person had read it already.
pub(crate) fn read_by_its_person(
    store: &mut Store,
    scope: &Scope,
    state: State,
    entry: Entry,
) -> Result<(State, Entry), Failure> {
    if act::had_read(&state, &entry).is_ok() {
        return Ok((state, entry));
    }
    let wait = store.location().push_wait;
    once_pushed(wait, || {
        let mut entry = entry.clone();
        let read = match &entry.actor {
            Actor::Person(person) => Some((person.clone(), store.reading(person)?)),
            Actor::Agent { .. } => None,
        };
        let mut state = store.state_for(scope)?;
        if let Some((person, read)) = read {
            store::held_to(&mut state, &person, &read);
            entry.read = Some(read);
        }
        act::had_read(&state, &entry).map_err(Failure::Refused)?;
        Ok((state, entry))
    })
}

/// [`write`], where `build` gives with the entry the words that the
/// signer tells the person once the judge takes the entry and before the
/// key signs it.
fn write_told(
    store: &mut Store,
    scope: &Scope,
    signer: Option<&dyn Signer>,
    blobs: &[&[u8]],
    build: impl FnOnce(&State) -> Result<(Entry, String), Failure>,
) -> Result<(Written, State), Failure> {
    let mut state = store.state_for(scope)?;
    let (mut entry, told) = build(&state)?;
    if signer.is_some() {
        read_now(store, &mut state, &mut entry)?;
    }
    let judged = |state: &mut State, entry: &Entry| {
        state.read_layout(entry, blobs);
        let proof = signer.map_or(Proof::Unsigned, |signer| {
            Proof::ToBeSigned(signer.public_key())
        });
        judge::judge(state, entry, &entry.signed_part(), proof)
    };
    match judged(&mut state, &entry) {
        Verdict::Counts => {}
        Verdict::Refused(why) => return Err(Failure::Refused(why)),
        Verdict::Repeats(seq) => return Ok((Written::Repeats(seq), state)),
    }
    if signer.is_some() && act::had_read(&state, &entry).is_err() {
        // The cloud may have ordered other entries before the proposal, so
        // the judge judges the act again where it now stands.
        (state, entry) = read_by_its_person(store, scope, state, entry)?;
        match judged(&mut state, &entry) {
            Verdict::Counts => {}
            Verdict::Refused(why) => return Err(Failure::Refused(why)),
            Verdict::Repeats(seq) => return Ok((Written::Repeats(seq), state)),
        }
    }
    let signed = entry.signed_part();
    // A body larger than a body holds is refused before a key signs.
    store::bodies_fit(&entry, blobs)?;
    let signature = match signer {
        Some(signer) => Some(store.sign(signer, &told, &signed, blobs)?),
        None => None,
    };
    match (store.append(&signed, signature.as_deref(), blobs), signer) {
        // The store moved past the base the command read, and the person
        // signed another act meanwhile: the act names their last signed
        // act now, and their key signs it again. Where only the base moved,
        // the act holds as signed
        // (a-signed-act-links-only-what-is-fixed-when-it-is-signed).
        (Err(Failure::Refused(why)), Some(signer)) if why.contains("signers_last_act") => {
            read_now(store, &mut state, &mut entry)?;
            let signed = entry.signed_part();
            let signature = store.sign(signer, "", &signed, blobs)?;
            store.append(&signed, Some(&signature), blobs)
        }
        (appended, _) => appended,
    }
}

/// Names in `entry`, a person's act that a key is about to sign, how far
/// the person had read the log and their last signed act, and gives
/// `state` the head and the act that the judge holds them to
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed).
fn read_now(store: &mut Store, state: &mut State, entry: &mut Entry) -> Result<(), Failure> {
    let Actor::Person(person) = &entry.actor else {
        return Ok(());
    };
    if entry.rules < judge::READS {
        return Ok(());
    }
    let read = store.reading(person)?;
    store::held_to(state, person, &read);
    entry.read = Some(read);
    Ok(())
}

/// `boom import ledger <file>`: moves an old ledger file whole into the
/// drive's store
/// (boom-import-ledger-moves-an-old-ledger-whole-into-one-drives-store).
fn import_ledger(path: &Location, file: &Path) -> Result<Answer, Failure> {
    let moved = crate::ledger_file::import(file, path)?;
    let (number, hash) = &moved.head;
    let mut words = format!(
        "moved {} of the {} entries of {} into the store {path}, to entry {number}, its head {hash}\n",
        moved.moved,
        moved.entries,
        file.display()
    );
    if moved.unnamed > 0 {
        words.push_str(&format!(
            "left {} that no entry names\n",
            plural(moved.unnamed, "blob", "blobs")
        ));
    }
    Ok(Answer {
        json: json!({
            "format": "boom-import-ledger/1",
            "file": file.display().to_string(),
            "store": path.display().to_string(),
            "entries": moved.entries,
            "moved": moved.moved,
            "unnamed_blobs": moved.unnamed,
            "head": {"number": number, "hash": hash},
            "stopped": null,
        }),
        words,
    })
}

/// The person the store registers `signer`'s key to.
/// The key a person's act signs with: the one `--key` names, else the
/// key of Boom's settings, else none
/// (boom-keeps-the-persons-key-in-its-own-settings).
fn person_key(given: Option<&Path>, env: &Env) -> Result<Option<Key>, Failure> {
    match given {
        Some(path) => Ok(Some(given_key(path, env))),
        None => settings::key(env),
    }
}

/// The key `--key` names, with the passphrase program of Boom's settings
/// where they name the same key.
fn given_key(path: &Path, env: &Env) -> Key {
    let askpass = settings::key(env)
        .ok()
        .flatten()
        .filter(|set| set.path == path)
        .and_then(|set| set.askpass);
    Key {
        path: path.to_owned(),
        askpass,
    }
}

/// The person who holds the key that `signer` signs with: refused where
/// an entry removed it from them, or where the store registers it to no
/// one (a-persons-act-counts-only-by-a-key-they-held-at-its-place).
pub(crate) fn person_of(state: &State, signer: &dyn Signer, key: &Key) -> Result<String, Failure> {
    let public_key = signer.public_key();
    if let Some(person) = state.person_by_key(public_key) {
        return Ok(person.name.clone());
    }
    if let Some((
        person,
        judge::HeldKey {
            removed_in: Some(removed),
            ..
        },
    )) = state.key_holder(public_key)
    {
        return Err(Failure::refused(format!(
            "the key {} was removed from {} by entry {removed}",
            key.path.display(),
            person.name
        )));
    }
    Err(Failure::refused(format!(
        "the key {} is not registered in this store",
        key.path.display()
    )))
}

fn registration_answer(
    format: &str,
    path: &Location,
    state: &State,
    person: &str,
    seq: u64,
) -> Answer {
    let registered = &state.persons[person];
    let owner = if registered.owner { ", an owner" } else { "" };
    let words = if format == "boom-init/1" {
        format!(
            "{person} is the first owner of the store {}, registered by entry {seq}\n",
            path.display()
        )
    } else {
        format!("{person} is registered{owner}, by entry {seq}\n")
    };
    Answer {
        json: json!({
            "format": format,
            "store": path.display().to_string(),
            "person": person,
            "owner": registered.owner,
            "key": sign::key_line(&registered.registration_key().key),
            "entry": seq,
        }),
        words,
    }
}

/// The answer of `boom init` for a drive of an account that has its Boom, in
/// the cloud, or on this computer alone where the cloud holds nothing of it
/// yet: it is open on this computer, and nothing was written
/// (a-drives-boom-begins-once).
fn has_its_boom(path: &Location) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;
    let state = store.state_for(&Scope::default())?;
    let entries = store.last()?;
    let owner = state.first_owner.as_deref();
    let held = if store.settled()? > 0 {
        "in the cloud, and it is open on this computer"
    } else {
        "on this computer, and the cloud has not confirmed it yet"
    };
    Ok(Answer {
        words: format!(
            "the drive {} already has its Boom {held}: {entries} {}, first owner {}. Nothing was written.\n",
            path.drive,
            if entries == 1 { "entry" } else { "entries" },
            owner.unwrap_or("nobody"),
        ),
        json: json!({
            "format": "boom-init/1",
            "store": path.display().to_string(),
            "opened": true,
            "entries": entries,
            "first_owner": owner,
        }),
    })
}

fn init(
    path: &Location,
    person: &str,
    key: &Key,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    path.may_begin("boom init")?;
    let begun = path.exists() && Store::create_or_open(path)?.last()? > 0;
    if begun && path.attached() {
        return has_its_boom(path);
    }
    let signer = keys.signer(key)?;
    let public_key = signer.public_key();
    let exists = |state: &State| {
        Failure::refused(format!(
            "the store at {} exists; its first owner is {}",
            path.display(),
            state.first_owner.as_deref().unwrap_or("nobody")
        ))
    };
    if begun {
        let state = Store::open(path)?.state_for(&Scope::default())?;
        return match state
            .first_owner
            .as_deref()
            .map(|name| &state.persons[name])
        {
            // Any key that the first owner holds answers as the first did.
            Some(owner) if owner.name == person && owner.holds(public_key) => Ok(
                registration_answer("boom-init/1", path, &state, person, owner.registered_in),
            ),
            _ => Err(exists(&state)),
        };
    }
    let entry = Entry {
        at: env.clock.now(),
        rules: crate::judge::RULES,
        read: None,
        actor: Actor::Person(person.to_owned()),
        act: Act::Registered {
            person: person.to_owned(),
            key: sign::key_line(public_key),
            owner: true,
        },
    };
    let mut entry = entry;
    let mut empty = State::default();
    let read = crate::entry::Read {
        read_up_to: crate::entry::ReadUpTo {
            number: 0,
            head: crate::tree::EMPTY.to_owned(),
        },
        signers_last_act: None,
    };
    store::held_to(&mut empty, person, &read);
    entry.read = Some(read);
    let signed = entry.signed_part();
    if let Verdict::Refused(why) =
        judge::judge(&empty, &entry, &signed, Proof::ToBeSigned(public_key))
    {
        return Err(Failure::Refused(why));
    }
    store::takes_first(path, &signed)?;
    let signature = sign::sign(&*signer, signed.as_bytes())?;
    if let Verdict::Refused(why) = judge::judge(&empty, &entry, &signed, Proof::Signed(&signature))
    {
        return Err(Failure::Refused(why));
    }
    let first = match Store::create(path)? {
        Some(mut store) => store.append_first(&signed, &signature)?,
        None => None,
    };
    let Some((written, state)) = first else {
        // Another first entry came while the person's key signed.
        if path.attached() {
            return has_its_boom(path);
        }
        return Err(exists(&Store::open(path)?.state_for(&Scope::default())?));
    };
    Ok(registration_answer(
        "boom-init/1",
        path,
        &state,
        person,
        written.seq(),
    ))
}

fn register(
    path: &Location,
    person: &str,
    public_key_file: &Path,
    owner: bool,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let Some(key) = key else {
        return Err(Failure::refused(
            "only an owner registers a person: boom register takes the owner's --key, or the key in Boom's settings",
        ));
    };
    let mut store = Store::open_to_write(path)?;
    let registered = sign::read_public_key(public_key_file)?;
    let signer = keys.signer(key)?;
    let (written, state) = write(
        &mut store,
        &Scope::default(),
        Some(signer.as_ref()),
        &[],
        |state| {
            Ok(Entry {
                at: env.clock.now(),
                rules: crate::judge::RULES,
                read: None,
                actor: Actor::Person(person_of(state, signer.as_ref(), key)?),
                act: Act::Registered {
                    person: person.to_owned(),
                    key: sign::key_line(&registered),
                    owner,
                },
            })
        },
    )?;
    Ok(registration_answer(
        "boom-register/1",
        path,
        &state,
        person,
        written.seq(),
    ))
}

/// An owner's add of the key in `public_key_file` to `person`, signed by
/// the owner's key (an-owner-adds-or-removes-a-persons-key-by-a-signed-act).
fn key_add(
    path: &Location,
    person: &str,
    public_key_file: &Path,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let Some(key) = key else {
        return Err(Failure::refused(
            "only an owner adds a key to a person: boom key add takes the owner's --key, or the key in Boom's settings",
        ));
    };
    let mut store = Store::open_to_write(path)?;
    let added = sign::read_public_key(public_key_file)?;
    let signer = keys.signer(key)?;
    let (written, _) = write(
        &mut store,
        &Scope::default(),
        Some(signer.as_ref()),
        &[],
        |state| {
            Ok(Entry {
                at: env.clock.now(),
                rules: crate::judge::RULES,
                read: None,
                actor: Actor::Person(person_of(state, signer.as_ref(), key)?),
                act: Act::KeyAdded {
                    person: person.to_owned(),
                    key: sign::key_line(&added),
                },
            })
        },
    )?;
    Ok(key_answer(path, person, true, &added, written.seq()))
}

/// An owner's removal of `person`'s key `removed`, a public key file or a
/// fingerprint, signed by the owner's key
/// (an-owner-adds-or-removes-a-persons-key-by-a-signed-act).
fn key_remove(
    path: &Location,
    person: &str,
    removed: &str,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let Some(key) = key else {
        return Err(Failure::refused(
            "only an owner removes a person's key: boom key remove takes the owner's --key, or the key in Boom's settings",
        ));
    };
    let mut store = Store::open_to_write(path)?;
    let signer = keys.signer(key)?;
    let mut named = None;
    let (written, _) = write(
        &mut store,
        &Scope::default(),
        Some(signer.as_ref()),
        &[],
        |state| {
            let found = named_key(state, person, removed)?;
            let entry = Entry {
                at: env.clock.now(),
                rules: crate::judge::RULES,
                read: None,
                actor: Actor::Person(person_of(state, signer.as_ref(), key)?),
                act: Act::KeyRemoved {
                    person: person.to_owned(),
                    key: sign::key_line(&found),
                },
            };
            named = Some(found);
            Ok(entry)
        },
    )?;
    let named = named.expect("a written removal names its key");
    Ok(key_answer(path, person, false, &named, written.seq()))
}

/// `boom intent <what>`: a version of an intent, or a person's act on
/// one (boom-keeps-each-intent).
fn intent_command(
    path: &Location,
    what: IntentCommand,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let (act, target, key) = match what {
        IntentCommand::Propose {
            name,
            subject,
            amends,
            body,
            provenance,
            key,
        } => {
            let given = IntentProposed {
                name,
                subject,
                amends,
                body,
                provenance,
            };
            let key = key.as_deref().map(|key| given_key(key, env));
            return intent_propose(path, &given, key.as_ref(), keys, env);
        }
        IntentCommand::Accept { target, key } => (IntentMove::Accept { starts: None }, target, key),
        IntentCommand::Reject { target, key } => (IntentMove::Reject, target, key),
        IntentCommand::Split { target, into, key } => {
            (IntentMove::Split(split_into(&into)?), target, key)
        }
        IntentCommand::Done { target, key } => (IntentMove::Done, target, key),
        IntentCommand::Reopen { target, key } => (IntentMove::Reopen, target, key),
        IntentCommand::Cancel { target, key } => (IntentMove::Cancel, target, key),
        IntentCommand::Show { name } => return intent_show(path, &name),
        IntentCommand::Acts { after } => return intent_acts(path, after),
    };
    let key = person_key(key.as_deref(), env)?;
    intent_act(path, act, &target, key.as_ref(), keys, env)
}

/// The words of a version of an intent that a view gives, `{version,
/// subject}`: `<version>: <subject>`.
fn intent_version_words(named: &Value) -> String {
    format!(
        "{}: {}",
        named["version"].as_str().unwrap_or_default(),
        named["subject"].as_str().unwrap_or_default()
    )
}

/// The words of an intent as `boom intents` lists it: its name and state,
/// its words, the version that waits, the version it was split from and
/// each claim that names it.
fn listed_intent_words(intent: &Value) -> String {
    let state = intent["state"]
        .as_str()
        .and_then(crate::intent::IntentState::from_name)
        .map_or("", crate::intent::IntentState::words);
    let mut words = format!("{}, {state}\n", intent["name"].as_str().unwrap_or_default());
    if !intent["words"].is_null() {
        words.push_str(&format!(
            "  words: {}\n",
            intent_version_words(&intent["words"])
        ));
    }
    if !intent["waiting"].is_null() {
        words.push_str(&format!(
            "  waits: {}\n",
            intent_version_words(&intent["waiting"])
        ));
    }
    if let Some(from) = intent["split_from"].as_str() {
        words.push_str(&format!("  split from: {from}\n"));
    }
    for claim in intent["claims"].as_array().into_iter().flatten() {
        words.push_str(&format!(
            "  claim: {} {}@{}, {}, from {}@{}\n",
            claim["kind"].as_str().unwrap_or_default(),
            claim["claim"].as_str().unwrap_or_default(),
            claim["version"].as_str().unwrap_or_default(),
            claim["status"].as_str().unwrap_or_default(),
            intent["name"].as_str().unwrap_or_default(),
            claim["intent_version"].as_str().unwrap_or_default()
        ));
    }
    words
}

/// `boom intents`: each intent of the store, apart from the claims, in
/// the order of its first version, those in `states` alone where it names
/// some, `boom-intents/1`. It writes nothing.
fn intents_list(path: &Location, states: &[String]) -> Result<Answer, Failure> {
    let states: Vec<crate::intent::IntentState> = states
        .iter()
        .filter_map(|state| crate::intent::IntentState::from_name(state))
        .collect();
    let mut store = Store::open(path)?;
    store.read(|conn| {
        let intents = crate::intent::intents(conn, &states)?;
        let mut words: String = intents.iter().map(listed_intent_words).collect();
        if intents.is_empty() {
            words.push_str("No intent.\n");
        }
        Ok(Answer {
            json: json!({
                "format": "boom-intents/1",
                "store": path.display().to_string(),
                "stopped": conn.stopped()?,
                "intents": intents,
            }),
            words,
        })
    })
}

/// The words of an act on an intent as `boom intent acts` and `boom intent
/// show` give it: its entry, its act, the intent version it names, its
/// answer and the versions a split makes, and its actor.
fn intent_act_words(act: &Value) -> String {
    let mut words = format!(
        "entry {}: {} {}@{}",
        act["entry"],
        act["act"].as_str().unwrap_or_default(),
        act["intent"].as_str().unwrap_or_default(),
        act["version"].as_str().unwrap_or_default()
    );
    if let Some(answer) = act["answer"].as_str() {
        words.push_str(&format!(" {answer}"));
    }
    let into: Vec<&str> = act["into"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if !into.is_empty() {
        words.push_str(&format!(" into {}", into.join(", ")));
    }
    match (act["person"].as_str(), act["provenance"].as_str()) {
        (Some(person), _) => words.push_str(&format!(" by {person}")),
        (None, Some(provenance)) => words.push_str(&format!(" by an agent ({provenance})")),
        _ => {}
    }
    words.push('\n');
    words
}

/// `boom intent show <name>`: one intent, with each of its versions, each
/// act on it and the claims that name it, `boom-intent/1`. It writes
/// nothing.
fn intent_show(path: &Location, name: &str) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;
    store.read(|conn| {
        let Some(intent) = crate::intent::intent(conn, name)? else {
            return Err(Failure::refused(format!("no intent holds the name {name}")));
        };
        let mut words = listed_intent_words(&intent);
        for version in intent["versions"].as_array().into_iter().flatten() {
            words.push_str(&format!(
                "version {} {}, proposed in entry {}",
                version["version"].as_str().unwrap_or_default(),
                version["status"].as_str().unwrap_or_default(),
                version["proposed_in"]
            ));
            if let Some(base) = version["base"].as_str() {
                words.push_str(&format!(", amends {base}"));
            }
            if let (Some(answer), Some(by)) =
                (version["answer"].as_str(), version["answered_by"].as_str())
            {
                words.push_str(&format!(
                    "; {by} answered {answer} in entry {}",
                    version["answered_in"]
                ));
            }
            words.push_str(&format!(
                "\n  {}\n",
                version["subject"].as_str().unwrap_or_default()
            ));
            if let Some(body) = version["body"].as_str() {
                for line in body.lines() {
                    words.push_str(&format!("  {line}\n"));
                }
            }
        }
        for act in intent["acts"].as_array().into_iter().flatten() {
            words.push_str(&intent_act_words(act));
        }
        let mut json = serde_json::Map::new();
        json.insert("format".into(), json!("boom-intent/1"));
        json.insert("store".into(), json!(path.display().to_string()));
        if let Value::Object(shown) = intent {
            json.extend(shown);
        }
        with_stopped(
            conn,
            Answer {
                json: Value::Object(json),
                words,
            },
        )
    })
}

/// `boom intent acts --after <entry>`: each counted act on an intent
/// after the reader's position, the oldest first, and the log's last
/// settled entry, which the reader saves as its next position
/// (a-reader-keeps-its-own-position), `boom-intent-acts/1`. It writes
/// nothing, and refuses a position after the log's last entry, as `boom
/// sends` does.
fn intent_acts(path: &Location, after: u64) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;
    let settled = store.settled()?;
    store.read(|conn| {
        let mut read = crate::intent::acts_after(conn, after)?;
        if after > read.head {
            return Err(past_the_end(after, read.head, conn.stopped()?.as_ref()));
        }
        let head = read.head.min(settled);
        read.acts.retain(|act| act.entry <= head);
        let acts: Vec<Value> = read
            .acts
            .iter()
            .map(crate::intent::IntentAct::json)
            .collect();
        let mut words: String = acts.iter().map(intent_act_words).collect();
        if acts.is_empty() {
            words.push_str(&format!("No act on an intent after entry {after}.\n"));
        }
        words.push_str(&format!("head: {head}\n"));
        Ok(Answer {
            json: json!({
                "format": "boom-intent-acts/1",
                "after": after,
                "head": head,
                "stopped": conn.stopped()?,
                "acts": acts,
            }),
            words,
        })
    })
}

/// What `boom intent propose` is given.
struct IntentProposed {
    name: String,
    subject: String,
    amends: Option<String>,
    body: Option<PathBuf>,
    provenance: Option<String>,
}

/// `boom intent propose`: an agent's version of an intent, with its
/// provenance and no signature, which waits on a person's answer, or a
/// person's, signed with their key, which is their accept
/// (what-a-member-makes-is-approved-by-their-act).
fn intent_propose(
    path: &Location,
    given: &IntentProposed,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    if key.is_none()
        && given
            .provenance
            .as_deref()
            .is_none_or(|provenance| provenance.trim().is_empty())
    {
        return Err(Failure::refused(
            "an agent's proposal names its provenance, with --provenance; a person's is signed, with --key",
        ));
    }
    let body = match &given.body {
        Some(file) => {
            let bytes = std::fs::read(file).map_err(|error| {
                Failure::refused(format!(
                    "the body {} cannot be read: {error}",
                    file.display()
                ))
            })?;
            if std::str::from_utf8(&bytes).is_err() {
                return Err(Failure::refused(format!(
                    "a body is text: {} is not UTF-8",
                    file.display()
                )));
            }
            Some(bytes)
        }
        None => None,
    };
    let mut store = Store::open_to_write(path)?;
    let signer = key.map(|key| keys.signer(key)).transpose()?;
    let scope = Scope {
        intents: std::iter::once(given.name.clone()).collect(),
        ..Scope::default()
    };
    let blobs: Vec<&[u8]> = body.as_deref().into_iter().collect();
    let intent = crate::intent::version(
        &given.name,
        given.amends.clone(),
        &given.subject,
        body.as_deref().map(crate::sha256_hex),
        None,
    );
    let (written, state) = write_told(&mut store, &scope, signer.as_deref(), &blobs, |state| {
        let actor = match (&signer, key) {
            (Some(signer), Some(key)) => Actor::Person(person_of(state, signer.as_ref(), key)?),
            _ => Actor::Agent {
                provenance: given.provenance.clone().unwrap_or_default(),
            },
        };
        let told = format!(
            "This version of the intent {} is your accept.\n{}",
            intent_words(&intent),
            body_words(body.as_deref())
        );
        Ok((
            Entry {
                at: env.clock.now(),
                rules: crate::judge::RULES,
                read: None,
                actor,
                act: Act::IntentProposed {
                    intent: Box::new(intent.clone()),
                },
            },
            told,
        ))
    })?;
    Ok(intent_act_answer(
        path,
        "intent_proposed",
        written.seq(),
        &state,
        &intent.name,
        &intent.version,
        &[],
    ))
}

/// The intent's name and the version that `target` names: `<name>@<version>`,
/// or `<name>` for the version that waits on an answer where `act`
/// answers one, else for the intent's words.
fn intent_target(
    state: &State,
    act: &IntentMove,
    target: &str,
) -> Result<(String, String), Failure> {
    if let Some((name, version)) = target.split_once('@') {
        return Ok((name.to_owned(), version.to_owned()));
    }
    let Some(intent) = state.intents.get(target) else {
        return Err(Failure::refused(format!(
            "no intent holds the name {target}"
        )));
    };
    let version = if act.answers() {
        intent.waiting().map(|held| held.intent.version.clone())
    } else {
        intent.words.clone()
    };
    version
        .map(|version| (target.to_owned(), version))
        .ok_or_else(|| {
            Failure::refused(if act.answers() {
                format!(
                    "no version of {target} waits on an answer: the intent is {}",
                    intent.state.words()
                )
            } else {
                format!(
                    "{target} has no words: the intent is {}",
                    intent.state.words()
                )
            })
        })
}

/// The two intents that `--into` gives a split, each `<name>=<subject>`
/// read at its first `=` (a-split-intent-reads-split).
fn split_into(into: &[String]) -> Result<Vec<act::Made>, Failure> {
    if into.len() != 2 {
        return Err(Failure::refused(format!(
            "a split makes two intents: boom intent split takes --into two times, and it is given {}",
            plural(into.len(), "time", "times")
        )));
    }
    into.iter()
        .map(|given| {
            let (made, subject) = given.split_once('=').ok_or_else(|| {
                Failure::refused(
                    "--into names the intent that a split makes and its subject, <name>=<subject>: one --into gives no =",
                )
            })?;
            Ok(act::Made {
                name: made.to_owned(),
                subject: subject.to_owned(),
            })
        })
        .collect()
}

/// The intents that an act makes: a split's two, and none of another act.
fn intents_made(act: &Act) -> &[crate::entry::IntentVersion] {
    match act {
        Act::IntentAnswered { into, .. } => into,
        _ => &[],
    }
}

/// `text` as a terminal shows it to a person before their key signs it:
/// each control character, and each character that changes the order or the
/// look of the words around it and shows nothing itself, as its escape,
/// `\u{1b}`, so no words hide others.
fn escaped(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for c in text.chars() {
        let hides = matches!(
            c,
            '\u{ad}'
                | '\u{61c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        );
        if c.is_control() || hides {
            shown.extend(c.escape_unicode());
        } else {
            shown.push(c);
        }
    }
    shown
}

/// A version of an intent in the words that a person reads before their key
/// signs: `<name>@<version>: <subject>`.
fn intent_words(intent: &crate::entry::IntentVersion) -> String {
    format!(
        "{}@{}: {}",
        escaped(&intent.name),
        intent.version,
        escaped(&intent.subject)
    )
}

/// The body of a version of an intent, where it has one, in the words that
/// a person reads before their key signs: each line set in two spaces.
fn body_words(body: Option<&[u8]>) -> String {
    let Some(body) = body else {
        return String::new();
    };
    String::from_utf8_lossy(body)
        .lines()
        .map(|line| format!("  {}\n", escaped(line)))
        .collect()
}

/// What a person's act on an intent does, in the words that their signer
/// tells them before their key signs: the version `words` that it names,
/// its subject and its `body`, and the intents `made` that a split makes,
/// each with its subject.
fn intent_told(
    act: &IntentMove,
    words: &crate::entry::IntentVersion,
    body: Option<&[u8]>,
    made: &[crate::entry::IntentVersion],
) -> String {
    let does = match act {
        IntentMove::Accept { .. } => "accepts",
        IntentMove::Reject => "rejects",
        IntentMove::Split(_) => "splits",
        IntentMove::Done => "marks done",
        IntentMove::Reopen => "reopens",
        IntentMove::Cancel => "cancels",
    };
    let mut told = format!(
        "This act {does} the intent {}\n{}",
        intent_words(words),
        body_words(body)
    );
    if !made.is_empty() {
        told.push_str("It makes these intents:\n");
        for made in made {
            told.push_str(&format!("  {}\n", intent_words(made)));
        }
    }
    told
}

/// A person's answer to a version of an intent that waits, `boom intent
/// accept`, `reject` or `split`, or their mark done, reopen or cancel,
/// `boom intent done`, `reopen` or `cancel`: one entry that boom's judge
/// writes, as it writes a page's, and that their key signs, with `--key`
/// or the key of Boom's settings
/// (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch;
/// a-person-accepts-rejects-or-splits-an-intents-version;
/// an-intent-is-proposed-in-progress-done-or-canceled). The person reads
/// the words that they sign first. Where the cloud does not hold them yet,
/// it waits for the push ([`once_pushed`]). Where the append is refused
/// because the person signed another act meanwhile, it asks the judge
/// again and the key signs again, read up to the same event: that is what
/// the person had read when boom told them the act
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed).
fn intent_act(
    path: &Location,
    act: IntentMove,
    target: &str,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let Some(key) = key else {
        return Err(Failure::refused(format!(
            "only a person acts on an intent: boom intent {} takes the person's --key, or the key in Boom's settings",
            act.as_str()
        )));
    };
    let name = target.split_once('@').map_or(target, |(name, _)| name);
    let scope = Scope {
        intents: std::iter::once(name.to_owned()).collect(),
        ..Scope::default()
    };
    let mut store = Store::open_to_write(path)?;
    let signer = keys.signer(key)?;
    let state = store.state_for(&scope)?;
    let (name, version) = intent_target(&state, &act, target)?;
    let mut asked = act::AskedOfIntent {
        act,
        intent: name.clone(),
        version: version.clone(),
        person: person_of(&state, signer.as_ref(), key)?,
        at: env.clock.now(),
        fixed: store.fixed()?,
    };
    let wait = path.push_wait;
    let mut given = once_pushed(wait, || {
        asked.fixed = store.fixed()?;
        store.read(|db| act::written_of_intent(db, &asked))
    })?;
    let mut again = false;
    let (act, seq, state) = loop {
        let act = match given {
            WrittenOfIntent::Repeats { seq, act } => break (act, seq, store.state_for(&scope)?),
            WrittenOfIntent::ToSign(act) => act,
        };
        let told = if again {
            String::new()
        } else {
            let body = act
                .words
                .body
                .as_deref()
                .map(|body| store.read(|db| store::blob(db, body)))
                .transpose()?;
            intent_told(
                &asked.act,
                &act.words,
                body.as_deref(),
                intents_made(&act.entry.act),
            )
        };
        let signature = store.sign(signer.as_ref(), &told, &act.signed, &[])?;
        match store.append(&act.signed, Some(&signature), &[]) {
            Err(Failure::Refused(why)) if !again && why.contains("signers_last_act") => {
                again = true;
                given = store.read(|db| act::written_of_intent(db, &asked))?;
            }
            appended => {
                let (written, state) = appended?;
                break (act.entry.act, written.seq(), state);
            }
        }
    };
    Ok(intent_act_answer(
        path,
        act.name(),
        seq,
        &state,
        &name,
        &version,
        intents_made(&act),
    ))
}

/// The answer of a version of an intent or of an act on one,
/// `boom-intent-act/1`: the act, its entry, the intent version it names,
/// the version's status, the intent's state after it, and the command
/// with which a person accepts a version that waits.
fn intent_act_answer(
    path: &Location,
    act: &str,
    seq: u64,
    state: &State,
    name: &str,
    version: &str,
    made: &[crate::entry::IntentVersion],
) -> Answer {
    let intent = state.intents.get(name);
    let status = intent
        .and_then(|intent| intent.version(version))
        .map_or("", |held| held.status.as_str());
    let intent_state = intent.map_or(crate::intent::IntentState::Proposed, |intent| intent.state);
    let accept =
        (status == "proposed").then(|| format!("boom intent accept {name}@{version} --key <key>"));
    let mut words = format!(
        "{act} {name}@{version}: the version is {status} and the intent is {}, by entry {seq}\n",
        intent_state.words()
    );
    for made in made {
        words.push_str(&format!(
            "{}@{} is proposed, split from {name}@{version}: {}\n",
            made.name, made.version, made.subject
        ));
    }
    if let Some(accept) = &accept {
        words.push_str(&format!("a person accepts with: {accept}\n"));
    }
    Answer {
        json: json!({
            "format": "boom-intent-act/1",
            "store": path.display().to_string(),
            "act": act,
            "entry": seq,
            "intent": name,
            "version": version,
            "status": status,
            "state": intent_state.as_str(),
            "accept": accept,
        }),
        words,
    }
}

/// The key that `named` names among `person`'s keys: a fingerprint,
/// `SHA256:<base64>`, of a key that they hold or held, or else a public
/// key file.
fn named_key(state: &State, person: &str, named: &str) -> Result<ssh_key::PublicKey, Failure> {
    if !named.starts_with("SHA256:") {
        return sign::read_public_key(Path::new(named));
    }
    let Some(registered) = state.persons.get(person) else {
        return Err(Failure::refused(format!(
            "no person {person} is registered"
        )));
    };
    registered
        .keys
        .iter()
        .find(|held| sign::fingerprint(&held.key) == named)
        .map(|held| held.key.clone())
        .ok_or_else(|| Failure::refused(format!("{person} holds no key {named}")))
}

/// The answer of a key's add or removal, `boom-key/1`: the person, the
/// act, the key, its fingerprint and the entry that holds the act.
fn key_answer(
    path: &Location,
    person: &str,
    added: bool,
    key: &ssh_key::PublicKey,
    seq: u64,
) -> Answer {
    let fingerprint = sign::fingerprint(key);
    let words = if added {
        format!("{person} holds the key {fingerprint}, added by entry {seq}\n")
    } else {
        format!("{person} no longer holds the key {fingerprint}, removed by entry {seq}\n")
    };
    Answer {
        json: json!({
            "format": "boom-key/1",
            "store": path.display().to_string(),
            "person": person,
            "act": if added { "added" } else { "removed" },
            "key": sign::key_line(key),
            "fingerprint": fingerprint,
            "entry": seq,
        }),
        words,
    }
}

/// Each person's keys, or `person`'s, held and removed, from the store's
/// tables, appending nothing: `boom-keys/1`.
fn key_show(path: &Location, person: Option<&str>) -> Result<Answer, Failure> {
    let state = Store::open(path)?.state_for(&Scope::default())?;
    let mut persons: Vec<&judge::Person> = match person {
        Some(name) => vec![state
            .persons
            .get(name)
            .ok_or_else(|| Failure::refused(format!("no person {name} is registered")))?],
        None => state.persons.values().collect(),
    };
    persons.sort_by_key(|person| person.registered_in);
    let mut words = String::new();
    let mut listed = Vec::with_capacity(persons.len());
    for person in persons {
        let owner = if person.owner { ", an owner" } else { "" };
        words.push_str(&format!("{}{owner}\n", person.name));
        let mut held = Vec::with_capacity(person.keys.len());
        for key in &person.keys {
            let kind = key.key.algorithm().as_str().to_owned();
            let fingerprint = sign::fingerprint(&key.key);
            let how = if key.added_in == person.registered_in {
                "registered"
            } else {
                "added"
            };
            words.push_str(&format!(
                "  {kind} {fingerprint}, {how} by entry {}{}\n",
                key.added_in,
                key.removed_in.map_or(String::new(), |removed| format!(
                    ", removed by entry {removed}"
                ))
            ));
            held.push(json!({
                "key": sign::key_line(&key.key),
                "type": kind,
                "fingerprint": fingerprint,
                "added_in": key.added_in,
                "removed_in": key.removed_in,
            }));
        }
        listed.push(json!({
            "person": person.name,
            "owner": person.owner,
            "keys": held,
        }));
    }
    Ok(Answer {
        json: json!({"format": "boom-keys/1", "persons": listed}),
        words,
    })
}

/// How the two contexts of a relationship relate, as `boom propose
/// relationship` takes it
/// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).
#[derive(clap::Args, Debug, Clone, Default)]
struct Relating {
    /// For a relationship, its pattern of domain-driven design. A
    /// partnership and a shared kernel join two equals, each named with
    /// --between; each other pattern names --upstream and --downstream.
    #[arg(long, value_name = "PATTERN")]
    pattern: Option<Pattern>,
    /// For a partnership or a shared kernel, one of its two contexts,
    /// `<name>` or `<name>@<version>` of a context of the store; two
    /// times. A name stores its accepted version, or its newest where none
    /// is accepted.
    #[arg(long, value_name = "CONTEXT")]
    between: Vec<String>,
    /// For a relationship of another pattern, the context whose changes
    /// reach the other, named as --between names one.
    #[arg(long, value_name = "CONTEXT")]
    upstream: Option<String>,
    /// The context that the changes of the upstream context reach, named
    /// as --between names one.
    #[arg(long, value_name = "CONTEXT")]
    downstream: Option<String>,
    /// What the upstream context does for the other; any number of times.
    /// The role that the pattern names is added.
    #[arg(long = "upstream-role", value_name = "ROLE")]
    upstream_roles: Vec<UpstreamRole>,
    /// How the downstream context takes what reaches it; any number of
    /// times, and one at least. The role that the pattern names is added.
    #[arg(long = "downstream-role", value_name = "ROLE")]
    downstream_roles: Vec<DownstreamRole>,
    /// For a relationship, a term that crosses it and the one of its two
    /// contexts that defines the term, `<term>=<context>`; any number of
    /// times. The term is `<name>`, the term of that context, else of a
    /// repository of it, else of the whole system, or `<name>@<version>`.
    #[arg(long = "term", value_name = "TERM=CONTEXT")]
    terms: Vec<String>,
}

impl Relating {
    /// Each flag given, with what it says of a relationship.
    fn given(&self) -> Vec<(&'static str, &'static str)> {
        [
            (self.pattern.is_some(), "pattern", "names a pattern"),
            (!self.between.is_empty(), "between", "joins two equals"),
            (
                self.upstream.is_some(),
                "upstream",
                "names an upstream context",
            ),
            (
                self.downstream.is_some(),
                "downstream",
                "names a downstream context",
            ),
            (
                !self.upstream_roles.is_empty(),
                "upstream-role",
                "names the roles of a side",
            ),
            (
                !self.downstream_roles.is_empty(),
                "downstream-role",
                "names the roles of a side",
            ),
            (
                !self.terms.is_empty(),
                "term",
                "names the terms that cross it",
            ),
        ]
        .into_iter()
        .filter(|(given, ..)| *given)
        .map(|(_, flag, what)| (flag, what))
        .collect()
    }

    /// The contexts that it names, as given.
    fn contexts(&self) -> impl Iterator<Item = &String> {
        self.between
            .iter()
            .chain(&self.upstream)
            .chain(&self.downstream)
    }

    /// Each `--term`, its term and its context, as given.
    fn crossings(&self) -> Result<Vec<(String, String)>, Failure> {
        self.terms
            .iter()
            .map(|given| match given.split_once('=') {
                Some((term, context)) if !term.is_empty() && !context.is_empty() => {
                    Ok((term.to_owned(), context.to_owned()))
                }
                _ => Err(Failure::refused(format!(
                    "a term that crosses names the context that defines it, <term>=<context>: --term {given} does not"
                ))),
            })
            .collect()
    }
}

/// A proposal's arguments.
struct Proposed {
    kind: Kind,
    name: String,
    statement: String,
    amends: Option<String>,
    body: Option<PathBuf>,
    provenance: Option<String>,
    repositories: Vec<String>,
    contexts: Vec<String>,
    system: bool,
    replaces: Vec<String>,
    source: Vec<String>,
    changes: Vec<String>,
    origin: Vec<String>,
    paths: Vec<String>,
    testing_tier: Option<TestingTier>,
    planning_tier: Option<PlanningTier>,
    includes: Vec<String>,
    answers: Vec<String>,
    view: Option<String>,
    narratives: Vec<String>,
    cause: Option<String>,
    /// The intents it came from, each `<name>` or `<name>@<version>`, as
    /// given.
    intents: Vec<String>,
    /// Whether it says that it serves no intent.
    no_intent: bool,
    /// How the two contexts of a relationship relate, as given.
    relating: Relating,
    /// The accepted version of each claim it supersedes, with its reason,
    /// in the order given.
    supersedes: Vec<crate::claim::Supersession>,
    /// The fingerprint of a body that the store keeps, which the version
    /// takes where `body` names no file: the body that `boom supersede`
    /// copies.
    kept_body: Option<String>,
    /// Whether `statement` is the one that `boom supersede` copies.
    kept_statement: bool,
}

impl Proposed {
    /// Whether it names what it binds: a repository, a context or the
    /// whole system.
    fn names_its_binding(&self) -> bool {
        !self.repositories.is_empty() || !self.contexts.is_empty() || self.system
    }
}

/// The edge to a claim that `--<flag> <given>` names, as an entry stores
/// it, `<name>@<version>`: for a name, its claim's accepted version, or
/// its newest where none is accepted
/// (a-link-remembers-the-version-it-meant).
fn resolve_edge(state: &State, flag: &str, given: &str) -> Result<String, Failure> {
    let (name, version) = match given.split_once('@') {
        Some((name, version)) => (name, Some(version)),
        None => (given, None),
    };
    if crate::claim::check_name(name).is_err() || version.is_some_and(str::is_empty) {
        return Err(Failure::refused(format!(
            "an edge names a claim of the store, <name> or <name>@<version>: --{flag} {given} does not"
        )));
    }
    let claims = state.named(name);
    if claims.is_empty() {
        return Err(Failure::refused(format!(
            "no claim has the name {name}: --{flag} {given} names a claim of the store"
        )));
    }
    if let Some(version) = version {
        return match state.holding(name, version) {
            Some(_) => Ok(format!("{name}@{version}")),
            None => Err(Failure::refused(format!(
                "the claim {name} has no version {version}: --{flag} {given}"
            ))),
        };
    }
    let [claim] = claims.as_slice() else {
        return Err(Failure::refused(format!(
            "the word {name} has a term in several repositories: name the version, --{flag} {name}@<version>"
        )));
    };
    let meant = claim
        .standing
        .clone()
        .or_else(|| {
            claim
                .versions
                .last()
                .map(|version| version.proposal.version.clone())
        })
        .ok_or_else(|| Failure::not_run(format!("the claim {name} has no version")))?;
    Ok(format!("{name}@{meant}"))
}

/// Each edge of `given` resolved, each one time, in the order given.
fn resolve_edges(state: &State, flag: &str, given: &[String]) -> Result<Vec<String>, Failure> {
    let resolved = given
        .iter()
        .map(|edge| resolve_edge(state, flag, edge))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(crate::claim::once(&resolved))
}

/// Refuses a flag of a relationship on another kind, and a relationship
/// whose flags are not those of its pattern.
fn check_relating(proposed: &Proposed) -> Result<(), Failure> {
    let relating = &proposed.relating;
    if proposed.kind != Kind::Relationship {
        return match relating.given().first() {
            Some((flag, what)) => Err(Failure::refused(format!(
                "only a relationship {what}: {} is proposed as {} {}, with --{flag}",
                proposed.name,
                crate::claim::article(proposed.kind),
                proposed.kind.as_str()
            ))),
            None => Ok(()),
        };
    }
    let Some(pattern) = relating.pattern else {
        return Err(Failure::refused(format!(
            "a relationship names one pattern, with --pattern: {}",
            crate::relationship::patterns_words()
        )));
    };
    if pattern.joins_equals() {
        if let Some((flag, _)) = relating
            .given()
            .iter()
            .find(|(flag, _)| flag.contains("stream"))
        {
            return Err(Failure::refused(format!(
                "a {} joins two equals, each named with --between: it takes no --{flag}",
                pattern.words()
            )));
        }
        if relating.between.len() != 2 {
            return Err(Failure::refused(format!(
                "a {} joins two contexts, each named with --between: {} given",
                pattern.words(),
                match relating.between.len() {
                    0 => "none is".to_owned(),
                    1 => "1 is".to_owned(),
                    n => format!("{n} are"),
                }
            )));
        }
        return Ok(());
    }
    if !relating.between.is_empty() {
        return Err(Failure::refused(format!(
            "a relationship of the pattern {} names an upstream and a downstream context, --upstream and --downstream, and takes no --between",
            pattern.as_str()
        )));
    }
    for (side, given) in [
        ("upstream", &relating.upstream),
        ("downstream", &relating.downstream),
    ] {
        if given.is_none() {
            return Err(Failure::refused(format!(
                "the relationship {} names no {side} context: the pattern {} takes --{side}",
                proposed.name,
                pattern.as_str()
            )));
        }
    }
    Ok(())
}

/// How the contexts of a proposed relationship relate, as an entry stores
/// it: each context at the version that its name means, two equals by
/// name, the pattern's own role added to its side, and each of `crossings`,
/// a term and its context as given. None for another kind.
fn resolve_relationship(
    state: &State,
    proposed: &Proposed,
    crossings: &[(String, String)],
) -> Result<Option<Relationship>, Failure> {
    let relating = &proposed.relating;
    let (Kind::Relationship, Some(pattern)) = (proposed.kind, relating.pattern) else {
        return Ok(None);
    };
    let parties =
        if let (Some(upstream), Some(downstream)) = (&relating.upstream, &relating.downstream) {
            Parties::Sides {
                upstream: Side {
                    context: resolve_context(state, "upstream", upstream)?,
                    roles: roles(&relating.upstream_roles, pattern.upstream_role()),
                },
                downstream: Side {
                    context: resolve_context(state, "downstream", downstream)?,
                    roles: roles(&relating.downstream_roles, pattern.downstream_role()),
                },
            }
        } else {
            let mut equals = relating
                .between
                .iter()
                .map(|given| resolve_context(state, "between", given))
                .collect::<Result<Vec<_>, _>>()?;
            // By name, then by version: `a-b@` sorts before `a@` as text.
            equals.sort_by(|one, other| one.split('@').cmp(other.split('@')));
            Parties::Equals(equals)
        };
    let mut relationship = Relationship {
        pattern,
        parties,
        terms: Vec::new(),
    };
    for (term, given) in crossings {
        let defines = relationship
            .contexts()
            .into_iter()
            .find(|stored| {
                *stored == given || stored.split_once('@').is_some_and(|(name, _)| name == given)
            })
            .map(str::to_owned)
            .ok_or_else(|| {
                Failure::refused(format!(
                    "{given} is neither of the relationship's contexts, and one of the two defines each term that crosses: --term {term}={given}"
                ))
            })?;
        let term = resolve_term(state, term, &defines)?;
        relationship.terms.push(Crossing {
            term,
            context: defines,
        });
    }
    Ok(Some(relationship))
}

/// The term that `--term <given>=<context>` names, as an entry stores it,
/// `<name>@<version>`: for a name, the term of `context`,
/// `<name>@<version>`, else of a repository of it, else of the whole
/// system, at its accepted version, or its newest where none is accepted.
fn resolve_term(state: &State, given: &str, context: &str) -> Result<String, Failure> {
    if given.contains('@') {
        return resolve_edge(state, "term", given);
    }
    let claims = state.named(given);
    let Some(first) = claims.first() else {
        return Err(Failure::refused(format!(
            "no claim has the name {given}: --term names a term of the store"
        )));
    };
    if first.kind != Kind::Term {
        return Err(Failure::refused(format!(
            "{given} is not a term: it is {} {}, and --term names a term",
            crate::claim::article(first.kind),
            first.kind.as_str()
        )));
    }
    let repositories: &[String] = context
        .split_once('@')
        .and_then(|(name, version)| state.holding(name, version)?.version(version))
        .map_or(&[], |version| &version.repositories);
    let defines = context.split_once('@').map_or(context, |(name, _)| name);
    let of_context: Vec<_> = claims
        .iter()
        .filter(|claim| claim.binding.context() == Some(defines))
        .collect();
    let own = if of_context.is_empty() {
        claims
            .iter()
            .filter(|claim| {
                claim
                    .binding
                    .repository()
                    .is_some_and(|name| repositories.iter().any(|repository| repository == name))
            })
            .collect()
    } else {
        of_context
    };
    let claim = match own.as_slice() {
        [claim] => claim,
        [] => claims
            .iter()
            .find(|claim| claim.binding == Binding::System)
            .ok_or_else(|| {
                Failure::refused(format!(
                    "{given} is no term of {defines}, of {} or of the whole system: name its version, --term {given}@<version>=<context>",
                    crate::repository::words(repositories)
                ))
            })?,
        _ => {
            return Err(Failure::refused(format!(
                "the word {given} has a term in several repositories of the context: name its version, --term {given}@<version>=<context>"
            )))
        }
    };
    let version = claim
        .standing
        .as_deref()
        .or_else(|| {
            claim
                .versions
                .last()
                .map(|version| version.proposal.version.as_str())
        })
        .ok_or_else(|| Failure::not_run(format!("the term {given} has no version")))?;
    Ok(format!("{given}@{version}"))
}

/// The version of `intent` that new work takes: the intent's words, or its
/// newest version where none of its versions is accepted
/// (an-intent-has-versions-and-work-keeps-the-version-it-started-with).
fn newest_of(intent: &Intent) -> String {
    intent
        .words
        .clone()
        .or_else(|| intent.head().map(|held| held.intent.version.clone()))
        .or_else(|| {
            intent
                .versions
                .last()
                .map(|held| held.intent.version.clone())
        })
        .unwrap_or_default()
}

/// The intent versions that `--intent` names, as an entry stores them,
/// `<name>@<version>`, each one time in the order first given: for a name,
/// the intent's words, or its newest version where none of its versions
/// is accepted (everything-done-for-an-intent-names-it-by-version).
fn resolve_intents(state: &State, given: &[String]) -> Result<Vec<String>, Failure> {
    let mut resolved: Vec<String> = Vec::with_capacity(given.len());
    for one in given {
        let stored = if one.contains('@') {
            one.clone()
        } else {
            let intent = state
                .intents
                .get(one)
                .ok_or_else(|| Failure::refused(format!("no intent holds the name {one}")))?;
            format!("{one}@{}", newest_of(intent))
        };
        if !resolved.contains(&stored) {
            resolved.push(stored);
        }
    }
    Ok(resolved)
}

/// The intents that a proposed version serves, and where they came from.
struct Served {
    /// Each intent version, `<name>@<version>`, in order.
    intents: Vec<String>,
    /// `proposal` where the proposal names them or says that it serves
    /// none, `base` where the version that it amends gave them, and none
    /// for a first version that names no intent.
    from: Option<&'static str>,
    /// Each intent version of the base that the version does not serve,
    /// since a person ended the intent, with the intent's state.
    left: Vec<(String, IntentState)>,
    /// What the answer says of them, one line each.
    lines: Vec<String>,
}

/// The intents that the version `proposed` serves: those that it names;
/// none, where it says so; else those that the version it amends serves,
/// each at its newest version, but for an intent that is done or canceled,
/// or that an answer ended (everything-done-for-an-intent-names-it-by-version).
fn served(state: &State, proposed: &Proposed) -> Result<Served, Failure> {
    let mut served = Served {
        intents: Vec::new(),
        from: None,
        left: Vec::new(),
        lines: Vec::new(),
    };
    if proposed.no_intent {
        served.from = Some("proposal");
        served
            .lines
            .push("it serves no intent: the proposal says so".to_owned());
        return Ok(served);
    }
    if !proposed.intents.is_empty() {
        served.from = Some("proposal");
        served.intents = resolve_intents(state, &proposed.intents)?;
        served.lines = served
            .intents
            .iter()
            .map(|intent| format!("intent: {intent}, which the proposal names"))
            .collect();
        return Ok(served);
    }
    let Some(base) = &proposed.amends else {
        served.lines.push(
            "it serves no intent: it is a first version, and the proposal names none; --intent names one"
                .to_owned(),
        );
        return Ok(served);
    };
    served.from = Some("base");
    let before = format!("{}@{base}", proposed.name);
    // The judge refuses a base that the claim does not have.
    let of_base = state
        .holding(&proposed.name, base)
        .and_then(|claim| claim.version(base))
        .map_or(&[][..], |version| &version.proposal.intents);
    for stored in of_base {
        let name = stored
            .split_once('@')
            .map_or(stored.as_str(), |(name, _)| name);
        let intent = state.intents.get(name).ok_or_else(|| {
            Failure::not_run(format!(
                "the store holds no intent {name}, which {before} serves"
            ))
        })?;
        match intent.state {
            IntentState::Proposed | IntentState::InProgress => {
                let newest = format!("{name}@{}", newest_of(intent));
                served.lines.push(format!(
                    "intent: {newest}, carried over from {before}, which serves {stored}"
                ));
                served.intents.push(newest);
            }
            IntentState::Done
            | IntentState::Canceled
            | IntentState::Rejected
            | IntentState::Split => {
                served.lines.push(format!(
                    "not carried over from {before}: {stored}, whose intent is {}",
                    intent.state.words()
                ));
                served.left.push((stored.clone(), intent.state));
            }
        }
    }
    if served.intents.is_empty() {
        served.lines.push(if served.left.is_empty() {
            format!(
                "it serves no intent: the version before it, {before}, serves none; --intent names one"
            )
        } else {
            format!(
                "it serves no intent: each one of the version before it, {before}, has ended; --intent names one"
            )
        });
    }
    Ok(served)
}

/// The origins `--origin` names, each one time, in the order given,
/// with the bytes of each file boom keeps (a-claim-links-to-its-origin).
fn origins(given: &[String]) -> Result<(Vec<Origin>, Vec<Vec<u8>>), Failure> {
    let mut kept = Vec::new();
    let mut files = Vec::new();
    for origin in given {
        if origin.starts_with(crate::claim::GIT) {
            kept.push(Origin::git(origin).map_err(Failure::Refused)?);
            continue;
        }
        if origin.starts_with(crate::claim::ELABORATION) {
            kept.push(Origin::elaboration(origin).map_err(Failure::Refused)?);
            continue;
        }
        let file = Path::new(origin);
        let bytes = std::fs::read(file).map_err(|error| {
            Failure::refused(format!(
                "the origin {origin} cannot be read: {error}; an origin is a file, git:<repository>@<commit>:<path> or elaboration:<repository>/<name>"
            ))
        })?;
        let name = file
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| Failure::refused(format!("the origin {origin} names no file")))?;
        let origin = Origin::File {
            name: name.to_owned(),
            fingerprint: crate::sha256_hex(&bytes),
        };
        origin.check().map_err(Failure::Refused)?;
        kept.push(origin);
        files.push(bytes);
    }
    Ok((crate::claim::once(&kept), files))
}

/// The context that `--<flag> <given>` names, as an entry stores it,
/// `<name>@<version>`: for a name, the accepted version of the context, or
/// its newest where none is accepted.
fn resolve_context(state: &State, flag: &str, given: &str) -> Result<String, Failure> {
    let (name, version) = match given.split_once('@') {
        Some((name, version)) => (name, Some(version)),
        None => (given, None),
    };
    if crate::claim::check_name(name).is_err() || version.is_some_and(str::is_empty) {
        return Err(Failure::refused(format!(
            "--{flag} names a context of the store, <name> or <name>@<version>: {given} does not"
        )));
    }
    let Some(claim) = state.named(name).first().copied() else {
        return Err(Failure::refused(format!(
            "no claim has the name {name}: --{flag} {given} names a context of the store"
        )));
    };
    if claim.kind != Kind::Context {
        return Err(Failure::refused(format!(
            "{name} is not a context: it is {} {}, and --{flag} names a context",
            crate::claim::article(claim.kind),
            claim.kind.as_str()
        )));
    }
    let meant = match version {
        Some(version) if claim.version(version).is_some() => version.to_owned(),
        Some(version) => {
            return Err(Failure::refused(format!(
                "the context {name} has no version {version}: --{flag} {given}"
            )))
        }
        None => claim
            .standing
            .clone()
            .or_else(|| {
                claim
                    .versions
                    .last()
                    .map(|version| version.proposal.version.clone())
            })
            .ok_or_else(|| Failure::not_run(format!("the context {name} has no version")))?,
    };
    Ok(format!("{name}@{meant}"))
}

/// The bindings that `given` names, sorted by name, each name one time.
fn resolve_contexts(state: &State, given: &[String]) -> Result<Vec<String>, Failure> {
    let mut resolved = given
        .iter()
        .map(|context| resolve_context(state, "context", context))
        .collect::<Result<Vec<_>, _>>()?;
    resolved.sort();
    resolved.dedup();
    let names = context::names(&resolved);
    if let Some(pair) = names.windows(2).find(|pair| pair[0] == pair[1]) {
        return Err(Failure::refused(format!(
            "a version binds each context one time: --context names two versions of {}",
            pair[0]
        )));
    }
    Ok(resolved)
}

/// What a proposal binds: for a context, the repositories of its globs;
/// for a relationship, those of its two contexts;
/// else the repositories and the contexts it names; else, with
/// `--system`, the whole system; else, for an amendment, the repositories
/// of its base and the contexts of its base by name, each at its accepted
/// version now, else its newest; else the repository `declared`; else the
/// whole system.
fn attachment(
    proposed: &Proposed,
    relationship: Option<&Relationship>,
    declared: Option<&str>,
    state: &State,
) -> Result<Option<Attach>, Failure> {
    let made = |repositories: Vec<String>, contexts: Vec<String>| {
        (!repositories.is_empty() || !contexts.is_empty()).then_some(Attach {
            repositories,
            contexts,
        })
    };
    if proposed.kind == Kind::Context {
        return Ok(made(context::repositories(&proposed.paths), Vec::new()));
    }
    // A relationship binds the repositories of the two contexts at the
    // versions that it names.
    if let Some(relationship) = relationship {
        let mut repositories: Vec<String> = relationship
            .contexts()
            .into_iter()
            .filter_map(|stored| stored.split_once('@'))
            .filter_map(|(name, version)| state.holding(name, version)?.version(version))
            .flat_map(|version| version.repositories.iter().cloned())
            .collect();
        repositories.sort();
        repositories.dedup();
        return Ok(made(repositories, Vec::new()));
    }
    // An outline binds the whole system, wherever it is proposed.
    if proposed.kind == Kind::Outline {
        return Ok(None);
    }
    if !proposed.repositories.is_empty() || !proposed.contexts.is_empty() {
        let mut repositories = proposed.repositories.clone();
        repositories.sort();
        repositories.dedup();
        return Ok(made(
            repositories,
            resolve_contexts(state, &proposed.contexts)?,
        ));
    }
    if proposed.system {
        return Ok(None);
    }
    if let Some(base) = &proposed.amends {
        let Some(base) = state
            .holding(&proposed.name, base)
            .and_then(|claim| claim.version(base))
        else {
            // The judge refuses a base the claim does not have.
            return Ok(None);
        };
        let names: Vec<String> = context::names(&base.contexts)
            .into_iter()
            .map(str::to_owned)
            .collect();
        return Ok(made(
            base.repositories.clone(),
            resolve_contexts(state, &names)?,
        ));
    }
    Ok(declared.and_then(|name| made(vec![name.to_owned()], Vec::new())))
}

fn propose(
    path: &Location,
    mut proposed: Proposed,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    if key.is_none()
        && proposed
            .provenance
            .as_deref()
            .is_none_or(|p| p.trim().is_empty())
    {
        return Err(Failure::refused(
            "an agent's proposal names its provenance, with --provenance; a person's is signed, with --key",
        ));
    }
    let mut store = Store::open_to_write(path)?;
    let body = match &proposed.body {
        Some(file) => {
            let bytes = std::fs::read(file).map_err(|error| {
                Failure::refused(format!(
                    "the body {} cannot be read: {error}",
                    file.display()
                ))
            })?;
            if std::str::from_utf8(&bytes).is_err() {
                if proposed.kind == Kind::Narrative {
                    return Err(Failure::refused(format!(
                        "the body of a narrative is UTF-8 text: {} is not",
                        file.display()
                    )));
                }
                return Err(Failure::refused(format!(
                    "a body is text: {} is not UTF-8",
                    file.display()
                )));
            }
            Some(bytes)
        }
        None => None,
    };
    // An outline's body is its layout, and the narratives that it lists
    // under its headings follow those given with --narrative, in the order
    // of the text.
    if let (Kind::Outline, Some(bytes)) = (proposed.kind, &body) {
        let text = std::str::from_utf8(bytes).expect("the body is UTF-8");
        let layout = crate::layout::Layout::read(text).map_err(Failure::Refused)?;
        proposed
            .narratives
            .extend(layout.pages.into_iter().map(|page| page.name));
    }
    // A narrative's images are read beside its body, and the body that
    // boom keeps names each by its blob
    // (a-narratives-images-are-blobs-signed-with-its-body).
    let kept = match (&proposed.body, &body) {
        (Some(file), Some(bytes)) if proposed.kind == Kind::Narrative => {
            let text = std::str::from_utf8(bytes).expect("the body is UTF-8");
            Some(images_beside(&mut store, file, text)?)
        }
        _ => None,
    };
    let body = match &kept {
        Some(kept) => Some(kept.body.clone().into_bytes()),
        None => body,
    };
    let images = kept
        .as_ref()
        .map(|kept| kept.images.clone())
        .unwrap_or_default();
    let plan_words = plan_words_of(&proposed.statement, body.as_deref())?;
    // New words of a decision hold the parts of one, and those of an
    // invariant a rule alone. Words that `boom supersede` copies from an
    // accepted version stay as they are, and the judge holds no entry to
    // either.
    let text = body
        .as_deref()
        .and_then(|bytes| std::str::from_utf8(bytes).ok());
    let mut advice: Vec<String> = Vec::new();
    match proposed.kind {
        Kind::Decision if proposed.kept_body.is_none() => {
            if let Some(refusal) = crate::decision::refusal(&proposed.name, text) {
                return Err(Failure::Refused(refusal));
            }
            advice.extend(text.and_then(crate::decision::advice_on_decision));
        }
        Kind::Invariant => {
            let statement = (!proposed.kept_statement).then_some(proposed.statement.as_str());
            if let Some(refusal) = crate::rule::refusal(&proposed.name, statement, text) {
                return Err(Failure::Refused(refusal));
            }
        }
        _ => {}
    }
    match proposed.kind {
        Kind::Context if proposed.names_its_binding() => {
            return Err(Failure::refused(
                "a context binds the repositories of its globs: boom propose context takes no --repository, --system or --context",
            ))
        }
        Kind::Outline if !proposed.repositories.is_empty() || !proposed.contexts.is_empty() => {
            return Err(Failure::refused(
                "an outline binds the whole system: boom propose outline takes no --repository or --context",
            ))
        }
        // What the judge asks of a term's entry, before the store is
        // written: one context, one repository or the whole system.
        Kind::Term => {
            let each = |given: &[String]| -> Vec<String> {
                let mut names: Vec<String> = context::names(given)
                    .into_iter()
                    .map(str::to_owned)
                    .collect();
                names.sort();
                names.dedup();
                names
            };
            Binding::of_term(
                &proposed.name,
                &each(&proposed.repositories),
                &each(&proposed.contexts),
            )
            .map_err(Failure::Refused)?;
        }
        Kind::Relationship if proposed.names_its_binding() => {
            return Err(Failure::refused(format!(
                "{}: boom propose relationship takes no --repository, --system or --context",
                judge::BINDS_ITS_CONTEXTS
            )))
        }
        Kind::Context => {}
        kind if !proposed.paths.is_empty() => {
            return Err(Failure::refused(format!(
                "only a context owns paths: {} is proposed as {} {}, with --path",
                proposed.name,
                crate::claim::article(kind),
                kind.as_str()
            )))
        }
        _ => {}
    }
    check_tier_given(&proposed, proposed.testing_tier)?;
    check_tier_given(&proposed, proposed.planning_tier)?;
    check_relating(&proposed)?;
    let declared = if !proposed.names_its_binding()
        && proposed.amends.is_none()
        && proposed.kind != Kind::Context
        && proposed.kind != Kind::Outline
        && proposed.kind != Kind::Relationship
    {
        session_repository(path, None, env)?
    } else {
        None
    };
    // A term binds the whole system only where --system says so: in a
    // folder of no repository, a first term that names no binding is
    // refused.
    if proposed.kind == Kind::Term
        && !proposed.names_its_binding()
        && proposed.amends.is_none()
        && declared.is_none()
    {
        return Err(Failure::refused(format!(
            "{}: {} names none, and its folder is of no repository; name it with --context, --repository or --system",
            crate::claim::TERM_BINDS_ONE,
            proposed.name
        )));
    }
    if !proposed.changes.is_empty() && proposed.kind != Kind::Decision {
        return Err(Failure::refused(format!(
            "only a decision changes claims: {} is proposed as {} {}, with --changes",
            proposed.name,
            crate::claim::article(proposed.kind),
            proposed.kind.as_str()
        )));
    }
    if proposed.kind != Kind::Narrative && !proposed.includes.is_empty() {
        return Err(Failure::refused(format!(
            "only a narrative includes claims: {} is proposed as {} {}, with --includes",
            proposed.name,
            crate::claim::article(proposed.kind),
            proposed.kind.as_str()
        )));
    }
    if proposed.kind == Kind::Outline {
        let mut held: Vec<&str> = Vec::with_capacity(proposed.narratives.len());
        for given in &proposed.narratives {
            let name = given
                .split_once('@')
                .map_or(given.as_str(), |(name, _)| name);
            if held.contains(&name) {
                return Err(Failure::refused(format!(
                    "the outline holds {name} two times: --narrative and the headings of --body name each narrative one time"
                )));
            }
            held.push(name);
        }
    } else {
        for (flag, given, what) in [
            (
                "narrative",
                !proposed.narratives.is_empty(),
                "holds narratives",
            ),
            ("view", proposed.view.is_some(), "names a view"),
        ] {
            if given {
                return Err(Failure::refused(format!(
                    "only an outline {what}: {} is proposed as {} {}, with --{flag}",
                    proposed.name,
                    crate::claim::article(proposed.kind),
                    proposed.kind.as_str()
                )));
            }
        }
    }
    let answers = proposed
        .answers
        .iter()
        .map(|given| crate::claim::Answer::parse(given).map_err(Failure::Refused))
        .collect::<Result<Vec<_>, _>>()?;
    let correlation = env.correlation()?;
    if correlation.is_some() {
        if let Some(named) = proposed
            .origin
            .iter()
            .find(|origin| origin.starts_with(crate::claim::ELABORATION))
        {
            return Err(Failure::refused(format!(
                "the correlation id of {CORRELATION} names the elaboration of this version: propose it without --origin {named}"
            )));
        }
    }
    let (origin, files) = origins(&proposed.origin)?;
    // A version that supersedes is an event of version 8, whose origin
    // names a file or a commit.
    if !proposed.supersedes.is_empty()
        && origin
            .iter()
            .any(|origin| matches!(origin, Origin::Elaboration { .. }))
    {
        return Err(Failure::refused(
            "a version that supersedes names no elaboration as its origin: leave --origin elaboration:... out",
        ));
    }
    let crossings = proposed.relating.crossings()?;
    let terms_given: Vec<String> = crossings.iter().map(|(term, _)| term.clone()).collect();
    let signer = key.map(|key| keys.signer(key)).transpose()?;
    // The claims the edges and the contexts name are read with the
    // claim, for the judge to find the versions they mean. An amendment
    // that names nothing binds the contexts of its base, which are read
    // first.
    let mut scope = Scope::names(
        std::iter::once(proposed.name.as_str())
            .chain(
                proposed
                    .source
                    .iter()
                    .chain(&proposed.changes)
                    .chain(&proposed.contexts)
                    .chain(&proposed.includes)
                    .chain(&proposed.narratives)
                    .chain(&proposed.cause)
                    .chain(proposed.relating.contexts())
                    .chain(&terms_given)
                    .chain(proposed.supersedes.iter().map(|one| &one.claim))
                    .map(|edge| edge.split_once('@').map_or(edge.as_str(), |(name, _)| name)),
            )
            .map(str::to_owned),
    );
    // The other relationships of the two contexts, by which the judge finds
    // a term that crosses already.
    if proposed.kind == Kind::Relationship {
        let mut pair: Vec<String> = proposed
            .relating
            .contexts()
            .map(|given| {
                given
                    .split_once('@')
                    .map_or(given.as_str(), |(name, _)| name)
            })
            .map(str::to_owned)
            .collect();
        pair.sort();
        scope.pairs.insert(pair);
    }
    // The judge reads each outline for the one book of a store, and each
    // intent that the version names.
    scope.outlines = proposed.kind == Kind::Outline;
    scope.intents.extend(proposed.intents.iter().map(|given| {
        given
            .split_once('@')
            .map_or(given.as_str(), |(name, _)| name)
            .to_owned()
    }));
    scope
        .notes
        .extend(answers.iter().map(|answer| answer.note.clone()));
    if let (Some(base), false) = (&proposed.amends, proposed.names_its_binding()) {
        let bound = store.read(|conn| store::contexts_of(conn, &proposed.name, base))?;
        scope
            .names
            .extend(context::names(&bound).into_iter().map(str::to_owned));
    }
    // A version that names no intent serves those of its base, which are
    // read first.
    if let (Some(base), true, false) = (
        &proposed.amends,
        proposed.intents.is_empty(),
        proposed.no_intent,
    ) {
        scope
            .intents
            .extend(store.read(|conn| store::intents_of(conn, &proposed.name, base))?);
    }
    let mut blobs: Vec<&[u8]> = body.as_deref().into_iter().collect();
    blobs.extend(files.iter().map(Vec::as_slice));
    if let Some(kept) = &kept {
        blobs.extend(kept.read.iter().map(|image| image.bytes.as_slice()));
    }
    let body_fingerprint = body
        .as_deref()
        .map(crate::sha256_hex)
        .or_else(|| proposed.kept_body.clone());
    // The version is made with what it binds: a term's version is the
    // fingerprint of its binding too. What the judge refuses of a binding
    // it refuses of the entry, whatever version it has.
    let binding_of = |attach: Option<&Attach>| {
        Binding::of_term(
            &proposed.name,
            judge::repositories(attach),
            judge::contexts(attach),
        )
        .unwrap_or_default()
    };
    let version_without_edges = |attach: Option<&Attach>| {
        if proposed.kind == Kind::Context {
            return Proposal::context(
                &proposed.name,
                &proposed.statement,
                body_fingerprint.clone(),
                proposed.amends.clone(),
                &proposed.paths,
            )
            .giving_tiers(proposed.testing_tier, proposed.planning_tier);
        }
        if proposed.kind == Kind::Term {
            return Proposal::term(
                &proposed.name,
                &proposed.statement,
                body_fingerprint.clone(),
                proposed.amends.clone(),
                &binding_of(attach),
                &proposed.replaces,
            );
        }
        // Another kind with old words is refused by the judge, which
        // reads them from the version.
        let mut proposal = Proposal::new(
            proposed.kind,
            &proposed.name,
            &proposed.statement,
            Vec::new(),
            body_fingerprint.clone(),
            proposed.amends.clone(),
            None,
        );
        proposal.replaces = crate::claim::replaces(&proposed.replaces);
        proposal.view.clone_from(&proposed.view);
        proposal.images.clone_from(&images);
        proposal.version = proposal.fingerprint(None);
        proposal
    };
    // The edges are part of its content, so a person signs them.
    let version_of = |attach: Option<&Attach>,
                      edges: [Vec<String>; 5],
                      cause: Option<String>,
                      relationship: Option<Relationship>| {
        let mut proposal = version_without_edges(attach);
        let [source, changes, includes, narratives, intents] = edges;
        if source.is_empty()
            && changes.is_empty()
            && origin.is_empty()
            && includes.is_empty()
            && answers.is_empty()
            && narratives.is_empty()
            && intents.is_empty()
            && cause.is_none()
            && relationship.is_none()
            && proposed.supersedes.is_empty()
        {
            return proposal;
        }
        proposal.intents = intents;
        proposal.cause = cause;
        proposal.relationship = relationship;
        proposal.supersedes = (!proposed.supersedes.is_empty())
            .then(|| crate::claim::Supersedes::List(proposed.supersedes.clone()));
        proposal.source = source;
        proposal.changes = changes;
        proposal.origin = origin.clone();
        proposal.includes = includes;
        proposal.answers = answers.clone();
        proposal.narratives = narratives;
        let term = (proposed.kind == Kind::Term).then(|| binding_of(attach));
        proposal.version = proposal.fingerprint(term.as_ref());
        proposal
    };
    let mut made = None;
    let (written, state) = write(&mut store, &scope, signer.as_deref(), &blobs, |state| {
        let actor = match (&signer, key) {
            (Some(signer), Some(key)) => Actor::Person(person_of(state, signer.as_ref(), key)?),
            _ => Actor::Agent {
                provenance: proposed.provenance.clone().unwrap_or_default(),
            },
        };
        let relationship = resolve_relationship(state, &proposed, &crossings)?;
        let attach = attachment(&proposed, relationship.as_ref(), declared.as_deref(), state)?;
        let source = resolve_edges(state, "source", &proposed.source)?;
        let changes = resolve_edges(state, "changes", &proposed.changes)?;
        let includes = resolve_edges(state, "includes", &proposed.includes)?;
        // An outline's narratives keep the order given, each one time.
        let narratives = proposed
            .narratives
            .iter()
            .map(|given| resolve_edge(state, "narrative", given))
            .collect::<Result<Vec<_>, _>>()?;
        let cause = proposed
            .cause
            .as_deref()
            .map(|given| resolve_edge(state, "cause", given))
            .transpose()?;
        let served = served(state, &proposed)?;
        let proposal = version_of(
            attach.as_ref(),
            [
                source,
                changes,
                includes,
                narratives,
                served.intents.clone(),
            ],
            cause,
            relationship,
        );
        made = Some((proposal.clone(), served));
        Ok(Entry {
            at: env.clock.now(),
            rules: crate::judge::RULES,
            read: None,
            actor,
            act: Act::Proposed {
                claim: Box::new(proposal),
                imported: None,
                attach,
                correlation: correlation.clone(),
            },
        })
    })?;
    let (proposal, served) = made.expect("a proposal written was made");
    let claim = state
        .holding(&proposal.name, &proposal.version)
        .expect("a proposal written is in the state");
    let version = claim
        .version(&proposal.version)
        .expect("a proposal written is in the state");
    let status = version.status.as_str();
    // What waits on a person is said: the command a person runs to accept
    // the version, while it is proposed
    // (boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign).
    let accept = (status == "proposed").then(|| {
        format!(
            "boom accept {}@{} --key <key>",
            proposal.name, proposal.version
        )
    });
    let mut words = format!(
        "{} {}@{} is {status}, by entry {}\nit binds {}\n",
        claim.kind.as_str(),
        proposal.name,
        proposal.version,
        written.seq(),
        context::binds_words(&version.repositories, &version.contexts)
    );
    if let Some(relationship) = &proposal.relationship {
        words.push_str(&format!("{}\n", relationship.line()));
    }
    for glob in &proposal.paths {
        words.push_str(&format!("path: {glob}\n"));
    }
    if proposal.kind == Kind::Context {
        words.push_str(&tiers_words(proposal.testing_tier, proposal.planning_tier));
    }
    words.push_str(&edges_words(
        &proposal.source,
        &proposal.changes,
        &proposal.origin,
    ));
    for edge in &proposal.includes {
        words.push_str(&format!("includes: {edge}\n"));
    }
    if let Some(view) = &proposal.view {
        words.push_str(&format!("view: {view}\n"));
    }
    for edge in &proposal.narratives {
        words.push_str(&format!("narrative: {edge}\n"));
    }
    for answer in &proposal.answers {
        words.push_str(&format!(
            "answers: note {}: {}\n",
            answer.note, answer.words
        ));
    }
    for image in &proposal.images {
        words.push_str(&format!("image: sha256-{image}\n"));
    }
    if let Some(cause) = &proposal.cause {
        words.push_str(&format!("cause: {cause}\n"));
    }
    for line in &served.lines {
        words.push_str(&format!("{line}\n"));
    }
    for supersession in proposal.supersessions() {
        words.push_str(&format!("supersedes: {}\n", supersession.claim));
        if let Some(reason) = &supersession.reason {
            words.push_str(&format!("  reason: {reason}\n"));
        }
    }
    if let Some(accept) = &accept {
        words.push_str(&format!("a person accepts it with: {accept}\n"));
    }
    let mut json = json!({
            "format": "boom-propose/2",
            "claim": proposal.name,
            "kind": claim.kind.as_str(),
            "version": proposal.version,
            "base": proposal.base,
            "status": status,
            "entry": written.seq(),
            "repositories": version.repositories,
            "contexts": version.contexts,
            "paths": proposal.paths,
            "source": proposal.source,
            "changes": proposal.changes,
            "origin": proposal.origin.iter().map(origin_json).collect::<Vec<_>>(),
            "includes": proposal.includes,
            "answers": proposal.answers,
            "images": proposal.images,
            "view": proposal.view,
            "narratives": proposal.narratives,
            "cause": proposal.cause,
            "intents": proposal.intents,
            "intents_from": served.from,
            "intents_left": served
                .left
                .iter()
                .map(|(intent, state)| json!({"intent": intent, "state": state.as_str()}))
                .collect::<Vec<_>>(),
            "serves": served.lines,
            "supersedes": proposal.supersessions().iter().map(supersession_json).collect::<Vec<_>>(),
            "accept": accept,
            "plan_words": plan_words,
            "advice": advice,
    });
    if let Some(relationship) = &proposal.relationship {
        json["relationship"] = json!(relationship);
        json["line"] = json!(relationship.line());
    }
    if let (Kind::Context, Some(object)) = (proposal.kind, json.as_object_mut()) {
        insert_tiers(object, proposal.testing_tier, proposal.planning_tier);
    }
    Ok(Answer { json, words })
}

/// Refuses the tier `given` on a kind that is no context, and beside an
/// elaboration as the version's origin, which the event of a version that
/// gives a tier does not hold.
fn check_tier_given<T: Tier>(proposed: &Proposed, given: Option<T>) -> Result<(), Failure> {
    if given.is_none() {
        return Ok(());
    }
    if proposed.kind != Kind::Context {
        return Err(Failure::refused(format!(
            "only a context gives a {}: {} is proposed as {} {}, with {}",
            T::WORDS,
            proposed.name,
            crate::claim::article(proposed.kind),
            proposed.kind.as_str(),
            T::FLAG
        )));
    }
    if let Some(elaboration) = proposed
        .origin
        .iter()
        .find(|origin| origin.starts_with(crate::claim::ELABORATION))
    {
        return Err(Failure::refused(format!(
            "a version that gives a tier names no elaboration as its origin: {} is proposed with {} and --origin {elaboration}",
            proposed.name,
            T::FLAG
        )));
    }
    Ok(())
}

/// The two tiers of a version of a context, one line each: its tier, or
/// the policy file's where it gives none.
fn tiers_words(testing: Option<TestingTier>, planning: Option<PlanningTier>) -> String {
    format!(
        "{}: {}\n{}: {}\n",
        TestingTier::WORDS,
        tier::words(testing),
        PlanningTier::WORDS,
        tier::words(planning)
    )
}

/// Writes the two tiers of a version of a context into its JSON, each null
/// where it gives none.
fn insert_tiers(
    object: &mut serde_json::Map<String, Value>,
    testing: Option<TestingTier>,
    planning: Option<PlanningTier>,
) {
    object.insert(TestingTier::FIELD.into(), tier::json_of(testing));
    object.insert(PlanningTier::FIELD.into(), tier::json_of(planning));
}

/// A narrative's body as boom keeps it, and its images.
struct KeptImages {
    /// The body, each address of an image that named a file written as
    /// `blob:sha256-<hex>`, and no other byte changed.
    body: String,
    /// The fingerprint of each image, in the order of the body, each one
    /// time.
    images: Vec<String>,
    /// Each image that a path named, one time, as boom read it.
    read: Vec<ImageRead>,
}

/// An image that a path of a body named, as boom read it.
struct ImageRead {
    /// Its bytes.
    bytes: Vec<u8>,
}

/// Reads each image of the narrative's body `text`, from the file `file`:
/// a relative path in the folder of the body or a folder under it, read
/// from the disk, or `blob:sha256-<hex>`, read from the store. Each is
/// SVG, PNG, JPEG or WebP by its bytes, and of 1 MiB or less. Refused,
/// naming the address, where one is not.
fn images_beside(store: &mut Store, file: &Path, text: &str) -> Result<KeptImages, Failure> {
    let named = crate::image::named(text).map_err(Failure::Refused)?;
    let folder = std::fs::canonicalize(file)
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .ok_or_else(|| {
            Failure::refused(format!(
                "the folder of the body {} cannot be read",
                file.display()
            ))
        })?;
    let mut images: Vec<String> = Vec::new();
    let mut read: Vec<ImageRead> = Vec::new();
    let mut written: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    for image in named {
        let address = image.address.as_str();
        let (fingerprint, bytes, from_path) = if let Some(hex) = crate::image::blob_of(address) {
            let bytes = if store.keeps_file(hex)? {
                store.file(hex)?
            } else {
                return Err(Failure::refused(format!(
                    "the image {address} is no file that this machine keeps"
                )));
            };
            (hex.to_owned(), bytes, false)
        } else {
            let bytes = image_file(&folder, address)?;
            let fingerprint = crate::sha256_hex(&bytes);
            written.push((image.range, format!("{}{fingerprint}", crate::image::BLOB)));
            (fingerprint, bytes, true)
        };
        if bytes.len() > crate::image::LARGEST {
            return Err(Failure::refused(format!(
                "the image {address} is {} bytes: an image is 1 MiB or less",
                crate::grouped(bytes.len())
            )));
        }
        if crate::image::kind(&bytes).is_none() {
            return Err(Failure::refused(format!(
                "the image {address} is not SVG, PNG, JPEG or WebP: an image is SVG, PNG, JPEG or WebP, by its bytes"
            )));
        }
        if images.contains(&fingerprint) {
            continue;
        }
        if from_path {
            read.push(ImageRead { bytes });
        }
        images.push(fingerprint);
    }
    Ok(KeptImages {
        body: crate::image::rewritten(text, &written),
        images,
        read,
    })
}

/// The bytes of the image file that the relative path `address` names in
/// `folder`, the canonical folder of a body, or a folder under it.
fn image_file(folder: &Path, address: &str) -> Result<Vec<u8>, Failure> {
    let beside = "an image is a file beside the body";
    let scheme = address.split_once(':').is_some_and(|(scheme, _)| {
        scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    if address.starts_with("blob:") {
        return Err(Failure::refused(format!(
            "the image {address} names no kept image: a kept image is {}<hex>, the 64 lowercase hexadecimal characters of the SHA-256 of its bytes",
            crate::image::BLOB
        )));
    }
    if scheme {
        return Err(Failure::refused(format!(
            "the image {address} is an address of another host: {beside}"
        )));
    }
    let path = Path::new(address);
    if address.starts_with('/') || path.is_absolute() {
        return Err(Failure::refused(format!(
            "the image {address} is an absolute path: {beside}"
        )));
    }
    if address.is_empty() {
        return Err(Failure::refused(format!(
            "an image names no address: {beside}"
        )));
    }
    let decoded = percent_decoded(address);
    let canonical = match std::fs::canonicalize(folder.join(&decoded)) {
        Ok(canonical) => canonical,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(Failure::refused(format!(
                "the image {address} is not there: the folder of the body holds no such file"
            )))
        }
        Err(error) => {
            return Err(Failure::refused(format!(
                "the image {address} cannot be read: {error}"
            )))
        }
    };
    if !canonical.starts_with(folder) {
        return Err(Failure::refused(format!(
            "the image {address} leaves the folder of the body: {beside}, in its folder or a folder under it"
        )));
    }
    std::fs::read(&canonical)
        .map_err(|error| Failure::refused(format!("the image {address} cannot be read: {error}")))
}

/// `address` with each `%` and two hexadecimal digits read as its byte,
/// where the bytes are UTF-8; else `address` as it is.
fn percent_decoded(address: &str) -> String {
    let bytes = address.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[at], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| address.to_owned())
}

/// `boom supersede`'s arguments.
struct Superseding {
    name: String,
    new_name: String,
    statement: Option<String>,
    kind: Option<Kind>,
    body: Option<PathBuf>,
    reason: Option<String>,
    answers: Vec<String>,
    intents: Vec<String>,
    no_intent: bool,
    provenance: Option<String>,
}

/// `boom supersede` (boom-supersede-retires-an-accepted-claim): it reads
/// `<name>` and `<new-name>` and proposes, through [`propose`], one
/// version that names the accepted version of `<name>`. For an accepted
/// claim of the same kind, that version amends its accepted version and
/// copies its statement, its body and its sources, each unless given, and
/// binds what it binds; for any other name, it is a first version of a
/// new claim, which binds what the accepted version of `<name>` binds.
/// The judge checks the version again in the write's transaction, so a
/// claim that changed after the read is refused there.
fn supersede(
    path: &Location,
    given: Superseding,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    if key.is_none()
        && given
            .provenance
            .as_deref()
            .is_none_or(|p| p.trim().is_empty())
    {
        return Err(Failure::refused(
            "an agent's proposal names its provenance, with --provenance; a person's is signed, with --key",
        ));
    }
    let name = given.name.as_str();
    let new_name = given.new_name.as_str();
    for named in [name, new_name] {
        crate::claim::check_name(named).map_err(Failure::Refused)?;
    }
    if name == new_name {
        return Err(Failure::refused(format!(
            "{}: amend {name} with boom propose --amends",
            crate::claim::NOT_ITSELF
        )));
    }
    let Some(reason) = &given.reason else {
        return Err(Failure::refused(format!(
            "a supersession gives its reason, with --reason: why {new_name} supersedes {name}"
        )));
    };
    crate::claim::check_reason(reason).map_err(Failure::Refused)?;
    let state = Store::open_to_write(path)?.state_for(&Scope::names([name, new_name]))?;
    let Some(old) = state.named(name).first().copied() else {
        return Err(Failure::refused(format!("no claim has the name {name}")));
    };
    let kinds = |kind: Kind, named: &str| {
        Failure::refused(format!(
            "{}: {named} is {} {}",
            crate::claim::SUPERSEDED_KINDS,
            crate::claim::article(kind),
            kind.as_str()
        ))
    };
    if !crate::claim::supersedes_kind(old.kind) {
        return Err(kinds(old.kind, name));
    }
    let Some(standing) = old.standing.as_deref().and_then(|v| old.version(v)) else {
        return Err(Failure::refused(format!(
            "{name} has no accepted version to supersede: a version supersedes the accepted version of a claim"
        )));
    };
    let supersedes = crate::claim::Supersession {
        claim: format!("{name}@{}", standing.proposal.version),
        reason: Some(reason.clone()),
    };
    let mut proposed = Proposed {
        kind: old.kind,
        name: given.new_name.clone(),
        statement: String::new(),
        amends: None,
        body: given.body.clone(),
        provenance: given.provenance.clone(),
        repositories: Vec::new(),
        contexts: Vec::new(),
        system: false,
        replaces: Vec::new(),
        source: Vec::new(),
        changes: Vec::new(),
        origin: Vec::new(),
        paths: Vec::new(),
        testing_tier: None,
        planning_tier: None,
        includes: Vec::new(),
        answers: given.answers.clone(),
        view: None,
        narratives: Vec::new(),
        cause: None,
        intents: given.intents.clone(),
        no_intent: given.no_intent,
        relating: Relating::default(),
        supersedes: vec![supersedes],
        kept_body: None,
        kept_statement: false,
    };
    let kept = state.named(new_name).first().copied().and_then(|claim| {
        let version = claim.version(claim.standing.as_deref()?)?;
        Some((claim, version))
    });
    if let Some((claim, base)) = kept {
        // The claim to keep: a version that amends its accepted version,
        // with its words unless new ones are given, and its binding.
        if claim.kind != old.kind {
            return Err(Failure::refused(format!(
                "{new_name} is {} {} and {name} {} {}: a version supersedes a claim of its own kind",
                crate::claim::article(claim.kind),
                claim.kind.as_str(),
                crate::claim::article(old.kind),
                old.kind.as_str()
            )));
        }
        if let Some(kind) = given.kind.filter(|kind| *kind != claim.kind) {
            return Err(Failure::refused(format!(
                "--kind {}: {new_name} is {} {}, and a version keeps the kind of its claim",
                kind.as_str(),
                crate::claim::article(claim.kind),
                claim.kind.as_str()
            )));
        }
        proposed.amends = Some(base.proposal.version.clone());
        proposed.statement = given
            .statement
            .clone()
            .unwrap_or_else(|| base.proposal.statement.clone());
        proposed.kept_statement = given.statement.is_none();
        if given.body.is_none() {
            proposed.kept_body.clone_from(&base.proposal.body);
        }
        proposed.source.clone_from(&base.proposal.source);
    } else {
        let kind = given.kind.unwrap_or(old.kind);
        if !crate::claim::supersedes_kind(kind) {
            return Err(kinds(kind, new_name));
        }
        let Some(statement) = given.statement.clone() else {
            return Err(Failure::refused(format!(
                "a new claim gives its statement: no claim named {new_name} is accepted, so boom supersede {name} {new_name} <statement>"
            )));
        };
        proposed.kind = kind;
        proposed.statement = statement;
        proposed.repositories.clone_from(&standing.repositories);
        proposed.contexts = context::names(&standing.contexts)
            .into_iter()
            .map(str::to_owned)
            .collect();
        proposed.system = standing.binds_the_whole_system();
    }
    let mut answer = propose(path, proposed, key, keys, env)?;
    let object = answer
        .json
        .as_object_mut()
        .expect("boom propose answers one object");
    object.insert("format".to_owned(), json!("boom-supersede/1"));
    object.insert("supersedes".to_owned(), json!(name));
    object.insert(
        "supersedes_version".to_owned(),
        json!(standing.proposal.version),
    );
    object.insert("reason".to_owned(), json!(reason));
    Ok(answer)
}

/// Each plan word in a proposal's statement and body, as the JSON of
/// `plan_words` gives it: the word, `statement` or `body`, and the line
/// of the body.
fn plan_words_of(statement: &str, body: Option<&[u8]>) -> Result<Vec<Value>, Failure> {
    let mut words: Vec<Value> = crate::terms::plan_words(statement)?
        .into_iter()
        .map(|found| json!({"word": found.word, "in": "statement", "line": null}))
        .collect();
    if let Some(text) = body.and_then(|bytes| std::str::from_utf8(bytes).ok()) {
        words.extend(
            crate::terms::plan_words(text)?
                .into_iter()
                .map(|found| json!({"word": found.word, "in": "body", "line": found.line})),
        );
    }
    Ok(words)
}

/// The warning of each plan word that an answer's `plan_words` gives, one
/// line each, for standard error.
fn plan_word_warnings(json: &Value) -> String {
    let Some(words) = json.get("plan_words").and_then(Value::as_array) else {
        return String::new();
    };
    words
        .iter()
        .map(|found| {
            let word = found["word"].as_str().unwrap_or_default();
            let place = match found["line"].as_u64() {
                Some(line) => format!("in line {line} of the body"),
                None => "in the statement".to_owned(),
            };
            format!("warning: \"{word}\" names a plan, {place}. A claim says what the system is.\n")
        })
        .collect()
}

/// Each line that an answer's `advice` gives, for standard error.
fn advice_lines(json: &Value) -> String {
    json.get("advice")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|line| format!("advice: {line}\n"))
        .collect()
}

/// `boom note`: a person's note on one paragraph of a version of any
/// claim, its statement as paragraph 0, with the words selected in it
/// where `selected` gives them, written at `now` with the person's name and
/// no signature. The person is `person`, registered, or the one person the
/// store registers, as `boom send` finds its own.
fn note(
    path: &Location,
    target: &str,
    (paragraph, selected): (u64, Option<&str>),
    words: &str,
    person: Option<&str>,
    now: u64,
) -> Result<Answer, Failure> {
    let (name, version) = version_target("note", target)?;
    let mut store = Store::open_to_write(path)?;
    let state = store.state_for(&Scope::default())?;
    let person = crate::page::person_who(&state, person, "writes")?;
    let written = crate::page::write_note(
        &mut store,
        &act::AskedOfNote {
            claim: name.to_owned(),
            version: version.to_owned(),
            paragraph,
            words: words.to_owned(),
            selected: selected.map(str::to_owned),
            person,
            at: now,
        },
    )?;
    let mut lines = format!(
        "note {} on paragraph {paragraph} of {name}@{version}, by {}, by entry {}\n",
        written.note, written.person, written.entry
    );
    if let Some(selected) = &written.selected {
        lines.push_str(&selected_line(selected));
    }
    lines.push_str("It stays open until a version of the claim answers it.\n");
    Ok(Answer {
        json: json!({
            "format": "boom-note/2",
            "note": written.note,
            "claim": name,
            "version": version,
            "paragraph": paragraph,
            "fingerprint": written.fingerprint,
            "selected": selected_json(written.selected.as_ref()),
            "person": written.person,
            "words": words,
            "entry": written.entry,
        }),
        words: lines,
    })
}

/// The line under a note that gives the words selected in its paragraph,
/// marked between the words before and after them.
fn selected_line(selected: &crate::entry::Selected) -> String {
    format!(
        "  selected: {}[{}]{}\n",
        selected.before, selected.words, selected.after
    )
}

/// The edges of a version as `boom propose` names them, one line each.
fn edges_words(source: &[String], changes: &[String], origin: &[Origin]) -> String {
    let mut words = String::new();
    for edge in source {
        words.push_str(&format!("source: {edge}\n"));
    }
    for edge in changes {
        words.push_str(&format!("changes: {edge}\n"));
    }
    for origin in origin {
        words.push_str(&format!("origin: {}\n", origin.words()));
    }
    words
}

/// An origin as JSON: a file's `name` and `fingerprint`, a commit's
/// `repository`, `commit` and `path`, or an elaboration's `repository`
/// and `elaboration`, with its `reference` as a person writes it.
fn origin_json(origin: &Origin) -> Value {
    match origin {
        Origin::File { name, fingerprint } => json!({
            "file": name,
            "fingerprint": fingerprint,
        }),
        Origin::Git {
            repository,
            commit,
            path,
        } => json!({
            "repository": repository,
            "commit": commit,
            "path": path,
            "reference": origin.words(),
        }),
        Origin::Elaboration { repository, name } => json!({
            "repository": repository,
            "elaboration": name,
            "reference": origin.words(),
        }),
    }
}

/// A superseded claim as an answer lists it under `supersedes`: its name,
/// the version superseded and the reason.
fn supersession_json(supersession: &crate::claim::Supersession) -> Value {
    let (name, version) = supersession
        .claim
        .split_once('@')
        .unwrap_or((&supersession.claim, ""));
    json!({
        "claim": name,
        "version": version,
        "reason": supersession.reason,
    })
}

/// Splits `<name>@<version>`.
fn version_target<'a>(command: &str, target: &'a str) -> Result<(&'a str, &'a str), Failure> {
    target
        .split_once('@')
        .filter(|(name, version)| !name.is_empty() && !version.is_empty())
        .ok_or_else(|| {
            Failure::refused(format!(
                "boom {command} names a version, <name>@<version>: {target} does not"
            ))
        })
}

/// What `boom accept` names: versions, causes and correlation ids.
struct Accepting<'a> {
    targets: &'a [String],
    causes: &'a [String],
    correlations: &'a [String],
}

fn accept(
    path: &Location,
    accepting: &Accepting<'_>,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let Accepting {
        targets,
        causes,
        correlations,
    } = accepting;
    if let Some(change) = targets.iter().find(|target| target.contains(':')) {
        return Err(Failure::refused(format!(
            "no person accepts a change record: an agent records {change}, and no one accepts it"
        )));
    }
    let versions = targets
        .iter()
        .map(|target| version_target("accept", target))
        .collect::<Result<Vec<_>, _>>()?;
    let causes = causes
        .iter()
        .map(|cause| version_target("accept --cause", cause))
        .collect::<Result<Vec<_>, _>>()?;
    let ids = correlations
        .iter()
        .map(|id| correlation_input("accept", id))
        .collect::<Result<Vec<_>, _>>()?;
    let Some(key) = key else {
        return Err(Failure::refused(
            "only a person accepts: boom accept takes the person's --key, or the key in Boom's settings",
        ));
    };
    let mut store = Store::open_to_write(path)?;
    let accepts = store.read(|conn| accept_takes(conn, &versions, &causes, &ids))?;
    let signer = keys.signer(key)?;
    let person = store
        .state_for(&Scope::default())?
        .person_by_key(signer.public_key())
        .map(|person| person.name.clone());
    store.read(|conn| with_what_it_rests_on(conn, person.as_deref(), &accepts.versions))?;
    let (accepted, mut words) = accept_versions(&mut store, &accepts, key, keys, env)?;
    let mut more = serde_json::Map::new();
    remains_answer(&accepts.remains, &mut words, &mut more);
    Ok(accepted_answer(accepted, words, more))
}

/// What an accept signs, and what it leaves waiting.
pub(crate) struct Accepts {
    /// Each version, its name and its version, in the order of its entry.
    versions: Vec<(String, String)>,
    /// Each narrative that it leaves waiting, since it includes a closed
    /// version.
    remains: Vec<batch::Beside>,
}

/// Adds to an accept's answer each version of `remains`, which it left
/// waiting: a line of its words, and `remains` of its JSON, where there is
/// one.
fn remains_answer(
    remains: &[batch::Beside],
    words: &mut String,
    more: &mut serde_json::Map<String, Value>,
) {
    if remains.is_empty() {
        return;
    }
    for left in remains {
        words.push_str(&format!("{}\n", left.waits_words()));
    }
    more.insert(
        "remains".into(),
        remains.iter().map(batch::Beside::json).collect(),
    );
}

/// The versions that an accept of `targets`, of `causes` and of the
/// correlation ids `ids` takes, in the order of its entry, each one time:
/// each target, after a proposed narrative each proposed version it
/// includes, each cause with each proposed version that names it, and each
/// proposed version of each id, as its batch takes them
/// (the-accept-of-a-narrative-accepts-the-claims-it-includes;
/// proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision).
/// A closed include or cause refuses it, and an id that no proposed version
/// carries. Of an id, a narrative that includes a closed version is left
/// waiting, and the others go
/// (the-book-and-the-drawer-take-notes-and-send-them).
pub(crate) fn accept_takes(
    conn: &dyn Db,
    targets: &[(&str, &str)],
    causes: &[(&str, &str)],
    ids: &[String],
) -> Result<Accepts, Failure> {
    let mut naming = Vec::new();
    for &(name, version) in causes {
        naming.extend(store::naming_cause(conn, name, version)?);
    }
    let mut names: BTreeSet<String> = targets
        .iter()
        .chain(causes)
        .map(|(name, _)| (*name).to_owned())
        .chain(naming.iter().map(|(name, _)| name.clone()))
        .collect();
    let mut carrying = Vec::new();
    for id in ids {
        carrying.extend(
            store::versions_of_correlation(conn, id)?
                .into_iter()
                .filter(|found| found.status == judge::Status::Proposed.as_str())
                .map(|found| (found.name, found.version)),
        );
    }
    names.extend(carrying.iter().map(|(name, _)| name.clone()));
    let first = store::load_state_for(conn, &Scope::names(names.iter().cloned()))?;
    let carrying = carrying
        .iter()
        .map(|(name, version)| (name.as_str(), version.as_str()));
    for (name, version) in targets.iter().copied().chain(carrying) {
        if let Some(found) = first
            .holding(name, version)
            .and_then(|c| c.version(version))
        {
            names.extend(
                found
                    .proposal
                    .includes
                    .iter()
                    .filter_map(|edge| edge.split_once('@'))
                    .map(|(name, _)| name.to_owned()),
            );
        }
    }
    let state = store::load_state_for(conn, &Scope::names(names))?;
    let find = |name: &str, version: &str| {
        state
            .holding(name, version)
            .and_then(|claim| claim.version(version))
    };
    let mut entry: Vec<(String, String)> = Vec::new();
    let mut push = |name: &str, version: &str| {
        let pair = (name.to_owned(), version.to_owned());
        if !entry.contains(&pair) {
            entry.push(pair);
        }
    };
    let mut closed = Vec::new();
    for &(name, version) in targets {
        push(name, version);
        let Some(narrative) = find(name, version).filter(|v| v.proposal.kind == Kind::Narrative)
        else {
            continue;
        };
        let takes = batch::of_narrative(&state, name, narrative);
        if narrative.status == judge::Status::Proposed {
            closed.extend(takes.closed);
            for named in &takes.versions {
                push(&named.name, &named.version);
            }
        } else {
            // A narrative accepted already lists again the versions that
            // its accept took, which its entry accepted with it.
            for named in takes.accepted.iter().filter(|named| {
                find(&named.name, &named.version)
                    .is_some_and(|v| v.decided_in.is_some() && v.decided_in == narrative.decided_in)
            }) {
                push(&named.name, &named.version);
            }
        }
    }
    for &(name, version) in causes {
        let Some(found) = find(name, version) else {
            return Err(Failure::refused(format!(
                "boom accept --cause names a version of the store: {name}@{version} is none"
            )));
        };
        let takes = batch::of_cause(&state, name, found);
        if takes.versions.len() + takes.accepted.len() + takes.closed.len() < 2 {
            return Err(Failure::refused(format!(
                "no version names {name}@{version} as its cause"
            )));
        }
        closed.extend(takes.closed);
        // The accept signs the proposed versions of the cause's batch,
        // as `boom accept --waiting` signs it, so a claim whose accepted
        // version and new draft both name the cause is named once, and
        // its accepted version stays as it is. A cause accepted already
        // is listed after them.
        for named in &takes.versions {
            push(&named.name, &named.version);
        }
        if found.status == judge::Status::Accepted
            && !takes.versions.iter().any(|named| named.name == name)
        {
            push(name, version);
        }
    }
    let mut remains: Vec<batch::Beside> = Vec::new();
    for id in ids {
        let takes = batch::of_correlation(&state, id);
        if takes.versions.is_empty() {
            return Err(Failure::refused(format!(
                "no proposed version carries the correlation id {id}"
            )));
        }
        for named in takes.accepts() {
            push(&named.name, &named.version);
        }
        if takes.remains.is_empty() {
            closed.extend(takes.closed);
        }
        remains.extend(takes.remains);
    }
    if !closed.is_empty() {
        return Err(Failure::refused(format!(
            "boom refuses the accept: {}",
            batch::closed_refusal(&closed)
        )));
    }
    let taken: Vec<Named> = entry
        .iter()
        .map(|(name, version)| Named {
            name: name.clone(),
            version: version.clone(),
        })
        .collect();
    Ok(Accepts {
        versions: entry,
        remains: batch::still_waiting(&remains, &taken),
    })
}

/// Refuses the accept of `taken` where it takes only a part of an
/// elaboration's batch and one version of that part rests, by a source or a
/// cause, on a version that waits and that it lacks: the refusal names each
/// to take with it, before any key signs, or says what the accept waits for
/// where Boom refuses the accept of one of them by `person` too
/// (the-book-and-the-drawer-take-notes-and-send-them).
fn with_what_it_rests_on(
    conn: &dyn Db,
    person: Option<&str>,
    taken: &[(String, String)],
) -> Result<(), Failure> {
    let waiting = batch::waiting(conn, person)?;
    let taken: Vec<Named> = taken
        .iter()
        .map(|(name, version)| Named {
            name: name.clone(),
            version: version.clone(),
        })
        .collect();
    match waiting.rests_on(&waiting.in_part(&taken), &taken) {
        Some(why) => Err(Failure::refused(format!("boom refuses the accept: {why}"))),
        None => Ok(()),
    }
}

/// Accepts the versions of `accepts` as the person whose key is `key`: each
/// version that waits goes into one entry, judged whole, which the key signs
/// one time once Boom has told the person what it takes, what it leaves
/// waiting and which closed version one of them rests on. A version this
/// person accepted already is left out of it. Gives each version as the
/// answer lists it, and its words.
pub(crate) fn accept_versions(
    store: &mut Store,
    accepts: &Accepts,
    key: &Key,
    keys: &dyn Keys,
    env: &Env,
) -> Result<(Vec<Value>, String), Failure> {
    let Accepts { versions, remains } = accepts;
    let signer = keys.signer(key)?;
    let scope = Scope::names(versions.iter().map(|(name, _)| name.as_str()));
    let mut state = store.state_for(&scope)?;
    let person = person_of(&state, signer.as_ref(), key)?;
    let read = store.reading(&person)?;
    store::held_to(&mut state, &person, &read);
    let state = state;
    let now = env.clock.now();
    let named = |name: &str, version: &str| Named {
        name: name.to_owned(),
        version: version.to_owned(),
    };
    let of = |versions: Vec<Named>| Entry {
        at: now,
        rules: crate::judge::RULES,
        read: Some(read.clone()),
        actor: Actor::Person(person.clone()),
        act: Act::Accepted { versions },
    };
    let judged = |state: &State, entry: &Entry| {
        judge::judge(
            state,
            entry,
            &entry.signed_part(),
            Proof::ToBeSigned(signer.public_key()),
        )
    };
    let mut waiting = Vec::new();
    // The judge's own check: each claim one time, by its key, so that
    // one accept takes a term of each of two repositories with one word.
    let mut claims: Vec<judge::Key> = Vec::new();
    for (name, version) in versions {
        let claim = state.holding(name, version).map(judge::Claim::key);
        if claim.as_ref().is_some_and(|claim| claims.contains(claim)) {
            return Err(Failure::refused(format!(
                "boom accept names each claim one time: it names {name} twice"
            )));
        }
        // Alone, a version is asked only whether it is accepted already. One
        // that rests on another of this accept, such as a relationship on
        // its contexts, is refused alone and counts in the whole.
        if !matches!(
            judged(&state, &of(vec![named(name, version)])),
            Verdict::Repeats(_)
        ) {
            claims.extend(claim);
            waiting.push(named(name, version));
        }
    }
    let state = if waiting.is_empty() {
        store.state_for(&scope)?
    } else {
        let entry = of(waiting);
        // Before the wait for what the person had read, and again after it,
        // on the state read then.
        if let Verdict::Refused(why) = judged(&state, &entry) {
            return Err(Failure::Refused(why));
        }
        let (state, entry) = read_by_its_person(store, &scope, state, entry)?;
        let told = match &entry.act {
            Act::Accepted { versions } => {
                let closed = store.read(|conn| batch::rests_on_closed(conn, versions))?;
                accept_told(&state, versions, remains, &closed)
            }
            _ => String::new(),
        };
        if let Verdict::Refused(why) = judged(&state, &entry) {
            return Err(Failure::Refused(why));
        }
        let signed = entry.signed_part();
        let signature = store.sign(signer.as_ref(), &told, &signed, &[])?;
        store.append_all(&[Append {
            signed: &signed,
            signature: Some(&signature),
            blobs: &[],
        }])?;
        // The state that the append answers holds only the claims of the
        // versions that its entry takes. A version named that was
        // accepted already, such as a cause, is of another claim, so the
        // answer reads each claim named.
        store.state_for(&scope)?
    };
    let mut accepted = Vec::with_capacity(versions.len());
    let mut words = String::new();
    for (name, version) in versions {
        let claim = state
            .holding(name, version)
            .expect("an accept written is in the state");
        let found = claim
            .version(version)
            .expect("an accept written is in the state");
        let by = found.decided_by.clone().unwrap_or_default();
        let seq = found.decided_in.unwrap_or_default();
        let supersedes = found.proposal.supersessions();
        accepted.push(json!({
            "claim": name,
            "version": version,
            "kind": claim.kind.as_str(),
            "status": found.status.as_str(),
            "superseded": found.proposal.base,
            "supersedes": supersedes.iter().map(supersession_json).collect::<Vec<_>>(),
            "by": by,
            "entry": seq,
        }));
        words.push_str(&format!(
            "{name}@{version} is {}, accepted by {by}, by entry {seq}",
            found.status.as_str(),
        ));
        if !supersedes.is_empty() {
            let claims: Vec<&str> = supersedes.iter().map(|one| one.claim.as_str()).collect();
            words.push_str(&format!(", and it superseded {}", claims.join(", ")));
        }
        words.push('\n');
    }
    Ok((accepted, words))
}

/// What an accept of `versions` takes, which the person reads before the
/// key signs: each version with its kind, and under it each claim that it
/// takes out of force, with the reason, or the term that it moves,
/// then each version of `remains`, which goes on waiting, and each closed
/// version that one of `versions` rests on.
fn accept_told(
    state: &State,
    versions: &[Named],
    remains: &[batch::Beside],
    closed: &[batch::RestsOnClosed],
) -> String {
    let mut told = format!(
        "This accept takes {} in one entry:\n",
        plural(versions.len(), "version", "versions")
    );
    for named in versions {
        let held = state.holding(&named.name, &named.version);
        let kind = held.map_or("claim", |claim| claim.kind.as_str());
        told.push_str(&format!("  {kind} {}@{}", named.name, named.version));
        let leaving = batch::leaving(state, [(named.name.as_str(), named.version.as_str())]);
        if !leaving.is_empty() {
            told.push_str(&format!(
                ", which supersedes {}:\n",
                plural(leaving.len(), "claim", "claims")
            ));
            for left in &leaving {
                told.push_str(&format!("    {}\n", leaving_words(left)));
            }
            continue;
        }
        if let Some((wider, moved)) = held.and_then(|claim| {
            let version = claim.version(&named.version)?;
            state.moved_from(claim, version)
        }) {
            told.push_str(&format!(
                ", which moves {}@{} from {} to {}",
                wider.name,
                moved.proposal.version,
                wider.binding.words(),
                held.map_or_else(String::new, |claim| claim.binding.words())
            ));
        }
        told.push('\n');
    }
    told.push_str(&remains_told(remains));
    for on in closed {
        told.push_str(&format!("{}\n", on.words()));
    }
    told
}

/// Each version that goes on waiting though an act touches it, one on each
/// line, which the person reads before the key signs.
fn remains_told(remains: &[batch::Beside]) -> String {
    remains
        .iter()
        .map(|left| format!("{}\n", left.waits_words()))
        .collect()
}

/// A claim that an accept takes out of force, in one line: its kind,
/// `<name>@<version>` and the reason, where its version gives one.
fn leaving_words(left: &batch::Leaving) -> String {
    let mut words = format!("{} {}", left.kind.as_str(), left.target());
    if let Some(reason) = &left.reason {
        words.push_str(&format!(": {reason}"));
    }
    words
}

/// What a send back of `versions` versions takes, which the person reads
/// before the key signs: each narrative of `also`, which the person did not
/// name and which goes back with a version that it includes, and each note
/// that it names.
fn send_back_told(versions: usize, also: &[Named], notes: &[judge::Note]) -> String {
    let mut told = format!(
        "The send back takes {} and {}:\n",
        plural(versions, "version", "versions"),
        plural(notes.len(), "note", "notes")
    );
    for narrative in also {
        told.push_str(&format!(
            "  narrative {}@{}, which includes a version sent back\n",
            narrative.name, narrative.version
        ));
    }
    for note in notes {
        told.push_str(&format!("  {}\n", note_words(note)));
    }
    told
}

/// `n` and its noun, of one or of many.
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The answer of an accept: `accepted`, each version, and where it is
/// one, its fields at the top as before; with `more` besides.
fn accepted_answer(
    accepted: Vec<Value>,
    words: String,
    more: serde_json::Map<String, Value>,
) -> Answer {
    let mut object = serde_json::Map::new();
    object.insert("format".into(), json!("boom-accept/3"));
    if let [one] = accepted.as_slice() {
        if let Some(fields) = one.as_object() {
            object.extend(fields.clone());
        }
    }
    object.insert("accepted".into(), Value::Array(accepted));
    object.extend(more);
    Answer {
        json: Value::Object(object),
        words,
    }
}

/// A batch as `boom accept --waiting` gives it: with its command, or
/// why Boom refuses it.
fn batch_json(batch: &batch::Batch, signing: &settings::Signing) -> Value {
    let mut json = batch.json();
    json["command"] = json!(batch::command(batch, signing));
    json
}

/// Each batch that one accept leaves out, as `boom accept --waiting`
/// gives it, with why Boom refuses it there.
fn left_out_json(together: &batch::Together<'_>, signing: &settings::Signing) -> Value {
    Value::Array(
        together
            .left_out
            .iter()
            .map(|(batch, why)| {
                let mut json = batch_json(batch, signing);
                json["refused"] = json!(why);
                json
            })
            .collect(),
    )
}

/// A batch in words: its shape and head, its title, its counts, each
/// claim that its accept takes out of force, with the reason, and its
/// command or why Boom refuses it, in the judge's own words.
fn batch_words(batch: &batch::Batch, signing: &settings::Signing) -> String {
    let mut words = format!(
        "{} {}: {}\n  {}\n",
        batch.shape.as_str(),
        batch.name(),
        batch.title,
        batch.counts()
    );
    if !batch.leaves_force.is_empty() {
        words.push_str(&format!(
            "  its accept takes {} out of force:\n",
            plural(batch.leaves_force.len(), "claim", "claims")
        ));
        for left in &batch.leaves_force {
            words.push_str(&format!(
                "    {}\n      superseded by {}\n",
                leaving_words(left),
                left.by
            ));
        }
    }
    match (batch::command(batch, signing), &batch.refusal) {
        (Some(command), _) => words.push_str(&format!("  {command}\n")),
        (None, Some(why)) => words.push_str(&format!("  refused: {why}\n")),
        (None, None) => {}
    }
    for left in batch.remains() {
        words.push_str(&format!("  {}\n", left.waits_words()));
    }
    words
}

/// `boom accept --waiting`: each batch that waits on a person, each
/// judged as the accept of the person would be, and with `key`, each
/// batch that one accept takes, accepted in one entry. A batch that Boom
/// refuses gets no command, and the command for every batch leaves it
/// out (boom-gives-only-an-accept-command-that-the-judge-takes).
fn accept_waiting(
    path: &Location,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    // With no key, it lists what waits and writes nothing.
    let mut store = match key {
        Some(_) => Store::open_to_write(path)?,
        None => Store::open_unstopped(path)?,
    };
    let state = store.state_for(&Scope::default())?;
    let signing = settings::signing(env, &state);
    // The person whose accept the batches are judged as: the key's, else
    // the one whose key Boom's settings name.
    let accepter = match key {
        Some(key) => {
            let signer = keys.signer(key)?;
            state
                .person_by_key(signer.public_key())
                .map(|person| person.name.clone())
        }
        None => signing.person().map(str::to_owned),
    };
    let waiting = store.read(|conn| batch::waiting(conn, accepter.as_deref()))?;
    let batches = &waiting.batches;
    let every = waiting.together(batches);
    let taken: Vec<Named> = every
        .versions()
        .into_iter()
        .map(|one| one.entry())
        .collect();
    let left = every.taken.iter().flat_map(|batch| batch.remains());
    let remains = batch::still_waiting(left, &taken);
    let versions: Vec<(String, String)> = taken
        .into_iter()
        .map(|named| (named.name, named.version))
        .collect();
    let command = batch::accept_command(every.taken.iter().copied(), &signing);
    let Some(key) = key else {
        let listed: Vec<Value> = batches
            .iter()
            .map(|batch| batch_json(batch, &signing))
            .collect();
        let mut words = if batches.is_empty() {
            "Nothing waits on a person.\n".to_owned()
        } else {
            format!(
                "{} wait on a person, {}.\n",
                plural(batches.len(), "batch", "batches"),
                plural(versions.len(), "version", "versions"),
            )
        };
        if let Some(command) = &command {
            words.push_str(&format!(
                "Each one that Boom does not refuse, in one sign: {command}\n"
            ));
        }
        // A batch that Boom takes alone, and refuses with those before it.
        for (batch, why) in every.left_out.iter().filter(|(batch, _)| !batch.refused()) {
            words.push_str(&format!(
                "  left out of it: {} {}: {why}\n",
                batch.shape.as_str(),
                batch.name()
            ));
        }
        for batch in batches {
            words.push_str(&batch_words(batch, &signing));
        }
        return Ok(Answer {
            json: json!({
                "format": "boom-waiting/1",
                "batches": listed,
                "versions": versions.len(),
                "command": command,
                "left_out": left_out_json(&every, &signing),
            }),
            words,
        });
    };
    let (accepted, mut words) = if versions.is_empty() {
        (
            Vec::new(),
            "Nothing waits on a person that Boom does not refuse.\n".to_owned(),
        )
    } else {
        let mut store = Store::open_to_write(path)?;
        let accepts = Accepts {
            versions,
            remains: remains.clone(),
        };
        accept_versions(&mut store, &accepts, key, keys, env)?
    };
    for (batch, why) in &every.left_out {
        words.push_str(&format!(
            "left out: {} {}: {why}\n",
            batch.shape.as_str(),
            batch.name()
        ));
    }
    let mut more = serde_json::Map::new();
    more.insert("left_out".into(), left_out_json(&every, &signing));
    remains_answer(&remains, &mut words, &mut more);
    Ok(accepted_answer(accepted, words, more))
}

/// How a reject ends the person's round: a send back, a drop, or
/// neither (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// A reject that says neither, as each before rule set 4.
    Neither,
    /// A send back with the notes the reject leaves open.
    SendBack,
    /// A drop, with no note.
    Drop,
}

impl Ending {
    /// The ending that `--send-back` and `--drop` give.
    pub fn of(send_back: bool, drop: bool) -> Ending {
        match (send_back, drop) {
            (true, _) => Ending::SendBack,
            (false, true) => Ending::Drop,
            (false, false) => Ending::Neither,
        }
    }
}

/// A reject that a person's key signed: the entry that holds it, the
/// state after it, and the notes of a send back.
pub struct Rejected {
    /// The entry appended, or the one it repeats.
    pub written: Written,
    /// The state after it, which holds each version it rejects.
    pub state: State,
    /// Each version it rejects, those named and then each narrative that a
    /// send back takes with them.
    pub versions: Vec<Named>,
    /// The notes it names, in the order written.
    pub notes: Vec<judge::Note>,
}

/// `boom reject`: one or more versions rejected by a person, with one
/// reason, in one entry that the key signs one time; a send back names
/// each note that it leaves open, and a drop none.
fn reject(
    path: &Location,
    targets: &[String],
    reason: Option<String>,
    ending: Ending,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let versions = named_targets("reject", targets)?;
    let Some(key) = key else {
        return Err(Failure::refused(
            "only a person rejects: boom reject takes the person's --key, or the key in Boom's settings",
        ));
    };
    let reason = reason.filter(|reason| !reason.trim().is_empty());
    if ending == Ending::Neither && reason.is_none() {
        return Err(Failure::refused("a reject gives its reason, with --reason"));
    }
    let mut store = Store::open_to_write(path)?;
    let signer = keys.signer(key)?;
    let rejected = reject_versions(
        &mut store,
        signer.as_ref(),
        key,
        &versions,
        ending,
        reason.unwrap_or_default(),
        env.clock.now(),
    )?;
    Ok(rejected_answer(ending, &rejected))
}

/// Rejects `versions` as the person whose key `signer` holds, at `now`,
/// in one entry that the key signs one time: with `Ending::SendBack`,
/// naming each note that the reject leaves open, which the person is
/// told of before the key signs
/// (a-send-back-names-each-note-that-its-reject-leaves-open). A send back
/// takes too each waiting narrative that includes one of `versions`, and a
/// drop leaves it waiting; the person is told of either
/// (the-book-and-the-drawer-take-notes-and-send-them). `boom
/// reject` writes through it.
pub fn reject_versions(
    store: &mut Store,
    signer: &dyn Signer,
    key: &Key,
    versions: &[Named],
    ending: Ending,
    reason: String,
    now: u64,
) -> Result<Rejected, Failure> {
    let (also, remains) = store.read(|conn| {
        let waiting = batch::waiting(conn, None)?;
        Ok(match ending {
            Ending::SendBack => (waiting.narratives_of(versions), Vec::new()),
            Ending::Drop | Ending::Neither => (Vec::new(), waiting.left_by_reject(versions)),
        })
    })?;
    let versions = &[versions, &also].concat();
    let mut notes: Vec<judge::Note> = Vec::new();
    let (written, state) = write_told(
        store,
        &Scope::names(versions.iter().map(|named| named.name.clone())),
        Some(signer),
        &[],
        |state| {
            let round = match ending {
                Ending::Neither => None,
                Ending::Drop => Some(crate::entry::Round::Drop),
                Ending::SendBack => {
                    notes = state.left_open(versions).into_iter().cloned().collect();
                    Some(crate::entry::Round::SendBack {
                        notes: notes.iter().map(|note| note.name.clone()).collect(),
                    })
                }
            };
            let told = if ending == Ending::SendBack {
                send_back_told(versions.len(), &also, &notes)
            } else {
                remains_told(&remains)
            };
            let entry = Entry {
                at: now,
                rules: crate::judge::RULES,
                read: None,
                actor: Actor::Person(person_of(state, signer, key)?),
                act: Act::Rejected {
                    versions: versions.to_vec(),
                    reason,
                    round,
                },
            };
            Ok((entry, told))
        },
    )?;
    Ok(Rejected {
        written,
        state,
        versions: versions.clone(),
        notes,
    })
}

/// Writes `asked`, a person's act on a batch that waits, as boom's judge
/// writes it (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch):
/// tells the person what it takes, in the words of `boom accept` and
/// `boom reject --send-back`, has `signer`'s key sign its signed part as
/// written, and appends it. Where the append is refused because the
/// person signed another act meanwhile, it asks the judge again, read up
/// to the event that the store had fixed now, and the key signs again
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed). Where the
/// cloud does not hold a version that it takes yet, it waits for the push
/// ([`once_pushed`]). The page's Accept, Send back and Drop write through
/// [`write_act_seen`].
pub fn write_act(
    store: &mut Store,
    signer: &dyn Signer,
    asked: &act::Asked,
) -> Result<(Written, State), Failure> {
    match write_act_seen(store, signer, asked, |_| Ok(()))? {
        Ok(written) => Ok(written),
        Err(_) => unreachable!("the person saw all that the act names"),
    }
}

/// What an act names that its person did not see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unseen {
    /// A note that a send back names.
    Note,
    /// A version that the act takes.
    Version,
}

/// [`write_act`], where `seen` says of the act as the judge writes it
/// whether the person saw each version that it takes and each note that it
/// names. Its [`Unseen`] where they did not: no key signs it then, and
/// nothing is appended, so no signature covers words that the person never
/// saw (a-note-takes-no-touch-and-the-end-of-a-round-takes-one). It asks
/// again before a second signature.
pub fn write_act_seen(
    store: &mut Store,
    signer: &dyn Signer,
    asked: &act::Asked,
    seen: impl Fn(&act::Written) -> Result<(), Unseen>,
) -> Result<Result<(Written, State), Unseen>, Failure> {
    let mut asked = asked.clone();
    let written = once_pushed(store.location().push_wait, || {
        asked.fixed = store.fixed()?;
        store.read(|db| act::written(db, &asked))
    })?;
    if let Err(unseen) = seen(&written) {
        return Ok(Err(unseen));
    }
    let told = match (asked.ending, &written.entry.act) {
        (act::Ending::Accept, Act::Accepted { versions }) => {
            let state = store.state_for(&Scope::names(
                versions.iter().map(|named| named.name.clone()),
            ))?;
            accept_told(&state, versions, &written.remains, &written.rests_on_closed)
        }
        (act::Ending::SendBack, _) => {
            let also: Vec<Named> = written
                .goes_with
                .iter()
                .filter(|with| with.named.kind == Kind::Narrative)
                .map(|with| with.named.entry())
                .collect();
            let notes: Vec<judge::Note> = written
                .notes
                .iter()
                .map(|shown| shown.note.clone())
                .collect();
            let mut told = send_back_told(written.takes.len(), &also, &notes);
            told.push_str(&remains_told(&written.remains));
            told
        }
        _ => remains_told(&written.remains),
    };
    let signature = store.sign(signer, &told, &written.signed, &[])?;
    match store.append(&written.signed, Some(&signature), &[]) {
        Err(Failure::Refused(why)) if why.contains("signers_last_act") => {
            let again = act::Asked {
                fixed: store.fixed()?,
                ..asked.clone()
            };
            let written = store.read(|db| act::written(db, &again))?;
            if let Err(unseen) = seen(&written) {
                return Ok(Err(unseen));
            }
            let signature = store.sign(signer, "", &written.signed, &[])?;
            store.append(&written.signed, Some(&signature), &[])
        }
        appended => appended,
    }
    .map(Ok)
}

/// A note in words: `<name> <claim>@<version> paragraph <n>: <words>`,
/// and under it, where it holds selected words, the line
/// `selected: <before>[<words>]<after>`, set in two more spaces.
pub fn note_words(note: &judge::Note) -> String {
    let mut words = format!(
        "{} {}@{} paragraph {}: {}",
        note.name, note.claim, note.version, note.paragraph, note.words
    );
    if let Some(selected) = &note.selected {
        words.push_str(&format!("\n  {}", selected_line(selected).trim_end()));
    }
    words
}

/// A note as an answer gives it: `note`, `claim`, `version`, `correlation`,
/// `paragraph`, `selected` and `words`.
pub fn note_json(note: &crate::sends::SentNote) -> Value {
    json!({
        "note": note.note,
        "claim": note.claim,
        "version": note.version,
        "correlation": note.correlation,
        "paragraph": note.paragraph,
        "selected": selected_json(note.selected.as_ref()),
        "words": note.words,
    })
}

/// The answer of a reject, `boom-reject/4`: the answer of a reject
/// before, its reason null where it gives none, with `round` and `notes`.
fn rejected_answer(ending: Ending, rejected: &Rejected) -> Answer {
    let mut answer = closed_answer(
        "reject",
        &rejected.versions,
        &rejected.state,
        rejected.written.seq(),
    );
    let round = match ending {
        Ending::Neither => None,
        Ending::SendBack => Some("send_back"),
        Ending::Drop => Some("drop"),
    };
    if answer.json["reason"] == json!("") {
        answer.json["reason"] = Value::Null;
    }
    answer.json["round"] = json!(round);
    answer.json["notes"] = rejected
        .notes
        .iter()
        .map(|note| note_json(&crate::sends::SentNote::of(&rejected.state, note)))
        .collect();
    if ending != Ending::Neither {
        let by = answer.json["by"].as_str().unwrap_or_default().to_owned();
        let mut words: String = answer
            .words
            .lines()
            .filter(|line| !line.starts_with("rejected by "))
            .map(|line| format!("{line}\n"))
            .collect();
        let act = if ending == Ending::SendBack {
            format!(
                "sent back by {by} with {}",
                plural(rejected.notes.len(), "note", "notes")
            )
        } else {
            format!("dropped by {by}")
        };
        let reason = answer.json["reason"]
            .as_str()
            .map(|reason| format!(": {reason}"))
            .unwrap_or_default();
        words.push_str(&format!(
            "{act}{reason}, by entry {}\n",
            rejected.written.seq()
        ));
        for note in &rejected.notes {
            words.push_str(&format!("  {}\n", note_words(note)));
        }
        answer.words = words;
    }
    answer
}

/// `boom withdraw`: one or more proposed versions withdrawn by their
/// author, with one reason and no signature
/// (the-author-of-a-proposal-withdraws-it).
fn withdraw(
    path: &Location,
    targets: &[String],
    reason: Option<String>,
    provenance: Option<String>,
    person: Option<String>,
    env: &Env,
) -> Result<Answer, Failure> {
    let versions = named_targets("withdraw", targets)?;
    let actor = match (provenance, person) {
        (Some(provenance), None) if !provenance.trim().is_empty() => Actor::Agent { provenance },
        (None, Some(person)) => Actor::Person(person),
        _ => return Err(Failure::refused(
            "a withdrawal names its author: an agent's with --provenance, a person's with --person",
        )),
    };
    let Some(reason) = reason.filter(|reason| !reason.trim().is_empty()) else {
        return Err(Failure::refused(
            "a withdrawal gives its reason, with --reason",
        ));
    };
    let mut store = Store::open_to_write(path)?;
    let (written, state) = write(
        &mut store,
        &Scope::names(versions.iter().map(|named| named.name.clone())),
        None,
        &[],
        |_| {
            Ok(Entry {
                at: env.clock.now(),
                rules: crate::judge::RULES,
                read: None,
                actor,
                act: Act::Withdrawn {
                    versions: versions.clone(),
                    reason,
                },
            })
        },
    )?;
    Ok(closed_answer("withdraw", &versions, &state, written.seq()))
}

/// `boom deprecate`: one or more accepted versions taken out of force by a
/// person, with one reason and nothing in their place, in one entry that
/// the key signs one time
/// (boom-supersede-retires-an-accepted-claim).
fn deprecate(
    path: &Location,
    targets: &[String],
    reason: Option<String>,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let versions = named_targets("deprecate", targets)?;
    let Some(key) = key else {
        return Err(Failure::refused(
            "only a person deprecates a claim: boom deprecate takes the person's --key, or the key in Boom's settings",
        ));
    };
    let Some(reason) = reason.filter(|reason| !reason.trim().is_empty()) else {
        return Err(Failure::refused(
            "a deprecation gives its reason, with --reason",
        ));
    };
    let mut store = Store::open_to_write(path)?;
    let signer = keys.signer(key)?;
    // What still names each claim, but for a version that the act takes.
    let naming: Vec<Vec<store::NamedBy>> = store.read(|conn| {
        versions
            .iter()
            .map(|named| {
                let mut naming = store::named_by(conn, &named.name, &named.version)?;
                naming.retain(|by| {
                    !versions
                        .iter()
                        .any(|taken| taken.name == by.name && taken.version == by.version)
                });
                Ok(naming)
            })
            .collect::<Result<_, Failure>>()
    })?;
    let mut scope = Scope::names(versions.iter().map(|named| named.name.clone()));
    scope.deprecated = scope.names.clone();
    let mut by = String::new();
    let (written, state) = write_told(&mut store, &scope, Some(signer.as_ref()), &[], |state| {
        by = person_of(state, signer.as_ref(), key)?;
        let entry = Entry {
            at: env.clock.now(),
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Person(by.clone()),
            act: Act::Deprecated {
                versions: versions.clone(),
                reason: reason.clone(),
            },
        };
        Ok((entry, deprecate_told(state, &versions, &naming, &reason)))
    })?;
    let seq = written.seq();
    let mut listed = Vec::with_capacity(versions.len());
    let mut words = String::new();
    for (named, naming) in versions.iter().zip(&naming) {
        let claim = state
            .holding(&named.name, &named.version)
            .expect("a version deprecated is in the state");
        let status = claim
            .version(&named.version)
            .expect("a version deprecated is in the state")
            .status
            .as_str();
        words.push_str(&format!("{}@{} is {status}\n", named.name, named.version));
        for by in naming {
            words.push_str(&format!("  still there: {}\n", by.words()));
        }
        listed.push(json!({
            "claim": named.name,
            "version": named.version,
            "kind": claim.kind.as_str(),
            "status": status,
            "named_by": naming
                .iter()
                .map(|by| json!({
                    "how": by.how,
                    "kind": by.kind,
                    "claim": by.name,
                    "version": by.version,
                    "status": by.status,
                }))
                .collect::<Vec<_>>(),
        }));
    }
    words.push_str(&format!("deprecated by {by}: {reason}, by entry {seq}\n"));
    Ok(Answer {
        json: json!({
            "format": "boom-deprecate/1",
            "deprecated": listed,
            "by": by,
            "reason": reason,
            "entry": seq,
        }),
        words,
    })
}

/// What a deprecation of `versions` takes out of force, which the person
/// reads before the key signs: each claim with its kind and its statement,
/// under it each version of `naming` that still names it, and the reason.
/// What names a claim stays as it is: Boom marks its link out of date.
fn deprecate_told(
    state: &State,
    versions: &[Named],
    naming: &[Vec<store::NamedBy>],
    reason: &str,
) -> String {
    let mut told = format!(
        "This act takes {} out of force, with nothing in {} place:\n",
        plural(versions.len(), "claim", "claims"),
        if versions.len() == 1 { "its" } else { "their" }
    );
    for (named, naming) in versions.iter().zip(naming) {
        let held = state.holding(&named.name, &named.version);
        let kind = held.map_or("claim", |claim| claim.kind.as_str());
        told.push_str(&format!("  {kind} {}@{}\n", named.name, named.version));
        if let Some(version) = held.and_then(|claim| claim.version(&named.version)) {
            told.push_str(&format!("    {}\n", version.proposal.statement));
        }
        for by in naming {
            told.push_str(&format!("    still there: {}\n", by.words()));
        }
    }
    told.push_str(&format!("Why: {reason}\n"));
    told
}

/// What a send wrote: the person who sent, the entry appended, none
/// where no note waited to be sent, and each note it sent, in the order
/// written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sending {
    /// The person who sent.
    pub person: String,
    /// The entry appended; none where it appended nothing.
    pub sent: Option<u64>,
    /// The notes it sent, in the order written.
    pub notes: Vec<crate::sends::SentNote>,
}

/// Sends every note of the person `person` names not yet sent, at `now`:
/// one entry with the person's name and no signature that names each,
/// through the write path of a withdrawal; nothing where no note waits to
/// be sent (the-person-sends-the-notes-written-outside-a-round-in-one-act).
/// The person is `person`, registered, or the one person the store
/// registers. `boom send` and the page's Send write through it.
pub fn send(store: &mut Store, person: Option<&str>, now: u64) -> Result<Sending, Failure> {
    let scope = store.read(crate::store::notes_scope)?;
    let state = store.state_for(&scope)?;
    let person = crate::page::person_who(&state, person, "sends")?;
    if state.unsent(&person).is_empty() {
        return Ok(Sending {
            person,
            sent: None,
            notes: Vec::new(),
        });
    }
    let mut notes: Vec<crate::sends::SentNote> = Vec::new();
    let (written, _) = write(store, &scope, None, &[], |state| {
        let unsent = state.unsent(&person);
        notes = unsent
            .iter()
            .map(|note| crate::sends::SentNote::of(state, note))
            .collect();
        Ok(Entry {
            at: now,
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Person(person.clone()),
            act: Act::Sent {
                notes: unsent.iter().map(|note| note.name.clone()).collect(),
            },
        })
    })?;
    Ok(Sending {
        person,
        sent: Some(written.seq()),
        notes,
    })
}

/// A note as a send gives it in words: `<name> <claim>@<version>
/// paragraph <n>: <words>`, and under it, where it holds selected words,
/// the line `selected: <before>[<words>]<after>`.
fn sent_note_words(note: &crate::sends::SentNote) -> String {
    let mut words = format!(
        "{} {}@{} paragraph {}: {}\n",
        note.note, note.claim, note.version, note.paragraph, note.words
    );
    if let Some(selected) = &note.selected {
        words.push_str(&format!("  {}", selected_line(selected)));
    }
    words
}

/// The answer of `boom send`, `boom-send/1`: the person, the entry it
/// appended or null, and each note it sent.
fn sending_answer(sending: &Sending) -> Answer {
    let person = &sending.person;
    let words = match sending.sent {
        None => format!("No note of {person} waits to be sent.\n"),
        Some(seq) => {
            let mut words = format!(
                "The send of {person} takes {}, by entry {seq}:\n",
                judge::notes_words(sending.notes.len())
            );
            for note in &sending.notes {
                words.push_str(&format!("  {}", sent_note_words(note)));
            }
            words
        }
    };
    Answer {
        json: json!({
            "format": "boom-send/1",
            "person": person,
            "sent": sending.sent,
            "notes": sending
                .notes
                .iter()
                .map(crate::sends::SentNote::json)
                .collect::<Vec<_>>(),
        }),
        words,
    }
}

/// The refusal of a reader's position `after` past `head`, the last entry
/// that the tables hold: the log's last, unless `stopped` stopped them.
fn past_the_end(after: u64, head: u64, stopped: Option<&Stopped>) -> Failure {
    Failure::refused(match stopped {
        None => {
            format!("--after {after} names an entry after the log: the log ends at entry {head}")
        }
        Some(_) => format!(
            "--after {after} names an entry after the tables: the tables end at entry {head}"
        ),
    })
}

/// The number of an entry as `--after` gives it: a whole number of 0 or
/// more.
fn entry_number(given: &str) -> Result<u64, String> {
    given.parse().map_err(|_| {
        format!("--after is the number of an entry, a whole number of 0 or more: {given} is not")
    })
}

/// `boom sends`: each counted send after the entry `after`, the oldest
/// first, and the log's last settled entry, which the reader saves as its
/// next position (a-reader-keeps-its-own-position). A send after that entry
/// can still move to another number, so it comes once it is settled. It
/// reads the store as `boom wait` does and writes nothing; a position after
/// the log's last entry is refused, since a reader there reads another
/// store.
fn sends(path: &Location, after: u64) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;
    let settled = store.settled()?;
    store.read(|conn| {
        let mut read = crate::sends::sends(conn, after)?;
        if after > read.head {
            return Err(past_the_end(after, read.head, conn.stopped()?.as_ref()));
        }
        let head = read.head.min(settled);
        read.sends.retain(|send| send.entry <= head);
        let mut words = String::new();
        if read.sends.is_empty() {
            words.push_str(&format!("No send after entry {after}.\n"));
        }
        for send in &read.sends {
            words.push_str(&format!(
                "entry {}: {} sent {} at {}\n",
                send.entry,
                send.person,
                judge::notes_words(send.notes.len()),
                crate::page::time_words(send.at)
            ));
            for note in &send.notes {
                words.push_str(&format!("  {}", sent_note_words(note)));
            }
        }
        words.push_str(&format!("head: {head}\n"));
        Ok(Answer {
            json: json!({
                "format": "boom-sends/1",
                "after": after,
                "head": head,
                "stopped": conn.stopped()?,
                "sends": read.sends.iter().map(crate::sends::Send::json).collect::<Vec<_>>(),
            }),
            words,
        })
    })
}

/// `boom acts`: each act after the entry `after` that closed a version of
/// `target`, an origin or a correlation id, the oldest first, the versions
/// of it that wait, and the log's last settled entry, which the reader saves as its next position
/// (boom-acts-gives-each-act-on-an-origins-versions-after-a-readers-position),
/// `boom-acts/1`. It writes nothing, and refuses a position after that
/// entry.
fn acts(path: &Location, target: &crate::round::Target, after: u64) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;
    let settled = store.settled()?;
    store.read(|conn| {
        let read = crate::round::acts(conn, target, after, settled)?;
        let head = read.head;
        if after > head {
            let last = crate::store::head_entry(conn)?.0;
            return Err(if after > last {
                past_the_end(after, last, conn.stopped()?.as_ref())
            } else {
                Failure::refused(format!(
                    "--after {after} names an entry that the cloud does not hold yet, whose number can still move: the last settled entry is {head}"
                ))
            });
        }
        let named = round_target_words(target);
        let correlation = matches!(target, crate::round::Target::Correlation(_));
        let mut words: String = read.acts.iter().map(round_act_words).collect();
        if read.acts.is_empty() {
            words.push_str(&format!("No act on {named} after entry {after}.\n"));
        }
        let waits = named_words(&read.waits);
        if !waits.is_empty() {
            words.push_str(&format!("waits: {}\n", waits.join(", ")));
        }
        words.push_str(&format!("head: {head}\n"));
        Ok(Answer {
            json: json!({
                "format": "boom-acts/1",
                "origin": (!correlation).then_some(&named),
                "correlation": correlation.then_some(&named),
                "after": after,
                "head": head,
                "stopped": conn.stopped()?,
                "acts": read.acts.iter().map(round_act_json).collect::<Vec<_>>(),
                "waits": waits,
            }),
            words,
        })
    })
}

/// The versions of `targets`, each `<name>@<version>`.
fn named_targets(command: &str, targets: &[String]) -> Result<Vec<Named>, Failure> {
    targets
        .iter()
        .map(|target| {
            version_target(command, target).map(|(name, version)| Named {
                name: name.to_owned(),
                version: version.to_owned(),
            })
        })
        .collect()
}

/// The answer of a reject or a withdrawal: each version with its status,
/// then who closed them, the reason and the entry.
fn closed_answer(command: &str, versions: &[Named], state: &State, seq: u64) -> Answer {
    let closed: Vec<&judge::Version> = versions
        .iter()
        .map(|named| {
            state
                .holding(&named.name, &named.version)
                .and_then(|claim| claim.version(&named.version))
                .expect("a version closed is in the state")
        })
        .collect();
    let first = closed[0];
    let reason = first.reason.clone().unwrap_or_default();
    let (format, key, by) = match command {
        "reject" => (
            "boom-reject/4",
            "rejected",
            first.decided_by.clone().unwrap_or_default(),
        ),
        _ => (
            "boom-withdraw/1",
            "withdrawn",
            first
                .decided_by
                .clone()
                .unwrap_or_else(|| "its author".to_owned()),
        ),
    };
    let listed: Vec<Value> = versions
        .iter()
        .zip(&closed)
        .map(|(named, version)| {
            json!({
                "claim": named.name,
                "version": named.version,
                "status": version.status.as_str(),
            })
        })
        .collect();
    let mut words = String::new();
    for (named, version) in versions.iter().zip(&closed) {
        words.push_str(&format!(
            "{}@{} is {}\n",
            named.name,
            named.version,
            version.status.as_str()
        ));
    }
    words.push_str(&format!("{key} by {by}: {reason}, by entry {seq}\n"));
    Answer {
        json: json!({
            "format": format,
            key: listed,
            "by": by,
            "reason": reason,
            "entry": seq,
        }),
        words,
    }
}

fn actor_words(actor: &Actor) -> String {
    match actor {
        Actor::Person(name) => name.clone(),
        Actor::Agent { provenance } => format!("an agent ({provenance})"),
    }
}

/// A version's fields as `boom show` gives them, of a claim of the kind
/// `kind`: only a context's gives its tiers.
fn version_json(view: &store::VersionView, kind: &str) -> serde_json::Map<String, Value> {
    // A person's reject and an author's withdrawal carry their reason;
    // every other decision is an accept, a record that came in as history
    // among them.
    let withdrawn = view.status == judge::Status::Withdrawn.as_str();
    let rejected = view.reason.is_some() && !withdrawn;
    let accepted = view.decided_by.is_some() && view.reason.is_none();
    let mut object = serde_json::Map::new();
    object.insert("version".into(), json!(view.version));
    object.insert("status".into(), json!(view.status));
    object.insert("base".into(), json!(view.base));
    object.insert("repositories".into(), json!(view.repositories));
    object.insert("contexts".into(), json!(view.contexts));
    object.insert("paths".into(), json!(view.paths));
    if kind == Kind::Context.as_str() {
        insert_tiers(&mut object, view.testing_tier, view.planning_tier);
    }
    object.insert("proposer".into(), json!(view.proposer));
    object.insert("proposed_in".into(), json!(view.proposed_in));
    object.insert("correlation".into(), json!(view.correlation));
    object.insert(
        "accepted_by".into(),
        json!(view.decided_by.as_ref().filter(|_| accepted)),
    );
    object.insert(
        "rejected_by".into(),
        json!(view.decided_by.as_ref().filter(|_| rejected)),
    );
    object.insert("decided_in".into(), json!(view.decided_in));
    // A send back that names a note, and a drop, may give no reason.
    object.insert(
        "reason".into(),
        json!(view.reason.as_deref().filter(|reason| !reason.is_empty())),
    );
    // A version that a person deprecated keeps its accept, and says who took
    // it out of force, when and why.
    if let Some(act) = &view.deprecated {
        object.insert(
            "deprecated".into(),
            json!({
                "by": act.by,
                "entry": act.entry,
                "at": act.at,
                "reason": act.reason,
            }),
        );
    }
    object
}

fn version_words(view: &store::VersionView) -> String {
    let mut words = format!("{} {}", view.version, view.status);
    if let Some(base) = &view.base {
        words.push_str(&format!(", amends {base}"));
    }
    words.push_str(&format!(
        ", proposed by {} in entry {}",
        actor_words(&view.proposer),
        view.proposed_in
    ));
    if let Some(id) = &view.correlation {
        words.push_str(&format!(" with the correlation id {id}"));
    }
    if view.status == judge::Status::Withdrawn.as_str() {
        let by = view.decided_by.as_deref().unwrap_or("its author");
        if let Some(seq) = view.decided_in {
            words.push_str(&format!("; withdrawn by {by} in entry {seq}"));
        }
    } else if let (Some(by), Some(seq)) = (&view.decided_by, view.decided_in) {
        let act = if view.reason.is_some() {
            "rejected"
        } else {
            "accepted"
        };
        words.push_str(&format!("; {act} by {by} in entry {seq}"));
    }
    if let Some(reason) = view.reason.as_deref().filter(|reason| !reason.is_empty()) {
        words.push_str(&format!(": {reason}"));
    }
    if let Some(act) = &view.deprecated {
        words.push_str(&format!(
            "; deprecated by {} on {} in entry {}: {}",
            act.by,
            &crate::page::time_words(act.at)[..10],
            act.entry,
            act.reason
        ));
    }
    words
}

fn show(
    path: &Location,
    target: &str,
    repository: Option<&str>,
    paragraphs_only: bool,
) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;
    store.read(|conn| with_stopped(conn, show_in(conn, target, repository, paragraphs_only)?))
}

/// What `boom show` gives of `target`, from the tables of `conn`.
fn show_in(
    conn: &dyn Db,
    target: &str,
    repository: Option<&str>,
    paragraphs_only: bool,
) -> Result<Answer, Failure> {
    if target.contains(':') {
        return show_change(conn, target);
    }
    let named;
    let (name, version) = if !target.is_empty() && target.bytes().all(|b| b.is_ascii_digit()) {
        named = entry_target(conn, target)?;
        (named.0.as_str(), Some(named.1.as_str()))
    } else {
        match target.split_once('@') {
            Some((name, version)) => (name, Some(version)),
            None => (target, None),
        }
    };
    let mut claims = store::claim_views(conn, name)?;
    if claims.is_empty() {
        return Err(Failure::refused(format!("no claim has the name {name}")));
    }
    if let Some(repository) = repository {
        claims.retain(|claim| claim.binding.repository() == Some(repository));
        if claims.is_empty() {
            return Err(Failure::refused(format!(
                "{name} has no term for the repository {repository}"
            )));
        }
    }
    let Some(version) = version else {
        if paragraphs_only {
            return Err(Failure::refused(format!(
                    "--paragraphs gives the paragraphs of one version, <name>@<version>: name a version of {name}"
                )));
        }
        // A word with several terms: that of the whole system, then of
        // each repository, then of each context.
        if let [claim] = claims.as_slice() {
            let (object, words) = claim_shown(conn, claim)?;
            let mut json = serde_json::Map::new();
            json.insert("format".into(), json!("boom-show/4"));
            json.extend(object);
            return Ok(Answer {
                json: Value::Object(json),
                words,
            });
        }
        let mut terms = Vec::with_capacity(claims.len());
        let mut words = String::new();
        for claim in &claims {
            let (object, shown) = claim_shown(conn, claim)?;
            terms.push(Value::Object(object));
            if !words.is_empty() {
                words.push('\n');
            }
            words.push_str(&shown);
        }
        return Ok(Answer {
            json: json!({
                "format": "boom-show/4",
                "claim": name,
                "kind": claims[0].kind,
                "terms": terms,
            }),
            words,
        });
    };
    let (claim, view) = claims
        .iter()
        .find_map(|claim| {
            claim
                .versions
                .iter()
                .find(|view| view.version == version)
                .map(|view| (claim, view))
        })
        .ok_or_else(|| Failure::refused(format!("the claim {name} has no version {version}")))?;
    let body = store::body_text(conn, view.body.as_deref())?;
    let (imported, history) = proposed_with(conn, view.proposed_in)?;
    let mut object = serde_json::Map::new();
    object.insert("format".into(), json!("boom-show/4"));
    object.insert("claim".into(), json!(claim.name));
    object.insert("kind".into(), json!(claim.kind));
    object.extend(binding_json(claim));
    object.extend(version_json(view, &claim.kind));
    object.insert("statement".into(), json!(view.statement));
    let (relates, relationship_words) = relationship_shown(conn, view)?;
    object.extend(relates);
    object.insert("scenarios".into(), json!(view.scenarios));
    object.insert("replaces".into(), json!(view.replaces));
    object.insert("body_fingerprint".into(), json!(view.body));
    object.insert("body".into(), json!(body));
    object.insert("imported".into(), json!(imported));
    object.insert("history".into(), json!(history));
    let narrative = claim.kind == Kind::Narrative.as_str();
    let (edges, edge_words) = edges_shown(conn, view, &claim.kind)?;
    object.extend(edges);
    let view_words = match &view.view {
        Some(shown) => {
            object.insert("view".into(), json!(shown));
            format!("view: {shown}\n")
        }
        None => String::new(),
    };
    // The paragraphs of a version of any claim, its statement as
    // paragraph 0, its answers and the notes on it
    // (a-note-is-on-a-paragraph-of-any-claims-version).
    let mut scope = Scope::names([name]);
    scope.intents.extend(view.intents.iter().map(|stored| {
        stored
            .split_once('@')
            .map_or(stored.as_str(), |(name, _)| name)
            .to_owned()
    }));
    let state = store::load_state_for(conn, &scope)?;
    let (intents, intent_words) = intents_shown(&state, &view.intents);
    object.insert("intents".into(), intents);
    let numbered = crate::narrative::numbered(&view.statement, body.as_deref().unwrap_or_default());
    object.insert(
        "paragraphs".into(),
        Value::Array(
            numbered
                .iter()
                .map(|paragraph| {
                    json!({
                        "number": paragraph.number,
                        "fingerprint": paragraph.fingerprint,
                        "kind": paragraph.kind,
                        "words": paragraph.words,
                    })
                })
                .collect(),
        ),
    );
    if paragraphs_only {
        let words = numbered
            .iter()
            .map(|paragraph| {
                format!(
                    "\u{b6}{} {}: {}\n",
                    paragraph.number, paragraph.kind, paragraph.words
                )
            })
            .collect();
        return Ok(Answer {
            json: Value::Object(object),
            words,
        });
    }
    let (answers, answer_words) = answers_shown(view);
    object.insert("answers".into(), answers);
    let (notes, note_words) = notes_shown(&state, name, &[version]);
    object.insert("notes".into(), notes);
    let mut narrative_words = String::new();
    if narrative {
        object.insert("images".into(), json!(view.images));
        let image_words: String = view
            .images
            .iter()
            .map(|image| format!("image: sha256-{image}\n"))
            .collect();
        narrative_words = format!("paragraphs: {}\n{image_words}", numbered.len() - 1);
    }
    narrative_words.push_str(&answer_words);
    narrative_words.push_str(&note_words);
    let (bindings, binding_words) = bindings_shown(conn, view)?;
    object.insert("bindings".into(), bindings);
    let mut words = format!(
        "{} {}@{}\n{}\n",
        claim.kind,
        claim.name,
        version_words(view),
        view.statement
    );
    words.push_str(&relationship_words);
    for scenario in &view.scenarios {
        words.push_str(&format!("scenario: {scenario}\n"));
    }
    if !view.replaces.is_empty() {
        // The old words are given to the person who accepts the term.
        words.push_str(&format!("replaces: {}\n", view.replaces.join(", ")));
    }
    words.push_str(&format!(
        "binds: {}\n",
        context::binds_words(&view.repositories, &view.contexts)
    ));
    words.push_str(&binding_words);
    for glob in &view.paths {
        words.push_str(&format!("path: {glob}\n"));
    }
    if claim.kind == Kind::Context.as_str() {
        words.push_str(&tiers_words(view.testing_tier, view.planning_tier));
    }
    if let Some(history) = &history {
        words.push_str(&format!("history: {}", history.status.as_str()));
        if let Some(by) = &history.by {
            words.push_str(&format!(" by {by}"));
        }
        words.push('\n');
    }
    if let Some(imported) = &imported {
        words.push_str(&format!(
            "imported from {} of {}",
            imported.from, imported.repository
        ));
        if let Some(legacy) = &imported.legacy {
            words.push_str(&format!(", {legacy}"));
        }
        if imported.drafted {
            words.push_str(", its scenarios drafted");
        }
        words.push('\n');
    }
    words.push_str(&view_words);
    words.push_str(&edge_words);
    words.push_str(&intent_words);
    words.push_str(&narrative_words);
    if let Some(body) = &body {
        words.push('\n');
        words.push_str(body);
        if !body.ends_with('\n') {
            words.push('\n');
        }
    }
    Ok(Answer {
        json: Value::Object(object),
        words,
    })
}

/// The intent versions that a version names, as `boom show
/// <name>@<version>` gives them, in their order: each with its subject and
/// the intent's state now.
fn intents_shown(state: &State, intents: &[String]) -> (Value, String) {
    let mut shown = Vec::with_capacity(intents.len());
    let mut words = String::new();
    for stored in intents {
        let (name, version) = stored.split_once('@').unwrap_or((stored, ""));
        let intent = state.intents.get(name);
        let subject = intent
            .and_then(|intent| intent.version(version))
            .map(|held| held.intent.subject.clone());
        let intent_state = intent.map(|intent| intent.state);
        shown.push(json!({
            "intent": name,
            "version": version,
            "subject": subject,
            "state": intent_state.map(crate::intent::IntentState::as_str),
        }));
        words.push_str(&format!(
            "intent: {name}@{version}, {}: {}\n",
            intent_state.map_or("held by no intent", crate::intent::IntentState::words),
            subject.as_deref().unwrap_or_default()
        ));
    }
    (Value::Array(shown), words)
}

/// The edges of a version as `boom show <name>@<version>` gives them, in
/// their order: for an edge to a claim, the version it meant and its
/// statement, marked out of date as [`store::link`] says; for a change,
/// `Before:` and `Now:`; for an origin, its file and fingerprint, or its
/// repository, commit and path.
fn edges_shown(
    conn: &dyn Db,
    view: &store::VersionView,
    kind: &str,
) -> Result<(serde_json::Map<String, Value>, String), Failure> {
    let mut object = serde_json::Map::new();
    let mut words = String::new();
    let mut kinds = vec![("source", &view.source), ("changes", &view.changes)];
    if kind == Kind::Narrative.as_str() {
        // The claims a narrative includes, each at the version it meant.
        kinds.push(("includes", &view.includes));
    }
    if kind == Kind::Outline.as_str() {
        // The narratives an outline holds, in its order, each at the
        // version it meant.
        kinds.push(("narratives", &view.narratives));
    }
    // The version of the claim that forced it.
    let cause: Vec<String> = view.cause.iter().cloned().collect();
    if !cause.is_empty() {
        kinds.push(("cause", &cause));
    }
    for (flag, edges) in kinds {
        let mut shown = Vec::with_capacity(edges.len());
        for stored in edges.iter() {
            let (name, version) = stored.split_once('@').unwrap_or((stored, ""));
            let (statement, _) = store::meant(conn, name, version)?.ok_or_else(|| {
                Failure::not_run(format!(
                    "the views hold no version {stored}, which an edge names"
                ))
            })?;
            let link = store::link(conn, name, version)?;
            let mut edge = json!({
                "claim": name,
                "version": version,
                "statement": statement,
                "accepted": link.accepted,
                "out_of_date": link.out_of_date(),
                "superseded_by": link.superseded_by,
            });
            words.push_str(&format!("{flag}: {stored}{}\n", link.words()));
            if flag == "changes" {
                edge["before"] = json!(statement);
                edge["now"] = json!(view.statement);
                words.push_str(&format!(
                    "  Before: {statement}\n  Now: {}\n",
                    view.statement
                ));
            } else {
                words.push_str(&format!("  {statement}\n"));
            }
            shown.push(edge);
        }
        object.insert(flag.into(), Value::Array(shown));
    }
    for origin in &view.origin {
        words.push_str(&format!("origin: {}\n", origin.words()));
    }
    object.insert(
        "origin".into(),
        Value::Array(view.origin.iter().map(origin_json).collect()),
    );
    // Each accepted version of another claim that it supersedes, in the
    // order that it names them, with its reason.
    let mut supersedes = Vec::with_capacity(view.supersedes.len());
    for supersession in &view.supersedes {
        let stored = &supersession.claim;
        let (name, version) = stored.split_once('@').unwrap_or((stored, ""));
        let (statement, accepted) = store::meant(conn, name, version)?.ok_or_else(|| {
            Failure::not_run(format!(
                "the views hold no version {stored}, which an edge names"
            ))
        })?;
        words.push_str(&format!("supersedes: {stored}\n  {statement}\n"));
        if let Some(reason) = &supersession.reason {
            words.push_str(&format!("  reason: {reason}\n"));
        }
        supersedes.push(json!({
            "claim": name,
            "version": version,
            "statement": statement,
            "accepted": accepted,
            "reason": supersession.reason,
        }));
    }
    object.insert("supersedes".into(), Value::Array(supersedes));
    Ok((object, words))
}

/// How the two contexts of a relationship's version relate, as `boom show`
/// gives it after the statement: its line, and each context and each term
/// of it marked out of date where another version of that claim is
/// accepted now. Nothing for a version of another kind.
fn relationship_shown(
    conn: &dyn Db,
    view: &store::VersionView,
) -> Result<(serde_json::Map<String, Value>, String), Failure> {
    let mut object = serde_json::Map::new();
    let Some(relationship) = &view.relationship else {
        return Ok((object, String::new()));
    };
    let mut words = format!("{}\n", relationship.line());
    let mut late = Vec::new();
    let named = relationship
        .contexts()
        .into_iter()
        .map(|stored| ("context", stored))
        .chain(
            relationship
                .terms
                .iter()
                .map(|crossing| ("term", crossing.term.as_str())),
        );
    for (what, stored) in named {
        let (name, version) = stored.split_once('@').unwrap_or((stored, ""));
        let (_, accepted) = store::meant(conn, name, version)?.ok_or_else(|| {
            Failure::not_run(format!(
                "the views hold no version {stored}, which a relationship names"
            ))
        })?;
        if let Some(accepted) = accepted.filter(|accepted| accepted != version) {
            words.push_str(&format!(
                "{what}: {stored}, out of date: {name}@{accepted} is accepted\n"
            ));
            late.push(stored);
        }
    }
    object.insert("relationship".into(), json!(relationship));
    object.insert("line".into(), json!(relationship.line()));
    object.insert("out_of_date".into(), json!(late));
    Ok((object, words))
}

/// The relationships whose accepted version names the context `claim`, as
/// `boom show <context>` gives them under `relationships:`, by name.
fn relationships_shown(
    conn: &dyn Db,
    claim: &store::ClaimView,
) -> Result<(Value, String), Failure> {
    let state = store::relating_to(conn, &claim.name)?;
    let mut words = String::new();
    let mut listed = Vec::new();
    for (found, version, relationship) in state.relationships_of(&claim.name) {
        if listed.is_empty() {
            words.push_str("\nrelationships:\n");
        }
        let line = relationship.line();
        words.push_str(&format!(
            "  {}@{}: {line}\n",
            found.name, version.proposal.version
        ));
        listed.push(json!({
            "claim": found.name,
            "version": version.proposal.version,
            "line": line,
        }));
    }
    Ok((Value::Array(listed), words))
}

/// The versions that supersede a version of `claim`, as `boom show
/// <name>` gives them under `superseded by:`, each with its status and
/// the version of `claim` that its edge meant.
fn superseding_shown(conn: &dyn Db, claim: &store::ClaimView) -> Result<(Value, String), Failure> {
    let found = store::superseding(conn, &claim.name)?;
    let mut words = String::new();
    if !found.is_empty() {
        words.push_str("\nsuperseded by:\n");
    }
    for superseding in &found {
        words.push_str(&format!(
            "  {}@{} {}, on {}@{}\n",
            superseding.name,
            superseding.version,
            superseding.status,
            claim.name,
            superseding.meant
        ));
    }
    let listed = found
        .iter()
        .map(|superseding| {
            json!({
                "claim": superseding.name,
                "version": superseding.version,
                "status": superseding.status,
                "meant": superseding.meant,
            })
        })
        .collect();
    Ok((Value::Array(listed), words))
}

/// The contexts a version binds, as `boom show <name>@<version>` gives
/// them: each with the version that the binding meant, marked out of date
/// where another version of that context is accepted now.
fn bindings_shown(conn: &dyn Db, view: &store::VersionView) -> Result<(Value, String), Failure> {
    let mut shown = Vec::with_capacity(view.contexts.len());
    let mut words = String::new();
    for stored in &view.contexts {
        let (name, version) = stored.split_once('@').unwrap_or((stored, ""));
        let (_, accepted) = store::meant(conn, name, version)?.ok_or_else(|| {
            Failure::not_run(format!(
                "the views hold no version {stored}, which a binding names"
            ))
        })?;
        let out_of_date = accepted
            .as_deref()
            .is_some_and(|accepted| accepted != version);
        words.push_str(&format!("context: {stored}"));
        if let (true, Some(accepted)) = (out_of_date, &accepted) {
            words.push_str(&format!(", out of date: {name}@{accepted} is accepted"));
        }
        words.push('\n');
        shown.push(json!({
            "context": name,
            "version": version,
            "accepted": accepted,
            "out_of_date": out_of_date,
        }));
    }
    Ok((Value::Array(shown), words))
}

/// The claims whose accepted version binds the context `claim`, as
/// `boom show <context>` gives them under `bound:`, each with the version
/// of the context that its binding meant.
fn bound_shown(conn: &dyn Db, claim: &store::ClaimView) -> Result<(Value, String), Failure> {
    let bound = store::bound_to(conn, &claim.name)?;
    let mut words = String::new();
    if !bound.is_empty() {
        words.push_str("\nbound:\n");
    }
    for found in &bound {
        words.push_str(&format!(
            "  {}@{}, on {}@{}",
            found.name, found.version, claim.name, found.meant
        ));
        if let Some(accepted) = claim.standing.as_deref().filter(|a| *a != found.meant) {
            words.push_str(&format!(
                ", out of date: {}@{accepted} is accepted",
                claim.name
            ));
        }
        words.push('\n');
    }
    let listed = bound
        .iter()
        .map(|found| {
            json!({
                "claim": found.name,
                "version": found.version,
                "meant": found.meant,
            })
        })
        .collect();
    Ok((Value::Array(listed), words))
}

/// The other versions of a claim as a tree by base, each amendment under
/// the version it amends and the versions of one base newest first, one
/// line pair each, indented by its depth.
fn tree_words(others: &[&store::VersionView], context: bool) -> String {
    fn under(
        others: &[&store::VersionView],
        context: bool,
        base: Option<&str>,
        depth: usize,
        words: &mut String,
    ) {
        let roots = |view: &&&store::VersionView| match base {
            None => view
                .base
                .as_deref()
                .is_none_or(|base| !others.iter().any(|other| other.version == base)),
            Some(base) => view.base.as_deref() == Some(base),
        };
        for view in others.iter().filter(roots) {
            let indent = "  ".repeat(depth + 1);
            words.push_str(&format!(
                "{indent}{}\n{indent}  {}\n{indent}  binds: {}\n",
                version_words(view),
                view.statement,
                context::binds_words(&view.repositories, &view.contexts)
            ));
            if context {
                for line in tiers_words(view.testing_tier, view.planning_tier).lines() {
                    words.push_str(&format!("{indent}  {line}\n"));
                }
            }
            under(others, context, Some(&view.version), depth + 1, words);
        }
    }
    let mut words = String::new();
    under(others, context, None, 0, &mut words);
    words
}

/// The claims that rest on `claim`, as `boom show <name>` gives them:
/// each version that counts for its claim and names a version of `claim`
/// as a source, then each that changes one.
fn resting_shown(
    conn: &dyn Db,
    claim: &store::ClaimView,
) -> Result<(serde_json::Map<String, Value>, String), Failure> {
    let resting: Vec<store::Resting> = store::resting_on(conn, &claim.name)?
        .into_iter()
        .filter(|resting| {
            claim
                .versions
                .iter()
                .any(|view| view.version == resting.meant)
        })
        .collect();
    let mut object = serde_json::Map::new();
    let mut words = String::new();
    for (edge, field, heading) in [
        ("source", "source_of", "source of"),
        ("changes", "changed_by", "changed by"),
    ] {
        let found: Vec<&store::Resting> = resting.iter().filter(|r| r.edge == edge).collect();
        if !found.is_empty() {
            words.push_str(&format!("\n{heading}:\n"));
        }
        for resting in &found {
            words.push_str(&format!(
                "  {}@{}, on {}@{}\n",
                resting.name, resting.version, claim.name, resting.meant
            ));
        }
        object.insert(
            field.into(),
            Value::Array(
                found
                    .iter()
                    .map(|resting| {
                        json!({
                            "claim": resting.name,
                            "version": resting.version,
                            "meant": resting.meant,
                        })
                    })
                    .collect(),
            ),
        );
    }
    Ok((object, words))
}

/// A claim as `boom show <name>` gives it: its kind, its accepted
/// version, the newest version in full, then the others as a tree by
/// base, then the claims that rest on it.
fn claim_shown(
    conn: &dyn Db,
    claim: &store::ClaimView,
) -> Result<(serde_json::Map<String, Value>, String), Failure> {
    // The newest version in full, then the others by base, newest first.
    let newest = claim
        .versions
        .last()
        .ok_or_else(|| Failure::not_run(format!("the claim {} has no version", claim.name)))?;
    let newest_body = store::body_text(conn, newest.body.as_deref())?;
    let others: Vec<_> = claim.versions.iter().rev().skip(1).collect();
    let (relates, relationship_words) = relationship_shown(conn, newest)?;
    let mut words = format!(
        "{} {}, {}\n\nnewest: {}\n{}\n{relationship_words}binds: {}\n",
        claim.kind,
        claim.name,
        claim
            .standing
            .as_deref()
            .map_or("no version is accepted".to_owned(), |standing| format!(
                "accepted: {standing}"
            )),
        version_words(newest),
        newest.statement,
        context::binds_words(&newest.repositories, &newest.contexts)
    );
    for glob in &newest.paths {
        words.push_str(&format!("path: {glob}\n"));
    }
    if claim.kind == Kind::Context.as_str() {
        words.push_str(&tiers_words(newest.testing_tier, newest.planning_tier));
    }
    if !newest.replaces.is_empty() {
        words.push_str(&format!("replaces: {}\n", newest.replaces.join(", ")));
    }
    if let Some(view) = &newest.view {
        words.push_str(&format!("view: {view}\n"));
    }
    let (newest_edges, newest_edge_words) = edges_shown(conn, newest, &claim.kind)?;
    words.push_str(&newest_edge_words);
    // The notes on the versions of a claim of any kind.
    let state = store::load_state_for(conn, &Scope::names([claim.name.as_str()]))?;
    let versions: Vec<&str> = claim
        .versions
        .iter()
        .map(|view| view.version.as_str())
        .collect();
    let (notes, note_words) = notes_shown(&state, &claim.name, &versions);
    words.push_str(&note_words);
    if let Some(body) = &newest_body {
        words.push_str(&format!("\n{}", body));
        if !body.ends_with('\n') {
            words.push('\n');
        }
    }
    if !others.is_empty() {
        words.push_str("\nother versions:\n");
        words.push_str(&tree_words(&others, claim.kind == Kind::Context.as_str()));
    }
    let (resting, resting_words) = resting_shown(conn, claim)?;
    words.push_str(&resting_words);
    let (superseded_by, superseded_words) = superseding_shown(conn, claim)?;
    words.push_str(&superseded_words);
    let bound = if claim.kind == Kind::Context.as_str() {
        let (bound, bound_words) = bound_shown(conn, claim)?;
        words.push_str(&bound_words);
        let (relationships, relationship_words) = relationships_shown(conn, claim)?;
        words.push_str(&relationship_words);
        Some((bound, relationships))
    } else {
        None
    };
    // An outline's view as Boom computes it from the log, and the
    // narratives of the book that it does not hold.
    let book = if claim.kind == Kind::Outline.as_str() {
        // The judge's book of the outline
        // (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).
        let book = crate::view::book_of(conn, Some(&claim.name))?.ok_or_else(|| {
            Failure::not_run(format!("the tables hold no outline {}", claim.name))
        })?;
        words.push('\n');
        words.push_str(&book.words());
        let unheld: Vec<&str> = book
            .unheld()
            .iter()
            .map(|entry| entry.narrative.as_str())
            .collect();
        Some((json!(book), json!(unheld)))
    } else {
        None
    };
    let mut newest_json = version_json(newest, &claim.kind);
    newest_json.insert("statement".into(), json!(newest.statement));
    newest_json.extend(relates);
    newest_json.insert("replaces".into(), json!(newest.replaces));
    newest_json.insert("body".into(), json!(newest_body));
    newest_json.extend(newest_edges);
    let versions: Vec<Value> = claim
        .versions
        .iter()
        .map(|view| Value::Object(version_json(view, &claim.kind)))
        .collect();
    let mut object = serde_json::Map::new();
    object.insert("claim".into(), json!(claim.name));
    object.insert("kind".into(), json!(claim.kind));
    object.extend(binding_json(claim));
    object.insert("accepted".into(), json!(claim.standing));
    let held = newest_json.get("narratives").cloned();
    object.insert("newest".into(), Value::Object(newest_json));
    object.insert("versions".into(), Value::Array(versions));
    object.extend(resting);
    object.insert("superseded_by".into(), superseded_by);
    if let Some((bound, relationships)) = bound {
        object.insert("bound".into(), bound);
        object.insert("relationships".into(), relationships);
    }
    object.insert("notes".into(), notes);
    if let Some((book, unheld)) = book {
        object.insert("view".into(), json!(newest.view));
        object.insert("narratives".into(), held.unwrap_or_default());
        object.insert("book".into(), book);
        object.insert("unheld".into(), unheld);
    }
    Ok((object, words))
}

/// What a term binds, as `boom show` gives it: `context`, null for a term
/// of no context, and `repository`, which a term of the whole system does
/// not have. None for a claim of another kind.
fn binding_json(claim: &store::ClaimView) -> serde_json::Map<String, Value> {
    let mut object = serde_json::Map::new();
    if claim.kind == Kind::Term.as_str() {
        if claim.binding != Binding::System {
            object.insert("repository".into(), json!(claim.binding.repository()));
        }
        object.insert("context".into(), json!(claim.binding.context()));
    }
    object
}

/// The answers of a version of a narrative to the notes before it, as
/// `boom show <name>@<version>` gives them.
fn answers_shown(view: &store::VersionView) -> (Value, String) {
    let mut words = String::new();
    for answer in &view.answers {
        words.push_str(&format!(
            "answers: note {}: {}\n",
            answer.note, answer.words
        ));
    }
    (json!(view.answers), words)
}

/// The notes on the versions `versions` of the claim `name`, of any
/// kind, in the order written: each with its paragraph, its selected
/// words, its person, its words and its elaboration, and `open` or the
/// version that answers it with its answer. A word with several terms
/// gives the notes of the term whose versions are given.
fn notes_shown(state: &State, name: &str, versions: &[&str]) -> (Value, String) {
    let mut shown = Vec::new();
    let mut words = String::new();
    for note in state.notes_of(name) {
        if !versions.contains(&note.version.as_str()) {
            continue;
        }
        let (json, note_words) = note_shown(state, note);
        shown.push(json);
        words.push_str(&note_words);
    }
    (Value::Array(shown), words)
}

/// One note as `boom show` and `boom query --elaboration` give it: its
/// claim, its version, its paragraph, its selected words, its person, its
/// words, its elaboration and its correlation id, and `open` or the version that answers it
/// with its answer, its JSON in the judge's one form of a note.
fn note_shown(state: &State, note: &crate::judge::Note) -> (Value, String) {
    let shown = Shown::of(state, note);
    let name = &note.claim;
    let mut words = format!(
        "note {} on paragraph {} of {name}@{}, by {}: {}\n",
        note.name, note.paragraph, note.version, note.person, note.words
    );
    if let Some(selected) = &note.selected {
        words.push_str(&selected_line(selected));
    }
    if let Some(elaboration) = &shown.elaboration {
        words.push_str(&format!("  elaboration: {}\n", elaboration.words()));
    }
    if let Some(id) = &shown.correlation {
        words.push_str(&format!("  correlation: {id}\n"));
    }
    match &shown.answer {
        Some(answer) => words.push_str(&format!(
            "  answered by {name}@{}: {}\n",
            answer.version, answer.words
        )),
        None => words.push_str("  open\n"),
    }
    (shown.json(), words)
}

/// What the entry that proposed a version says of where it came from
/// and its history
/// (an-import-proposes-a-repositorys-records-and-rules-in-their-own-words-with-what-its-agent-drafts).
fn proposed_with(conn: &dyn Db, seq: u64) -> Result<(Option<Imported>, Option<History>), Failure> {
    let signed = store::signed_at(conn, seq)?
        .ok_or_else(|| Failure::not_run(format!("the log holds no entry {seq}")))?;
    match Entry::parse(&signed) {
        Ok(Entry {
            act: Act::Proposed {
                claim, imported, ..
            },
            ..
        }) => Ok((imported.map(|imported| *imported), claim.history)),
        _ => Err(Failure::not_run(format!(
            "entry {seq} is not the proposal its version names"
        ))),
    }
}

/// The claim's name and the version that the entry numbered `number`
/// names: refused where the log has no such entry, where the entry names
/// no version, or where it names several, which it lists.
fn entry_target(conn: &dyn Db, number: &str) -> Result<(String, String), Failure> {
    let seq: u64 = number
        .parse()
        .map_err(|_| Failure::refused(format!("the log has no entry {number}")))?;
    let row = store::row_at(conn, seq)?
        .ok_or_else(|| Failure::refused(format!("the log has no entry {number}")))?;
    let entry = Entry::parse(&row.signed)
        .map_err(|why| Failure::refused(format!("boom cannot read entry {number}: {why}")))?;
    match entry.act.targets().as_slice() {
        [] => Err(Failure::refused(format!(
            "entry {number} names no version: it is a {} entry",
            entry.act.name()
        ))),
        [(name, version)] => Ok(((*name).to_owned(), (*version).to_owned())),
        several => Err(Failure::refused(format!(
            "entry {number} accepts {} versions; show one of them by <name>@<version>: {}",
            several.len(),
            several
                .iter()
                .map(|(name, version)| format!("{name}@{version}"))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// What `boom record change` is given besides its change record.
struct Recording {
    approval: Option<String>,
    unit: Option<String>,
    bolt: Option<String>,
    covers: Vec<String>,
    amends: Option<String>,
    folder: Option<PathBuf>,
    origin: Option<String>,
    provenance: Option<String>,
}

/// The largest file of a change's folder that boom keeps.
const CHANGE_FILE_LIMIT: u64 = 1024 * 1024;

/// `<repository>:<name>`, each kebab case.
fn change_target(target: &str) -> Result<(String, String), Failure> {
    let (repository, name) = target
        .split_once(':')
        .filter(|(repository, name)| {
            repository::check_name(repository).is_ok() && crate::claim::check_name(name).is_ok()
        })
        .ok_or_else(|| {
            Failure::refused(format!(
                "a change record is named <repository>:<name>, each kebab case: {target} is not"
            ))
        })?;
    Ok((repository.to_owned(), name.to_owned()))
}

/// Each file under `folder`, by its path in it with `/` between its
/// parts, with its bytes, sorted by path: refused for an empty folder, a
/// symbolic link, and a file of more than 1 MiB.
fn change_files(folder: &Path) -> Result<Vec<(String, Vec<u8>)>, Failure> {
    fn walk(root: &Path, dir: &Path, found: &mut Vec<(String, Vec<u8>)>) -> Result<(), Failure> {
        let unreadable = |error: std::io::Error| {
            Failure::refused(format!(
                "the change's folder {} could not be read: {error}",
                dir.display()
            ))
        };
        for item in std::fs::read_dir(dir).map_err(unreadable)? {
            let path = item.map_err(unreadable)?.path();
            let meta = std::fs::symlink_metadata(&path).map_err(unreadable)?;
            let relative = path
                .strip_prefix(root)
                .ok()
                .and_then(|relative| {
                    relative
                        .components()
                        .map(|part| part.as_os_str().to_str())
                        .collect::<Option<Vec<_>>>()
                })
                .map(|parts| parts.join("/"))
                .ok_or_else(|| {
                    Failure::refused(format!("{} is not a path boom names", path.display()))
                })?;
            if meta.file_type().is_symlink() {
                return Err(Failure::refused(format!(
                    "the change's folder holds the symbolic link {relative}: boom keeps no link"
                )));
            }
            if meta.is_dir() {
                walk(root, &path, found)?;
            } else if meta.len() > CHANGE_FILE_LIMIT {
                return Err(Failure::refused(format!(
                    "{relative} is more than 1 MiB: boom keeps a change's file of 1 MiB or less"
                )));
            } else {
                found.push((relative, std::fs::read(&path).map_err(unreadable)?));
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    walk(folder, folder, &mut found)?;
    if found.is_empty() {
        return Err(Failure::refused(format!(
            "the change's folder {} holds no file",
            folder.display()
        )));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(found)
}

/// `boom record change`: an agent's version of a change record, which
/// no person accepts
/// (a-change-record-is-a-record-of-its-own-that-no-person-accepts).
fn record_change(
    path: &Location,
    target: &str,
    given: Recording,
    env: &Env,
) -> Result<Answer, Failure> {
    let (repository, name) = change_target(target)?;
    let Some(provenance) = given
        .provenance
        .filter(|provenance| !provenance.trim().is_empty())
    else {
        return Err(Failure::refused(
            "a change record names its provenance, with --provenance: an agent records it",
        ));
    };
    let named = |value: Option<String>, what: &str| {
        value.ok_or_else(|| {
            Failure::refused(format!("a change record names its {what}, with --{what}"))
        })
    };
    let approval = named(given.approval, "approval")?;
    let unit = named(given.unit, "unit")?;
    let bolt = named(given.bolt, "bolt")?;
    let origin = given
        .origin
        .map(|origin| Origin::git(&origin).map(|origin| origin.words()))
        .transpose()
        .map_err(Failure::Refused)?;
    let folder = match given.folder {
        Some(folder) => folder,
        None => env
            .cwd
            .as_ref()
            .ok_or_else(|| Failure::not_run("the working folder could not be read"))?
            .join("openspec/changes")
            .join(&name),
    };
    let read = change_files(&folder)?;
    let mut store = Store::open_to_write(path)?;
    let short = approval.get(..12).unwrap_or(&approval).to_owned();
    let mut scope = Scope::default();
    scope.acts.insert(approval.clone());
    let approved: Option<Vec<String>> = store.read(|conn| {
        let state = store::load_state_for(conn, &scope)?;
        Ok(state
            .approvals
            .get(&approval)
            .map(|found| found.covers.clone()))
    })?;
    let Some(approved) = approved else {
        return Err(Failure::refused(format!(
            "{approval} is not an approved entry: a change record links the approval of its plan"
        )));
    };
    let mut covers = Vec::with_capacity(given.covers.len());
    for covered in &given.covers {
        if covered.contains('@') {
            covers.push(covered.clone());
            continue;
        }
        let found = approved
            .iter()
            .find(|approved| approved.split_once('@').map(|(n, _)| n) == Some(covered.as_str()))
            .ok_or_else(|| {
                Failure::refused(format!(
                    "{covered} is a claim that the approval {short} does not cover"
                ))
            })?;
        covers.push(found.clone());
    }
    let covers = claim_once(covers);
    let mut change = crate::entry::Change {
        repository: repository.clone(),
        name: name.clone(),
        version: String::new(),
        base: given.amends,
        approval: approval.clone(),
        unit,
        bolt,
        covers: covers.clone(),
        files: read
            .iter()
            .map(|(path, bytes)| crate::entry::ChangeFile {
                path: path.clone(),
                sha256: crate::sha256_hex(bytes),
            })
            .collect(),
    };
    change.version = change.fingerprint();
    scope.names.extend(
        covers
            .iter()
            .filter_map(|covered| covered.split_once('@'))
            .map(|(name, _)| name.to_owned()),
    );
    scope.changes.insert((repository.clone(), name.clone()));
    let blobs: Vec<&[u8]> = read.iter().map(|(_, bytes)| bytes.as_slice()).collect();
    let record = change.record();
    let version = change.version.clone();
    let base = change.base.clone();
    let (written, _) = write(&mut store, &scope, None, &blobs, |_| {
        Ok(Entry {
            at: env.clock.now(),
            rules: judge::RULES,
            read: None,
            actor: Actor::Agent { provenance },
            act: Act::Recorded {
                change: Box::new(change),
                origin,
            },
        })
    })?;
    let repeats = matches!(written, Written::Repeats(_));
    let words = if repeats {
        format!(
            "{record}@{version} is recorded already, by entry {}: nothing is appended\n",
            written.seq()
        )
    } else {
        format!(
            "{record}@{version} is recorded, by entry {}\n",
            written.seq()
        )
    };
    Ok(Answer {
        json: json!({
            "format": "boom-record-change/1",
            "change": record,
            "version": version,
            "base": base,
            "entry": written.seq(),
            "repeats": repeats,
            "files": read.len(),
        }),
        words,
    })
}

/// `boom show <repository>:<name>[@<version>]`: a change record, its
/// status and its versions.
fn show_change(conn: &dyn Db, target: &str) -> Result<Answer, Failure> {
    let (record, only) = match target.split_once('@') {
        Some((record, version)) => (record, Some(version)),
        None => (target, None),
    };
    let (repository, name) = change_target(record)?;
    let found = store::change_record(conn, &repository, &name)?
        .ok_or_else(|| Failure::refused(format!("no change record has the name {record}")))?;
    if let Some(only) = only {
        if !found.versions.iter().any(|version| version.version == only) {
            return Err(Failure::refused(format!("{record} has no version {only}")));
        }
    }
    let status = if found.landed.is_some() {
        "landed"
    } else {
        "written"
    };
    let mut words = match &found.landed {
        Some(landed) => format!("change {record}, landed at {landed}\n"),
        None => format!("change {record}, written\n"),
    };
    let mut versions = Vec::new();
    for version in found
        .versions
        .iter()
        .filter(|version| only.is_none_or(|only| only == version.version))
    {
        let row = store::row_at(conn, version.seq)?
            .ok_or_else(|| Failure::not_run(format!("the log holds no entry {}", version.seq)))?;
        let Ok(Entry {
            act: Act::Recorded { change, origin },
            actor,
            ..
        }) = Entry::parse(&row.signed)
        else {
            return Err(Failure::not_run(format!(
                "entry {} is not the record its version names",
                version.seq
            )));
        };
        words.push_str(&format!(
            "\nversion {}, {}, by {} in entry {}\n",
            change.version,
            change
                .base
                .as_ref()
                .map_or("a first version".to_owned(), |base| format!(
                    "amends {base}"
                )),
            actor_words(&actor),
            version.seq
        ));
        words.push_str(&format!("approval: {}\n", change.approval));
        words.push_str(&format!("unit: {}, bolt: {}\n", change.unit, change.bolt));
        let mut covers = Vec::new();
        for covered in &change.covers {
            let (claim, meant) = covered.split_once('@').unwrap_or((covered, ""));
            let link = store::link(conn, claim, meant)?;
            words.push_str(&format!("covers: {covered}{}\n", link.words()));
            covers.push(json!({
                "claim": claim,
                "version": meant,
                "out_of_date": link.out_of_date(),
                "accepted": link.accepted,
                "superseded_by": link.superseded_by,
            }));
        }
        for file in &change.files {
            words.push_str(&format!("file: {}, sha256 {}\n", file.path, file.sha256));
        }
        if let Some(origin) = &origin {
            words.push_str(&format!("origin: {origin}\n"));
        }
        versions.push(json!({
            "version": change.version,
            "base": change.base,
            "entry": version.seq,
            "act_hash": version.act_hash,
            "actor": actor,
            "approval": change.approval,
            "unit": change.unit,
            "bolt": change.bolt,
            "covers": covers,
            "files": change.files,
            "origin": origin,
        }));
    }
    Ok(Answer {
        json: json!({
            "format": "boom-change/1",
            "change": record,
            "repository": repository,
            "name": name,
            "status": status,
            "landed": found.landed,
            "newest": found.newest().map(|version| version.version.clone()),
            "versions": versions,
        }),
        words,
    })
}

/// What `boom approve` is given besides its plan and its key.
struct Approval<'a> {
    links: &'a [String],
    outputs: &'a [String],
    covers: &'a [String],
}

/// `boom approve`: a person's signed approval of a plan
/// (a-plans-approval-links-the-claims-it-covers).
fn approve(
    path: &Location,
    plan: &Path,
    given: &Approval<'_>,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let Some(key) = key else {
        return Err(Failure::refused(
            "only a person approves a plan: boom approve takes the person's --key, or the key in Boom's settings",
        ));
    };
    let bytes = std::fs::read(plan).map_err(|error| {
        Failure::refused(format!(
            "the plan {} could not be read: {error}",
            plan.display()
        ))
    })?;
    let fingerprint = crate::sha256_hex(&bytes);
    let names: Vec<String> = given
        .covers
        .iter()
        .map(|covered| {
            covered
                .split_once('@')
                .map_or(covered.as_str(), |(name, _)| name)
                .to_owned()
        })
        .collect();
    let mut store = Store::open_to_write(path)?;
    // Each claim it covers at its version, and the act hash of the entry
    // that proposed that version.
    let resolved: Vec<(String, Option<String>)> = store.read(|conn| {
        let state = store::load_state_for(conn, &Scope::names(names.clone()))?;
        let mut resolved = Vec::with_capacity(given.covers.len());
        for covered in given.covers {
            let (name, version) = match covered.split_once('@') {
                Some((name, version)) => (name.to_owned(), version.to_owned()),
                None => {
                    let standing: Vec<&str> = state
                        .named(covered)
                        .into_iter()
                        .filter_map(|claim| claim.standing.as_deref())
                        .collect();
                    match standing.as_slice() {
                        [one] => (covered.clone(), (*one).to_owned()),
                        [] if state.named(covered).is_empty() => {
                            return Err(Failure::refused(format!(
                                "no claim has the name {covered}"
                            )))
                        }
                        [] => {
                            return Err(Failure::refused(format!(
                                "an approval covers only accepted versions: {covered} has no accepted version"
                            )))
                        }
                        _ => {
                            return Err(Failure::refused(format!(
                                "{covered} names a term of several repositories: --covers names it as <name>@<version>"
                            )))
                        }
                    }
                }
            };
            let proposed = state
                .holding(&name, &version)
                .and_then(|claim| claim.version(&version))
                .map(|found| found.proposed_in);
            let hash = match proposed {
                Some(seq) => store::row_at(conn, seq)?
                    .map(|row| crate::entry::act_hash(&row.signed)),
                None => None,
            };
            resolved.push((format!("{name}@{version}"), hash));
        }
        Ok(resolved)
    })?;
    let covers: Vec<String> = claim_once(resolved.iter().map(|(covered, _)| covered.clone()));
    let links: Vec<String> = claim_once(
        resolved
            .iter()
            .filter_map(|(_, hash)| hash.clone())
            .chain(given.links.iter().cloned()),
    );
    let outputs: Vec<String> = claim_once(given.outputs.iter().cloned());
    let mut scope = Scope::names(names);
    scope.acts.extend(links.iter().cloned());
    scope.plans.insert(fingerprint.clone());
    let signer = keys.signer(key)?;
    let (written, _) = write(&mut store, &scope, Some(signer.as_ref()), &[], |state| {
        Ok(Entry {
            at: env.clock.now(),
            rules: judge::RULES,
            read: None,
            actor: Actor::Person(person_of(state, signer.as_ref(), key)?),
            act: Act::Approved {
                plan: fingerprint.clone(),
                links: links.clone(),
                outputs: outputs.clone(),
                covers: covers.clone(),
            },
        })
    })?;
    let mut words = format!(
        "plan {fingerprint} is approved, by entry {}\n",
        written.seq()
    );
    for covered in &covers {
        words.push_str(&format!("covers: {covered}\n"));
    }
    for link in &links {
        words.push_str(&format!("links: {link}\n"));
    }
    for output in &outputs {
        words.push_str(&format!("output: {output}\n"));
    }
    Ok(Answer {
        json: json!({
            "format": "boom-approve/1",
            "plan": fingerprint,
            "entry": written.seq(),
            "links": links,
            "outputs": outputs,
            "covers": covers,
        }),
        words,
    })
}

/// Each of `items` one time, in the order first given.
fn claim_once(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let all: Vec<String> = items.into_iter().collect();
    crate::claim::once(&all)
}

/// `boom append`: an entry of another tool's type
/// (boom-takes-an-entry-of-another-tools-type-and-judges-only-its-form-and-links).
fn append(
    path: &Location,
    act: &str,
    links: &[String],
    content: Option<&Path>,
    provenance: Option<String>,
    person: Option<String>,
    env: &Env,
) -> Result<Answer, Failure> {
    judge::check_other_type(act).map_err(Failure::Refused)?;
    let actor = match (person, provenance) {
        (Some(_), Some(_)) => {
            return Err(Failure::refused(
                "an entry has one actor: boom append takes --person or --provenance, not both",
            ))
        }
        (Some(person), None) => Actor::Person(person),
        (None, Some(provenance)) => Actor::Agent { provenance },
        (None, None) => {
            return Err(Failure::refused(
                "an entry names its actor: --provenance for an agent, or --person for a person the store registers",
            ))
        }
    };
    let content = match content {
        None => "{}".to_owned(),
        Some(file) => {
            let text = std::fs::read_to_string(file).map_err(|error| {
                Failure::refused(format!(
                    "the content {} could not be read: {error}",
                    file.display()
                ))
            })?;
            match serde_json::from_str::<&serde_json::value::RawValue>(text.trim()) {
                Ok(raw) if raw.get().starts_with('{') => raw.get().to_owned(),
                _ => {
                    return Err(Failure::refused(format!(
                        "the content is one JSON object: {} is not",
                        file.display()
                    )))
                }
            }
        }
    };
    let mut named: Vec<String> = Vec::with_capacity(links.len());
    for link in links {
        if !named.contains(link) {
            named.push(link.clone());
        }
    }
    let entry = Entry {
        at: env.clock.now(),
        rules: judge::RULES,
        read: None,
        actor,
        act: Act::Other {
            act: act.to_owned(),
            links: named.clone(),
            content,
        },
    };
    let signed = entry.signed_part();
    let act_hash = crate::entry::act_hash(&signed);
    let mut store = Store::open_to_write(path)?;
    let (written, _) = store.append(&signed, None, &[])?;
    let (number, repeats) = match written {
        Written::Entry(seq) => (seq, false),
        Written::Repeats(seq) => (seq, true),
    };
    let words = if repeats {
        format!("{act} {act_hash} repeats entry {number}: nothing is appended\n")
    } else {
        format!("{act} {act_hash} is appended, by entry {number}\n")
    };
    Ok(Answer {
        json: json!({
            "format": "boom-append/1",
            "entry": number,
            "repeats": repeats,
            "act": act,
            "act_hash": act_hash,
            "links": named,
            "actor": entry.actor,
        }),
        words,
    })
}

/// A key as `boom log` names it: its fingerprint, or the line as written
/// where it reads as no key.
fn key_words(key: &str) -> String {
    ssh_key::PublicKey::from_openssh(key)
        .map_or_else(|_| key.to_owned(), |key| sign::fingerprint(&key))
}

fn log(path: &Location) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;

    store.read(|conn| {
        let mut entries = Vec::new();
        let mut words = String::new();
        for found in store::log_entries(conn)? {
            let row = &found.row;
            let signed: Option<Value> = serde_json::from_str(&row.signed).ok();
            let field = |name: &str| {
                signed
                    .as_ref()
                    .and_then(|signed| signed.get(name))
                    .cloned()
                    .unwrap_or(Value::Null)
            };
            let parsed = Entry::parse(&row.signed);
            // An entry of an intent names its intent version, and no claim.
            let targets: Vec<String> = parsed
                .as_ref()
                .map(|entry| {
                    entry
                        .act
                        .targets()
                        .into_iter()
                        .chain(entry.act.intent_target())
                        .map(|(name, version)| format!("{name}@{version}"))
                        .collect()
                })
                .unwrap_or_default();
            let target = match targets.as_slice() {
                [one] => Some(one.clone()),
                _ => None,
            };
            let links: Vec<String> = parsed
                .as_ref()
                .map(|entry| entry.act.links().to_vec())
                .unwrap_or_default();
            entries.push(json!({
                "number": row.seq,
                "target": target,
                "targets": targets,
                "leaf": row.leaf,
                "act_hash": crate::entry::act_hash(&row.signed),
                "links": links,
                "format": field("format"),
                "act": field("act"),
                "actor": field("actor"),
                "at": field("at"),
                "rules": parsed.as_ref().ok().map(|entry| entry.rules),
                "signed": row.signed,
                "signature": row.signature,
                "counted": found.counted,
                "reason": found.reason,
            }));
            let act = field("act");
            let actor = serde_json::from_value::<Actor>(field("actor"))
                .map_or("no one boom reads".to_owned(), |actor| actor_words(&actor));
            words.push_str(&format!(
                "{} {}{} by {}{}\n",
                row.seq,
                act.as_str().unwrap_or("(unreadable)"),
                if let Ok(Entry {
                    act: Act::Approved { plan, .. },
                    ..
                }) = &parsed
                {
                    format!(" plan {}", plan.get(..12).unwrap_or(plan))
                } else if let Ok(Entry {
                    act: Act::Recorded { change, .. },
                    ..
                }) = &parsed
                {
                    format!(" {}@{}", change.record(), change.version)
                } else if let Ok(Entry {
                    act: Act::Sent { notes },
                    ..
                }) = &parsed
                {
                    format!(" {}", judge::notes_words(notes.len()))
                } else if let Ok(Entry {
                    act: Act::KeyAdded { person, key } | Act::KeyRemoved { person, key },
                    ..
                }) = &parsed
                {
                    format!(" {person} {}", key_words(key))
                } else if let Ok(Entry {
                    act:
                        Act::IntentAnswered {
                            name,
                            version,
                            answer,
                            into,
                            ..
                        },
                    ..
                }) = &parsed
                {
                    let mut line = format!(" {name}@{version} {}", answer.as_str());
                    if !into.is_empty() {
                        line.push_str(&format!(
                            " into {}",
                            into.iter()
                                .map(|made| format!("{}@{}", made.name, made.version))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }
                    line
                } else if !targets.is_empty() {
                    format!(" {}", targets.join(", "))
                } else if !links.is_empty() {
                    format!(
                        " {}",
                        links
                            .iter()
                            .map(|link| link.get(..12).unwrap_or(link))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                } else {
                    String::new()
                },
                actor,
                found
                    .reason
                    .as_deref()
                    .filter(|_| !found.counted)
                    .map_or(String::new(), |why| format!(", not counted: {why}"))
            ));
        }
        let (number, hash) = store::head_entry(conn)?;
        Ok(Answer {
            json: json!({
                "format": "boom-log/2",
                "head": {"number": number, "hash": hash},
                "stopped": conn.stopped()?,
                "entries": entries,
            }),
            words,
        })
    })
}

/// `boom status`: what the file of the drive says of where its rules are
/// signed ([`crate::elsewhere`]), each of absent, stands and unreadable by
/// its own word, and whether this computer holds a store of the drive. It
/// answers with no store, so a program can ask before it starts an agent.
fn status(path: &Location) -> Answer {
    let mark = Mark::of(path);
    let file = crate::elsewhere::file(path).display().to_string();
    let (place, reason) = match &mark {
        Mark::Absent => (None, None),
        Mark::Stands(place) => (Some(place), None),
        Mark::Unreadable(why) => (None, Some(why)),
    };
    let drive = &path.drive;
    let mut words = match &mark {
        Mark::Absent => format!(
            "There is no file {file}, so boom takes entries for the drive {drive} on this computer.\n"
        ),
        Mark::Stands(place) => format!(
            "The rules of the drive {drive} are signed on {place}, and boom takes no entry for it on this computer: {file} says so.\n"
        ),
        Mark::Unreadable(why) => format!(
            "The file {file} does not read, {why}, so boom cannot tell where the rules of the drive {drive} are signed, and takes no entry for it.\n"
        ),
    };
    if !path.made() {
        words.push_str("This computer holds no store of the drive.\n");
    }
    Answer {
        json: json!({
            "format": "boom-status/1",
            "drive": drive,
            "store_made": path.made(),
            "signed_elsewhere": {
                "state": mark.word(),
                "place": place,
                "reason": reason,
                "file": file,
            },
        }),
        words,
    }
}

/// `boom verify`: what [`Store::verify`] found, exit 0. Where an event
/// stopped the tables, the entries from it on are not checked: it says so,
/// naming the event, and exits 3.
fn verify(json: bool, path: Result<Location, Failure>) -> Outcome {
    let verified = match path.and_then(|path| Store::open(&path)?.verify()) {
        Ok(verified) => verified,
        Err(failure) => return failed(json, failure),
    };
    let rebuilt = if verified.rebuilt.is_empty() {
        "No table differed from the replay.".to_owned()
    } else {
        format!(
            "Built again, as they differed from the replay: {}.",
            verified.rebuilt.join(", ")
        )
    };
    let mut words = format!(
        "The tree holds, to entry {} of the store's log, its head {}.\n{rebuilt}\n",
        verified.seq, verified.head
    );
    if let Some(stopped) = &verified.stopped {
        let why = match stopped.rules {
            None => "does not read it".to_owned(),
            Some(rules) => format!("does not know its rule set {rules}"),
        };
        words.push_str(&format!(
            "The entries from {}, {}, on are not checked: this boom {why}.\n",
            stopped.number, stopped.event
        ));
    }
    let object = json!({
        "format": "boom-verify/2",
        "head": {"number": verified.seq, "hash": verified.head},
        "stopped": verified.stopped,
        "tree": "holds",
        "rebuilt": verified.rebuilt,
    });
    Outcome {
        bytes: None,
        code: if verified.stopped.is_some() { 3 } else { 0 },
        stdout: if json { format!("{object}\n") } else { words },
        stderr: String::new(),
    }
}

/// A standing claim's fields as `boom query` gives them, in its order;
/// `boom search` gives the same and more. Only a context gives its tiers.
fn standing_json(
    claim: &judge::Claim,
    standing: &judge::Version,
) -> serde_json::Map<String, Value> {
    let proposal = &standing.proposal;
    let mut object = serde_json::Map::new();
    object.insert("name".into(), json!(claim.name));
    object.insert("kind".into(), json!(claim.kind.as_str()));
    object.insert("version".into(), json!(proposal.version));
    object.insert("statement".into(), json!(proposal.statement));
    object.insert("scenarios".into(), json!(proposal.scenarios));
    object.insert("body".into(), json!(proposal.body));
    object.insert("repositories".into(), json!(standing.repositories));
    object.insert("contexts".into(), json!(standing.contexts));
    if claim.kind == Kind::Term {
        object.insert("context".into(), json!(claim.binding.context()));
    }
    if claim.kind == Kind::Context {
        insert_tiers(&mut object, proposal.testing_tier, proposal.planning_tier);
    }
    object.insert(
        "accepted".into(),
        json!({"by": standing.decided_by, "entry": standing.decided_in}),
    );
    if let Some(relationship) = &proposal.relationship {
        object.insert("relationship".into(), json!(relationship));
        object.insert("line".into(), json!(relationship.line()));
    }
    object
}

/// The context `name` as `boom query` gives it beside its statement: the
/// text of its body, `body`, and its language, each accepted term that
/// binds it with its version and its meaning; and both in words, set in
/// under the context's line
/// (a-context-states-what-it-is-responsible-for,
/// a-contexts-language-is-the-terms-that-bind-it).
fn context_shown(state: &State, name: &str, body: Option<&str>) -> (Value, String) {
    let language = state.language(name);
    let mut words = String::new();
    for line in body.unwrap_or_default().lines() {
        if line.is_empty() {
            words.push('\n');
        } else {
            words.push_str(&format!("  {line}\n"));
        }
    }
    if language.is_empty() {
        words.push_str("  language: no accepted term\n");
    } else {
        words.push_str("  language:\n");
    }
    let mut terms = Vec::with_capacity(language.len());
    for (term, version) in language {
        let proposal = &version.proposal;
        words.push_str(&format!("    {}: {}\n", term.name, proposal.statement));
        terms.push(json!({
            "name": term.name,
            "version": proposal.version,
            "statement": proposal.statement,
        }));
    }
    (Value::Array(terms), words)
}

/// The repository of the session: the one `named` names, else the one
/// `BOOM_REPOSITORY` names, else the registered one whose remote matches
/// a remote of the working folder's repository.
fn session_repository(
    path: &Location,
    named: Option<&str>,
    env: &Env,
) -> Result<Option<String>, Failure> {
    if named.is_some() {
        return repository::find(named, None, None, &[]);
    }
    let mut store = Store::open(path)?;
    let registered = store.read(store::repositories)?;
    repository::find(
        None,
        env.boom_repository.as_deref(),
        env.cwd.as_deref(),
        &registered,
    )
}

/// `boom repo add`: an owner registers a repository and its remote.
fn repo_add(
    path: &Location,
    name: &str,
    remote: &str,
    session: bool,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    repository::check_name(name).map_err(Failure::Refused)?;
    let remote = remote_form(remote)?;
    let mut store = Store::open_to_write(path)?;
    let registered = store.read(store::repositories)?;
    if registered.iter().any(|found| found.name == name) {
        return Err(Failure::refused(format!(
            "{name} is registered already: change it with boom repo set"
        )));
    }
    repo_write(&mut store, path, name, &remote, session, key, keys, env)
}

/// `boom repo set`: an owner changes a registered repository's remote or
/// its delivery at session start.
fn repo_set(
    path: &Location,
    name: &str,
    remote: Option<&str>,
    session: Option<bool>,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    if remote.is_none() && session.is_none() {
        return Err(Failure::refused(
            "boom repo set changes --remote, --session, or both",
        ));
    }
    let mut store = Store::open_to_write(path)?;
    let registered = store.read(store::repositories)?;
    let Some(found) = registered.into_iter().find(|found| found.name == name) else {
        return Err(Failure::refused(format!(
            "this store registers no repository {name}: register it with boom repo add"
        )));
    };
    let remote = match remote {
        Some(remote) => remote_form(remote)?,
        None => found.remote,
    };
    let session = session.unwrap_or(found.session);
    repo_write(&mut store, path, name, &remote, session, key, keys, env)
}

/// A remote in its one form, or a refusal that names it.
fn remote_form(remote: &str) -> Result<String, Failure> {
    repository::remote_form(remote).ok_or_else(|| {
        Failure::refused(format!(
            "a remote is an https://, ssh:// or git@<host>: address of a repository: {remote} is not"
        ))
    })
}

/// Writes a `repository` entry an owner signs, and answers as
/// `boom repo show` for it.
#[allow(clippy::too_many_arguments)]
fn repo_write(
    store: &mut Store,
    path: &Location,
    name: &str,
    remote: &str,
    session: bool,
    key: Option<&Key>,
    keys: &dyn Keys,
    env: &Env,
) -> Result<Answer, Failure> {
    let Some(key) = key else {
        return Err(Failure::refused(
            "only an owner sets a repository: boom repo takes the owner's --key, or the key in Boom's settings",
        ));
    };
    let signer = keys.signer(key)?;
    write(
        store,
        &Scope::default(),
        Some(signer.as_ref()),
        &[],
        |state| {
            Ok(Entry {
                at: env.clock.now(),
                rules: crate::judge::RULES,
                read: None,
                actor: Actor::Person(person_of(state, signer.as_ref(), key)?),
                act: Act::Repository {
                    name: name.to_owned(),
                    remote: remote.to_owned(),
                    session,
                },
            })
        },
    )?;
    repo_show(path, Some(name))
}

/// `boom repo show`: the repositories the store registers, or one, with
/// their settings and the entry and owner that set them.
fn repo_show(path: &Location, name: Option<&str>) -> Result<Answer, Failure> {
    let mut store = Store::open(path)?;
    let mut registered = store.read(store::repositories)?;
    if let Some(name) = name {
        registered.retain(|found| found.name == name);
        if registered.is_empty() {
            return Err(Failure::refused(format!(
                "this store registers no repository {name}"
            )));
        }
    }
    let mut words = String::new();
    let mut listed = Vec::with_capacity(registered.len());
    for found in &registered {
        let session = if found.session { "on" } else { "off" };
        words.push_str(&format!(
            "{}  {}\n  at session start: {session}\n  set by {} in entry {}\n",
            found.name, found.remote, found.set_by, found.set_in
        ));
        listed.push(json!({
            "name": found.name,
            "remote": found.remote,
            "session": found.session,
            "set_by": found.set_by,
            "set_in": found.set_in,
        }));
    }
    if registered.is_empty() {
        words.push_str("This store registers no repository: register one with boom repo add.\n");
    }
    Ok(Answer {
        json: json!({"format": "boom-repo/1", "repositories": listed}),
        words,
    })
}

/// The claims that stand for the repository `named`, or else the one
/// the working folder declares
/// (an-agent-gets-a-repositorys-rules-from-boom-query-each-claim-attached-to-the-repositories-it-binds):
/// taken from the views, once they are at the log's last entry, and
/// appending nothing. With `if_declared`, where none is named or
/// declared, nothing: no store opened, no words, and `boom-query/1`
/// with no repository
/// (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version).
/// With `paths`, the claims for those files of one repository, each word's
/// narrowest term for each file, and the contexts each falls in.
fn query(
    path: Result<Location, Failure>,
    named: Option<&str>,
    if_declared: bool,
    paths: &[String],
    env: &Env,
) -> Result<Answer, Failure> {
    let files = paths
        .iter()
        .map(|given| context::path(given).map_err(Failure::Refused))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some((first, _)) = files.first() {
        if named.is_some() {
            return Err(Failure::refused(
                "a path names its repository: boom query takes --path or --repository, and not both",
            ));
        }
        if if_declared {
            return Err(Failure::refused(
                "boom query takes --path or --if-declared: the two flags cannot be given together",
            ));
        }
        if let Some((other, _)) = files.iter().find(|(name, _)| name != first) {
            return Err(Failure::refused(format!(
                "the paths of one query name one repository: they name {first} and {other}"
            )));
        }
    }
    let nothing = || Answer {
        json: json!({
            "format": "boom-query/3",
            "repository": null,
            "head": null,
            "stopped": null,
            "claims": [],
        }),
        words: String::new(),
    };
    let path = path?;
    repository::check_launcher(env.boom_repository.as_deref())?;
    if if_declared && !path.exists() && !path.attached() {
        // No store where it would open one: no store made, nothing said.
        // The Boom of a drive that an account holds is on its way, and is
        // never answered as if it held no claim.
        return Ok(nothing());
    }
    let mut store = Store::open(&path)?;
    // One read of the views: the repositories, then the claims.
    store.read(|conn| {
        let registered = store::repositories(conn)?;
        let found = match files.first() {
            Some((name, _)) => Some((*name).to_owned()),
            None => repository::find(
                named,
                env.boom_repository.as_deref(),
                env.cwd.as_deref(),
                &registered,
            )?,
        };
        let Some(repository) = found else {
            if if_declared {
                return Ok(nothing());
            }
            return Err(Failure::refused(
                "boom query answers for a repository: name it with --repository, or register its remote with boom repo add",
            ));
        };
        let delivered = registered
            .iter()
            .find(|registered| registered.name == repository)
            .is_none_or(|registered| registered.session);
        if if_declared && !delivered {
            return Ok(nothing());
        }
        // The contexts each path falls in, and the claims of each.
        let mut fallen = Vec::with_capacity(files.len());
        let mut lines = String::new();
        let mut names: Vec<Vec<String>> = Vec::with_capacity(files.len());
        for (given, (_, file)) in paths.iter().zip(&files) {
            let contexts = context::falls_in(conn, &repository, file)?;
            let words = if contexts.is_empty() {
                "no context".to_owned()
            } else {
                contexts.join(", ")
            };
            lines.push_str(&format!("path {given}: {words}\n"));
            names.push(
                context::names(&contexts)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            );
            fallen.push(json!({"path": given, "contexts": contexts}));
        }
        let state = store::accepted_state(conn)?;
        let accepted = if files.is_empty() {
            state.standing_for(Some(&repository), &[])
        } else {
            state.standing_for_files(&repository, &names)
        };
        let (number, hash) = store::head_entry(conn)?;
        let mut claims = Vec::new();
        for (claim, standing) in accepted {
            let proposal = &standing.proposal;
            let mut object = standing_json(claim, standing);
            lines.push_str(&format!(
                "{} {}@{}: {}\n",
                claim.kind.as_str(),
                claim.name,
                proposal.version,
                proposal.statement
            ));
            if let Some(relationship) = &proposal.relationship {
                lines.push_str(&format!("  {}\n", relationship.line()));
            }
            if claim.kind == Kind::Context {
                lines.push_str(&format!(
                    "  {} {}, {} {}\n",
                    TestingTier::WORDS,
                    tier::words(proposal.testing_tier),
                    PlanningTier::WORDS,
                    tier::words(proposal.planning_tier)
                ));
            }
            for scenario in &proposal.scenarios {
                lines.push_str(&format!("  - {scenario}\n"));
            }
            if claim.kind == Kind::Context {
                let body = store::body_text(conn, proposal.body.as_deref())?;
                let (language, words) = context_shown(&state, &claim.name, body.as_deref());
                object.insert("body_text".into(), json!(body));
                object.insert("language".into(), language);
                lines.push_str(&words);
            } else if proposal.body.is_some() {
                lines.push_str(&format!(
                    "  body: boom show {}@{}\n",
                    claim.name, proposal.version
                ));
            }
            claims.push(Value::Object(object));
        }
        let count = match claims.len() {
            1 => "1 claim".to_owned(),
            n => format!("{n} claims"),
        };
        let mut json = json!({
            "format": "boom-query/3",
            "repository": repository,
            "head": {"number": number, "hash": hash},
            "stopped": conn.stopped()?,
            "claims": claims,
        });
        if !files.is_empty() {
            json["paths"] = Value::Array(fallen);
        }
        Ok(Answer {
            json,
            words: format!("Boom: {count} for {repository}, at entry {number}\n{lines}"),
        })
    })
}

/// The outline of the whole system, or of the repository `named`, from one
/// read of the store's tables, appending nothing
/// (a-views-outline-is-a-claim-and-its-levels-come-from-the-view).
fn outline(path: &Location, named: Option<&str>) -> Result<Answer, Failure> {
    if let Some(name) = named {
        repository::check_name(name).map_err(Failure::Refused)?;
    }
    Store::open(path)?.read(|conn| {
        let outline = crate::outline::read(conn, named)?;
        with_stopped(
            conn,
            Answer {
                json: outline.json(),
                words: outline.words(),
            },
        )
    })
}

/// The rules of the repository `named`, or else of the session's, whole,
/// from one read of the store's tables, appending nothing
/// (boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with).
/// Where `input` holds an object, what it asks for: some kinds of the
/// same, or each rule that a piece of work names, whole, for which it
/// needs no repository
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
fn rules(
    path: Result<Location, Failure>,
    named: Option<&str>,
    env: &Env,
    input: &mut dyn std::io::Read,
) -> Result<Answer, Failure> {
    let mut given = String::new();
    input.read_to_string(&mut given).map_err(|error| {
        Failure::refused(format!(
            "the standard input of boom rules cannot be read: {error}"
        ))
    })?;
    let kinds = match Asked::read(&given)? {
        None => crate::rules::KINDS.to_vec(),
        Some(Asked::Repository { kinds }) => kinds,
        Some(Asked::Work { kinds, rules }) => {
            return Store::open(&path?)?.read(|conn| {
                let work = crate::rules::work(conn, &kinds, &rules)?;
                with_stopped(
                    conn,
                    Answer {
                        json: work.json(),
                        words: work.words(),
                    },
                )
            });
        }
    };
    let path = path?;
    repository::check_launcher(env.boom_repository.as_deref())?;
    let mut store = Store::open(&path)?;
    store.read(|conn| {
        let repository = repository::find(
            named,
            env.boom_repository.as_deref(),
            env.cwd.as_deref(),
            &store::repositories(conn)?,
        )?
        .ok_or_else(|| {
            Failure::refused(
                "boom rules answers for a repository: name it with --repository, or register its remote with boom repo add",
            )
        })?;
        let rules = crate::rules::read(conn, &repository, &kinds)?;
        with_stopped(
            conn,
            Answer {
                json: rules.json(),
                words: rules.words(),
            },
        )
    })
}

/// The open notes on the versions of any claim that came from the
/// elaboration `given`, `<repository>/<name>`, in the order written, each
/// with its claim, its selected words and its elaboration: read from the
/// views once they are at the log's last entry, appending nothing.
fn elaboration_notes(
    path: Result<Location, Failure>,
    given: &str,
    repository: bool,
    if_declared: bool,
    paths: &[String],
) -> Result<Answer, Failure> {
    for (named, flag) in [
        (repository, "--repository"),
        (!paths.is_empty(), "--path"),
        (if_declared, "--if-declared"),
    ] {
        if named {
            return Err(Failure::refused(format!(
                "boom query takes --elaboration or {flag}, and not both: an elaboration's notes bind no repository"
            )));
        }
    }
    let elaboration = Origin::elaboration_named(given).map_err(Failure::Refused)?;
    let mut store = Store::open(&path?)?;
    store.read(|conn| {
        let state = store::notes_state(conn)?;
        let (number, hash) = store::head_entry(conn)?;
        let mut notes: Vec<&crate::judge::Note> = state
            .notes
            .values()
            .filter(|note| state.elaboration_of(note) == Some(&elaboration))
            .filter(|note| state.answer_of(note).is_none())
            .collect();
        notes.sort_by_key(|note| note.noted_in);
        let mut shown = Vec::with_capacity(notes.len());
        let mut lines = String::new();
        for note in &notes {
            let (json, words) = note_shown(&state, note);
            shown.push(json);
            lines.push_str(&words);
        }
        let count = match notes.len() {
            1 => "1 open note".to_owned(),
            n => format!("{n} open notes"),
        };
        Ok(Answer {
            json: json!({
                "format": "boom-query/3",
                "repository": null,
                "elaboration": elaboration_json(&elaboration),
                "head": {"number": number, "hash": hash},
                "stopped": conn.stopped()?,
                "claims": [],
                "notes": shown,
            }),
            words: format!(
                "Boom: {count} of {}, at entry {number}\n{lines}",
                elaboration.words()
            ),
        })
    })
}

/// Each version that carries the correlation id `id` and is not withdrawn,
/// in the order proposed, those alone that an entry after `after` proposed
/// where it is given, and each open note on a version of the id, in the
/// order written, read as [`elaboration_notes`] reads its notes. Refused
/// beside an argument of `beside` that was given, and with an `after` past
/// the log.
fn correlated(
    path: Result<Location, Failure>,
    id: &str,
    after: Option<u64>,
    beside: &[(bool, &str)],
) -> Result<Answer, Failure> {
    if let Some((_, flag)) = beside.iter().find(|(given, _)| *given) {
        return Err(Failure::refused(format!(
            "boom query takes --correlation or {flag}, and not both: a correlation id names versions, whatever they bind"
        )));
    }
    let id = correlation_input("query", id)?;
    let mut store = Store::open(&path?)?;
    store.read(|conn| {
        let (number, hash) = store::head_entry(conn)?;
        if let Some(after) = after.filter(|after| *after > number) {
            return Err(past_the_end(after, number, conn.stopped()?.as_ref()));
        }
        let versions: Vec<store::Correlated> = store::versions_of_correlation(conn, &id)?
            .into_iter()
            .filter(|found| found.status != judge::Status::Withdrawn.as_str())
            .filter(|found| found.proposed_in > after.unwrap_or(0))
            .collect();
        let state = store::notes_state(conn)?;
        let mut notes: Vec<&crate::judge::Note> = state
            .notes
            .values()
            .filter(|note| state.correlation_of(note) == Some(id.as_str()))
            .filter(|note| state.answer_of(note).is_none())
            .collect();
        notes.sort_by_key(|note| note.noted_in);
        let mut words = format!(
            "Boom: {} and {} of the correlation id {id}, at entry {number}\n",
            plural(versions.len(), "version", "versions"),
            plural(notes.len(), "open note", "open notes"),
        );
        for found in &versions {
            words.push_str(&format!(
                "{} {}@{} {}, proposed in entry {}: {}\n",
                found.kind.as_str(),
                found.name,
                found.version,
                found.status,
                found.proposed_in,
                found.statement
            ));
        }
        let mut shown = Vec::with_capacity(notes.len());
        for note in &notes {
            let (json, note_words) = note_shown(&state, note);
            shown.push(json);
            words.push_str(&note_words);
        }
        Ok(Answer {
            json: json!({
                "format": "boom-query/3",
                "repository": null,
                "correlation": id,
                "after": after,
                "head": {"number": number, "hash": hash},
                "stopped": conn.stopped()?,
                "claims": [],
                "versions": versions
                    .iter()
                    .map(|found| json!({
                        "name": found.name,
                        "version": found.version,
                        "kind": found.kind.as_str(),
                        "statement": found.statement,
                        "status": found.status,
                        "entry": found.proposed_in,
                    }))
                    .collect::<Vec<_>>(),
                "notes": shown,
            }),
            words,
        })
    })
}

/// The claims that stand whose words hold every word of `given`, for
/// the repository `named`, or else the one the working folder declares,
/// or with `all` every claim
/// (an-agent-finds-claims-by-their-words-searched-in-memory-from-the-log):
/// taken from the views, once they are at the log's last entry,
/// searched in memory, keeping no index and appending nothing.
fn search(
    path: &Location,
    given: &[String],
    proposed: bool,
    named: Option<&str>,
    all: bool,
    limit: u64,
    env: &Env,
) -> Result<Answer, Failure> {
    let words = crate::search::words(given);
    // With --proposed, no word gives each version that waits; a word
    // with no letter or digit is still refused.
    if words.is_empty() && !(proposed && given.is_empty()) {
        return Err(Failure::refused(crate::search::NO_WORD));
    }
    let now = env.clock.now();
    let mut store = Store::open(path)?;
    // One read of the views: the repository of the session, then the
    // claims.
    store.read(|conn| {
        let repository = if all {
            None
        } else {
            let registered = store::repositories(conn)?;
            Some(
                repository::find(
                    named,
                    env.boom_repository.as_deref(),
                    env.cwd.as_deref(),
                    &registered,
                )?
                .ok_or_else(|| {
                    Failure::refused(
                        "boom search searches a repository: name it with --repository, register its remote with boom repo add, or search every repository with --all",
                    )
                })?,
            )
        };
        // A search of a repository finds the claims of its contexts too.
        let contexts = match repository.as_deref() {
            Some(repository) => store::contexts_in(conn, repository)?,
            None => Vec::new(),
        };
        let found = if proposed {
            crate::search::proposed(conn, repository.as_deref(), &contexts, &words)?
        } else {
            crate::search::standing(conn, repository.as_deref(), &contexts, &words)?
        };
        let (number, hash) = store::head_entry(conn)?;
        let total = found.len();
        let shown = usize::try_from(limit).unwrap_or(usize::MAX);
        let mut claims = Vec::new();
        let mut lines = String::new();
        for found in found.iter().take(shown) {
            let (claim, version) = (&found.claim, &found.version);
            let proposal = &version.proposal;
            let legacy = found.legacy.as_deref();
            let mut object = standing_json(claim, version);
            object.insert("excerpt".into(), json!(found.excerpt));
            object.insert("legacy".into(), json!(legacy));
            let binds = context::binds_words(&version.repositories, &version.contexts);
            if proposed {
                let at = store::entry_at(conn, version.proposed_in)?;
                let days = now.saturating_sub(at) / 86_400;
                object.insert("accepted".into(), Value::Null);
                object.insert("status".into(), json!(version.status.as_str()));
                object.insert("proposer".into(), json!(version.proposer));
                object.insert("proposed_in".into(), json!(version.proposed_in));
                object.insert("proposed_at".into(), json!(at));
                object.insert("age_days".into(), json!(days));
                let age = if days == 1 {
                    "1 day".to_owned()
                } else {
                    format!("{days} days")
                };
                lines.push_str(&format!(
                    "{} {}@{}, for {binds}, proposed by {} in entry {}, {age} ago: {}\n",
                    claim.kind.as_str(),
                    claim.name,
                    proposal.version,
                    actor_words(&version.proposer),
                    version.proposed_in,
                    proposal.statement
                ));
            } else {
                lines.push_str(&format!(
                    "{} {}@{}, for {binds}: {}\n",
                    claim.kind.as_str(),
                    claim.name,
                    proposal.version,
                    proposal.statement
                ));
            }
            claims.push(Value::Object(object));
            if let Some(relationship) = &proposal.relationship {
                lines.push_str(&format!("  {}\n", relationship.line()));
            }
            if let Some(excerpt) = &found.excerpt {
                lines.push_str(&format!("  excerpt: {excerpt}\n"));
            }
            if proposal.body.is_some() {
                lines.push_str(&format!(
                    "  body: boom show {}@{}\n",
                    claim.name, proposal.version
                ));
            }
        }
        let matches = match (proposed, total) {
            (false, 0) => "No claim matches".to_owned(),
            (false, 1) => "1 claim matches".to_owned(),
            (false, n) => format!("{n} claims match"),
            (true, 0) => "No version waits".to_owned(),
            (true, 1) => "1 version waits".to_owned(),
            (true, n) => format!("{n} versions wait"),
        };
        let scope = repository.as_deref().map_or_else(
            || "across every repository".to_owned(),
            |repository| format!("for {repository}"),
        );
        let follow = if total > shown {
            format!("; the first {shown} follow")
        } else {
            String::new()
        };
        let mut json = json!({
            "format": "boom-search/2",
            "words": words,
            "repository": repository,
            "head": {"number": number, "hash": hash},
            "stopped": conn.stopped()?,
            "total": total,
            "claims": claims,
        });
        if proposed {
            json["proposed"] = json!(true);
        }
        let searched = if words.is_empty() {
            String::new()
        } else {
            format!(" \"{}\"", words.join(" "))
        };
        Ok(Answer {
            json,
            words: format!(
                "{matches}{searched} {scope}, at entry {number} of the store's log{follow}.\n{lines}"
            ),
        })
    })
}

fn import(
    path: &Location,
    form: Form,
    target: &Path,
    options: ImportOptions,
    env: &Env,
) -> Result<Answer, Failure> {
    let Some(repository) = options
        .repository
        .filter(|repository| !repository.trim().is_empty())
    else {
        return Err(Failure::refused(
            "an import names its repository, with --repository",
        ));
    };
    crate::claim::check_name(&repository)
        .map_err(|why| Failure::refused(format!("the repository's name: {why}")))?;
    let provenance = options
        .provenance
        .filter(|provenance| !provenance.trim().is_empty());
    if !options.dry_run && provenance.is_none() {
        return Err(Failure::refused(
            "an agent's proposal names its provenance, with --provenance",
        ));
    }
    let mut read = match form {
        Form::Madr => import::read_adr(target, &repository)?,
        Form::Rules => import::read_rules(target, &repository)?,
    };
    if let Some(drafts) = &options.drafts {
        import::read_drafts(drafts)?.apply(&mut read)?;
    }
    if options.dry_run {
        return Ok(import_answer(&repository, &read, None));
    }
    let needing: Vec<String> = read
        .records
        .iter()
        .filter(|record| !record.needs().is_empty())
        .map(|record| format!("{} needs {}", record.source, record.needs().join(" and ")))
        .collect();
    if !needing.is_empty() {
        return Err(Failure::refused(format!(
            "an import proposes a record once its draft gives what it needs: {}",
            needing.join("; ")
        )));
    }
    import::check_names(&read.records)?;
    let correlation = env.correlation()?;
    let provenance = provenance.unwrap_or_default();
    let mut store = Store::open_to_write(path)?;
    let scope = Scope {
        names: read
            .records
            .iter()
            .filter_map(|record| record.name.clone())
            .collect(),
        imported: read
            .records
            .iter()
            .map(|record| store::record_of(&record.imported))
            .collect(),
        ..Scope::default()
    };
    let mut judged = store.state_for(&scope)?;
    let mut entries = Vec::new();
    for record in &read.records {
        let entry = Entry {
            at: env.clock.now(),
            rules: crate::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: provenance.clone(),
            },
            act: Act::Proposed {
                claim: Box::new(record.proposal()),
                imported: Some(Box::new(record.imported.clone())),
                // Imported for one repository, it stands for that one alone
                // (an-agent-gets-a-repositorys-rules-from-boom-query-each-claim-attached-to-the-repositories-it-binds).
                attach: Some(Attach {
                    repositories: vec![repository.clone()],
                    contexts: Vec::new(),
                }),
                correlation: correlation.clone(),
            },
        };
        let signed = entry.signed_part();
        match judge::judge(&judged, &entry, &signed, Proof::Unsigned) {
            Verdict::Counts => {
                judge::apply(&mut judged, 0, &signed, &entry);
                entries.push((signed, record.body.as_deref()));
            }
            Verdict::Refused(why) => {
                return Err(Failure::Refused(format!("{}: {why}", record.source)))
            }
            Verdict::Repeats(_) => {}
        }
    }
    let blobs: Vec<Vec<&[u8]>> = entries
        .iter()
        .map(|(_, body)| body.map(str::as_bytes).into_iter().collect())
        .collect();
    let appends: Vec<Append<'_>> = entries
        .iter()
        .zip(&blobs)
        .map(|((signed, _), blobs)| Append {
            signed,
            signature: None,
            blobs,
        })
        .collect();
    let state = if appends.is_empty() {
        store.state_for(&scope)?
    } else {
        store.append_all(&appends)?.1
    };
    Ok(import_answer(&repository, &read, Some(&state)))
}

/// An import's answer: each record, as read or as proposed, the files
/// skipped, and the versions to accept together.
fn import_answer(repository: &str, read: &Read, state: Option<&State>) -> Answer {
    let mut records = Vec::with_capacity(read.records.len());
    let mut words = String::new();
    let mut to_accept = Vec::new();
    for record in &read.records {
        let proposal = record.proposal();
        let found = state.and_then(|state| {
            state
                .holding(&proposal.name, &proposal.version)
                .and_then(|claim| claim.version(&proposal.version))
        });
        let name = record.name.as_deref();
        records.push(json!({
            "source": record.source,
            "kind": record.kind.as_str(),
            "name": name,
            "version": found.map(|_| &proposal.version),
            "status": found.map(|version| version.status.as_str()),
            "entry": found.map(|version| version.proposed_in),
            "statement": record.statement,
            "body": record.body,
            "imported": record.imported,
            "history": record.history,
            "needs": record.needs(),
        }));
        words.push_str(&record_words(
            record,
            found.map(|version| {
                (
                    proposal.version.as_str(),
                    version.status.as_str(),
                    version.proposed_in,
                )
            }),
        ));
        if found.is_some() && !record.waits() {
            to_accept.push(format!("{}@{}", proposal.name, proposal.version));
        }
    }
    let skipped: Vec<Value> = read
        .skipped
        .iter()
        .map(|skipped| json!({"file": skipped.file, "why": skipped.why}))
        .collect();
    for skipped in &read.skipped {
        words.push_str(&format!("skipped {}: {}\n", skipped.file, skipped.why));
    }
    let accept = state.map(|_| {
        let command = (!to_accept.is_empty())
            .then(|| format!("boom accept {} --key <key>", to_accept.join(" ")));
        if let Some(command) = &command {
            words.push_str(&format!("accept them together: {command}\n"));
        }
        json!({"versions": to_accept, "command": command})
    });
    Answer {
        json: json!({
            "format": "boom-import/2",
            "repository": repository,
            "dry_run": state.is_none(),
            "records": records,
            "skipped": skipped,
            "accept": accept,
        }),
        words,
    }
}

fn record_words(record: &Record, proposed: Option<(&str, &str, u64)>) -> String {
    let name = record.name.as_deref().unwrap_or("(no name)");
    let mut words = format!("{} {name}", record.kind.as_str());
    if let Some((version, status, seq)) = proposed {
        words.push_str(&format!("@{version} is {status}, by entry {seq},"));
    }
    words.push_str(&format!(" from {}", record.source));
    if let Some(history) = &record.history {
        words.push_str(&format!(", history: {}", history.status.as_str()));
        if let Some(by) = &history.by {
            words.push_str(&format!(" by {by}"));
        }
    }
    let needs = record.needs();
    if !needs.is_empty() {
        words.push_str(&format!(", needs {}", needs.join(" and ")));
    }
    words.push('\n');
    words
}

/// The arguments of `boom terms check`.
struct TermsCheck {
    files: Vec<PathBuf>,
    named: Option<String>,
    if_declared: bool,
    hook: bool,
}

/// What `boom terms check` checks: each file, or each text that a hook's
/// event writes, with its name.
struct Checked {
    file: PathBuf,
    texts: Vec<(Option<String>, String)>,
}

/// `boom terms check`: each old word of the accepted terms that stand for
/// each file, those of its contexts, of its repository and of the whole
/// system, from the store, which it reads and never writes. An old word found is a refusal, exit 2, with each one in
/// `refused.found`. With `--hook`, the text of one `PreToolUse` event,
/// and no word where none is found.
fn terms_check(
    json: bool,
    path: Result<Location, Failure>,
    check: &TermsCheck,
    env: &Env,
    input: &mut dyn std::io::Read,
) -> Outcome {
    let silent = Outcome {
        bytes: None,
        code: 0,
        stdout: String::new(),
        stderr: String::new(),
    };
    let checked = match terms_input(check, input) {
        Ok(Some(checked)) => checked,
        Ok(None) => return silent,
        Err(failure) => return failed(json, failure),
    };
    match terms_found(path, check, &checked, env) {
        Ok(None) if check.hook => silent,
        Ok(None) => {
            let answer = json!({
                "format": "boom-terms-check/1",
                "head": null,
                "stopped": null,
                "files": [],
                "found": [],
            });
            Outcome {
                bytes: None,
                code: 0,
                stdout: if json {
                    format!("{answer}\n")
                } else {
                    String::new()
                },
                stderr: String::new(),
            }
        }
        Ok(Some(report)) if report.found.is_empty() => {
            if check.hook {
                return silent;
            }
            let files = report.files.len();
            let words = format!(
                "No old word in {} file{}, at entry {} of the store's log.\n",
                files,
                if files == 1 { "" } else { "s" },
                report.head.0
            );
            let answer = json!({
                "format": "boom-terms-check/1",
                "head": {"number": report.head.0, "hash": report.head.1},
                "stopped": report.stopped,
                "files": report.files,
                "found": [],
            });
            if json {
                Outcome {
                    bytes: None,
                    code: 0,
                    stdout: format!("{answer}\n"),
                    stderr: words,
                }
            } else {
                Outcome {
                    bytes: None,
                    code: 0,
                    stdout: words,
                    stderr: String::new(),
                }
            }
        }
        Ok(Some(report)) => {
            let count = report.found.len();
            let reason = format!(
                "{count} old word{} of an accepted term: write the term in place of each",
                if count == 1 { "" } else { "s" }
            );
            let object = json!({
                "format": "boom-refused/1",
                "refused": {
                    "reason": reason,
                    "head": {"number": report.head.0, "hash": report.head.1},
                    "stopped": report.stopped,
                    "found": report.found,
                },
            });
            Outcome {
                bytes: None,
                code: 2,
                stdout: if json {
                    format!("{object}\n")
                } else {
                    String::new()
                },
                stderr: format!("boom: refused: {reason}\n{}", report.words),
            }
        }
        Err(failure) => failed(json, failure),
    }
}

/// The files a check names, or the text of the hook's event: none for an
/// event of a tool that writes no file's text.
fn terms_input(
    check: &TermsCheck,
    input: &mut dyn std::io::Read,
) -> Result<Option<Vec<Checked>>, Failure> {
    if !check.hook {
        return Ok(Some(
            check
                .files
                .iter()
                .map(|file| Checked {
                    file: file.clone(),
                    texts: Vec::new(),
                })
                .collect(),
        ));
    }
    let mut event = String::new();
    input
        .read_to_string(&mut event)
        .map_err(|error| Failure::refused(format!("the hook's event cannot be read: {error}")))?;
    let event: Value = serde_json::from_str(&event)
        .map_err(|error| Failure::refused(format!("the hook's event is not JSON: {error}")))?;
    Ok(crate::terms::written(&event)?.map(|(file, texts)| {
        vec![Checked {
            file,
            texts: texts
                .into_iter()
                .map(|(name, text)| (Some(name), text))
                .collect(),
        }]
    }))
}

/// What a check found, with the entry of the log it read at.
struct TermsReport {
    head: (u64, String),
    stopped: Option<crate::db::Stopped>,
    files: Vec<Value>,
    found: Vec<Value>,
    words: String,
}

/// Checks `checked`: none where `--if-declared` finds no store; else
/// each file of a repository with what it holds.
fn terms_found(
    path: Result<Location, Failure>,
    check: &TermsCheck,
    checked: &[Checked],
    env: &Env,
) -> Result<Option<TermsReport>, Failure> {
    let path = path?;
    if let Some(launched) = env.boom_repository.as_deref() {
        repository::check_name(launched).map_err(|why| {
            Failure::refused(format!(
                "{} names {launched:?}: {why}",
                repository::LAUNCHER
            ))
        })?;
    }
    if let Some(named) = &check.named {
        repository::check_name(named).map_err(Failure::Refused)?;
    }
    if check.if_declared && !path.exists() && !path.attached() {
        return Ok(None);
    }
    let read = store::read_terms(&path)?;
    let mut report = TermsReport {
        head: read.head.clone(),
        stopped: read.stopped.clone(),
        files: Vec::new(),
        found: Vec::new(),
        words: String::new(),
    };
    for one in checked {
        let shown = one.file.display().to_string();
        let found = crate::terms::repository_of(
            &one.file,
            check.named.as_deref(),
            env.boom_repository.as_deref(),
            &read.repositories,
        )?;
        let Some(repository) = found else {
            if check.if_declared {
                continue;
            }
            return Err(Failure::refused(format!(
                "boom finds no repository of {shown}: name it with --repository, or register its remote with boom repo add"
            )));
        };
        let contexts = crate::terms::contexts_of(&read.state, &repository, &one.file)?;
        let terms = crate::terms::accepted(&read.state, &repository, &contexts);
        let texts = if one.texts.is_empty() && !check.hook {
            let bytes = std::fs::read(&one.file)
                .map_err(|error| Failure::refused(format!("{shown} cannot be read: {error}")))?;
            match String::from_utf8(bytes) {
                Ok(text) => vec![(None, text)],
                Err(_) => {
                    // A file that is not text holds no word.
                    report.files.push(json!({
                        "file": shown,
                        "repository": repository,
                        "text": false,
                    }));
                    continue;
                }
            }
        } else {
            one.texts.clone()
        };
        report.files.push(json!({
            "file": shown,
            "repository": repository,
            "text": true,
        }));
        for (name, text) in &texts {
            for found in crate::terms::find(text, &terms)? {
                report.found.push(crate::terms::found_json(
                    &shown,
                    &found,
                    &terms,
                    name.as_deref(),
                ));
                report.words.push_str(&crate::terms::found_words(
                    &shown,
                    &found,
                    &terms,
                    name.as_deref(),
                ));
            }
        }
    }
    Ok(Some(report))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn unread(how: &str) -> Failure {
        Failure::refused(format!("an-intent@000000000000 {how}: entry 3"))
    }

    /// An act that waits for a push goes on once the push has come, and any
    /// other failure ends the wait at once.
    #[test]
    fn an_act_goes_on_once_its_proposal_is_pushed() {
        let wait = store::PushWait(Duration::from_secs(30));
        let mut tries = 0;
        let given = once_pushed(wait, || {
            tries += 1;
            if tries < 3 {
                Err(unread(act::UNREAD_VERSION))
            } else {
                Ok(tries)
            }
        });
        assert!(matches!(given, Ok(3)));
        let mut tries = 0;
        let refused: Result<(), Failure> = once_pushed(wait, || {
            tries += 1;
            Err(Failure::refused("no person bo is registered"))
        });
        assert!(matches!(refused, Err(Failure::Refused(why)) if why.contains("no person bo")));
        assert_eq!(tries, 1);
    }

    /// Once the wait has passed, the refusal says that the proposal is not
    /// in the cloud, and that of an intent that another person moved keeps
    /// the judge's words.
    #[test]
    fn an_act_whose_proposal_is_not_pushed_in_time() {
        let wait = store::PushWait(Duration::ZERO);
        let refused = |how: &str| {
            let given: Result<(), Failure> = once_pushed(wait, || Err(unread(how)));
            match given {
                Err(Failure::Refused(why)) => why,
                other => panic!("the act is refused: {other:?}"),
            }
        };
        assert_eq!(
            refused(act::UNREAD_VERSION),
            "This proposal is not in the cloud yet."
        );
        assert!(refused(act::UNREAD_MOVE).contains(act::UNREAD_MOVE));
    }

    #[test]
    fn words_that_hide_words_are_escaped() {
        assert_eq!(
            escaped("Pay\u{1b}[2K\r\u{9b}\u{202e}\u{200b} \u{e9}\u{4e2d}"),
            "Pay\\u{1b}[2K\\u{d}\\u{9b}\\u{202e}\\u{200b} \u{e9}\u{4e2d}"
        );
    }
}
