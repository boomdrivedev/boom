//! The store's LiveStore schema, whose tables are the views: its tables
//! made by its materializers, each the judge's, opened in weir-resident's
//! kit and held to what the judge replays from the same entries.

use boom::entry::{Act, Entry, Event, Round};
use boom::ledger::{self, Logged};
use boom::store;
use serde_json::Value;
use weir_resident::kit::{self, Setup};

use super::support::{self, Numbers, Place};

/// A log of a case of the tests' support: each event that a store made
/// by commands holds, its name and its arguments.
fn case(place: &Place) -> Vec<(String, Value)> {
    place
        .opened()
        .events()
        .unwrap()
        .into_iter()
        .map(|event| (event.name, event.args))
        .collect()
}

/// The cases: the support's three entries; an accept, an amendment and a
/// reject; a narrative and a note on it; and an accept written by hand
/// with no signature, which counts for nothing.
fn cases() -> Vec<Vec<(String, Value)>> {
    let three = Place::new();
    three.three_entries();

    let decided = Place::new();
    let ada = decided.made();
    let first = decided.proposed("money-has-currency", "Every amount names its currency.");
    decided.accepted("money-has-currency", &first, &ada);
    let second = decided.amended(
        "money-has-currency",
        "Every amount names one currency.",
        &first,
    );
    decided.json(&[
        "reject",
        &format!("money-has-currency@{second}"),
        "--reason",
        "One currency is too few.",
        "--key",
        &ada,
    ]);

    let noted = Place::new();
    noted.made_by("chuck");
    let narrative = noted.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    );
    let target = format!("boom-end-to-end@{}", narrative["version"].as_str().unwrap());
    noted.noted(&target, 2, "Say what a claim is.");

    let by_hand = Place::new();
    by_hand.made();
    let version = by_hand.proposed("money-has-currency", "Every amount names its currency.");
    by_hand.append_by_hand(
        &support::accept_entry("ada", "money-has-currency", &version),
        None,
    );

    [three, decided, noted, by_hand].iter().map(case).collect()
}

/// The state that `state` holds, as words: its first owner, its persons,
/// its claims, its notes and its counted acts.
fn words(state: &boom::judge::State) -> String {
    format!(
        "{:?}\n{:?}\n{:?}\n{:?}\n{:?}",
        state.first_owner, state.persons, state.claims, state.notes, state.acts
    )
}

#[test]
fn each_table_is_what_the_judge_replays() {
    for events in cases() {
        held_to_the_judges_replay(in_a_store(events));
    }
}

/// What a store holds: the state that its tables hold, as words, the rows
/// of each of its tables, and its log.
pub(super) struct Held {
    state: String,
    rows: Vec<Vec<Value>>,
    logged: Vec<Logged>,
}

impl Held {
    /// What the tables that `db` reads hold, of the store whose log is
    /// `logged`.
    pub(super) fn of(db: &dyn boom::db::Db, logged: Vec<Logged>) -> Held {
        Held {
            state: words(&store::load_state(db).unwrap()),
            rows: ledger::table_names()
                .into_iter()
                .map(|table| ledger::rows_of(db, table).unwrap())
                .collect(),
            logged,
        }
    }
}

/// Brings `events` into a store of their own, and gives what it holds.
fn in_a_store(events: Vec<(String, Value)>) -> Held {
    kit::run(Setup::default(), |kit| async move {
        let store = kit
            .store_with(ledger::schema(), ledger::SPOKEN, ledger::fields())
            .await;
        let inputs = events
            .iter()
            .map(|(name, args)| ledger::raw(name, args.clone()).unwrap())
            .collect();
        store.commit(inputs).await.unwrap();
        let logged: Vec<Logged> = store
            .log()
            .unwrap()
            .rows(
                "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, \
                 sessionId FROM eventlog ORDER BY seqNumGlobal",
                &[],
            )
            .unwrap()
            .into_iter()
            .map(|row| {
                let row = boom::db::row_of_object(Value::Object(row));
                Logged {
                    number: row.get(0).unwrap(),
                    parent: row.get(1).unwrap(),
                    name: row.get(2).unwrap(),
                    args: serde_json::from_str(&row.get::<String>(3).unwrap()).unwrap(),
                    client: row.get(4).unwrap(),
                    session: row.get(5).unwrap(),
                }
            })
            .collect();
        let tables = boom::store::Leading::of(&store).unwrap();
        Held::of(&tables, logged)
    })
}

/// Holds what a store holds to the state that the judge's replay of the
/// same entries builds in memory, which reads no table, to its
/// judgments and its design book, and to the tables that the same
/// materializers make in memory.
pub(super) fn held_to_the_judges_replay(held: Held) {
    let Held {
        state: held,
        rows,
        logged,
    } = held;
    // The judge's replay of the same entries, reading each body the
    // events carry.
    let read: Vec<boom::entry::Event> = logged
        .iter()
        .map(|event| {
            boom::entry::Event::read(&event.name, &event.args, boom::checkers::own()).unwrap()
        })
        .collect();
    let bodies: std::collections::BTreeMap<String, Vec<u8>> = read
        .iter()
        .flat_map(|event| event.blobs.iter())
        .map(|blob| (blob.fingerprint.clone(), blob.bytes.clone()))
        .collect();
    // The tree's heads that the signed acts name, as the store's tree
    // gives them.
    let at = ledger::table_names()
        .iter()
        .position(|table| *table == "tree")
        .unwrap();
    let heads = rows[at]
        .iter()
        .map(|row| {
            (
                row[0].as_u64().unwrap(),
                row[2].as_str().unwrap().to_owned(),
            )
        })
        .chain([(0, boom::tree::EMPTY.to_owned())])
        .collect();
    let seeded = boom::judge::State {
        heads,
        ..boom::judge::State::default()
    };
    let (replayed, judgments) = boom::judge::replay_from(
        seeded,
        read.iter().zip(&logged).map(|(event, logged)| {
            (
                logged.number,
                event.signed.as_str(),
                event.signature.as_deref(),
            )
        }),
        |state, entry| {
            if let boom::entry::Act::Proposed { claim, .. } = &entry.act {
                if let Some(text) = claim
                    .body
                    .as_ref()
                    .and_then(|body| bodies.get(body))
                    .and_then(|bytes| String::from_utf8(bytes.clone()).ok())
                {
                    state
                        .paragraphs
                        .insert(claim.body.clone().unwrap(), boom::narrative::held(&text));
                }
            }
        },
    );
    assert_eq!(held, words(&replayed));
    // The design book is the one that the replayed state gives.
    let at = ledger::table_names()
        .iter()
        .position(|table| *table == "book")
        .unwrap();
    assert_eq!(rows[at], support::book_rows(&replayed));
    let judged: Vec<Value> = judgments
        .iter()
        .map(|(seq, judgment)| {
            Value::Array(vec![
                (*seq).into(),
                i64::from(judgment.counted).into(),
                judgment.reason.clone().into(),
            ])
        })
        .collect();
    let at = ledger::table_names()
        .iter()
        .position(|table| *table == "judgments")
        .unwrap();
    assert_eq!(rows[at], judged);
    // And each table is the one the same materializers make in memory.
    let again = ledger::replay(&logged).unwrap();
    for (table, held) in ledger::table_names().into_iter().zip(&rows) {
        assert_eq!(held, &ledger::rows_of(&again, table).unwrap(), "{table}");
    }
}

/// Folds `logged` onto tables in memory, and after each event holds the
/// batches, the context map, the levels, the book and the pages of the claims
/// that the event names, as the rows give them, to those that the judge
/// computes, and at the end every page.
fn held_to_the_judge_after_each_event(logged: &[Logged]) {
    let tables = ledger::in_memory().unwrap();
    for event in logged {
        let writes = ledger::materialize(event, &tables).unwrap();
        boom::db::run(&tables, &writes).unwrap();
        let at = format!("entry {}, {}", event.number, event.name);
        support::held_to_the_judges_batches(&tables, &at);
        support::held_to_the_map(&tables, &at);
        support::held_to_the_book(&tables, event);
    }
    support::held_to_every_page(&tables, "the log");
}

/// A version that the generator made: its claim, its version, and the
/// person who proposed it, or none for an agent.
struct Made {
    name: String,
    version: String,
    author: Option<usize>,
}

/// The newest version made of one of the claims whose names start with
/// `prefix`, which `numbers` picks.
fn newest_of<'a>(made: &'a [Made], prefix: &str, numbers: &mut Numbers) -> Option<&'a Made> {
    let names: std::collections::BTreeSet<&str> = made
        .iter()
        .filter(|made| made.name.starts_with(prefix))
        .map(|made| made.name.as_str())
        .collect();
    let name = *names.iter().nth(numbers.below(names.len().max(1)))?;
    made.iter().rfind(|made| made.name == name)
}

/// The notes on the claim `name` that no version answers, as `boom show`
/// gives them.
fn open_notes(place: &Place, name: &str) -> Vec<String> {
    place.show(name)["notes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|note| note["status"] == "open")
        .map(|note| note["note"].as_str().unwrap().to_owned())
        .collect()
}

/// The arguments of the proposal of a version of the narrative `name`,
/// written at `act`, that amends `base` where there is one, answers each
/// open note of the narrative and includes each of `included`.
fn narrative_args(
    place: &Place,
    name: &str,
    base: Option<&str>,
    included: &[String],
    act: usize,
) -> Vec<String> {
    let file = place.file(&format!("{name}-{act}.md"), support::NARRATIVE);
    let mut args: Vec<String> = ["propose", "narrative", name, "A narrative", "--body", &file]
        .map(str::to_owned)
        .to_vec();
    if let Some(base) = base {
        args.extend(["--amends".to_owned(), base.to_owned()]);
        for note in open_notes(place, name) {
            args.push("--answers".to_owned());
            args.push(format!("{note}=The generator answered it at {act}."));
        }
    }
    for included in included {
        args.extend(["--includes".to_owned(), included.clone()]);
    }
    args
}

/// The arguments of the proposal of a version of the outline of the
/// book, with the newest version made of each narrative, amending the
/// newest version made of the outline where there is one.
fn outline_args(made: &[Made]) -> Vec<String> {
    let mut newest: Vec<String> = Vec::new();
    for narrative in made
        .iter()
        .filter(|made| made.name.starts_with("narrative-"))
    {
        let held = format!("{}@", narrative.name);
        newest.retain(|kept| !kept.starts_with(&held));
        newest.push(format!("{}@{}", narrative.name, narrative.version));
    }
    let mut args: Vec<String> = [
        "propose",
        "outline",
        "the-design-book",
        "The design book",
        "--view",
        "book",
        "--provenance",
        "the-generator",
    ]
    .map(str::to_owned)
    .to_vec();
    for narrative in newest {
        args.extend(["--narrative".to_owned(), narrative]);
    }
    if let Some(base) = made.iter().rfind(|made| made.name == "the-design-book") {
        args.extend(["--amends".to_owned(), base.version.clone()]);
    }
    args
}

/// Relationships between three contexts, and what a person does with each:
/// the contexts, invariants that bind one of them, relationships, some
/// with a term and some with a source, and narratives that include any of
/// these, each proposed by an agent and some amended, and accepts and
/// rejects of any of them in any order. The first acts, the same in each
/// log, relate two accepted contexts with a source, a term and a
/// narrative, so each log holds a row of each table of the context map. A
/// proposal that a command refuses does not happen; an accept that a
/// command refuses is committed by hand, and counts for nothing.
fn relationships(place: &Place, numbers: &mut Numbers, persons: [(&str, &str); 2]) {
    const CONTEXTS: [&str; 3] = ["catalog", "checkout", "shipping"];
    let tried = |args: &[&str]| -> Option<String> {
        let mut all = args.to_vec();
        all.push("--json");
        let outcome = place.run(&all);
        match outcome.code {
            0 => {
                let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
                Some(answer["version"].as_str().unwrap_or_default().to_owned())
            }
            2 => None,
            _ => panic!("{args:?}: {outcome:?}"),
        }
    };
    let mut made: Vec<(String, String)> = Vec::new();
    for name in CONTEXTS {
        let glob = format!("shop:src/{name}/**");
        let statement = "It owns its part.";
        let args = ["propose", "context", name, statement, "--path", &glob];
        let version = tried(&[&args[..], &["--provenance", "the-generator"]].concat()).unwrap();
        made.push((name.to_owned(), version));
    }
    for name in ["price", "money"] {
        let args = ["propose", "term", name, "A word of the shop."];
        let bound = ["--repository", "shop", "--provenance", "the-generator"];
        let version = tried(&[&args[..], &bound].concat()).unwrap();
        made.push((name.to_owned(), version));
    }
    // The first eight acts, which nothing can refuse.
    let provenance = ["--provenance", "the-generator"];
    let first = |kind: &str, name: &str, extra: &[&str]| -> (String, String) {
        let head = ["propose", kind, name, "The generator wrote it first."];
        let version = tried(&[&head[..], extra, &provenance].concat()).unwrap();
        (name.to_owned(), version)
    };
    let accepts = |(name, version): &(String, String)| {
        let named = format!("{name}@{version}");
        tried(&["accept", &named, "--key", persons[0].1]).unwrap();
    };
    accepts(&made[0]);
    accepts(&made[1]);
    made.push(first(
        "invariant",
        "binds-first",
        &["--context", CONTEXTS[0]],
    ));
    made.push(first(
        "relationship",
        "relates-first",
        &[
            "--pattern",
            "conformist",
            "--upstream",
            CONTEXTS[0],
            "--downstream",
            CONTEXTS[1],
            "--source",
            "binds-first",
            "--term",
            "price=catalog",
        ],
    ));
    accepts(&made[made.len() - 2]);
    accepts(&made[made.len() - 1]);
    let body = place.file("story-first.md", support::NARRATIVE);
    made.push(first(
        "narrative",
        "story-first",
        &["--body", &body, "--includes", "relates-first"],
    ));
    accepts(&made[made.len() - 1]);
    for act in 8..30 {
        let proposes = numbers.below(8);
        // An invariant that binds a context, or a next version of one,
        // which can bind another.
        if proposes == 0 {
            let amended = newest_binding(&made, numbers);
            let (name, base) = amended.map_or_else(
                || (format!("binds-{act}"), None),
                |(name, base)| (name, Some(base)),
            );
            let statement = format!("A context holds what the generator wrote at {act}.");
            let context = CONTEXTS[numbers.below(3)];
            let mut args = vec!["propose", "invariant", &name, &statement];
            args.extend(["--context", context]);
            if let Some(base) = &base {
                args.extend(["--amends", base]);
            }
            args.extend(provenance);
            if let Some(version) = tried(&args) {
                made.push((name, version));
            }
            continue;
        }
        // A narrative that includes one or two of the claims made before.
        if proposes == 1 {
            let told: Vec<&(String, String)> = made
                .iter()
                .filter(|(name, _)| !name.starts_with("story-"))
                .collect();
            let included: std::collections::BTreeSet<String> = (0..2)
                .map(|_| told[numbers.below(told.len())])
                .map(|(name, version)| format!("{name}@{version}"))
                .collect();
            let included: Vec<String> = included.into_iter().collect();
            let name = format!("story-{act}");
            let mut args = narrative_args(place, &name, None, &included, act);
            args.extend(provenance.map(str::to_owned));
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            if let Some(version) = tried(&args) {
                made.push((name, version));
            }
            continue;
        }
        if proposes < 4 {
            let upstream = numbers.below(3);
            let downstream = (upstream + 1 + numbers.below(2)) % 3;
            let mut args = vec![
                "--pattern",
                "conformist",
                "--upstream",
                CONTEXTS[upstream],
                "--downstream",
                CONTEXTS[downstream],
                "--provenance",
                "the-generator",
            ];
            let term = format!(
                "{}={}",
                ["price", "money"][numbers.below(2)],
                CONTEXTS[upstream]
            );
            if numbers.below(3) > 0 {
                args.extend(["--term", &term]);
            }
            let source = made
                .iter()
                .rfind(|(name, _)| name.starts_with("binds-"))
                .map(|(name, version)| format!("{name}@{version}"));
            if let Some(source) = source.as_ref().filter(|_| numbers.below(2) == 0) {
                args.extend(["--source", source]);
            }
            let amended = if numbers.below(3) == 0 {
                made.iter()
                    .rfind(|(name, _)| name.starts_with("relates-"))
                    .cloned()
            } else {
                None
            };
            let (name, base) = match amended {
                Some((name, base)) => (name, Some(base)),
                None => (format!("relates-{act}"), None),
            };
            if let Some(base) = &base {
                args.extend(["--amends", base]);
            }
            let statement = format!("They relate as the generator wrote at {act}.");
            let head = ["propose", "relationship", &name, &statement];
            if let Some(version) = tried(&[&head[..], &args].concat()) {
                made.push((name, version));
            }
            continue;
        }
        let (name, version) = &made[numbers.below(made.len())];
        let named = format!("{name}@{version}");
        let (person, key) = persons[numbers.below(2)];
        if numbers.below(4) == 0 && name.starts_with("relates-") {
            tried(&["reject", &named, "--reason", "the generator", "--key", key]);
        } else if tried(&["accept", &named, "--key", key]).is_none() {
            place.append_by_hand(
                &support::accept_entry(person, name, version),
                Some(std::path::Path::new(key)),
            );
        }
    }
}

/// The newest version of an invariant that [`relationships`] made, by its
/// name and version, which `numbers` picks, or none in half of its picks.
fn newest_binding(made: &[(String, String)], numbers: &mut Numbers) -> Option<(String, String)> {
    let names: std::collections::BTreeSet<&str> = made
        .iter()
        .map(|(name, _)| name.as_str())
        .filter(|name| name.starts_with("binds-"))
        .collect();
    if numbers.below(2) == 0 {
        return None;
    }
    let name = *names.iter().nth(numbers.below(names.len().max(1)))?;
    made.iter().rfind(|(made, _)| made == name).cloned()
}

/// The log that the generator seeded with `seed` makes, in a store that
/// ada and bea hold: proposals of invariants by agents and by persons,
/// some of two repositories, each citing up to two versions made before,
/// one of them as its cause in some; amendments; accepts and rejects, by
/// the versions' authors and by others, some of the rejects a send back
/// or a drop; withdrawals by their authors; supersessions; narratives that include versions made before,
/// with notes, and new versions of them that answer the notes; contexts
/// of one repository and of two, invariants that bind them, and new
/// versions of them that change their repositories; relationships between
/// contexts, as [`relationships`] makes them; and versions of the outline of
/// the book, one of them the log's last entry. Of the acts before the
/// relationships, four of each ten are fixed, whatever the seed: a version of
/// a context, an invariant that binds one, an invariant of two repositories,
/// and its send back, its drop or its withdrawal. Each act runs as a command;
/// an accept that a command refuses is committed by hand, and counts for
/// nothing.
fn generated(seed: u64) -> Place {
    let place = Place::new();
    let ada = place.made();
    let bea = place.registered(&ada, "bea", 2);
    let persons = [("ada", ada.as_str()), ("bea", bea.as_str())];
    let mut numbers = Numbers(seed);
    let mut made: Vec<Made> = Vec::new();
    // The claims that a person accepted a version of, which may stand
    // still.
    let mut accepted: Vec<String> = Vec::new();
    // Each context, with its newest version and that version's
    // repositories.
    let mut contexts: Vec<(&str, String, &[&str])> = Vec::new();
    // A command whose refusal the generator takes as an act that does
    // not happen.
    let tried = |args: &[&str]| -> Option<Value> {
        let mut all = args.to_vec();
        all.push("--json");
        let outcome = place.run(&all);
        match outcome.code {
            0 => Some(serde_json::from_str(&outcome.stdout).unwrap()),
            2 => None,
            _ => panic!("{args:?}: {outcome:?}"),
        }
    };
    for act in 0..60 {
        // The act's place among its ten, and the number of the ten.
        let (turn, ten) = (act % 10, act / 10);
        let author = match turn {
            5 => None,
            _ => numbers.below(3).checked_sub(1),
        };
        let by: Vec<&str> = match author {
            Some(person) => vec!["--key", persons[person].1],
            None => vec!["--provenance", "the-generator"],
        };
        let cited: Vec<String> = (0..numbers.below(3))
            .filter(|_| !made.is_empty() && !matches!(turn, 4 | 5))
            .map(|_| {
                let at = numbers.below(made.len());
                format!("{}@{}", made[at].name, made[at].version)
            })
            .collect();
        let what = match turn {
            3 => 9,
            4 | 5 => 0,
            6 if ten % 3 == 0 => 5,
            6 => 4,
            _ => numbers.below(9),
        };
        match what {
            // A first version of an invariant, or a new version of one.
            0 | 1 => {
                let amended = if !matches!(turn, 4 | 5) && numbers.below(2) == 0 {
                    newest_of(&made, "claim-", &mut numbers)
                        .map(|made| (made.name.clone(), made.version.clone()))
                } else {
                    None
                };
                let (name, base) = amended.map_or_else(
                    || (format!("claim-{act}"), None),
                    |(name, base)| (name, Some(base)),
                );
                let statement = format!("A claim that the generator wrote at {act}.");
                let mut args = vec!["propose", "invariant", &name, &statement];
                match &base {
                    Some(base) => args.extend(["--amends", base]),
                    None if turn == 4 => {
                        args.extend(["--context", contexts[ten % contexts.len()].0]);
                    }
                    None if turn == 5 => {
                        args.extend(["--repository", "shop", "--repository", "billing"]);
                    }
                    None => match numbers.below(3) {
                        0 => args.extend(["--repository", "shop"]),
                        1 => args.extend(["--repository", "shop", "--repository", "billing"]),
                        _ => args.push("--system"),
                    },
                }
                let own = format!("{name}@");
                let mut others = cited.iter().filter(|cited| !cited.starts_with(&own));
                if numbers.below(2) == 0 {
                    if let Some(cause) = others.next() {
                        args.extend(["--cause", cause]);
                    }
                }
                for source in others {
                    args.extend(["--source", source]);
                }
                args.extend(&by);
                if let Some(answer) = tried(&args) {
                    made.push(Made {
                        name,
                        version: answer["version"].as_str().unwrap().to_owned(),
                        author,
                    });
                }
            }
            // An accept by one of the two, by hand where the command
            // refuses it.
            2 | 3 => {
                if made.is_empty() {
                    continue;
                }
                let target = &made[numbers.below(made.len())];
                let (person, key) = persons[numbers.below(2)];
                let named = format!("{}@{}", target.name, target.version);
                if tried(&["accept", &named, "--key", key]).is_some() {
                    accepted.push(target.name.clone());
                } else {
                    place.append_by_hand(
                        &support::accept_entry(person, &target.name, &target.version),
                        Some(std::path::Path::new(key)),
                    );
                }
            }
            // A reject by one of the two: with a reason alone, a send
            // back or a drop.
            4 => {
                if made.is_empty() {
                    continue;
                }
                let target = match turn {
                    6 => made.last().unwrap(),
                    _ => &made[numbers.below(made.len())],
                };
                let named = format!("{}@{}", target.name, target.version);
                let key = persons[numbers.below(2)].1;
                let mut args = vec!["reject", &named, "--reason", "the generator", "--key", key];
                let round = match turn {
                    6 => ten % 3,
                    _ => numbers.below(3),
                };
                match round {
                    0 => {}
                    1 => args.push("--send-back"),
                    _ => args.push("--drop"),
                }
                tried(&args);
            }
            // A withdrawal by its author.
            5 => {
                if made.is_empty() {
                    continue;
                }
                let target = match turn {
                    6 => made.last().unwrap(),
                    _ => &made[numbers.below(made.len())],
                };
                let named = format!("{}@{}", target.name, target.version);
                let mut args = vec!["withdraw", &named, "--reason", "the generator"];
                match target.author {
                    Some(person) => args.extend(["--person", persons[person].0]),
                    None => args.extend(["--provenance", "the-generator"]),
                }
                tried(&args);
            }
            // A version of a new claim that supersedes one to three of the
            // invariants that a person accepted, each where it stands still.
            6 => {
                let named: std::collections::BTreeSet<&String> = accepted
                    .iter()
                    .filter(|name| name.starts_with("claim-"))
                    .collect();
                let mut targets: Vec<String> = named
                    .into_iter()
                    .filter_map(|name| {
                        let shown = place.show(name);
                        Some(format!("{name}@{}", shown["accepted"].as_str()?))
                    })
                    .collect();
                let count = 1 + numbers.below(3);
                while targets.len() > count {
                    targets.remove(numbers.below(targets.len()));
                }
                // Where fewer stand, ada accepts an agent's new ones.
                for more in targets.len()..count {
                    let name = format!("claim-{act}-{more}");
                    let version = place.proposed(&name, "A claim to supersede.");
                    place.accepted(&name, &version, persons[0].1);
                    targets.push(format!("{name}@{version}"));
                    accepted.push(name.clone());
                    made.push(Made {
                        name,
                        version,
                        author: None,
                    });
                }
                let name = format!("supersedes-{act}");
                let targets: Vec<String> = targets
                    .into_iter()
                    .map(|target| format!("{target}=The generator's reason at {act}."))
                    .collect();
                let mut args = vec![
                    "propose",
                    "invariant",
                    &name,
                    "A claim that supersedes others.",
                    "--system",
                ];
                for target in &targets {
                    args.extend(["--supersedes", target]);
                }
                args.extend(&by);
                if let Some(answer) = tried(&args) {
                    let version = answer["version"].as_str().unwrap().to_owned();
                    // Two times of three, a person who is not its author
                    // accepts it at once, so each claim is still accepted.
                    if numbers.below(3) > 0 {
                        let person = author.map_or(0, |author| 1 - author);
                        tried(&[
                            "accept",
                            &format!("{name}@{version}"),
                            "--key",
                            persons[person].1,
                        ]);
                    }
                    made.push(Made {
                        name,
                        version,
                        author,
                    });
                }
            }
            // A narrative that includes versions made before, or a new
            // version of one that answers each of its open notes.
            7 => {
                let amended = if numbers.below(2) == 0 {
                    newest_of(&made, "narrative-", &mut numbers)
                        .map(|made| (made.name.clone(), made.version.clone()))
                } else {
                    None
                };
                let (name, base) = amended.map_or_else(
                    || (format!("narrative-{act}"), None),
                    |(name, base)| (name, Some(base)),
                );
                let included: Vec<String> = cited
                    .into_iter()
                    .filter(|cited| !cited.starts_with("narrative-"))
                    .collect();
                let mut args = narrative_args(&place, &name, base.as_deref(), &included, act);
                args.extend(by.iter().map(|&arg| arg.to_owned()));
                let args: Vec<&str> = args.iter().map(String::as_str).collect();
                if let Some(answer) = tried(&args) {
                    made.push(Made {
                        name,
                        version: answer["version"].as_str().unwrap().to_owned(),
                        author,
                    });
                }
            }
            // A first version of a context, of one repository and then of
            // two, or a new version of one with other repositories.
            9 => {
                let (name, base, repositories): (&str, Option<String>, &[&str]) = match ten {
                    0 => ("context-one", None, &["shop"]),
                    1 => ("context-two", None, &["billing", "shop"]),
                    _ => {
                        let (name, base, held) = &contexts[ten % contexts.len()];
                        let next: &[&str] = match held {
                            ["shop"] => &["shop", "till"],
                            ["till"] => &["billing", "shop"],
                            _ => &["till"],
                        };
                        (*name, Some(base.clone()), next)
                    }
                };
                let statement = format!("A context that the generator wrote at {act}.");
                let globs: Vec<String> = repositories
                    .iter()
                    .map(|repository| format!("{repository}:src/{name}/**"))
                    .collect();
                let mut args = vec!["propose", "context", name, &statement];
                for glob in &globs {
                    args.extend(["--path", glob]);
                }
                if let Some(base) = &base {
                    args.extend(["--amends", base]);
                }
                args.extend(&by);
                if let Some(answer) = tried(&args) {
                    let version = answer["version"].as_str().unwrap().to_owned();
                    contexts.retain(|(held, _, _)| *held != name);
                    contexts.push((name, version.clone(), repositories));
                    contexts.sort();
                    made.push(Made {
                        name: name.to_owned(),
                        version,
                        author,
                    });
                }
            }
            // A version of the outline of the book, or a note on a
            // version of a narrative.
            _ => {
                let narratives: Vec<&Made> = made
                    .iter()
                    .filter(|made| made.name.starts_with("narrative-"))
                    .collect();
                if narratives.len() >= 2 && numbers.below(3) == 0 {
                    let args = outline_args(&made);
                    let args: Vec<&str> = args.iter().map(String::as_str).collect();
                    if let Some(answer) = tried(&args) {
                        made.push(Made {
                            name: "the-design-book".to_owned(),
                            version: answer["version"].as_str().unwrap().to_owned(),
                            author: None,
                        });
                    }
                } else if !narratives.is_empty() {
                    let target = narratives[numbers.below(narratives.len())];
                    let named = format!("{}@{}", target.name, target.version);
                    let paragraph = (1 + numbers.below(3)).to_string();
                    let words = format!("A note that the generator wrote at {act}.");
                    let (person, _) = persons[numbers.below(2)];
                    tried(&[
                        "note",
                        &named,
                        "--paragraph",
                        &paragraph,
                        &words,
                        "--person",
                        person,
                    ]);
                }
            }
        }
    }
    relationships(&place, &mut numbers, persons);
    // Last, a new version of each narrative with open notes, which
    // answers them, and then a version of the outline: the book that the
    // tables end with is the one that the outline's proposal wrote, which
    // reads the narratives it holds short.
    let noted: std::collections::BTreeSet<String> = made
        .iter()
        .filter(|made| made.name.starts_with("narrative-"))
        .map(|made| made.name.clone())
        .filter(|name| !open_notes(&place, name).is_empty())
        .collect();
    for name in noted {
        let base = made.iter().rfind(|made| made.name == name).unwrap();
        let mut args = narrative_args(&place, &name, Some(&base.version), &[], 60);
        args.extend(["--provenance".to_owned(), "the-generator".to_owned()]);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let answer = place.json(&args);
        made.push(Made {
            name,
            version: answer["version"].as_str().unwrap().to_owned(),
            author: None,
        });
    }
    if made.iter().any(|made| made.name.starts_with("narrative-")) {
        let args = outline_args(&made);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        place.json(&args);
    }
    place
}

/// Whether an accept that counts in the log of `held` names a version that
/// supersedes two claims or more.
fn retired_several(held: &Held) -> bool {
    let at = ledger::table_names()
        .iter()
        .position(|table| *table == "judgments")
        .unwrap();
    let counted: std::collections::BTreeSet<u64> = held.rows[at]
        .iter()
        .filter(|row| row[1] == 1)
        .filter_map(|row| row[0].as_u64())
        .collect();
    let signed: Vec<(u64, Value)> = held
        .logged
        .iter()
        .map(|event| {
            let signed = event.args["signed"].as_str().unwrap();
            (event.number, serde_json::from_str(signed).unwrap())
        })
        .collect();
    let several: std::collections::BTreeSet<&str> = signed
        .iter()
        .map(|(_, signed)| &signed["claim"])
        .filter(|claim| {
            claim["supersedes"]
                .as_array()
                .is_some_and(|claims| claims.len() > 1)
        })
        .filter_map(|claim| claim["version"].as_str())
        .collect();
    signed.iter().any(|(number, signed)| {
        signed["act"] == "accepted"
            && counted.contains(number)
            && signed["version"]
                .as_str()
                .is_some_and(|version| several.contains(version))
    })
}

#[test]
fn a_generated_log_folds_to_what_the_judge_replays() {
    // Each log in the store that its commands wrote, whose tree's heads
    // its persons' acts name.
    let logs: Vec<Held> = [20_261_216, 7, 1_763_424_600]
        .into_iter()
        .map(|seed| {
            let place = generated(seed);
            let logged = place.opened().events().unwrap();
            Held::of(&place.sqlite(), logged)
        })
        .collect();
    // The logs hold each act that the generator makes.
    let acts: std::collections::BTreeSet<&str> = logs
        .iter()
        .flat_map(|held| &held.logged)
        .map(|event| event.name.as_str())
        .collect();
    for act in [
        "v1.Proposed",
        "v1.Accepted",
        "v1.Rejected",
        "v1.Withdrawn",
        "v1.Noted",
        "v8.Proposed",
    ] {
        assert!(acts.contains(act), "no {act} in {acts:?}");
    }
    assert!(
        logs.iter().any(retired_several),
        "no accept takes several claims out of force"
    );
    let entries: Vec<Entry> = logs
        .iter()
        .flat_map(|held| &held.logged)
        .map(|event| Entry::parse(&Event::signed_of(&event.args)).unwrap())
        .collect();
    let holds = |what: &str, is: &dyn Fn(&Act) -> bool| {
        assert!(entries.iter().any(|entry| is(&entry.act)), "no {what}");
    };
    holds("claim of two repositories", &|act| {
        matches!(act, Act::Proposed { attach, .. }
            if boom::judge::repositories(attach.as_ref()).len() == 2)
    });
    holds(
        "version that names a cause",
        &|act| matches!(act, Act::Proposed { claim, .. } if claim.cause.is_some()),
    );
    let context_of = |act: &Act| match act {
        Act::Proposed { claim, attach, .. } if claim.kind == boom::claim::Kind::Context => Some((
            claim.name.clone(),
            boom::judge::repositories(attach.as_ref()).to_vec(),
        )),
        _ => None,
    };
    for count in [1, 2] {
        holds(&format!("context of {count} repositories"), &|act| {
            context_of(act).is_some_and(|(_, repositories)| repositories.len() == count)
        });
    }
    holds("version that binds a context", &|act| {
        matches!(act, Act::Proposed { attach, .. }
            if !boom::judge::contexts(attach.as_ref()).is_empty())
    });
    let moved = logs.iter().any(|held| {
        let mut repositories = std::collections::BTreeMap::new();
        held.logged
            .iter()
            .filter_map(|event| {
                context_of(&Entry::parse(&Event::signed_of(&event.args)).unwrap().act)
            })
            .any(|(name, now)| {
                let before = repositories.insert(name, now.clone());
                before.is_some_and(|before| before != now)
            })
    });
    assert!(
        moved,
        "no next version of a context that changes its repositories"
    );
    holds("send back", &|act| {
        matches!(
            act,
            Act::Rejected {
                round: Some(Round::SendBack { .. }),
                ..
            }
        )
    });
    holds("drop", &|act| {
        matches!(
            act,
            Act::Rejected {
                round: Some(Round::Drop),
                ..
            }
        )
    });
    for table in ledger::table_names() {
        if !table.starts_with("map_") {
            continue;
        }
        assert!(
            logs.iter().any(|held| {
                let tables = ledger::replay(&held.logged).unwrap();
                !ledger::rows_of(&tables, table).unwrap().is_empty()
            }),
            "no row of {table}"
        );
    }
    for held in logs {
        held_to_the_judge_after_each_event(&held.logged);
        held_to_the_judges_replay(held);
    }
}

/// The process that materializes a skipped event says so once, with its
/// number and its name, and nothing of an event that the judge reads or
/// that stops the tables.
#[test]
fn a_skipped_event_is_said_once() {
    use boom::entry::Class;
    let event = Logged {
        number: 3,
        parent: 2,
        name: "v9.Seen".to_owned(),
        client: "a-client-of-this-test".to_owned(),
        session: "session".to_owned(),
        args: serde_json::json!({}),
    };
    assert_eq!(ledger::passed_over(Class::Read, &event), None);
    assert_eq!(ledger::passed_over(Class::Stop, &event), None);
    let words = ledger::passed_over(Class::Skip, &event).unwrap();
    assert!(words.contains("entry 3, v9.Seen"), "{words}");
    assert_eq!(ledger::passed_over(Class::Skip, &event), None);
}
