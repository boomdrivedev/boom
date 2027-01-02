//! `boom rules`: the text that an agent starts with, each accepted rule
//! of a repository on one line, whole; its order; the entry that it
//! names, which moves only with its claims; and its JSON.

use super::hooks_store::{
    many_rules, sluice, unreadable, version, HOST, HOST_GLOB, ONE_READ, ONE_READ_WORDS, QUEUE,
    QUEUE_WORDS,
};
use super::{examples, support};

use std::path::Path;

use boom::claim::Kind;
use boom::rules::{self, Asked};
use serde_json::{json, Value};
use support::{path_arg, Place};

const FLUME: &str = "https://github.com/boomdrivedev/flume";
const HOST_WORDS: &str = "The host process of sluice.";

/// Proposes `args` as an agent, giving the version.
fn proposed(place: &Place, args: &[&str]) -> String {
    let mut all = vec!["propose"];
    all.extend(args);
    all.extend(["--provenance", "run-1"]);
    version(&place.json(&all))
}

/// Proposes `args`, `<kind> <name> …`, and accepts the version with
/// `key`, giving the version and the entry of the accept.
fn accepted(place: &Place, key: &str, args: &[&str]) -> (String, u64) {
    let version = proposed(place, args);
    let answer = place.accepted(args[1], &version, key);
    (version, answer["entry"].as_u64().unwrap())
}

/// Accepts the invariant `successor` of `flume`, and proposes a version of
/// it that supersedes the accepted claim `name`, giving that version.
fn superseded_by_flumes(place: &Place, key: &str, name: &str, successor: &str) -> String {
    let words = "Flume lands one branch at a time.";
    accepted(
        place,
        key,
        &["invariant", successor, words, "--repository", "flume"],
    );
    let answer = place.json(&[
        "supersede",
        name,
        successor,
        "--reason",
        "flume has it now",
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["repositories"], json!(["flume"]), "{answer}");
    version(&answer)
}

/// What the store gives as the newest entry that changed the text of
/// `sluice`.
fn changed_in(place: &Place) -> u64 {
    let mut store = boom::store::Store::open(&place.location()).unwrap();
    store
        .read(|db| {
            let contexts = boom::store::contexts_in(db, "sluice")?;
            let kinds = [
                Kind::Invariant,
                Kind::Term,
                Kind::Decision,
                Kind::Assumption,
                Kind::Context,
            ];
            boom::store::rules_changed_in(db, "sluice", &contexts, &kinds)
        })
        .unwrap()
}

// The newest entry that changed the text

#[test]
fn the_newest_entry_that_changed_the_text() {
    let place = Place::new();
    let ada = place.made();
    assert_eq!(changed_in(&place), 0, "nothing accepted");

    let sluice = ["--repository", "sluice"];
    let flume = ["--repository", "flume"];
    let rule = |name: &'static str, words: &'static str, extra: &[&'static str]| {
        let mut args = vec!["invariant", name, words];
        args.extend(extra);
        args
    };

    // An accept.
    let (queue, entry) = accepted(&place, &ada, &rule(QUEUE, QUEUE_WORDS, &sluice));
    assert_eq!(changed_in(&place), entry, "an accept");

    // A draft, a draft that a newer draft superseded, a rejected version
    // and a rule of another repository change nothing.
    let draft = proposed(&place, &rule("a-draft", "A draft holds.", &sluice));
    let newer = place.amended("a-draft", "A newer draft holds.", &draft);
    assert_eq!(changed_in(&place), entry, "a draft");
    let rejected = place.run(&[
        "reject",
        &format!("a-draft@{newer}"),
        "--reason",
        "no",
        "--key",
        &ada,
    ]);
    assert_eq!(rejected.code, 0, "{rejected:?}");
    assert_eq!(changed_in(&place), entry, "a rejected version");
    accepted(&place, &ada, &rule("of-flume", "Flume has it.", &flume));
    assert_eq!(changed_in(&place), entry, "a rule of flume");

    // An amendment.
    let amended = place.amended(QUEUE, "The queue lands one at a time.", &queue);
    let entry = place.accepted(QUEUE, &amended, &ada)["entry"]
        .as_u64()
        .unwrap();
    assert_eq!(changed_in(&place), entry, "an amendment");

    // An amendment that moves a claim to another repository, and then a
    // version of the claim there.
    let (moves, _) = accepted(&place, &ada, &rule("it-moves", "It moves.", &sluice));
    let mut args = rule("it-moves", "It moved.", &flume);
    args.extend(["--amends", &moves]);
    let (moved, entry) = accepted(&place, &ada, &args);
    assert_eq!(changed_in(&place), entry, "a claim that moved away");
    let again = place.amended("it-moves", "It moved for good.", &moved);
    place.accepted("it-moves", &again, &ada);
    assert_eq!(changed_in(&place), entry, "a claim of flume now");

    // A claim that a version of another repository's claim supersedes.
    accepted(&place, &ada, &rule("it-retires", "It retires.", &sluice));
    let successor = superseded_by_flumes(&place, &ada, "it-retires", "its-successor");
    let waits = changed_in(&place);
    let entry = place.accepted("its-successor", &successor, &ada)["entry"]
        .as_u64()
        .unwrap();
    assert!(waits < entry);
    assert_eq!(changed_in(&place), entry, "a claim superseded");
}

/// A context whose new globs leave the repository takes its invariants
/// with it.
#[test]
fn the_newest_entry_that_changed_the_text_with_a_context() {
    let place = Place::new();
    let ada = place.made();
    let (host, entry) = accepted(
        &place,
        &ada,
        &["context", HOST, HOST_WORDS, "--path", HOST_GLOB],
    );
    assert_eq!(changed_in(&place), entry, "a context that comes");
    let one = [
        "invariant",
        "one-read",
        "One read at a time.",
        "--context",
        HOST,
    ];
    let (read, entry) = accepted(&place, &ada, &one);
    assert_eq!(changed_in(&place), entry, "an invariant of the context");
    let (_, entry) = accepted(
        &place,
        &ada,
        &[
            "context",
            HOST,
            HOST_WORDS,
            "--path",
            "flume:src/host/**",
            "--amends",
            &host,
        ],
    );
    assert_eq!(changed_in(&place), entry, "a context that leaves");
    let again = place.amended("one-read", "One read at one time.", &read);
    place.accepted("one-read", &again, &ada);
    assert_eq!(changed_in(&place), entry, "an invariant of flume's context");
}

/// A term of the whole system that the repository's own term replaces is
/// not in the text.
#[test]
fn the_newest_entry_that_changed_the_text_with_a_term() {
    let place = Place::new();
    let ada = place.made();
    let (system, entry) = accepted(
        &place,
        &ada,
        &["term", "link", "A name of an entry.", "--system"],
    );
    assert_eq!(changed_in(&place), entry, "the whole system's term");
    let (_, entry) = accepted(
        &place,
        &ada,
        &["term", "link", "A wire.", "--repository", "sluice"],
    );
    assert_eq!(changed_in(&place), entry, "the repository's own term");
    accepted(
        &place,
        &ada,
        &[
            "term",
            "link",
            "The name of one entry.",
            "--system",
            "--amends",
            &system,
        ],
    );
    assert_eq!(changed_in(&place), entry, "a term that it stands over");
}

// boom rules prints the rules of a repository

const MONEY: &str = "Every amount names its currency.";
const FLUME_RULE: &str = "A place has one branch.";

/// The text of `boom rules` with `args` in `folder`: exit 0, with nothing
/// on standard error.
fn text(place: &Place, folder: &Path, args: &[&str]) -> String {
    let mut all = vec!["rules"];
    all.extend(args);
    let outcome = place.run_in(folder, &all);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stderr, "", "{outcome:?}");
    outcome.stdout
}

/// The store of [`sluice`], with a rule of the whole system that has a
/// body, and one of `flume`, which it registers.
fn two_repositories(place: &Place) -> (String, std::path::PathBuf) {
    let (ada, folder) = sluice(place);
    place.repo_added(&ada, "flume", FLUME);
    let body = place.file(
        "money.md",
        "Breaks the rule:\n- an amount that is a number alone\n",
    );
    accepted(
        place,
        &ada,
        &[
            "invariant",
            "money-has-currency",
            MONEY,
            "--system",
            "--body",
            &body,
        ],
    );
    accepted(
        place,
        &ada,
        &[
            "invariant",
            "a-place-has-one-branch",
            FLUME_RULE,
            "--repository",
            "flume",
        ],
    );
    (ada, folder)
}

#[test]
fn the_rules_of_a_repository() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    let before = place.rows();
    let text = text(&place, &folder, &[]);
    let lines: Vec<&str> = text.lines().collect();
    for rule in [
        format!("money-has-currency: {MONEY}"),
        format!("{QUEUE}: {QUEUE_WORDS}"),
        "run-log: The log of a run.".to_owned(),
    ] {
        assert!(lines.contains(&rule.as_str()), "{rule}: {text}");
    }
    assert!(!text.contains("a number alone"), "{text}");
    assert!(!text.contains('@'), "no version: {text}");
    assert!(!text.contains(FLUME_RULE), "{text}");
    assert_eq!(place.rows(), before, "it appends nothing");
}

#[test]
fn another_repository_named() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    let text = text(&place, &folder, &["--repository", "flume"]);
    assert!(text.contains(FLUME_RULE), "{text}");
    assert!(!text.contains(QUEUE) && !text.contains("run-log"), "{text}");
}

#[test]
fn a_version_that_waits() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let base = place.show(QUEUE)["accepted"].as_str().unwrap().to_owned();
    place.amended(QUEUE, "The queue lands two at a time.", &base);
    proposed(
        &place,
        &[
            "invariant",
            "it-waits",
            "It waits on ada.",
            "--repository",
            "sluice",
        ],
    );
    let text = text(&place, &folder, &[]);
    assert!(text.contains(QUEUE_WORDS), "{text}");
    assert!(
        !text.contains("two at a time") && !text.contains("it-waits"),
        "{text}"
    );
}

#[test]
fn a_narrative_and_an_outline() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let narrative = version(&place.narrative(
        "sluice-end-to-end",
        "Sluice, end to end",
        support::NARRATIVE,
        &["--repository", "sluice"],
    ));
    place.accepted("sluice-end-to-end", &narrative, &ada);
    accepted(
        &place,
        &ada,
        &[
            "outline",
            "the-design-book",
            "The design book",
            "--view",
            "book",
            "--narrative",
            "sluice-end-to-end",
        ],
    );
    let text = text(&place, &folder, &[]);
    for absent in ["sluice-end-to-end", "the-design-book"] {
        assert!(!text.contains(absent), "{absent}: {text}");
    }
}

#[test]
fn delivery_off() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let on = text(&place, &folder, &[]);
    let off = place.run(&["repo", "set", "sluice", "--session", "off", "--key", &ada]);
    assert_eq!(off.code, 0, "{off:?}");
    assert_eq!(text(&place, &folder, &[]), on);
}

#[test]
fn more_rules_than_a_harness_shows() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let rules = many_rules(&place, &ada, 200);
    let text = text(&place, &folder, &[]);
    let lines: std::collections::BTreeSet<&str> = text.lines().collect();
    for rule in &rules {
        assert!(lines.contains(rule.as_str()), "{rule}");
    }
    assert!(
        text.contains("The rules of sluice, 202, beside the 0 of"),
        "{text}"
    );
}

// Its first lines

#[test]
fn the_first_lines() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    for repository in ["sluice", "flume"] {
        let text = text(&place, &folder, &["--repository", repository]);
        assert!(
            text.starts_with(
                "These are the accepted rules that bind work in this repository. You hold them all from here on.
A line is a rule's name and what it says. Before you rely on a rule or cite it, read it whole with `boom show <name>`: it gives the version, what breaks the rule and what does not.
A rule that you break or leave out is named, with why.

"
            ),
            "{text}"
        );
    }
}

// Its order

#[test]
fn the_whole_order() {
    let place = Place::new();
    let (ada, folder) = two_repositories(&place);
    let (_, entry) = accepted(
        &place,
        &ada,
        &[
            "assumption",
            "one-host-runs-one-queue",
            "One host runs one queue.",
            "--repository",
            "sluice",
        ],
    );
    let text = text(&place, &folder, &[]);
    let (_, parts) = text.split_once("\n\n").unwrap();
    assert_eq!(
        parts,
        format!(
            "The rules of the whole system:
money-has-currency: {MONEY}

The rules of sluice, 2, beside the 1 of the whole system above and the 1 of its contexts below, at entry {entry} of the log:
{QUEUE}: {QUEUE_WORDS}
run-log: The log of a run.

The rules of the context sluice-host:
{ONE_READ}: {ONE_READ_WORDS}

The decisions, by name:
one-worker-limit-per-tool
sluices-runs-end-with-its-host-process

The assumptions, by name:
one-host-runs-one-queue
"
        )
    );
}

#[test]
fn nothing_of_the_repository_before_the_rules_of_the_whole_system() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    let before = |repository: &str| {
        let text = text(&place, &folder, &["--repository", repository]);
        let at = text
            .find(&format!("The rules of {repository},"))
            .unwrap_or_else(|| panic!("{text}"));
        text[..at].to_owned()
    };
    assert!(before("sluice").contains(MONEY));
    assert_eq!(before("sluice"), before("flume"));
}

#[test]
fn a_term_of_the_repository_in_place_of_the_whole_systems() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    accepted(
        &place,
        &ada,
        &["term", "link", "A name of an entry.", "--system"],
    );
    accepted(
        &place,
        &ada,
        &["term", "link", "A wire.", "--repository", "sluice"],
    );
    let text = text(&place, &folder, &[]);
    let (system, own) = text.split_once("The rules of sluice, 3,").unwrap();
    assert!(!system.contains("link:"), "{text}");
    assert_eq!(own.matches("link:").count(), 1, "{text}");
    assert!(own.contains("link: A wire.\n"), "{text}");
}

#[test]
fn an_invariant_of_the_repository_and_a_context() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    accepted(
        &place,
        &ada,
        &[
            "invariant",
            "it-binds-both",
            "It binds both.",
            "--repository",
            "sluice",
            "--context",
            HOST,
        ],
    );
    let text = text(&place, &folder, &[]);
    assert_eq!(text.matches("it-binds-both").count(), 1, "{text}");
    let context = text.find("The rules of the context").unwrap();
    assert!(text.find("it-binds-both").unwrap() < context, "{text}");
}

#[test]
fn a_context_with_no_invariant() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    accepted(
        &place,
        &ada,
        &[
            "context",
            "sluice-site",
            "The site of sluice.",
            "--path",
            "sluice:site/**",
        ],
    );
    let text = text(&place, &folder, &[]);
    assert!(
        text.contains("\n\nThe context sluice-site has no rule of its own.\n\n"),
        "{text}"
    );
}

#[test]
fn no_decision_and_no_assumption() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    let text = text(&place, &folder, &["--repository", "flume"]);
    assert!(
        !text.contains("decisions") && !text.contains("assumptions"),
        "{text}"
    );
    assert!(text.ends_with(&format!("{FLUME_RULE}\n")), "{text}");
}

#[test]
fn no_rule_of_a_context() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    let text = text(&place, &folder, &["--repository", "flume"]);
    assert!(
        text.contains("\nThe rules of flume, 1, beside the 1 of the whole system above, at entry "),
        "{text}"
    );
}

#[test]
fn a_level_with_no_rule() {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "flume", FLUME);
    let folder = place.empty_folder("anywhere");
    let text = text(&place, &folder, &["--repository", "flume"]);
    let (_, parts) = text.split_once("\n\n").unwrap();
    assert_eq!(
        parts,
        "The rules of the whole system: none.\n\nThe rules of flume, 0, beside the 0 of the whole system above, at entry 0 of the log.\n"
    );
}

// Its bytes change only with its claims

#[test]
fn entries_that_change_nothing_of_the_text() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let queue = place.show(QUEUE)["accepted"].as_str().unwrap().to_owned();
    let before = text(&place, &folder, &[]);
    proposed(
        &place,
        &[
            "invariant",
            "it-waits",
            "It waits on ada.",
            "--repository",
            "sluice",
        ],
    );
    place.noted(&format!("{QUEUE}@{queue}"), 0, "Say which queue.");
    accepted(
        &place,
        &ada,
        &[
            "invariant",
            "a-place-has-one-branch",
            FLUME_RULE,
            "--repository",
            "flume",
        ],
    );
    assert_eq!(text(&place, &folder, &[]), before);
}

#[test]
fn a_rule_amended() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let base = place.show(QUEUE)["accepted"].as_str().unwrap().to_owned();
    let words = "The queue lands each branch alone.";
    let amended = place.amended(QUEUE, words, &base);
    let entry = place.accepted(QUEUE, &amended, &ada)["entry"].clone();
    let text = text(&place, &folder, &[]);
    assert!(text.contains(&format!("{QUEUE}: {words}\n")), "{text}");
    assert!(
        text.contains(&format!("sluice, 2, beside the 0 of the whole system above and the 1 of its contexts below, at entry {entry} of the log:")),
        "{text}"
    );
}

#[test]
fn a_rule_taken_out_of_force() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let successor = superseded_by_flumes(&place, &ada, QUEUE, "flume-lands-one-at-a-time");
    let entry = place.accepted("flume-lands-one-at-a-time", &successor, &ada)["entry"].clone();
    let text = text(&place, &folder, &[]);
    assert!(!text.contains("lands-one-at-a-time"), "{text}");
    assert!(
        text.contains(&format!("sluice, 1, beside the 0 of the whole system above and the 1 of its contexts below, at entry {entry} of the log:")),
        "{text}"
    );
}

#[test]
fn a_rule_that_moves_to_another_repository() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let base = place.show(QUEUE)["accepted"].as_str().unwrap().to_owned();
    let (_, entry) = accepted(
        &place,
        &ada,
        &[
            "invariant",
            QUEUE,
            QUEUE_WORDS,
            "--amends",
            &base,
            "--repository",
            "flume",
        ],
    );
    let text = text(&place, &folder, &[]);
    assert!(!text.contains(QUEUE), "{text}");
    assert!(
        text.contains(&format!("sluice, 1, beside the 0 of the whole system above and the 1 of its contexts below, at entry {entry} of the log:")),
        "{text}"
    );
}

#[test]
fn the_tables_built_again() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    let rows = place.rows();
    let before = text(&place, &folder, &[]);
    place.tables_deleted();
    assert_eq!(text(&place, &folder, &[]), before);
    assert_eq!(place.rows(), rows);
}

// The whole text or none

#[test]
fn no_repository() {
    let place = Place::new();
    sluice(&place);
    let shop = place.repository("shop", Some(support::SHOP_REMOTE));
    let outcome = place.run_in(&shop, &["rules"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert_eq!(outcome.stdout, "");
    for words in ["--repository", "boom repo add"] {
        assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
    }
    let outcome = place.run_launched(&shop, "nowhere", &["rules"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert_eq!(outcome.stdout, "");
    assert!(outcome.stderr.contains("nowhere"), "{outcome:?}");
}

#[test]
fn a_store_that_cannot_be_read() {
    let place = Place::new();
    let (_, folder) = sluice(&place);
    unreadable(&place);
    let outcome = place.run_in(&folder, &["rules"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert_eq!(outcome.stdout, "");
    assert!(
        outcome.stderr.contains(&path_arg(&place.store_folder())),
        "{outcome:?}"
    );
}

// As JSON

/// The JSON gives what the text gives: the text written from it is the
/// text.
#[test]
fn answered_as_json() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    let answer = place.json(&["rules", "--repository", "sluice"]);
    assert_eq!(answer["format"], "boom-rules/1");
    assert_eq!(answer["repository"], "sluice");
    assert_eq!(
        answer["rules"][0],
        json!({"name": QUEUE, "kind": "invariant", "statement": QUEUE_WORDS})
    );
    assert_eq!(
        answer["contexts"],
        json!([{
            "name": HOST,
            "rules": [{"name": ONE_READ, "kind": "invariant", "statement": ONE_READ_WORDS}],
        }])
    );
    let rules = |given: &Value| -> String {
        given
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| {
                format!(
                    "{}: {}\n",
                    rule["name"].as_str().unwrap(),
                    rule["statement"].as_str().unwrap()
                )
            })
            .collect()
    };
    let decisions: Vec<&str> = answer["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    assert_eq!(answer["assumptions"], json!([]));
    let text = text(&place, &folder, &[]);
    let (_, parts) = text.split_once("\n\n").unwrap();
    assert_eq!(
        parts,
        format!(
            "The rules of the whole system:\n{}\nThe rules of sluice, 2, beside the 1 of the whole system above and the 1 of its contexts below, at entry {} of the log:\n{}\nThe rules of the context {HOST}:\n{}\nThe decisions, by name:\n{}\n",
            rules(&answer["system"]),
            answer["entry"],
            rules(&answer["rules"]),
            rules(&answer["contexts"][0]["rules"]),
            decisions.join("\n"),
        )
    );
}

// What an entry asks for

/// `boom rules` in `folder` with `input` on its standard input.
fn asked(place: &Place, folder: &Path, args: &[&str], input: &str) -> boom::cli::Outcome {
    let mut env = place.env.clone();
    env.cwd = Some(folder.to_owned());
    let store = place.store_arg();
    let mut all = vec!["rules", "--store", &store];
    all.extend(args);
    boom::cli::run_with_input(all, &place.keys, &env, &mut input.as_bytes())
}

/// The object that asks for `kinds` of `of`, with the rules `named`.
fn entry(of: &str, kinds: &[&str], named: &[&str]) -> String {
    json!({"entry": {"from": "boom", "of": of, "kinds": kinds}, "rules": named}).to_string()
}

/// The words of the refusal of `input`.
fn refusal(input: &str) -> String {
    match Asked::read(input) {
        Err(boom::Failure::Refused(words)) => words,
        other => panic!("{input}: {other:?}"),
    }
}

#[test]
fn the_kinds_of_a_repository_over_an_example() {
    let input = entry("repository", &["decision", "invariant"], &[]);
    let Some(Asked::Repository { kinds }) = Asked::read(&input).unwrap() else {
        panic!("{input}");
    };
    let given = examples::read_of("claims", |db| rules::read(db, "shop", &kinds).unwrap());
    let text = given.words();
    let (_, parts) = text.split_once("with why.\n").unwrap();
    assert_eq!(
        parts,
        format!(
            "Of the invariants, terms, decisions and assumptions, this text gives the invariants and decisions alone.

The rules of the whole system: none.

The rules of shop, 2, beside the 0 of the whole system above, at entry {} of the log:
amounts-in-cents: Every amount is kept in cents.
refunds-name-their-payment: Each refund names the payment that it returns.

The context billing has no rule of its own.

The decisions, by name:
money-is-an-integer
",
            given.entry
        )
    );
    assert_eq!(given.json()["kinds"], json!(["invariant", "decision"]));
}

#[test]
fn the_rules_of_a_work_over_an_example() {
    let input = entry(
        "work",
        &["invariant", "decision"],
        &[
            "amounts-in-cents@15642a128fe5",
            "refunds-name-their-payment@c089d5301ed8",
            "amount@46c685c70b7c",
            "discounts-are-percentages@7c57e91555cb",
            "amounts-in-cents@15642a128fe5",
        ],
    );
    let Some(Asked::Work { kinds, rules }) = Asked::read(&input).unwrap() else {
        panic!("{input}");
    };
    let work = examples::read_of("claims", |db| rules::work(db, &kinds, &rules).unwrap());
    let body = work.rules[0].body.clone().expect("the example has a body");
    let text = work.words();
    for line in body.lines() {
        assert!(text.contains(line), "{line}: {text}");
    }
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with(' '))
        .collect();
    assert_eq!(
        lines,
        [
            "These are the invariants and decisions that this work names, each whole, at the version that it names. The work keeps each of them.",
            "invariant amounts-in-cents@15642a128fe5: Every amount is kept in cents.",
            "invariant refunds-name-their-payment@c089d5301ed8, superseded, while refunds-name-their-payment@4407faf2b781 is accepted: A refund names its payment.",
            "invariant discounts-are-percentages@7c57e91555cb, withdrawn: A discount is a percentage of its price.",
            "The work also names these, of a kind that was not asked for:",
            "term amount@46c685c70b7c",
        ]
    );
}

#[test]
fn a_word_that_boom_does_not_know() {
    let takes = "it takes invariant, term, decision, assumption";
    for kind in ["rule", "narrative"] {
        let words = refusal(&entry("work", &["invariant", kind], &[]));
        assert!(words.contains(kind) && words.contains(takes), "{words}");
    }
    let words = refusal(&entry("drive", &["invariant"], &[]));
    assert!(
        words.contains("\"drive\": it takes \"repository\" or \"work\""),
        "{words}"
    );
    let words = refusal(r#"{"entry": {"of": "work", "kind": ["invariant"]}}"#);
    assert!(words.contains("it takes of and kinds"), "{words}");
    let words = refusal(r#"{"entry": {"of": "work"}}"#);
    assert!(words.contains("lists its kinds"), "{words}");
    let words = refusal(&entry("work", &["invariant"], &["amounts-in-cents"]));
    assert!(words.contains("<name>@<version>"), "{words}");
    for input in ["rules", "[]", "{}"] {
        let words = refusal(input);
        assert!(words.contains("standard input"), "{input}: {words}");
    }
}

#[test]
fn asked_on_standard_input() {
    let place = Place::new();
    let (_, folder) = two_repositories(&place);
    let whole = text(&place, &folder, &[]);
    for nothing in ["", "\n"] {
        assert_eq!(asked(&place, &folder, &[], nothing).stdout, whole);
    }
    let all = ["assumption", "decision", "invariant", "term"];
    let every = asked(&place, &folder, &[], &entry("repository", &all, &[]));
    assert_eq!(every.stdout, whole, "each kind is the whole text");

    let refused = asked(&place, &folder, &[], &entry("repository", &["rule"], &[]));
    assert_eq!(refused.code, 2, "{refused:?}");
    assert_eq!(refused.stdout, "");
    assert!(refused.stderr.contains("invariant, term"), "{refused:?}");

    // A work needs no repository, and a rule that no store holds is refused.
    let anywhere = place.empty_folder("anywhere");
    let named = format!(
        "{QUEUE}@{}",
        place.show(QUEUE)["accepted"].as_str().unwrap()
    );
    let work = asked(
        &place,
        &anywhere,
        &["--json"],
        &entry("work", &["invariant"], &[&named]),
    );
    assert_eq!(work.code, 0, "{work:?}");
    let work: Value = serde_json::from_str(&work.stdout).unwrap();
    assert_eq!(work["format"], "boom-work-rules/1");
    assert_eq!(work["rules"][0]["statement"], QUEUE_WORDS);
    assert_eq!(work["rules"][0]["status"], "accepted");
    let none = asked(&place, &anywhere, &[], &entry("work", &["invariant"], &[]));
    assert_eq!(
        none.stdout,
        "This work names no rule among the invariants.\n"
    );
    for absent in [
        "no-such-rule@15642a128fe5",
        &format!("{QUEUE}@000000000000"),
    ] {
        let outcome = asked(
            &place,
            &anywhere,
            &[],
            &entry("work", &["invariant"], &[absent]),
        );
        assert_eq!(outcome.code, 2, "{outcome:?}");
        assert_eq!(outcome.stdout, "");
    }
}

/// The entry that the text names moves only with a claim of a kind that it
/// gives.
#[test]
fn the_entry_of_the_kinds_asked_for() {
    let place = Place::new();
    let (ada, folder) = sluice(&place);
    let decisions = entry("repository", &["decision"], &[]);
    let before = asked(&place, &folder, &[], &decisions);
    assert_eq!(before.code, 0, "{before:?}");
    accepted(
        &place,
        &ada,
        &[
            "invariant",
            "a-new-rule",
            "It is new.",
            "--repository",
            "sluice",
        ],
    );
    assert_eq!(
        asked(&place, &folder, &[], &decisions).stdout,
        before.stdout
    );
}
