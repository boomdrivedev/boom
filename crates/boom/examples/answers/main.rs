//! Boom's answers, `answers/` at the root of the repository: one bare file
//! for each answer that another tool or the cloud's page reads, refusals
//! too, so that a tool's test reads what Boom prints and no copy of it.
//! `answers/README.md` says who reads each.
//!
//! sluice exec <branch> -- moon run boom:answers
//!
//! makes them all again. Each is what Boom's own code answers from the
//! events of an example ledger of `examples/`: a command of `boom`, run
//! through the library's call as the program runs it, [`COMMANDS`], or a
//! function of the judge's WebAssembly module, by the machine's build of the
//! same code, `crates/judge/answers.json`. This file's test holds each file
//! to what Boom answers and writes none; the judge's test holds the module
//! itself to the module's files, in bun
//! (booms-webassembly-judge-is-held-to-the-examples-by-bun).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use boom::cli::Env;
use boom::db::Sqlite;
use boom::ledger::Logged;
use boom::sign::{Key, Keys, Signer};
use boom::Failure;
use boom_judge::host::{self, Refusal};
use boom_judge::secret::{self, Found, Passes};
use serde::Deserialize;
use serde_json::Value;

/// A store that answers: its drive, the example whose events it holds and
/// the commands that run on it first.
struct Given {
    drive: &'static str,
    example: &'static str,
    first: &'static [&'static [&'static str]],
}

/// A store of the events of the example of its own name.
const fn example(name: &'static str) -> Given {
    Given {
        drive: name,
        example: name,
        first: &[],
    }
}

const STORES: [Given; 11] = [
    example("claims"),
    example("cloud-acts"),
    example("context-map"),
    example("correlation-ids"),
    example("intents"),
    example("keys"),
    example("rounds"),
    example("several-batches"),
    example("stopped"),
    // Two notes that one send names, one with selected words and on a
    // version of an elaboration.
    Given {
        drive: "notes-sent",
        example: "claims",
        first: &[
            &[
                "note",
                "money-is-an-integer@b82582a76329",
                "--paragraph",
                "0",
                "Say which currency.",
                "--selected",
                "number of cents",
                "--person",
                "ada",
            ],
            &[
                "note",
                "refunds-name-their-payment@4407faf2b781",
                "--paragraph",
                "0",
                "Say what a refund of two payments names.",
                "--person",
                "ada",
            ],
            &["send", "--person", "ada"],
        ],
    },
    // The commands that write have a store of their own.
    Given {
        drive: "written",
        example: "claims",
        first: &[],
    },
];

/// The drive that has no store, in a folder of stores with none, whose
/// refusals then name no other drive.
const NOT_BEGUN: &str = "not-begun";

/// Each answer of a command: its file without the ending that its exit and
/// its form give, the store that answers and the command.
const COMMANDS: &[(&str, &str, &[&str])] = &[
    (
        "intent-propose/proposed",
        "written",
        &[
            "intent",
            "propose",
            "--provenance",
            "run-3",
            "--json",
            "--",
            "gifts-arrive-wrapped",
            "Each gift arrives wrapped.",
        ],
    ),
    (
        "intent-propose/refused",
        "written",
        &[
            "intent",
            "propose",
            "--provenance",
            "run-3",
            "--json",
            "--",
            "Gifts",
            "Each gift arrives wrapped.",
        ],
    ),
    (
        "intent-show/canceled",
        "intents",
        &["intent", "show", "--json", "--", "gift-wrap-at-checkout"],
    ),
    (
        "intent-show/done-with-a-claim",
        "intents",
        &["intent", "show", "--json", "--", "orders-ship-in-a-day"],
    ),
    (
        "intent-show/in-progress",
        "intents",
        &[
            "intent",
            "show",
            "--json",
            "--",
            "card-checkout-in-under-a-minute",
        ],
    ),
    (
        "intent-show/in-progress-with-accepted-claims",
        "correlation-ids",
        &["intent", "show", "--json", "--", "refunds-in-a-day"],
    ),
    (
        "intent-show/proposed",
        "intents",
        &["intent", "show", "--json", "--", "returns-within-a-month"],
    ),
    (
        "intent-show/refused",
        "intents",
        &["intent", "show", "--json", "--", "no-such-intent"],
    ),
    (
        "intent-show/rejected",
        "intents",
        &[
            "intent",
            "show",
            "--json",
            "--",
            "wallet-checkout-in-under-a-minute",
        ],
    ),
    (
        "intent-show/split-with-a-body",
        "intents",
        &[
            "intent",
            "show",
            "--json",
            "--",
            "checkout-in-under-a-minute",
        ],
    ),
    ("intents/each-state", "intents", &["intents", "--json"]),
    ("intents/none", "claims", &["intents", "--json"]),
    ("intents/not-run", NOT_BEGUN, &["intents", "--json"]),
    ("intents/stopped", "stopped", &["intents", "--json"]),
    ("log/accepts", "keys", &["log", "--json"]),
    ("log/acts-on-intents", "intents", &["log", "--json"]),
    ("log/not-run", NOT_BEGUN, &["log", "--json"]),
    (
        "query/a-repository",
        "claims",
        &["query", "--repository", "shop", "--json"],
    ),
    (
        "query/a-repository-that-boom-does-not-register",
        "claims",
        &["query", "--repository", "attic", "--json"],
    ),
    (
        "query/not-run",
        NOT_BEGUN,
        &["query", "--repository", "shop", "--json"],
    ),
    ("query/refused", "claims", &["query", "--json"]),
    ("repo-show/none", "rounds", &["repo", "show", "--json"]),
    ("repo-show/not-run", NOT_BEGUN, &["repo", "show", "--json"]),
    ("repo-show/one", "claims", &["repo", "show", "--json"]),
    (
        "rules/a-repository",
        "context-map",
        &["rules", "--repository", "shop"],
    ),
    (
        "sends/none",
        "notes-sent",
        &["sends", "--after", "23", "--json"],
    ),
    (
        "sends/not-run",
        NOT_BEGUN,
        &["sends", "--after", "0", "--json"],
    ),
    (
        "sends/refused",
        "notes-sent",
        &["sends", "--after", "900", "--json"],
    ),
    (
        "sends/two-notes",
        "notes-sent",
        &["sends", "--after", "0", "--json"],
    ),
    (
        "show/a-claim",
        "claims",
        &["show", "--json", "--", "refunds-name-their-payment"],
    ),
    (
        "show/a-claim-that-a-waiting-version-supersedes",
        "claims",
        &["show", "--json", "--", "cents-fit-in-64-bits"],
    ),
    (
        "show/a-claim-with-a-newer-proposal",
        "claims",
        &["show", "--json", "--", "amounts-in-cents"],
    ),
    (
        "show/a-claim-with-no-accepted-version",
        "claims",
        &["show", "--json", "--", "prices-include-tax"],
    ),
    (
        "show/a-context",
        "claims",
        &["show", "--json", "--", "billing@6814419a3b8b"],
    ),
    (
        "show/a-narrative",
        "several-batches",
        &["show", "--json", "--", "change-records@e5b911368498"],
    ),
    (
        "show/a-persons-proposal",
        "cloud-acts",
        &[
            "show",
            "--json",
            "--",
            "currency-codes-are-upper-case@8c45a086ba2f",
        ],
    ),
    (
        "show/a-relationship",
        "context-map",
        &[
            "show",
            "--json",
            "--",
            "checkout-is-a-customer-of-catalog@30b5f68ea1e5",
        ],
    ),
    (
        "show/a-version-accepted-with-its-origins",
        "claims",
        &["show", "--json", "--", "money-is-an-integer@b82582a76329"],
    ),
    (
        "show/a-version-proposed-that-supersedes",
        "claims",
        &[
            "show",
            "--json",
            "--",
            "amounts-fit-in-128-bits@520fbe65609d",
        ],
    ),
    (
        "show/a-version-rejected",
        "claims",
        &["show", "--json", "--", "prices-include-tax@1cec7c4dba98"],
    ),
    (
        "show/a-version-superseded",
        "claims",
        &[
            "show",
            "--json",
            "--",
            "refunds-name-their-payment@c089d5301ed8",
        ],
    ),
    (
        "show/a-version-with-an-intent",
        "correlation-ids",
        &["show", "--json", "--", "refund-within-payment@fa871779f3bd"],
    ),
    (
        "show/a-version-withdrawn",
        "claims",
        &[
            "show",
            "--json",
            "--",
            "discounts-are-percentages@7c57e91555cb",
        ],
    ),
    (
        "show/not-run",
        NOT_BEGUN,
        &["show", "--json", "--", "money-is-an-integer"],
    ),
    (
        "show/refused",
        "claims",
        &["show", "--json", "--", "no-such-claim"],
    ),
    (
        "wait/accepted",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "boom-end-to-end@b34689a95f6c",
        ],
    ),
    (
        "wait/an-origin-that-no-version-names",
        "claims",
        &[
            "wait",
            "--origin",
            "elaboration:shop/study",
            "--timeout",
            "0s",
            "--json",
        ],
    ),
    (
        "wait/an-origin-waiting",
        "several-batches",
        &[
            "wait",
            "--origin",
            "elaboration:shop/money",
            "--timeout",
            "0s",
            "--json",
        ],
    ),
    (
        "wait/dropped",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "money-has-currency@c9eb54c4520d",
        ],
    ),
    (
        "wait/not-run",
        NOT_BEGUN,
        &[
            "wait",
            "--origin",
            "elaboration:shop/study",
            "--timeout",
            "0s",
            "--json",
        ],
    ),
    (
        "wait/sent-back-with-a-reason",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "amounts-are-floats@179cd6126557",
        ],
    ),
    (
        "wait/sent-back-with-notes",
        "rounds",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "boom-end-to-end@b93106b35811",
        ],
    ),
    (
        "wait/waiting",
        "claims",
        &[
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            "amounts-fit-in-128-bits@520fbe65609d",
        ],
    ),
    (
        "withdraw/refused",
        "written",
        &[
            "withdraw",
            "--reason=The place ended.",
            "--provenance=run-1",
            "--json",
            "--",
            "prices-include-tax@1cec7c4dba98",
        ],
    ),
    (
        "withdraw/withdrawn",
        "written",
        &[
            "withdraw",
            "--reason=The place ended.",
            "--provenance=run-1",
            "--json",
            "--",
            "amounts-fit-in-128-bits@520fbe65609d",
        ],
    ),
];

/// A call of the judge's module, as `crates/judge/answers.json` lists them
/// for this program and for the module's test in bun.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModuleCall {
    /// Its file in `answers/module/`: JSON text that the function gives, or,
    /// with the ending `.thrown.txt`, the words of the error that it throws.
    file: String,
    /// The example whose events the module's tables hold.
    example: String,
    /// The function.
    call: String,
    /// Its arguments, a value that is no text as its JSON text.
    #[serde(default)]
    with: Vec<Value>,
    /// Fields of its first argument, each in parts that are joined here, so
    /// that no file of the tree holds a secret's form. Each is made up.
    #[serde(default)]
    joined: BTreeMap<String, Vec<String>>,
    /// The number of the event that is its argument: the tables then hold
    /// each event before it.
    event: Option<u64>,
}

/// The error that a function of the module throws.
struct Thrown {
    /// Its words.
    words: String,
    /// What its `secret` is, as JSON text, where it refuses a secret.
    secret: Option<String>,
    /// The words of the call that hold that secret, which no answer repeats.
    held: Option<String>,
}

impl From<Failure> for Thrown {
    fn from(failure: Failure) -> Thrown {
        let (Failure::Refused(words) | Failure::NotRun(words)) = failure;
        Thrown {
            words,
            secret: None,
            held: None,
        }
    }
}

impl Thrown {
    /// The refusal of `asked`, the text of an act or a note.
    fn of(asked: &str, refusal: Refusal) -> Thrown {
        let place = match &refusal {
            Refusal::Secret { found, .. } => Some((host::secret_json(found), held(asked, found))),
            Refusal::Failure(_) => None,
        };
        let (secret, held) = place.unzip();
        Thrown {
            secret,
            held,
            ..Failure::from(refusal).into()
        }
    }
}

/// The words of `asked` in which `found` says that a secret stands.
fn held(asked: &str, found: &Found) -> String {
    let asked: Value = serde_json::from_str(asked).expect("the call is JSON");
    let field = asked.pointer(&found.field).and_then(Value::as_str);
    let letters: Vec<u16> = field.expect("the field's text").encode_utf16().collect();
    String::from_utf16(&letters[found.letters.clone()]).expect("whole letters")
}

/// No answer here is signed.
struct NoKey;

impl Keys for NoKey {
    fn signer(&self, _key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        Err(Failure::refused("no answer of answers/ is signed"))
    }
}

/// Each answer by its file in `answers/`.
type Answers = BTreeMap<String, Vec<u8>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The events of the example `name`, in the order of its log.
fn events_of(name: &str) -> Vec<Logged> {
    #[derive(Deserialize)]
    struct Example {
        events: Vec<Logged>,
    }
    let path = root().join(format!("examples/{name}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let example: Example =
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("the example {name}: {error}"));
    example.events
}

/// The environment of a command: folders with nothing in them and a clock
/// that stands.
fn env() -> Env {
    Env {
        xdg_data_home: Some("data".into()),
        xdg_config_home: Some("config".into()),
        xdg_state_home: Some("state".into()),
        home: Some("home".into()),
        cwd: Some(std::env::current_dir().expect("the scratch folder")),
        clock: boom::cli::Clock::Fixed(1_763_424_600),
        ..Env::default()
    }
}

/// What `boom <args>` answers from the store of the drive `drive`, in a
/// folder of the scratch folder that it names from there, so that an answer that names its
/// store names it alike on every computer.
fn ran(drive: &str, args: &[&str]) -> boom::cli::Outcome {
    let folder = if drive == NOT_BEGUN { "empty" } else { "boom" };
    let named = ["--store", folder, "--drive", drive];
    boom::cli::run_with_input(
        named.iter().chain(args).copied(),
        &NoKey,
        &env(),
        &mut std::io::empty(),
    )
}

/// Makes the store of `given`. Boom makes an empty log, the example's events
/// go into it as they are, each with its own client and session, which a
/// signed act's head covers, and Boom makes the tables from them.
fn hold(given: &Given) {
    let folder = Path::new("boom/stores").join(format!("boom_{}", given.drive));
    let location = boom::store::Location::new(Path::new("boom"), given.drive);
    drop(boom::store::Store::create_or_open(&location).expect("an empty store"));
    let log = rusqlite::Connection::open(folder.join("eventlog.db")).expect("its log");
    for event in events_of(given.example) {
        log.execute(
            "INSERT INTO eventlog (seqNumGlobal, seqNumClient, seqNumRebaseGeneration, \
             parentSeqNumGlobal, parentSeqNumClient, parentSeqNumRebaseGeneration, name, \
             argsJson, clientId, sessionId, schemaHash, syncMetadataJson) \
             VALUES (?1, 0, 0, ?2, 0, 0, ?3, ?4, ?5, ?6, 0, 'null')",
            rusqlite::params![
                event.number,
                event.parent,
                event.name,
                event.args.to_string(),
                event.client,
                event.session
            ],
        )
        .expect("the event is written");
    }
    drop(log);
    for entry in std::fs::read_dir(&folder).expect("the store's folder") {
        let entry = entry.expect("an entry");
        if entry.file_name().to_string_lossy().starts_with("state") {
            std::fs::remove_file(entry.path()).expect("the tables of the empty log");
        }
    }
    for args in given.first {
        let outcome = ran(given.drive, args);
        assert_eq!(outcome.code, 0, "{}: {args:?}: {outcome:?}", given.drive);
    }
}

/// The answers of the commands. It works in a scratch folder, which it makes
/// the process's own, and leaves the process where it was.
fn of_the_commands(answers: &mut Answers) {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let before = std::env::current_dir().expect("the working folder");
    std::env::set_current_dir(scratch.path()).expect("the scratch folder");
    for given in &STORES {
        hold(given);
    }
    for (file, drive, args) in COMMANDS {
        let outcome = ran(drive, args);
        let exit = match outcome.code {
            0 => String::new(),
            code => format!(".exit-{code}"),
        };
        let form = if args.contains(&"--json") {
            "json"
        } else {
            "txt"
        };
        let printed = outcome.bytes.unwrap_or(outcome.stdout.into_bytes());
        let twice = answers.insert(format!("{file}{exit}.{form}"), printed);
        assert!(twice.is_none(), "two calls make {file}");
    }
    std::env::set_current_dir(before).expect("the working folder");
}

/// The judge's tables in memory after `events`, as a host of the module
/// makes them.
fn tables_of(events: &[Logged]) -> Sqlite {
    let tables = Sqlite(rusqlite::Connection::open_in_memory().expect("SQLite in memory"));
    for table in boom::ledger::TABLES.iter() {
        for statement in table.ddl() {
            tables.execute_batch(&statement).expect("a table");
        }
    }
    for event in events {
        let writes = boom::ledger::materialize(event, &tables).expect("the event's statements");
        boom::db::run(&tables, &writes).expect("the event's rows");
    }
    tables
}

/// What the module's function of `call` gives, or the error that it throws.
fn called(call: &ModuleCall) -> Result<String, Thrown> {
    let events = events_of(&call.example);
    let before = |event: &&Logged| call.event.is_none_or(|number| event.number < number);
    let held: Vec<Logged> = events.iter().take_while(before).cloned().collect();
    let tables = tables_of(&held);
    let mut with = call.with.clone();
    for (field, parts) in &call.joined {
        with[0][field] = Value::String(parts.concat());
    }
    let mut with: Vec<String> = with
        .iter()
        .map(|value| match value {
            Value::String(text) => text.clone(),
            value => value.to_string(),
        })
        .collect();
    if call.event.is_some() {
        with.push(serde_json::to_string(&events[held.len()]).expect("an event"));
    }
    let with: Vec<&str> = with.iter().map(String::as_str).collect();
    let given = match (call.call.as_str(), &with[..]) {
        ("act", [asked]) => {
            return host::act(asked, &tables).map_err(|refusal| Thrown::of(asked, refusal))
        }
        ("book", [outline]) => host::book(outline, &tables),
        ("closed", []) => host::closed(&tables),
        ("levels", []) => host::levels(&tables),
        ("materialize", [event]) => host::materialize(event, &tables),
        ("narrative", [claim, version, address]) => {
            host::narrative(claim, version, address, &tables)
        }
        ("note", [asked]) => {
            return host::note(asked, &tables).map_err(|refusal| Thrown::of(asked, refusal))
        }
        ("rows", [table]) => host::rows(table, &tables),
        ("stopped", [event]) => {
            host::stopped(event).map(|stopped| stopped.expect("the event stops the tables"))
        }
        ("tables", []) => Ok(host::tables()),
        ("waiting", [accepter]) => host::waiting(accepter, &tables),
        (name, with) => panic!("{}: no call {name} of {} texts", call.file, with.len()),
    };
    given.map_err(Thrown::from)
}

/// The answers of the module, and the words of its calls that a refusal
/// found to be a secret.
fn of_the_module(answers: &mut Answers) -> Vec<String> {
    let text = std::fs::read_to_string(root().join("crates/judge/answers.json"))
        .expect("crates/judge/answers.json");
    let calls: Vec<ModuleCall> = serde_json::from_str(&text).expect("the module's calls");
    let mut secrets = Vec::new();
    let mut keep = |file: &str, text: String| {
        let twice = answers.insert(format!("module/{file}"), text.into_bytes());
        assert!(twice.is_none(), "two calls make module/{file}");
    };
    for call in &calls {
        let file = &call.file;
        match (called(call), file.strip_suffix(".thrown.txt")) {
            (Ok(given), None) => keep(file, given),
            (Err(thrown), Some(state)) => {
                keep(file, thrown.words);
                if let Some(secret) = thrown.secret {
                    keep(&format!("{state}.thrown.json"), secret);
                }
                secrets.extend(thrown.held);
            }
            // What it gives can hold the words that no refusal found.
            (Ok(_), Some(_)) => panic!("the ending of {file} says that its call throws: it gives"),
            (Err(thrown), None) => panic!("the call of {file} throws: {}", thrown.words),
        }
    }
    secrets
}

/// Each file of `answers` that repeats a part of one of `secrets`, or that
/// holds a private key's or a token's form, by its name alone
/// (no-tool-repeats-a-secret-or-a-private-name). A long run of mixed
/// characters alone is no fault: a signature is one.
fn repeating(answers: &Answers, secrets: &[String]) -> Vec<String> {
    let runs = Passes {
        runs: true,
        ..Passes::default()
    };
    let repeats = |text: &str| {
        secrets.iter().any(|secret| {
            let letters: Vec<char> = secret.chars().collect();
            letters
                .windows(8.min(letters.len()).max(1))
                .any(|part| text.contains(&part.iter().collect::<String>()))
        })
    };
    answers
        .iter()
        .filter(|(_, bytes)| {
            let text = String::from_utf8_lossy(bytes).into_owned();
            repeats(&text) || secret::first_in(&Value::String(text), runs).is_some()
        })
        .map(|(file, _)| format!("answers/{file}"))
        .collect()
}

/// Each answer as Boom gives it now. It stops before a file is written where
/// one of them repeats a secret.
fn answers() -> Answers {
    let mut answers = Answers::new();
    of_the_commands(&mut answers);
    let secrets = of_the_module(&mut answers);
    let repeating = repeating(&answers, &secrets);
    assert!(
        repeating.is_empty(),
        "an answer repeats a secret: {}",
        repeating.join(", ")
    );
    answers
}

/// The files of `folder`, each by its path in it, but its `README.md`.
fn kept(folder: &Path) -> Answers {
    let mut found = Answers::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        let entries =
            std::fs::read_dir(&next).unwrap_or_else(|error| panic!("{}: {error}", next.display()));
        for entry in entries {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let name = path
                .strip_prefix(folder)
                .expect("a file of the folder")
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            if name != "README.md" {
                found.insert(name, std::fs::read(&path).expect("a file"));
            }
        }
    }
    found
}

fn main() {
    let folder = root().join("answers");
    let given = answers();
    let held = kept(&folder);
    for file in held.keys().filter(|file| !given.contains_key(*file)) {
        std::fs::remove_file(folder.join(file)).expect("an old answer is removed");
        println!("removed answers/{file}");
    }
    for (file, bytes) in &given {
        if held.get(file) == Some(bytes) {
            continue;
        }
        let path = folder.join(file);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the answer's folder");
        std::fs::write(&path, bytes).expect("the answer is written");
        println!("wrote answers/{file}");
    }
    println!("answers/ holds {} answers", given.len());
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Each file in which `kept` and `given` differ, in words.
    fn differences(kept: &Answers, given: &Answers) -> Vec<String> {
        let files: BTreeSet<&String> = kept.keys().chain(given.keys()).collect();
        files
            .into_iter()
            .filter_map(|file| match (kept.get(file), given.get(file)) {
                (Some(kept), Some(given)) if kept == given => None,
                (Some(kept), Some(given)) => Some(format!(
                    "answers/{file} is not what Boom gives:\n  the file: {}\n  Boom:     {}",
                    String::from_utf8_lossy(kept).trim_end(),
                    String::from_utf8_lossy(given).trim_end(),
                )),
                (None, _) => Some(format!("answers/{file} is missing: Boom gives it")),
                (_, None) => Some(format!("answers/{file} is no answer that Boom gives")),
            })
            .collect()
    }

    /// Each file of `answers/` holds what Boom answers now, byte for byte,
    /// and the folder holds no other file and lacks none.
    #[test]
    fn each_file_is_what_boom_answers() {
        let differ = differences(&kept(&root().join("answers")), &answers());
        assert!(
            differ.is_empty(),
            "{}\n\nanswers/README.md says which tool reads each. `sluice exec <branch> -- moon run boom:answers` makes them again; the commit then names the readers.",
            differ.join("\n")
        );
    }

    /// A file that differs, one that lacks and one that no call makes are
    /// each named.
    #[test]
    fn a_file_that_differs_is_named() {
        let of = |files: &[(&str, &str)]| -> Answers {
            files
                .iter()
                .map(|(file, text)| ((*file).to_owned(), text.as_bytes().to_vec()))
                .collect()
        };
        let kept = of(&[("a.json", "1"), ("b.json", "1"), ("d.json", "1")]);
        let given = of(&[("a.json", "1"), ("b.json", "2"), ("c.json", "1")]);
        let said = differences(&kept, &given);
        assert_eq!(said.len(), 3, "{said:?}");
        assert!(said[0].starts_with("answers/b.json is not what Boom gives"));
        assert!(said[1].starts_with("answers/c.json is missing"));
        assert!(said[2].starts_with("answers/d.json is no answer"));
    }

    /// No kept answer holds a part of the words that a refusal found to be a
    /// secret, and one that did would be named by its file alone, before any
    /// file is written.
    #[test]
    fn no_answer_repeats_a_secret() {
        let secrets = of_the_module(&mut Answers::new());
        assert_eq!(secrets.len(), 2, "one act and one note hold a secret");
        let kept = kept(&root().join("answers"));
        assert_eq!(repeating(&kept, &secrets), Vec::<String>::new());
        for secret in &secrets {
            let part = &secret[secret.len() / 2..][..8];
            for told in [secret.as_str(), part] {
                let given = Answers::from([
                    (
                        "act/a.thrown.txt".to_owned(),
                        b"the act is refused".to_vec(),
                    ),
                    (
                        "act/b.thrown.txt".to_owned(),
                        format!("not {told}").into_bytes(),
                    ),
                ]);
                assert_eq!(repeating(&given, &secrets), ["answers/act/b.thrown.txt"]);
            }
        }
        // A token that no call was refused for is found by its form.
        let token = secrets.iter().find(|held| held.starts_with("ghp_"));
        let given = Answers::from([("a.json".to_owned(), token.unwrap().clone().into_bytes())]);
        assert_eq!(repeating(&given, &[]), ["answers/a.json"]);
    }

    /// Each answer to `--json` of a command names its form and its version,
    /// so a reader can refuse a form that it does not know.
    #[test]
    fn each_answer_of_a_command_names_its_form() {
        for (file, bytes) in kept(&root().join("answers")) {
            if file.starts_with("module/") || !file.ends_with(".json") {
                continue;
            }
            let answer: Value = serde_json::from_slice(&bytes).expect("JSON");
            let format = answer["format"].as_str().unwrap_or_default();
            let (_, major) = format.split_once('/').unwrap_or_default();
            assert!(major.parse::<u32>().is_ok(), "answers/{file}: {format:?}");
        }
    }
}
