//! Builds large stores through the store's own append path, and times
//! what the command line cannot sign for: an accept by a security key
//! made in software, as the tests make theirs. It also writes a made-up log
//! of a whole drive, and measures the tables of the book's pages: the time
//! of a store's tables built anew, and the megabytes that each table takes.
//! No check runs any of it (a-gate-test-asserts-no-real-time-bound).
//!
//! cargo run --release --example scale -- generate <dir> <entries>
//! cargo run --release --example scale -- behind <dir> <entries>
//! cargo run --release --example scale -- propose-accept <dir>
//! sluice exec main -- moon run boom:made-up-log -- <entries> <file>
//! sluice exec main -- moon run boom:measure-book -- <entries>|<eventlog.db>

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
        start_host: boom::store::Starter::default(),
        store_wait: boom::store::Wait::default(),
        push_wait: boom::store::PushWait::default(),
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
const PAGES: [&str; 5] = [
    "levels",
    "level_claims",
    "page_paragraphs",
    "page_claims",
    "page_notes",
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

/// The events of the log `eventlog`, a copy of a store's `eventlog.db`,
/// which it opens read only.
fn events_of(eventlog: &Path) -> Vec<Logged> {
    let conn =
        rusqlite::Connection::open_with_flags(eventlog, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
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

/// Builds the tables of `events` in the new file `file`, in one
/// transaction, and gives them with the seconds that it took.
fn built(events: &[Logged], file: &Path) -> (boom::db::Sqlite, f64) {
    let conn = rusqlite::Connection::open(file).unwrap();
    for table in ledger::TABLES.iter() {
        for statement in table.ddl() {
            conn.execute_batch(&statement).unwrap();
        }
    }
    let tables = boom::db::Sqlite(conn);
    let started = Instant::now();
    tables.execute_batch("BEGIN").unwrap();
    for event in events {
        let writes = ledger::materialize(event, &tables).unwrap();
        boom::db::run(&tables, &writes).unwrap();
    }
    tables.execute_batch("COMMIT").unwrap();
    (tables, started.elapsed().as_secs_f64())
}

/// The host's load, over 1, 5 and 15 minutes, as `uptime` says it.
fn load() -> String {
    let said = std::process::Command::new("uptime").output().unwrap();
    let said = String::from_utf8(said.stdout).unwrap();
    let (_, load) = said.split_once("load average").unwrap();
    load.trim_start_matches(['s', ':', ' ']).trim().to_owned()
}

/// The figures of the tables of `given`, a number of entries of a made-up
/// log or a copy of a store's `eventlog.db`: the time of their build, three
/// times, then their megabytes, whole and after each table of the book's
/// pages is dropped, so the last figure is the store without the five. The
/// time is that of the judge and SQLite in this build, without LiveStore's
/// own work for each statement
/// (a-speed-figure-measures-the-shipped-build-on-a-working-drive). No figure
/// holds a name or a word of the log.
fn figures(given: &str) -> Vec<String> {
    let events = match given.parse() {
        Ok(entries) => made_up::log(entries, &SoftKey { secret: [1; 32] }),
        Err(_) => events_of(Path::new(given)),
    };
    let scratch = tempfile::tempdir().unwrap();
    let before = load();
    let mut seconds = Vec::new();
    let mut last = None;
    for run in 0..RUNS {
        let file = scratch.path().join(format!("tables-{run}.db"));
        let (tables, took) = built(&events, &file);
        seconds.push(took);
        last = Some(tables);
    }
    seconds.sort_by(f64::total_cmp);
    let tables = last.unwrap();
    let mut said = vec![
        format!("{} events", events.len()),
        format!(
            "build: median {:.2} s, lowest {:.2} s, highest {:.2} s, of {RUNS}",
            seconds[RUNS / 2],
            seconds[0],
            seconds[RUNS - 1]
        ),
        format!("load: {before} before, {} after", load()),
    ];
    let megabytes = || {
        tables.execute_batch("VACUUM").unwrap();
        let read = |pragma: &str| -> f64 {
            tables
                .pragma_query_value(None, pragma, |row| row.get(0))
                .unwrap()
        };
        read("page_count") * read("page_size") / 1_000_000.0
    };
    said.push(format!("whole: {:.2} MB", megabytes()));
    for table in PAGES {
        tables
            .execute_batch(&format!("DROP TABLE {table}"))
            .unwrap();
        said.push(format!("without {table} too: {:.2} MB", megabytes()));
    }
    said
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args[1].as_str() {
        "made-up-log" => return made_up_log(args[2].parse().unwrap(), Path::new(&args[3])),
        "measure-book" => return println!("{}", figures(&args[2]).join("\n")),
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

    /// The measure gives the time, the load, the whole store's megabytes
    /// and a figure after each table of the book's pages is dropped.
    #[test]
    fn the_measure_drops_each_table() {
        let said = figures("60");
        assert_eq!(said.len(), 4 + PAGES.len(), "{said:?}");
        assert_eq!(said[0], "60 events");
        assert!(said[1].starts_with("build: median "), "{said:?}");
        assert!(said[2].starts_with("load: "), "{said:?}");
        assert!(said[3].starts_with("whole: "), "{said:?}");
        for (line, table) in said[4..].iter().zip(PAGES) {
            assert!(
                line.starts_with(&format!("without {table} too: ")),
                "{said:?}"
            );
            assert!(line.ends_with(" MB"), "{said:?}");
        }
    }
}
