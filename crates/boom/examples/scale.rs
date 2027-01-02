//! Builds large stores through the store's own append path, and times
//! what the command line cannot sign for: an accept by a security key
//! made in software, as the tests make theirs. It also writes a made-up log
//! of a whole drive, and measures a store before and after the tables of the
//! book's pages: its size, its rebuild and a reader's first copy. And it
//! counts what one entry of each kind costs boom's judge, on a made-up log
//! of 1,000 entries and on one of 10,000, and fails where a kind costs more
//! on the longer one.
//! No check runs any of it (a-gate-test-asserts-no-real-time-bound).
//!
//! cargo run --release --example scale -- generate <dir> <entries>
//! cargo run --release --example scale -- behind <dir> <entries>
//! cargo run --release --example scale -- propose-accept <dir>
//! sluice exec main -- moon run boom:made-up-log -- <entries> <file>
//! sluice exec main -- moon run boom:measure-book -- <entries>|<eventlog.db>
//! sluice exec main -- moon run boom:count-reads

mod made_up;

use std::path::{Path, PathBuf};
use std::time::Instant;

use boom::claim::{Kind, Proposal};
use boom::entry::{self, Act, Actor, Attach, Entry};
use boom::ledger::{self, Logged};
use boom::sign::{Key, Keys, SignError, Signer};
use boom::store::{Append, Store};
use boom::Failure;
use ed25519_dalek::Signer as _;
use sha2::{Digest, Sha256};
use ssh_key::public::{KeyData, SkEd25519};
use ssh_key::{Algorithm, HashAlg, LineEnding, PublicKey, Signature, SshSig};

const CLAIMS: usize = 5_000;
const REPOSITORIES: usize = 20;
const BATCH: usize = 10_000;
const WORDS: [&str; 8] = [
    "amounts", "refunds", "orders", "invoices", "currency", "payments", "ledgers", "queues",
];

/// A security key made in software from a seed, signing with its person
/// present, as an authenticator does.
struct SoftKey {
    secret: [u8; 32],
}

impl SoftKey {
    fn signing_key(&self) -> ed25519_dalek::SigningKey {
        ed25519_dalek::SigningKey::from_bytes(&self.secret)
    }

    fn public_key(&self) -> PublicKey {
        let point =
            ssh_key::public::Ed25519PublicKey(self.signing_key().verifying_key().to_bytes());
        PublicKey::new(KeyData::SkEd25519(SkEd25519::new(point, "ssh:")), "")
    }

    fn sign(&self, namespace: &str, message: &[u8]) -> String {
        let signed_data = SshSig::signed_data(namespace, HashAlg::Sha512, message).unwrap();
        let flags = 0x01;
        let counter: u32 = 1;
        let mut data = Vec::new();
        data.extend_from_slice(&Sha256::digest(b"ssh:"));
        data.push(flags);
        data.extend_from_slice(&counter.to_be_bytes());
        data.extend_from_slice(&Sha256::digest(&signed_data));
        let mut raw = self.signing_key().sign(&data).to_bytes().to_vec();
        raw.push(flags);
        raw.extend_from_slice(&counter.to_be_bytes());
        let signature = Signature::new(Algorithm::SkEd25519, raw).unwrap();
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
}

struct SoftSigner {
    key: SoftKey,
    public_key: PublicKey,
}

impl Signer for SoftSigner {
    fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    fn sign(&self, namespace: &str, message: &[u8]) -> Result<String, SignError> {
        Ok(self.key.sign(namespace, message))
    }
}

/// Ada's key, the one key of every store this makes.
struct AdasKey;

impl Keys for AdasKey {
    fn signer(&self, _key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        let key = SoftKey { secret: [1; 32] };
        Ok(Box::new(SoftSigner {
            public_key: key.public_key(),
            key,
        }))
    }
}

fn env(dir: &Path) -> boom::cli::Env {
    boom::cli::Env {
        boom_repository: None,
        boom_drive: None,
        boom_correlation: None,
        start_host: boom::store::Starter::default(),
        store_wait: boom::store::Wait::default(),
        push_wait: boom::store::PushWait::default(),
        arrival_wait: boom::store::ArrivalWait::default(),
        store_speaks: boom::store::Speaks::default(),
        xdg_data_home: Some(dir.join("data")),
        xdg_config_home: Some(dir.join("config")),
        xdg_state_home: Some(dir.join("state")),
        home: Some(dir.join("home")),
        cwd: Some(dir.to_owned()),
        clock: boom::cli::Clock::Fixed(1_763_424_000),
        wait_poll: boom::cli::WAIT_POLL,
        identity: boom::host::Identity::own(),
    }
}

fn store_of(dir: &Path) -> PathBuf {
    dir.join("boom")
}

fn location_of(dir: &Path) -> boom::store::Location {
    boom::store::Location::new(&store_of(dir), boom::store::LOCAL)
}

fn run(dir: &Path, args: &[&str]) -> boom::cli::Outcome {
    let store = store_of(dir);
    let mut all: Vec<&str> = args.to_vec();
    all.extend(["--store", store.to_str().unwrap()]);
    let outcome = boom::cli::run(all, &AdasKey, &env(dir));
    assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
    outcome
}

fn proposal(claim: usize, version: usize, base: Option<String>) -> Proposal {
    let word = WORDS[claim % WORDS.len()];
    Proposal::new(
        Kind::Invariant,
        &format!("claim-{claim}"),
        &format!("Claim {claim} keeps its {word}, as version {version} says."),
        Vec::new(),
        None,
        base,
        None,
    )
}

/// One claim's life, step by step: propose a version, then accept it
/// (half the time), reject it (a quarter) or leave it waiting.
struct Life {
    standing: Option<String>,
    versions: usize,
    waiting: Option<String>,
}

fn generate(dir: &Path, entries: usize) {
    std::fs::create_dir_all(dir).unwrap();
    let key = dir.join("ada");
    let soft = SoftKey { secret: [1; 32] };
    soft.public_key()
        .write_openssh_file(&boom::sign::public_key_path(&key))
        .unwrap();
    run(
        dir,
        &["init", "--person", "ada", "--key", key.to_str().unwrap()],
    );
    let mut store = Store::open(&location_of(dir)).unwrap();
    let mut lives: Vec<Life> = (0..CLAIMS)
        .map(|_| Life {
            standing: None,
            versions: 0,
            waiting: None,
        })
        .collect();
    let mut made = 1;
    let mut step = 0usize;
    let started = Instant::now();
    let mut last: Option<String> = store.reading("ada").unwrap().signers_last_act;
    while made < entries {
        let mut batch: Vec<(String, Option<String>)> = Vec::new();
        // Each accept or reject of the batch names how far the log went
        // when the batch began, and ada's act before it.
        let read_up_to = store.reading("ada").unwrap().read_up_to;
        while batch.len() < BATCH && made + batch.len() < entries {
            let claim = step % CLAIMS;
            let round = step / CLAIMS;
            step += 1;
            let life = &mut lives[claim];
            match life.waiting.take() {
                None => {
                    life.versions += 1;
                    let proposal = proposal(claim, life.versions, life.standing.clone());
                    let version = proposal.version.clone();
                    let entry = Entry {
                        at: 1_763_424_600,
                        rules: boom::judge::RULES,
                        read: None,
                        actor: Actor::Agent {
                            provenance: format!("run-{round}"),
                        },
                        act: Act::Proposed {
                            claim: Box::new(proposal),
                            imported: None,
                            attach: Some(Attach {
                                repositories: vec![format!("repo-{}", claim % REPOSITORIES)],
                                contexts: Vec::new(),
                            }),
                            correlation: None,
                        },
                    };
                    batch.push((entry.signed_part(), None));
                    life.waiting = Some(version);
                }
                Some(version) => {
                    let act = match life.versions % 4 {
                        0 | 1 => Act::accepted(&format!("claim-{claim}"), &version),
                        2 => Act::Rejected {
                            versions: vec![entry::Named {
                                name: format!("claim-{claim}"),
                                version: version.clone(),
                            }],
                            reason: "Not what the project means.".to_owned(),
                            round: None,
                        },
                        _ => {
                            // Left waiting: the next version amends the
                            // standing one beside it.
                            continue;
                        }
                    };
                    if matches!(act, Act::Accepted { .. }) {
                        life.standing = Some(version);
                    }
                    let signed = Entry {
                        at: 1_763_424_700,
                        rules: boom::judge::RULES,
                        read: Some(entry::Read {
                            read_up_to: read_up_to.clone(),
                            signers_last_act: last.clone(),
                        }),
                        actor: Actor::Person("ada".to_owned()),
                        act,
                    }
                    .signed_part();
                    last = Some(entry::act_hash(&signed));
                    let signature = soft.sign(boom::sign::NAMESPACE, signed.as_bytes());
                    batch.push((signed, Some(signature)));
                }
            }
        }
        let appends: Vec<Append<'_>> = batch
            .iter()
            .map(|(signed, signature)| Append {
                signed,
                signature: signature.as_deref(),
                blobs: &[],
            })
            .collect();
        let (written, _) = store.append_all(&appends).unwrap();
        made += written.len();
        eprintln!("{made} entries, {:.1} s", started.elapsed().as_secs_f64());
    }
}

/// Commits `count` agents' proposals to the store as another program
/// does, judged by the store's materializers alone.
fn behind(dir: &Path, count: usize) {
    let mut store = Store::open(&location_of(dir)).unwrap();
    let from = store.last().unwrap();
    let events: Vec<entry::Event> = (0..count)
        .map(|at| {
            let signed = Entry {
                at: 1_763_424_800,
                rules: boom::judge::RULES,
                read: None,
                actor: Actor::Agent {
                    provenance: "another-program".to_owned(),
                },
                act: Act::Proposed {
                    claim: Box::new(Proposal::new(
                        Kind::Invariant,
                        &format!("behind-{from}-{at}"),
                        "A claim another program proposed.",
                        Vec::new(),
                        None,
                        None,
                        None,
                    )),
                    imported: None,
                    attach: None,
                    correlation: None,
                },
            }
            .signed_part();
            entry::Event::of(&signed, None, &[])
        })
        .collect();
    store.commit_events(&events).unwrap();
}

/// Times one agent's proposal and its accept by ada, as the command
/// line runs them.
fn propose_accept(dir: &Path) {
    let name = format!("timed-{}", std::process::id());
    let started = Instant::now();
    let proposed = run(
        dir,
        &[
            "propose",
            "invariant",
            &name,
            "A timed claim holds.",
            "--repository",
            "repo-3",
            "--provenance",
            "timing",
            "--json",
        ],
    );
    let propose = started.elapsed();
    let version = serde_json::from_str::<serde_json::Value>(&proposed.stdout).unwrap()["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let key = dir.join("ada");
    let started = Instant::now();
    run(
        dir,
        &[
            "accept",
            &format!("{name}@{version}"),
            "--key",
            key.to_str().unwrap(),
        ],
    );
    let accept = started.elapsed();
    println!(
        "propose {:.0} ms, accept {:.0} ms",
        propose.as_secs_f64() * 1000.0,
        accept.as_secs_f64() * 1000.0
    );
}

/// The tables of the book's pages.
const PAGES: [&str; 7] = [
    "levels",
    "level_claims",
    "page_paragraphs",
    "page_claims",
    "page_notes",
    "page_relationships",
    "page_tiers",
];

/// How many times a measure builds the tables.
const RUNS: usize = 3;

/// Writes a made-up log of `entries` entries to `file`, one event on each
/// line in the form of an example's `events`.
fn made_up_log(entries: usize, file: &Path) {
    let mut text = String::new();
    for event in made_up::log(entries, &SoftKey { secret: [1; 32] }) {
        text.push_str(&serde_json::to_string(&event).unwrap());
        text.push('\n');
    }
    std::fs::write(file, text).unwrap();
}

/// The events of the store's file `eventlog`, its `eventlog.db`, in order.
/// It only reads the file: it opens a copy of it, with the events that lie
/// in its `-wal` file, in the folder `scratch`.
fn events_of(eventlog: &Path, scratch: &Path) -> Vec<Logged> {
    let copy = scratch.join("eventlog.db");
    std::fs::copy(eventlog, &copy).unwrap();
    let beside = |file: &Path| {
        let mut name = file.as_os_str().to_owned();
        name.push("-wal");
        PathBuf::from(name)
    };
    if beside(eventlog).exists() {
        std::fs::copy(beside(eventlog), beside(&copy)).unwrap();
    }
    let conn = rusqlite::Connection::open(&copy).unwrap();
    let mut statement = conn
        .prepare(
            "SELECT seqNumGlobal, parentSeqNumGlobal, name, clientId, sessionId, argsJson \
             FROM eventlog WHERE seqNumClient = 0 ORDER BY seqNumGlobal",
        )
        .unwrap();
    let events = statement
        .query_map([], |row| {
            Ok(Logged {
                number: row.get(0)?,
                parent: row.get(1)?,
                name: row.get(2)?,
                client: row.get(3)?,
                session: row.get(4)?,
                args: serde_json::from_str(&row.get::<_, String>(5)?).unwrap(),
            })
        })
        .unwrap();
    events.map(Result::unwrap).collect()
}

/// What a store costs with the tables of the book's pages or without them.
struct Cost {
    tables: boom::db::Sqlite,
    file: PathBuf,
    /// The seconds of each build, the lowest first.
    seconds: Vec<f64>,
}

impl Cost {
    /// The median of its builds.
    fn median(&self) -> f64 {
        self.seconds[self.seconds.len() / 2]
    }

    /// The megabytes of the file, with no empty page.
    fn megabytes(&self) -> f64 {
        self.tables.execute_batch("VACUUM").unwrap();
        std::fs::metadata(&self.file).unwrap().len() as f64 / 1_000_000.0
    }

    /// The rows of all its tables.
    fn rows(&self) -> u64 {
        let names: Vec<String> = self
            .tables
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        names
            .iter()
            .map(|name| -> u64 {
                let sql = format!("SELECT count(*) FROM \"{name}\"");
                self.tables.query_row(&sql, [], |row| row.get(0)).unwrap()
            })
            .sum()
    }

    /// The megabytes of the file as `gzip` makes it at its default level.
    fn packed(&self) -> f64 {
        let packed = std::process::Command::new("gzip")
            .arg("-c")
            .arg(&self.file)
            .output()
            .unwrap();
        assert!(packed.status.success());
        packed.stdout.len() as f64 / 1_000_000.0
    }
}

/// Builds the tables of `events` in the new file `file`, in one
/// transaction, with the tables of the book's pages or, as before a store
/// had them, without, and gives them with the seconds that it took.
fn built(events: &[Logged], file: &Path, pages: bool) -> (boom::db::Sqlite, f64) {
    let conn = rusqlite::Connection::open(file).unwrap();
    for table in ledger::TABLES.iter() {
        if !pages && PAGES.contains(&table.name.as_str()) {
            continue;
        }
        for statement in table.ddl() {
            conn.execute_batch(&statement).unwrap();
        }
    }
    let tables = boom::db::Sqlite(conn);
    let materialize = if pages {
        ledger::materialize
    } else {
        boom_judge::ledger::materialize_without_pages
    };
    let started = Instant::now();
    tables.execute_batch("BEGIN").unwrap();
    for event in events {
        let writes = materialize(event, &tables).unwrap();
        boom::db::run(&tables, &writes).unwrap();
    }
    tables.execute_batch("COMMIT").unwrap();
    let took = started.elapsed().as_secs_f64();
    // The tables stay as they were from an event that they stop at, and
    // their figures would then be those of a part of the log.
    let taken: usize = tables
        .query_row("SELECT count(*) FROM tree", [], |row| row.get(0))
        .unwrap();
    assert_eq!(taken, events.len(), "the tables stop inside the log");
    (tables, took)
}

/// Builds the tables of `events` in the folder `scratch`, without the
/// tables of the book's pages and with them, three times each and in
/// turns, so that a load that grows or falls weighs on both.
fn costs(events: &[Logged], scratch: &Path) -> [Cost; 2] {
    let mut seconds = [Vec::new(), Vec::new()];
    let mut last = [None, None];
    for run in 0..RUNS {
        for side in [run % 2, 1 - run % 2] {
            let file = scratch.join(format!("tables-{side}-{run}.db"));
            let (tables, took) = built(events, &file, side == 1);
            seconds[side].push(took);
            last[side] = Some((tables, file));
        }
    }
    let mut sides = seconds.into_iter().zip(last).map(|(mut seconds, last)| {
        seconds.sort_by(f64::total_cmp);
        let (tables, file) = last.unwrap();
        Cost {
            tables,
            file,
            seconds,
        }
    });
    [sides.next().unwrap(), sides.next().unwrap()]
}

/// The host's load, over 1, 5 and 15 minutes, as `uptime` says it.
fn load() -> String {
    let said = std::process::Command::new("uptime").output().unwrap();
    let said = String::from_utf8(said.stdout).unwrap();
    let (_, load) = said.split_once("load average").unwrap();
    load.trim_start_matches(['s', ':', ' ']).trim().to_owned()
}

/// A line of the measure's table: what it counts, before and after the
/// tables of the book's pages, and how much more that is.
fn line(what: &str, before: f64, after: f64, decimals: usize) -> String {
    let more = (after / before - 1.0) * 100.0;
    format!("{what:<30}{before:>12.decimals$}{after:>12.decimals$}{more:>+9.1}%")
}

/// The figures of the tables of `given`, a number of entries of a made-up
/// log or the path of a store's `eventlog.db`. First one table, each line
/// before and after the tables of the book's pages: the megabytes of the
/// database, the median seconds of its rebuild from the events, and a
/// reader's first copy, which is a snapshot of the tables
/// (tables-are-livestores-wherever-they-are-read), as its rows and as its
/// megabytes with gzip. Then the spread of the times, the host's load, and
/// the megabytes as each of them is dropped. The time is that of the
/// judge and SQLite in this build, without LiveStore's own work for each
/// statement
/// (a-speed-figure-measures-the-shipped-build-on-a-working-drive). No figure
/// holds a name or a word of the log.
fn figures(given: &str) -> Vec<String> {
    let scratch = tempfile::tempdir().unwrap();
    let events = match given.parse() {
        Ok(entries) => made_up::log(entries, &SoftKey { secret: [1; 32] }),
        Err(_) => events_of(Path::new(given), scratch.path()),
    };
    let loaded = load();
    let [before, after] = costs(&events, scratch.path());
    let load = format!("load: {loaded} before, {} after", load());
    let whole = after.megabytes();
    let mut said = vec![
        format!("{} events", events.len()),
        format!("{:<30}{:>12}{:>12}{:>10}", "", "before", "after", "more"),
        line("database, MB", before.megabytes(), whole, 2),
        line("rebuild, s", before.median(), after.median(), 2),
        line(
            "first copy, rows",
            before.rows() as f64,
            after.rows() as f64,
            0,
        ),
        line(
            "first copy, MB with gzip",
            before.packed(),
            after.packed(),
            2,
        ),
    ];
    for (side, cost) in [("before", &before), ("after", &after)] {
        said.push(format!(
            "rebuild {side}: {:.2} s to {:.2} s, of {RUNS}",
            cost.seconds[0],
            cost.seconds[RUNS - 1]
        ));
    }
    said.push(load);
    let mut held = whole;
    for table in PAGES {
        after
            .tables
            .execute_batch(&format!("DROP TABLE {table}"))
            .unwrap();
        let left = after.megabytes();
        said.push(format!("{table}: {:.2} MB", held - left));
        held = left;
    }
    said
}

/// The lengths of the two logs that the cost of an entry is held to.
const LOGS: [usize; 2] = [1_000, 10_000];

/// What one entry of each kind costs the judge on a made-up log of each of
/// the lengths `logs`: how often it reads the tables, the rows that it
/// reads, the rows that it writes and the steps that SQLite takes, in which
/// a walk over a table shows that gives few rows. The two must be the same
/// for each kind, or the judge's cost for an entry grows with the log: the
/// lines of the kinds whose cost differs are then the error, each with the
/// statements whose steps differ. Beside them each entry
/// reads the tree's edge, a row for each bit set in the number of entries
/// before it, so a log of ten times as many gives it four rows more at
/// most.
fn reads_counted(logs: [usize; 2]) -> Result<Vec<String>, Vec<String>> {
    let key = SoftKey { secret: [1; 32] };
    let [short, long] = logs.map(|entries| made_up::judged::costs(entries, &key));
    let mut said = vec![format!(
        "{:<46}{:>7}{:>7}{:>9}{:>7}",
        "one entry", "reads", "rows", "written", "steps"
    )];
    let mut grown = Vec::new();
    assert_eq!(short.len(), long.len());
    for ((kind, before), (_, after)) in short.iter().zip(&long) {
        let line = |cost: &made_up::judged::Cost| {
            format!(
                "{kind:<46}{:>7}{:>7}{:>9}{:>7}",
                cost.reads,
                cost.rows,
                cost.written,
                cost.stepped()
            )
        };
        if line(before) == line(after) {
            said.push(line(before));
        } else {
            grown.push(format!("{} on {} entries", line(before), logs[0]));
            grown.push(format!("{} on {} entries", line(after), logs[1]));
            for ((sql, few), (_, many)) in before.steps.iter().zip(&after.steps) {
                if few != many {
                    grown.push(format!("  {few} steps, then {many}: {sql}"));
                }
            }
        }
        for cost in [before, after] {
            assert!(cost.edge <= 64, "{kind}: {} rows of the edge", cost.edge);
        }
    }
    if grown.is_empty() {
        Ok(said)
    } else {
        Err(grown)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args[1].as_str() {
        "made-up-log" => return made_up_log(args[2].parse().unwrap(), Path::new(&args[3])),
        "measure-book" => return println!("{}", figures(&args[2]).join("\n")),
        "count-reads" => match reads_counted(LOGS) {
            Ok(said) => return println!("{}", said.join("\n")),
            Err(grown) => {
                eprintln!("an entry costs more on a longer log:\n{}", grown.join("\n"));
                std::process::exit(1);
            }
        },
        _ => {}
    }
    let dir = Path::new(&args[2]);
    match args[1].as_str() {
        "generate" => generate(dir, args[3].parse().unwrap()),
        "behind" => behind(dir, args[3].parse().unwrap()),
        "propose-accept" => propose_accept(dir),
        other => panic!("no command {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The measure gives the database, the rebuild and the first copy,
    /// each before and after the tables of the book's pages, then the
    /// spread, the load and a figure for each table.
    #[test]
    fn the_measure_drops_each_table() {
        let said = figures("60");
        assert_eq!(said.len(), 9 + PAGES.len(), "{said:?}");
        assert_eq!(said[0], "60 events");
        let counted = [
            "database, MB",
            "rebuild, s",
            "first copy, rows",
            "first copy, MB with gzip",
        ];
        for (line, what) in said[2..].iter().zip(counted) {
            let given = line.strip_prefix(what).unwrap();
            assert_eq!(given.split_whitespace().count(), 3, "{said:?}");
        }
        assert!(said[6].starts_with("rebuild before: "), "{said:?}");
        assert!(said[7].starts_with("rebuild after: "), "{said:?}");
        assert!(said[8].starts_with("load: "), "{said:?}");
        for (line, table) in said[9..].iter().zip(PAGES) {
            assert!(line.starts_with(&format!("{table}: ")), "{said:?}");
        }
    }

    /// One entry of each kind reads as often, as many rows, writes as many
    /// and takes SQLite as many steps, on a log of 100 entries as on one of 1,000.
    #[test]
    fn an_entry_costs_no_more_on_a_longer_log() {
        let said = reads_counted([100, 1_000]).unwrap_or_else(|grown| panic!("{grown:#?}"));
        assert!(said.len() > 40, "{said:#?}");
    }

    /// A store's file, which the measure only reads, gives the events that
    /// it holds, those in its `-wal` file among them.
    #[test]
    fn a_stores_file_is_only_read() {
        let events = made_up::log(20, &SoftKey { secret: [1; 32] });
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("eventlog.db");
        let conn = rusqlite::Connection::open(&file).unwrap();
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE eventlog (seqNumGlobal, seqNumClient, parentSeqNumGlobal, name,
             argsJson, clientId, sessionId);",
        )
        .unwrap();
        for event in &events {
            conn.execute(
                "INSERT INTO eventlog VALUES (?1, 0, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![
                    event.number,
                    event.parent,
                    event.name,
                    event.args.to_string(),
                    event.client,
                    event.session
                ],
            )
            .unwrap();
        }
        let held = || {
            ["eventlog.db", "eventlog.db-wal"]
                .map(|name| std::fs::read(dir.path().join(name)).unwrap())
        };
        let before = held();
        let scratch = tempfile::tempdir().unwrap();
        assert_eq!(events_of(&file, scratch.path()), events);
        assert_eq!(held(), before);
    }

    /// The tables without the pages are the others of a store, row for row.
    #[test]
    fn a_store_without_the_pages_holds_the_same_other_rows() {
        let events = made_up::log(200, &SoftKey { secret: [1; 32] });
        let scratch = tempfile::tempdir().unwrap();
        let [(without, _), (with, _)] = [false, true]
            .map(|pages| built(&events, &scratch.path().join(format!("{pages}.db")), pages));
        for table in ledger::table_names() {
            if !PAGES.contains(&table) {
                assert_eq!(
                    ledger::rows_of(&without, table).unwrap(),
                    ledger::rows_of(&with, table).unwrap(),
                    "{table}"
                );
            }
        }
    }
}
