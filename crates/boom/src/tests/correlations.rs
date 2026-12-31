//! The correlation id of a version: how a proposal gets it, what holds it,
//! and what reads by it, a query, a wait, the acts, an accept, a batch and
//! the page
//! (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).

use super::fold::{self, Fold};
use super::page::{served, Response, Served};
use super::{fit, relationships, support};

use boom::claim::{Kind, Proposal};
use boom::entry::{Act, Actor, Entry, Event};
use boom_judge::act::{self, Asked, Ending, Head};
use serde_json::{json, Value};
use support::{Place, NARRATIVE};

/// The correlation id of an elaboration.
const RUN: &str = "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35";
pub(super) const RUN_A: &str = "run-a";
pub(super) const RUN_B: &str = "run-b";
pub(super) const MONEY: &str = "money-has-currency";
pub(super) const MONEY_WORDS: &str = "Every amount names its currency.";
pub(super) const CENTS: &str = "prices-in-cents";
pub(super) const CENTS_WORDS: &str = "A price is kept in cents.";
pub(super) const REFUND: &str = "refund-within-payment";
pub(super) const REFUND_WORDS: &str = "A refund never exceeds the payment.";
const STATUS: &str = "status-read-from-events";
pub(super) const STORY: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";

/// The version that an answer gives.
fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The arguments of an agent's proposal of the invariant `name`.
fn proposing<'a>(name: &'a str, statement: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["propose", "invariant", name, statement];
    args.extend(extra);
    if !extra.contains(&"--provenance") {
        args.extend(["--provenance", "run-1"]);
    }
    args
}

/// An agent's proposal of the invariant `name` under `id`, with `extra`:
/// its `<name>@<version>`.
pub(super) fn under(
    place: &Place,
    id: &str,
    name: &str,
    statement: &str,
    extra: &[&str],
) -> String {
    let answer = place.json_under(id, &proposing(name, statement, extra));
    format!("{name}@{}", version(&answer))
}

/// An agent's proposal of the narrative `name` under `id`, which includes
/// each of `includes`: its `<name>@<version>`.
pub(super) fn telling(
    place: &Place,
    id: &str,
    name: &str,
    includes: &[&str],
    extra: &[&str],
) -> String {
    let body = place.file(&format!("{name}.md"), NARRATIVE);
    let mut args = vec!["propose", "narrative", name, TITLE, "--body", &body];
    for include in includes {
        args.extend(["--includes", include]);
    }
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    format!("{name}@{}", version(&place.json_under(id, &args)))
}

/// The name and the version of `target`.
pub(super) fn split(target: &str) -> (&str, &str) {
    target.split_once('@').unwrap()
}

/// The signed part of the log's last entry, which counts.
pub(super) fn last(place: &Place) -> Value {
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    serde_json::from_str(logged["signed"].as_str().unwrap()).unwrap()
}

/// The correlation id that `boom show` gives the version `target`.
fn id_of(place: &Place, target: &str) -> Value {
    place.show(target)["correlation"].clone()
}

/// The `<name>@<version>` of each version that an act's signed part names.
pub(super) fn named_by(signed: &Value) -> Vec<String> {
    let of = |named: &Value| {
        format!(
            "{}@{}",
            named["name"].as_str().unwrap(),
            named["version"].as_str().unwrap()
        )
    };
    match signed["versions"].as_array() {
        Some(versions) => versions.iter().map(of).collect(),
        None => vec![of(signed)],
    }
}

/// An agent's entry of the invariant `name` under the rule set `rules`,
/// with `correlation`, as another program writes it.
fn entry(name: &str, statement: &str, rules: u32, correlation: Option<&str>) -> Entry {
    Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor: Actor::Agent {
            provenance: "run-9".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(Proposal::new(
                Kind::Invariant,
                name,
                statement,
                Vec::new(),
                None,
                None,
                None,
            )),
            imported: None,
            attach: None,
            correlation: correlation.map(str::to_owned),
        },
    }
}

/// Asserts that `outcome` is a refusal, exit 2, that names each of `words`.
pub(super) fn refused(outcome: &boom::cli::Outcome, words: &[&str]) {
    assert_eq!(outcome.code, 2, "{outcome:?}");
    for named in words {
        assert!(outcome.stderr.contains(named), "{named}: {outcome:?}");
    }
}

// Rule set 14 brings the correlation id of a version

#[test]
fn rule_set_14_an_id_of_rule_set_13_counts_for_nothing() {
    let place = Place::new();
    place.made();
    let mut event = Event::of(
        &entry(MONEY, MONEY_WORDS, 13, Some(RUN)).signed_part(),
        None,
        &[],
    );
    event.name = "v8.Proposed".to_owned();
    place.commit_by_hand(&[event]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("a correlation id comes with rule set 14"),
        "{reason}"
    );
}

/// Entries of rule sets 1 to 13 count as they did once the tables are built
/// again, and each version is as it was, with no correlation id.
#[test]
fn rule_set_14_leaves_a_log_written_before_it_as_it_was() {
    let place = Place::new();
    place.made();
    for rules in 1..=13 {
        let name = format!("claim-of-rule-set-{rules}");
        let statement = format!("The rule set {rules} holds.");
        place.append_by_hand(&entry(&name, &statement, rules, None), None);
    }
    let before = place.log();
    assert_eq!(before.len(), 14);
    let shown = |place: &Place| -> Vec<Value> {
        (1..=13)
            .map(|rules| place.show(&format!("claim-of-rule-set-{rules}")))
            .collect()
    };
    let versions = shown(&place);
    place.tables_deleted();
    assert_eq!(place.log(), before);
    assert!(before.iter().all(|logged| logged["counted"] == true));
    assert_eq!(shown(&place), versions);
    for shown in &versions {
        assert_eq!(shown["versions"][0]["correlation"], Value::Null, "{shown}");
    }
}

// The table versions holds the correlation id

#[test]
fn the_table_gives_the_versions_of_an_id_through_an_index() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    under(&place, RUN_B, "names-are-short", "A name is short.", &[]);
    let second = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    place.proposed(STATUS, "A record never holds its status.");
    let third = under(&place, RUN_A, REFUND, REFUND_WORDS, &[]);
    let tables = place.sqlite();
    let sql = "SELECT name || '@' || version FROM versions WHERE correlation = ?1";
    let read = |sql: &str, column: usize| -> Vec<String> {
        tables
            .0
            .prepare(sql)
            .unwrap()
            .query_map([RUN_A], |row| row.get(column))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let mut found = read(sql, 0);
    found.sort();
    let mut expected = vec![first, second, third];
    expected.sort();
    assert_eq!(found, expected);
    let plan = read(&format!("EXPLAIN QUERY PLAN {sql}"), 3);
    assert!(
        plan.iter()
            .any(|step| step.starts_with("SEARCH versions USING INDEX versions_correlation")),
        "{plan:?}"
    );
}

/// A store whose tables an older boom made, with no column `correlation`:
/// this boom builds them from the log, each version as it was.
#[test]
fn the_table_of_an_older_boom_is_built_again() {
    let place = Place::new();
    let ada = place.made();
    let money = place.proposed(MONEY, MONEY_WORDS);
    place.accepted(MONEY, &money, &ada);
    place.proposed(CENTS, CENTS_WORDS);
    let before: Vec<Value> = [MONEY, CENTS].map(|name| place.show(name)).to_vec();
    place
        .sqlite()
        .0
        .execute_batch(
            "DROP INDEX versions_correlation; ALTER TABLE versions DROP COLUMN correlation;",
        )
        .unwrap();
    place.older_form();
    let after: Vec<Value> = [MONEY, CENTS].map(|name| place.show(name)).to_vec();
    assert_eq!(after, before);
    for shown in &after {
        assert_eq!(shown["versions"][0]["correlation"], Value::Null, "{shown}");
    }
}

// A version carries the correlation id that its launcher hands over

#[test]
fn proposed_by_an_elaboration() {
    let place = Place::new();
    place.made();
    let target = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    let signed = last(&place);
    assert_eq!(signed["correlation"], RUN, "{signed}");
    assert!(signed["claim"].get("correlation").is_none(), "{signed}");
    assert_eq!(id_of(&place, &target), RUN);
    assert_eq!(place.event_names().last().unwrap(), "v7.Proposed");
}

#[test]
fn proposed_by_two_places_of_one_elaboration() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN, MONEY, MONEY_WORDS, &["--provenance", "run-1"]);
    let second = under(&place, RUN, CENTS, CENTS_WORDS, &["--provenance", "run-2"]);
    assert_eq!(id_of(&place, &first), RUN);
    assert_eq!(id_of(&place, &second), RUN);
}

#[test]
fn proposed_with_the_variable_unset_and_empty() {
    let place = Place::new();
    place.made();
    place.json(&proposing(MONEY, MONEY_WORDS, &[]));
    assert!(last(&place).get("correlation").is_none());
    under(&place, "", CENTS, CENTS_WORDS, &[]);
    assert!(last(&place).get("correlation").is_none());
    assert_eq!(place.event_names()[1..], ["v1.Proposed", "v1.Proposed"]);
}

#[test]
fn proposed_with_an_intent_and_an_id() {
    let place = Place::new();
    let ada = place.made();
    let intent = place.json(&[
        "intent",
        "propose",
        "orders-ship-in-a-day",
        "Each order ships within a day.",
        "--key",
        &ada,
    ]);
    let intent = format!("orders-ship-in-a-day@{}", version(&intent));
    let target = under(&place, RUN, MONEY, MONEY_WORDS, &["--intent", &intent]);
    let signed = last(&place);
    assert_eq!(signed["claim"]["intents"], json!([intent]), "{signed}");
    assert_eq!(signed["correlation"], RUN, "{signed}");
    assert_eq!(place.event_names().last().unwrap(), "v7.Proposed");
    assert_eq!(place.show(&target)["status"], "proposed");
}

#[test]
fn proposed_as_a_relationship_with_an_id() {
    let place = Place::new();
    relationships::two_contexts(&place);
    let answer = place.json_under(
        RUN,
        &[
            "propose",
            "relationship",
            "checkout-conforms-to-catalog",
            "Checkout takes the words of the catalog as they are.",
            "--pattern",
            "conformist",
            "--upstream",
            "catalog",
            "--downstream",
            "checkout",
            "--provenance",
            "run-1",
        ],
    );
    assert_eq!(last(&place)["correlation"], RUN);
    assert_eq!(place.event_names().last().unwrap(), "v8.Proposed");
    let target = format!("checkout-conforms-to-catalog@{}", version(&answer));
    assert_eq!(place.show(&target)["status"], "proposed");
    assert_eq!(id_of(&place, &target), RUN);
}

#[test]
fn proposed_with_an_id_of_any_form() {
    let place = Place::new();
    place.made();
    let longest = "é".repeat(128);
    for (id, name, statement) in [
        ("Refunds, round 2", MONEY, MONEY_WORDS),
        (longest.as_str(), CENTS, CENTS_WORDS),
    ] {
        let target = under(&place, id, name, statement, &[]);
        assert_eq!(id_of(&place, &target), id);
        assert_eq!(last(&place)["correlation"], id);
    }
}

#[test]
fn proposed_with_an_id_that_is_too_long() {
    let place = Place::new();
    place.made();
    let before = place.log();
    let outcome = place.run_under(&"a".repeat(129), &proposing(MONEY, MONEY_WORDS, &[]));
    refused(&outcome, &["BOOM_CORRELATION", "128 characters"]);
    assert_eq!(place.log(), before);
}

#[cfg(unix)]
#[test]
fn proposed_with_an_id_that_is_no_unicode() {
    use std::os::unix::ffi::OsStringExt as _;
    let mut place = Place::new();
    place.made();
    let before = place.log();
    place.env.boom_correlation = Some(std::ffi::OsString::from_vec(vec![b'r', 0xff, b'n']));
    let outcome = place.run(&proposing(MONEY, MONEY_WORDS, &[]));
    refused(&outcome, &["BOOM_CORRELATION", "Unicode"]);
    place.env.boom_correlation = None;
    assert_eq!(place.log(), before);
}

#[test]
fn proposed_with_an_id_of_a_secrets_form() {
    let place = Place::new();
    place.made();
    let before = place.log();
    let token = fit::token();
    let outcome = place.run_under(&token, &proposing(MONEY, MONEY_WORDS, &[]));
    fit::refused_naming(&outcome, &["/correlation"], &token);
    assert_eq!(place.log(), before);
}

/// A supersession carries the id, and its accept takes the claim that it
/// supersedes out of force.
#[test]
fn also_a_supersession() {
    let place = Place::new();
    let ada = place.made();
    let money = place.proposed(MONEY, MONEY_WORDS);
    place.accepted(MONEY, &money, &ada);
    let answer = place.json_under(
        RUN,
        &[
            "supersede",
            MONEY,
            "amounts-name-a-code",
            "Every amount names the code of its currency.",
            "--reason",
            "Two currencies share a sign.",
            "--provenance",
            "run-1",
        ],
    );
    let target = format!("amounts-name-a-code@{}", version(&answer));
    assert_eq!(last(&place)["correlation"], RUN);
    assert_eq!(id_of(&place, &target), RUN);
    place.json(&["accept", &target, "--key", &ada]);
    assert_eq!(place.status(MONEY, &money), "superseded");
}

/// `boom import adr` of two records and `boom import rules` of a page give
/// each version that they propose the id.
#[test]
fn also_the_imports() {
    let place = Place::new();
    place.made();
    let record = |title: &str| {
        format!(
            "# {title}\n\nStatus: accepted\n\n## Context and Problem Statement\n\nThe shop needs one way.\n\n## Considered Options\n\n* This way\n* Another way\n\n## Decision Outcome\n\nChosen option: \"This way\", because every part follows it.\n"
        )
    };
    let (first, second) = (record("Amounts in cents"), record("One owner of a drive"));
    let records = place.folder(
        "adr",
        &[
            ("0001-amounts-in-cents.md", &first),
            ("0002-one-owner-of-a-drive.md", &second),
        ],
    );
    let before = place.log().len();
    let import = |form: &str, path: &str, extra: &[&str]| {
        let mut args = vec!["import", form, path, "--repository", "shop"];
        args.extend(["--provenance", "run-1"]);
        args.extend(extra);
        place.json_under(RUN, &args)
    };
    import("adr", &records, &[]);
    assert_eq!(place.log().len(), before + 2);
    let rules = place.folder(
        "rules",
        &[(
            "core.md",
            "# shop rules\n\n## Rules\n\n- **[core.1]** Every amount names its currency.\n",
        )],
    );
    // A rule of a page has no name of its own: its draft names it.
    let drafts = json!({
        "format": "boom-import-drafts/2",
        "records": {"core.1": {"name": MONEY}},
    });
    let drafts = place.file("drafts.json", &drafts.to_string());
    import("rules", &format!("{rules}/core.md"), &["--drafts", &drafts]);
    let proposed: Vec<Value> = place.log()[before..]
        .iter()
        .map(|logged| serde_json::from_str(logged["signed"].as_str().unwrap()).unwrap())
        .collect();
    assert!(proposed.len() > 2, "{proposed:?}");
    for signed in &proposed {
        assert_eq!(signed["correlation"], RUN, "{signed}");
    }
}

#[test]
fn also_a_tool_of_boom_mcp() {
    let mut place = Place::new();
    place.made();
    place.env.boom_correlation = Some(RUN.into());
    let answer = support::text(&place.call(
        "propose",
        json!({
            "kind": "invariant",
            "name": MONEY,
            "statement": MONEY_WORDS,
            "provenance": "run-1",
        }),
    ));
    let target = format!("{MONEY}@{}", version(&answer));
    assert_eq!(id_of(&place, &target), RUN);
    let answers = place.mcp(&[
        support::initialize(1),
        support::request(2, "tools/list", json!({})),
    ]);
    let tools = answers[1]["result"]["tools"].as_array().unwrap();
    let propose = tools.iter().find(|tool| tool["name"] == "propose").unwrap();
    let taken = propose["inputSchema"]["properties"].as_object().unwrap();
    assert!(!taken.contains_key("correlation"), "{taken:?}");
}

// A correlation id is no part of a version

#[test]
fn fingerprint_is_the_same_with_an_id_and_with_none() {
    let (with, without) = (Place::new(), Place::new());
    with.made();
    without.made();
    let target = under(&with, RUN, MONEY, MONEY_WORDS, &[]);
    assert_eq!(
        target,
        format!("{MONEY}@{}", without.proposed(MONEY, MONEY_WORDS))
    );
}

#[test]
fn fingerprint_of_the_same_version_proposed_again() {
    let place = Place::new();
    place.made();
    let target = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let before = place.log();
    place.run_under(RUN_B, &proposing(MONEY, MONEY_WORDS, &[]));
    assert_eq!(place.log(), before);
    assert_eq!(id_of(&place, &target), RUN_A);
}

#[test]
fn fingerprint_of_an_amendment_by_another_elaboration() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let second = under(
        &place,
        RUN_B,
        MONEY,
        "Every amount names its currency's code.",
        &["--amends", split(&first).1],
    );
    let third = place.amended(
        MONEY,
        "Every amount names the code of its currency.",
        split(&second).1,
    );
    assert_eq!(id_of(&place, &first), RUN_A);
    assert_eq!(id_of(&place, &second), RUN_B);
    assert_eq!(id_of(&place, &format!("{MONEY}@{third}")), Value::Null);
}

// A version with a correlation id names no elaboration as its origin

#[test]
fn origin_of_an_elaboration_beside_the_id() {
    let place = Place::new();
    place.made();
    let before = place.log();
    let outcome = place.run_under(
        RUN,
        &proposing(
            MONEY,
            MONEY_WORDS,
            &["--origin", "elaboration:shop/checkout"],
        ),
    );
    refused(&outcome, &["the correlation id", "names the elaboration"]);
    assert_eq!(place.log(), before);
}

#[test]
fn origin_of_a_file_and_of_a_commit_beside_the_id() {
    let place = Place::new();
    place.made();
    let mockup = place.file(
        "mockup.svg",
        "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
    );
    let commit = format!("git:shop@{}:design/overview.svg", "a".repeat(40));
    let target = under(
        &place,
        RUN,
        MONEY,
        MONEY_WORDS,
        &["--origin", &mockup, "--origin", &commit],
    );
    let shown = place.show(&target);
    assert_eq!(shown["correlation"], RUN);
    assert_eq!(shown["origin"][0]["file"], "mockup.svg", "{shown}");
    assert_eq!(shown["origin"][1]["repository"], "shop", "{shown}");
}

#[test]
fn origin_of_an_elaboration_with_no_variable() {
    let place = Place::new();
    place.made();
    let answer = place.json(&proposing(
        MONEY,
        MONEY_WORDS,
        &["--origin", "elaboration:shop/checkout"],
    ));
    let shown = place.show(&format!("{MONEY}@{}", version(&answer)));
    assert_eq!(
        last(&place)["claim"]["origin"],
        json!([{"elaboration": {"repository": "shop", "name": "checkout"}}])
    );
    assert_eq!(shown["correlation"], Value::Null, "{shown}");
}

// boom show gives the correlation id of a version

#[test]
fn shown_under_the_version_that_has_one() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let second = place.amended(
        MONEY,
        "Every amount names its currency's code.",
        split(&first).1,
    );
    let shown = place.show(MONEY);
    let of = |version: &str| {
        shown["versions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|held| held["version"] == version)
            .unwrap()["correlation"]
            .clone()
    };
    assert_eq!(of(split(&first).1), RUN_A);
    assert_eq!(of(&second), Value::Null);
    let words = place.run(&["show", MONEY]).stdout;
    let named: Vec<&str> = words.lines().filter(|line| line.contains(RUN_A)).collect();
    assert_eq!(named.len(), 1, "{words}");
    assert!(named[0].contains(split(&first).1), "{words}");
    // One version alone.
    assert_eq!(id_of(&place, &first), RUN_A);
    assert!(place.run(&["show", &first]).stdout.contains(RUN_A));
    let second = format!("{MONEY}@{second}");
    assert_eq!(id_of(&place, &second), Value::Null);
    let words = place.run(&["show", &second]).stdout;
    assert!(!words.contains("correlation"), "{words}");
}

// A note gives the correlation id of its version

#[test]
fn note_on_a_version_of_an_elaboration() {
    let place = Place::new();
    let ada = place.made();
    let target = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    place.json(&["accept", &target, "--key", &ada]);
    place.noted(&target, 0, "Say which currency.");
    place.json(&["send", "--person", "ada"]);
    let shown = &place.show(MONEY)["notes"][0];
    assert_eq!(shown["correlation"], RUN_A, "{shown}");
    assert_eq!(shown["elaboration"], Value::Null, "{shown}");
    let sent = place.json(&["sends"]);
    let note = &sent["sends"][0]["notes"][0];
    assert_eq!(note["correlation"], RUN_A, "{sent}");
    assert_eq!(note["elaboration"], Value::Null, "{sent}");
    let words = place.run(&["show", MONEY]).stdout;
    assert!(
        words.contains(&format!("\n  correlation: {RUN_A}\n")),
        "{words}"
    );
    for logged in place.log() {
        let signed: Value = serde_json::from_str(logged["signed"].as_str().unwrap()).unwrap();
        if signed["act"] == "noted" {
            assert!(signed.get("correlation").is_none(), "{signed}");
        }
    }
}

#[test]
fn note_keeps_the_id_of_its_version() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let one = place.noted(&first, 0, "Say which currency.");
    let answer = format!("{}=It names it.", one["note"].as_str().unwrap());
    let second = under(
        &place,
        RUN_B,
        MONEY,
        "Every amount names its currency's code.",
        &["--amends", split(&first).1, "--answers", &answer],
    );
    place.noted(&second, 0, "Say which code.");
    let notes = place.show(MONEY)["notes"].clone();
    let ids: Vec<(&Value, &Value)> = notes
        .as_array()
        .unwrap()
        .iter()
        .map(|note| (&note["version"], &note["correlation"]))
        .collect();
    assert_eq!(
        ids,
        [
            (&json!(split(&first).1), &json!(RUN_A)),
            (&json!(split(&second).1), &json!(RUN_B)),
        ]
    );
}

// A query gives the versions and the open notes of a correlation id

/// `boom query --correlation <id>` with `extra`.
fn queried(place: &Place, id: &str, extra: &[&str]) -> Value {
    let mut args = vec!["query", "--correlation", id];
    args.extend(extra);
    place.json(&args)
}

/// The versions that a query's answer gives, each `<name>@<version>`.
fn versions_of(answer: &Value) -> Vec<String> {
    named_by(answer)
}

#[test]
fn query_of_an_elaborations_versions() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN, CENTS, CENTS_WORDS, &[]);
    let refund = under(&place, RUN, REFUND, REFUND_WORDS, &[]);
    place.json(&["accept", &money, "--key", &ada]);
    place.json(&[
        "withdraw",
        &refund,
        "--reason",
        "Said elsewhere.",
        "--provenance",
        "run-1",
    ]);
    let before = place.log();
    let answer = queried(&place, RUN, &[]);
    assert_eq!(answer["format"], "boom-query/3");
    assert_eq!(answer["correlation"], RUN);
    assert_eq!(answer["claims"], json!([]));
    assert_eq!(answer["notes"], json!([]));
    assert_eq!(
        answer["versions"],
        json!([
            {"name": MONEY, "version": split(&money).1, "kind": "invariant",
             "statement": MONEY_WORDS, "status": "accepted", "entry": 2},
            {"name": CENTS, "version": split(&cents).1, "kind": "invariant",
             "statement": CENTS_WORDS, "status": "proposed", "entry": 3},
        ])
    );
    assert_eq!(place.log(), before);
    let words = place.run(&["query", "--correlation", RUN]).stdout;
    assert!(words.contains(&money) && words.contains(&cents), "{words}");
    assert!(!words.contains(&refund), "{words}");
}

#[test]
fn query_of_the_versions_after_an_entry() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    place.noted(&first, 0, "Say which currency.");
    place.proposed(STATUS, "A record never holds its status.");
    let second = under(&place, RUN, CENTS, CENTS_WORDS, &[]);
    let third = under(&place, RUN, REFUND, REFUND_WORDS, &[]);
    let answer = queried(&place, RUN, &["--after", "2"]);
    assert_eq!(versions_of(&answer), [second, third]);
    assert_eq!(answer["after"], 2);
    // The position leaves out no open note.
    assert_eq!(answer["notes"].as_array().unwrap().len(), 1, "{answer}");
}

#[test]
fn query_of_an_id_that_no_version_carries() {
    let place = Place::new();
    place.made();
    let answer = queried(&place, "run-z", &[]);
    assert_eq!(answer["versions"], json!([]));
    assert_eq!(answer["notes"], json!([]));
}

#[test]
fn query_of_two_ids_that_differ_in_case() {
    let place = Place::new();
    place.made();
    let first = under(&place, "run-a", MONEY, MONEY_WORDS, &[]);
    under(&place, "run-A", CENTS, CENTS_WORDS, &[]);
    assert_eq!(versions_of(&queried(&place, "run-a", &[])), [first]);
}

/// One case for each argument that does not go with another, and for each
/// value that names nothing
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn query_refuses_arguments_that_do_not_go_together() {
    let place = Place::new();
    place.made();
    let before = place.log();
    let long = "a".repeat(129);
    let cases: [(&[&str], &[&str]); 8] = [
        (
            &["--correlation", RUN_A, "--repository", "shop"],
            &["--correlation", "--repository"],
        ),
        (
            &["--correlation", RUN_A, "--elaboration", "shop/refunds"],
            &["--correlation", "--elaboration"],
        ),
        (
            &["--correlation", RUN_A, "--path", "shop:src/till.rs"],
            &["--correlation", "--path"],
        ),
        (
            &["--correlation", RUN_A, "--if-declared"],
            &["--correlation", "--if-declared"],
        ),
        (&["--after", "1"], &["--after", "--correlation"]),
        (
            &["--correlation", RUN_A, "--after", "24"],
            &["--after 24", "the log ends at entry 1"],
        ),
        (&["--correlation", ""], &["1 to 128 characters"]),
        (&["--correlation", &long], &["1 to 128 characters"]),
    ];
    for (args, words) in cases {
        let mut all = vec!["query"];
        all.extend(args);
        refused(&place.run(&all), words);
    }
    assert_eq!(place.log(), before);
}

#[test]
fn query_gives_the_open_notes() {
    let place = Place::new();
    place.made();
    let money = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN, CENTS, CENTS_WORDS, &[]);
    let answered = place.noted(&money, 0, "Say which currency.");
    let open = place.noted(&cents, 0, "Say whose cents.");
    let answer = format!("{}=Its own.", answered["note"].as_str().unwrap());
    under(
        &place,
        RUN,
        MONEY,
        "Every amount names its own currency.",
        &["--amends", split(&money).1, "--answers", &answer],
    );
    let given = queried(&place, RUN, &[]);
    let notes = given["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{given}");
    assert_eq!(notes[0]["note"], open["note"]);
    assert_eq!(notes[0]["claim"], CENTS);
    assert_eq!(notes[0]["version"], split(&cents).1);
    assert_eq!(notes[0]["paragraph"], 0);
    assert_eq!(notes[0]["person"], "ada");
    assert_eq!(notes[0]["words"], "Say whose cents.");
    assert_eq!(place.show(CENTS)["notes"][0], notes[0]);
}

// boom wait waits on each version of a correlation id

/// `boom wait` with `args`, for one second at most: its exit code and its
/// answer.
pub(super) fn waited(place: &Place, args: &[&str]) -> (u8, Value) {
    let mut all = vec!["wait"];
    all.extend(args);
    all.extend(["--timeout", "1s", "--json"]);
    let outcome = place.run(&all);
    let answer = serde_json::from_str(&outcome.stdout).unwrap_or(Value::Null);
    (outcome.code, answer)
}

/// One elaboration through two rounds: a narrative and a ruling, one
/// accepted while the other waits; the narrative sent back, which ends the
/// round; and its next version, of the next round, accepted.
#[test]
fn wait_through_the_rounds_of_an_elaboration() {
    let place = Place::new();
    let ada = place.made();
    let story = telling(&place, RUN, STORY, &[], &[]);
    let money = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    place.json(&["accept", &money, "--key", &ada]);
    let (code, answer) = waited(&place, &["--correlation", RUN]);
    assert_eq!(code, 5, "{answer}");

    let note = place.noted(&story, 2, "Name the claim.")["note"].clone();
    place.json(&["reject", &story, "--send-back", "--key", &ada]);
    let (code, answer) = waited(&place, &["--correlation", RUN]);
    assert_eq!(code, 3, "{answer}");
    assert_eq!(answer["correlation"], RUN);
    assert_eq!(answer["version"], Value::Null);
    assert_eq!(answer["origin"], Value::Null);
    let acts = answer["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 2, "{answer}");
    assert_eq!(acts[0]["act"], "accepted");
    assert_eq!(acts[1]["act"], "sent_back");
    assert_eq!(acts[1]["notes"][0]["note"], note);
    assert_eq!(acts[1]["notes"][0]["correlation"], RUN);

    let answers = format!("{}=Named it.", note.as_str().unwrap());
    let next = telling(
        &place,
        RUN,
        STORY,
        &[],
        &["--amends", split(&story).1, "--answers", &answers],
    );
    place.json(&["accept", &next, "--key", &ada]);
    let (code, answer) = waited(&place, &["--correlation", RUN]);
    assert_eq!(code, 0, "{answer}");
    let acts = answer["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 1, "{answer}");
    assert_eq!(acts[0]["act"], "accepted");
    assert_eq!(acts[0]["versions"], json!([next]));
}

#[test]
fn wait_on_an_id_that_no_version_carries_yet() {
    let place = Place::new();
    place.made();
    let (code, answer) = waited(&place, &["--correlation", "run-z"]);
    assert_eq!(code, 5, "{answer}");
}

/// A wait on a version gives `correlation` null.
#[test]
fn wait_on_a_version_names_no_id() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    place.json(&["accept", &money, "--key", &ada]);
    let (code, answer) = waited(&place, &[&money]);
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["correlation"], Value::Null, "{answer}");
}

// boom acts gives the acts on a correlation id's versions

/// `boom acts --correlation <id>`.
pub(super) fn acts(place: &Place, id: &str) -> Value {
    place.json(&["acts", "--correlation", id])
}

#[test]
fn acts_on_one_version_of_three() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN, CENTS, CENTS_WORDS, &[]);
    let refund = under(&place, RUN, REFUND, REFUND_WORDS, &[]);
    place.noted(&cents, 0, "Say whose cents.");
    place.json(&["reject", &cents, "--send-back", "--key", &ada]);
    let answer = acts(&place, RUN);
    assert_eq!(answer["correlation"], RUN);
    assert_eq!(answer["origin"], Value::Null);
    let given = answer["acts"].as_array().unwrap();
    assert_eq!(given.len(), 1, "{answer}");
    assert_eq!(given[0]["act"], "sent_back");
    assert_eq!(given[0]["versions"], json!([cents]));
    assert_eq!(answer["waits"], json!([money, refund]));
    assert_eq!(answer["head"], json!(place.log().len()));
}

#[test]
fn acts_of_one_entry_over_two_elaborations() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_B, CENTS, CENTS_WORDS, &[]);
    let on_money = place.noted(&money, 0, "Say which currency.")["note"].clone();
    let on_cents = place.noted(&cents, 0, "Say whose cents.")["note"].clone();
    place.json(&["reject", &money, &cents, "--send-back", "--key", &ada]);
    let entry = place.log().len();
    for (id, target, note) in [(RUN_A, &money, &on_money), (RUN_B, &cents, &on_cents)] {
        let answer = acts(&place, id);
        let given = answer["acts"].as_array().unwrap();
        assert_eq!(given.len(), 1, "{answer}");
        assert_eq!(given[0]["entry"], entry);
        assert_eq!(given[0]["versions"], json!([target]));
        let notes = given[0]["notes"].as_array().unwrap();
        assert_eq!(notes.len(), 1, "{answer}");
        assert_eq!(&notes[0]["note"], note);
        assert_eq!(notes[0]["correlation"], id);
    }
}

#[test]
fn acts_on_a_draft_that_another_elaboration_amends() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    under(
        &place,
        RUN_B,
        MONEY,
        "Every amount names its currency's code.",
        &["--amends", split(&first).1],
    );
    let answer = acts(&place, RUN_A);
    let given = answer["acts"].as_array().unwrap();
    assert_eq!(given.len(), 1, "{answer}");
    assert_eq!(given[0]["act"], "superseded");
    assert_eq!(given[0]["versions"], json!([first]));
    assert_eq!(answer["waits"], json!([]));
}

/// `boom acts` and `boom wait` take one target, and an id of 1 to 128
/// characters.
#[test]
fn acts_and_a_wait_name_one_target() {
    let place = Place::new();
    place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let long = "a".repeat(129);
    let origin = "elaboration:boom/the-talk";
    let cases: [(&[&str], &[&str]); 9] = [
        (
            &["acts", "--origin", origin, "--correlation", RUN_A],
            &["--origin", "--correlation"],
        ),
        (&["acts"], &["--origin", "--correlation"]),
        (
            &["acts", "--correlation", ""],
            &["--correlation", "1 to 128 characters"],
        ),
        (
            &["acts", "--correlation", &long],
            &["--correlation", "1 to 128 characters"],
        ),
        (
            &["wait", &money, "--correlation", RUN_A],
            &["a version", "--origin", "--correlation"],
        ),
        (
            &["wait", &money, "--origin", origin],
            &["a version", "--origin", "--correlation"],
        ),
        (
            &["wait", "--origin", origin, "--correlation", RUN_A],
            &["a version", "--origin", "--correlation"],
        ),
        (&["wait"], &["a version", "--origin", "--correlation"]),
        (
            &["wait", "--correlation", &long],
            &["--correlation", "1 to 128 characters"],
        ),
    ];
    for (args, words) in cases {
        refused(&place.run(args), words);
    }
}

// The judge's page and boom's page give the id of their version

#[test]
fn judges_page_gives_the_id_of_its_version() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let second = format!("{CENTS}@{}", place.proposed(CENTS, CENTS_WORDS));
    let tables = place.sqlite();
    let id = |target: &str| {
        let (name, version) = split(target);
        boom_judge::page::page(&tables, name, version, "blob:sha256-")
            .unwrap()
            .unwrap()
            .json()["correlation"]
            .clone()
    };
    assert_eq!(id(&first), RUN_A);
    assert_eq!(id(&second), Value::Null);
}

/// The first address after `Made in` on a page: the page of its id.
fn made_in(html: &str) -> &str {
    let rest = &html[html
        .find("Made in <a href=\"")
        .expect("a link after Made in")..];
    let from = rest.find('"').unwrap() + 1;
    &rest[from..from + rest[from..].find('"').unwrap()]
}

/// The page at the whole path `path`, asserting that it answers.
fn followed(page: &Served, path: &str) -> String {
    let rest = path.strip_prefix(&format!("/{}/", page.token)).unwrap();
    let response = page.at(rest);
    assert_eq!(response.status, 200, "{path}");
    response.body
}

#[test]
fn made_in_lists_the_elaborations_others() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN, CENTS, CENTS_WORDS, &[]);
    let story = telling(&place, RUN, STORY, &[], &[]);
    place.json(&["accept", &money, "--key", &ada]);
    let page = served(&place, &[&story]);
    for path in [format!("claims/{cents}"), format!("n/{story}")] {
        let html = page.at(&path).body;
        let listed = followed(&page, made_in(&html));
        let mut at = 0;
        for (view, target, status) in [
            ("claims", &money, "accepted"),
            ("claims", &cents, "proposed"),
            ("n", &story, "proposed"),
        ] {
            let link = format!("<a href=\"/{}/{view}/{target}\">", page.token);
            let found = listed[at..]
                .find(&link)
                .unwrap_or_else(|| panic!("{link} after {at}: {listed}"));
            at += found;
            let row = &listed[at..at + listed[at..].find("</li>").unwrap()];
            assert!(row.contains(status), "{row}");
        }
    }
}

/// An id that holds HTML and each character that an address reads is text
/// on the page, and its address leads to its page.
#[test]
fn made_in_writes_an_id_as_text() {
    for id in ["<b>/a?b", "50%41/../<i>&\"'#x"] {
        let place = Place::new();
        place.made();
        let money = under(&place, id, MONEY, MONEY_WORDS, &[]);
        let page = served(&place, &["--correlation", id]);
        let html = page.at(&format!("claims/{money}")).body;
        let address = made_in(&html).to_owned();
        let segment = address.rsplit("/made-in/").next().unwrap();
        for held in ['<', '/', '?', '#', '"', '&'] {
            assert!(!segment.contains(held), "{address}");
        }
        let listed = followed(&page, &address);
        for shown in [&html, &listed] {
            for element in ["<b>", "<i>"] {
                assert!(!shown.contains(element), "{element}: {shown}");
            }
            assert!(shown.contains("&lt;"), "{shown}");
        }
        assert!(listed.contains(&money), "{listed}");
    }
}

#[test]
fn made_in_is_on_no_page_of_a_version_with_no_id() {
    let place = Place::new();
    place.made();
    let money = format!("{MONEY}@{}", place.proposed(MONEY, MONEY_WORDS));
    let story = version(&place.narrative(STORY, TITLE, NARRATIVE, &[]));
    let page = served(&place, &[STORY]);
    for path in [format!("claims/{money}"), format!("n/{STORY}@{story}")] {
        let html = page.at(&path).body;
        assert!(html.contains(TITLE) || html.contains(MONEY_WORDS), "{html}");
        assert!(!html.contains("Made in"), "{html}");
    }
}

/// The page of an id that no version carries is a 404 that names it.
#[test]
fn made_in_an_id_that_no_version_carries() {
    let place = Place::new();
    place.made();
    place.narrative(STORY, TITLE, NARRATIVE, &[]);
    let page = served(&place, &[STORY]);
    let response = page.at("made-in/run-z");
    assert_eq!(response.status, 404);
    assert!(response.body.contains("run-z"), "{}", response.body);
}

// The versions of one correlation id wait as one batch

/// The batches that wait, each its shape, its head and the versions that
/// its accept takes.
pub(super) fn waiting(place: &Place) -> Vec<(String, String, Vec<String>)> {
    place.json(&["accept", "--waiting"])["batches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|batch| {
            let of = |named: &Value| {
                format!(
                    "{}@{}",
                    named["claim"].as_str().unwrap(),
                    named["version"].as_str().unwrap()
                )
            };
            (
                batch["shape"].as_str().unwrap().to_owned(),
                of(batch),
                batch["versions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(of)
                    .collect(),
            )
        })
        .collect()
}

/// A batch of [`waiting`].
pub(super) fn a_batch(shape: &str, head: &str, takes: &[&str]) -> (String, String, Vec<String>) {
    (
        shape.to_owned(),
        head.to_owned(),
        takes.iter().map(|target| (*target).to_owned()).collect(),
    )
}

#[test]
fn batch_of_a_narrative_and_two_rules() {
    let place = Place::new();
    place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let story = telling(&place, RUN_A, STORY, &[&money], &[]);
    assert_eq!(
        waiting(&place),
        [a_batch("elaboration", &story, &[&money, &cents, &story])]
    );
    let given = place.json(&["accept", "--waiting"]);
    let batch = &given["batches"][0];
    assert_eq!(batch["correlation"], RUN_A);
    assert_eq!(batch["title"], TITLE);
    let counts = batch["counts"].as_str().unwrap();
    assert!(counts.contains("1 narrative"), "{counts}");
    assert!(counts.contains("2 invariants"), "{counts}");
    assert_eq!(
        batch["command"],
        "boom accept --correlation run-a --key <key>"
    );
}

/// A narrative of the elaboration brings in a waiting claim of another
/// author, right after it.
#[test]
fn batch_takes_what_its_narrative_includes() {
    let place = Place::new();
    place.made();
    let cents = format!("{CENTS}@{}", place.proposed(CENTS, CENTS_WORDS));
    let story = telling(&place, RUN_A, STORY, &[&cents], &[]);
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    assert_eq!(
        waiting(&place),
        [a_batch("elaboration", &story, &[&story, &cents, &money])]
    );
}

#[test]
fn batch_of_each_of_two_elaborations_and_a_ruling() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let second = under(&place, RUN_B, CENTS, CENTS_WORDS, &[]);
    let alone = format!(
        "{STATUS}@{}",
        place.proposed(STATUS, "A record never holds its status.")
    );
    let third = under(&place, RUN_B, REFUND, REFUND_WORDS, &[]);
    let fourth = under(&place, RUN_A, "names-are-short", "A name is short.", &[]);
    assert_eq!(
        waiting(&place),
        [
            a_batch("elaboration", &first, &[&first, &fourth]),
            a_batch("elaboration", &second, &[&second, &third]),
            a_batch("ruling", &alone, &[&alone]),
        ]
    );
}

/// One version of an id waits as a ruling, a second makes the elaboration's
/// batch, and an accept of one leaves the other a ruling again.
#[test]
fn batch_comes_with_the_second_version_and_goes_with_it() {
    let place = Place::new();
    let ada = place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    assert_eq!(waiting(&place), [a_batch("ruling", &first, &[&first])]);
    let second = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    assert_eq!(
        waiting(&place),
        [a_batch("elaboration", &first, &[&first, &second])]
    );
    place.json(&["accept", &first, "--key", &ada]);
    assert_eq!(waiting(&place), [a_batch("ruling", &second, &[&second])]);
}

#[test]
fn batch_of_a_narrative_alone_is_a_ruling() {
    let place = Place::new();
    let ada = place.made();
    let money = place.proposed(MONEY, MONEY_WORDS);
    place.accepted(MONEY, &money, &ada);
    let story = telling(&place, RUN_A, STORY, &[MONEY], &[]);
    assert_eq!(waiting(&place), [a_batch("ruling", &story, &[&story])]);
}

/// The two batches are as old as the version that they share, and stand in
/// the order of their heads' names.
#[test]
fn batch_shares_a_version_with_another_narrative() {
    let place = Place::new();
    place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let story = version(&place.narrative(STORY, TITLE, NARRATIVE, &["--includes", &money]));
    let story = format!("{STORY}@{story}");
    assert_eq!(
        waiting(&place),
        [
            a_batch("narrative", &story, &[&story, &money]),
            a_batch("elaboration", &money, &[&money, &cents]),
        ]
    );
}

#[test]
fn batch_of_a_ruling_gives_the_id_of_its_version() {
    let place = Place::new();
    place.made();
    under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    place.proposed(CENTS, CENTS_WORDS);
    let given = place.json(&["accept", "--waiting"]);
    let ids: Vec<(&Value, &Value)> = given["batches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|batch| (&batch["shape"], &batch["correlation"]))
        .collect();
    assert_eq!(
        ids,
        [
            (&json!("ruling"), &json!(RUN_A)),
            (&json!("ruling"), &Value::Null),
        ]
    );
}

#[test]
fn batch_accepted_whole_closes_as_one() {
    let place = Place::new();
    let ada = place.made();
    under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let story = telling(&place, RUN_A, STORY, &[], &[]);
    place.json(&["accept", "--correlation", RUN_A, "--key", &ada]);
    let closed: Vec<Value> = boom::batch::closed(&place.sqlite())
        .unwrap()
        .iter()
        .map(boom::batch::Closed::json)
        .collect();
    assert_eq!(closed.len(), 1, "{closed:?}");
    assert_eq!(closed[0]["shape"], "elaboration");
    assert_eq!(closed[0]["correlation"], RUN_A);
    assert_eq!(closed[0]["version"], split(&story).1);
    assert_eq!(closed[0]["act"], "accepted");
    assert_eq!(closed[0]["number"], place.log().len());
}

// The rows of an elaboration's batch

#[test]
fn rows_of_an_elaborations_batch() {
    let place = Place::new();
    place.made();
    let first = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let second = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let events = fold::log(&place);
    let fold = Fold::new();
    fold.fold(&events[..2]);
    let batches = |fold: &Fold| -> Vec<(String, String, Option<String>)> {
        fold.tables
            .0
            .prepare(
                "SELECT batch, shape, correlation FROM waiting_batches \
                 ORDER BY since, batch, shape",
            )
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    assert_eq!(
        batches(&fold),
        [(first.clone(), "ruling".to_owned(), Some(RUN_A.to_owned()))]
    );
    fold.fold(&events[2..]);
    assert_eq!(
        batches(&fold),
        [(
            RUN_A.to_owned(),
            "elaboration".to_owned(),
            Some(RUN_A.to_owned())
        )]
    );
    let versions: Vec<String> = fold
        .tables
        .0
        .prepare(
            "SELECT claim || '@' || version FROM waiting_batch_versions \
             WHERE batch = ?1 AND shape = 'elaboration' ORDER BY position",
        )
        .unwrap()
        .query_map([RUN_A], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(versions, [first, second]);
    assert_eq!(fold.rows("waiting_batch_versions").len(), 2);
}

/// The rows are the judge's batches after each event of a run of proposals,
/// accepts, rejects, withdrawals and notes on versions of three ids and of
/// none, some of them in narratives and in revisions.
#[test]
fn rows_are_the_judges_batches_after_each_event() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let refund = under(&place, RUN_B, REFUND, REFUND_WORDS, &["--cause", &money]);
    let names = under(&place, RUN_B, "names-are-short", "A name is short.", &[]);
    let status = format!(
        "{STATUS}@{}",
        place.proposed(STATUS, "A record never holds its status.")
    );
    // A narrative with no id takes a version of each elaboration, and one
    // of an elaboration takes a claim with none.
    let shop = version(&place.narrative(
        "the-shop",
        "The shop",
        NARRATIVE,
        &["--includes", &cents, "--includes", &names],
    ));
    let shop = format!("the-shop@{shop}");
    let story = telling(&place, RUN_A, STORY, &[&status], &[]);
    let note = place.noted(&cents, 0, "Say whose cents.")["note"].clone();
    let on_story = place.noted(&story, 2, "Name the claim.")["note"].clone();
    // A newer draft of another id leaves the one elaboration for the other.
    let answers = format!("{}=The shop's.", note.as_str().unwrap());
    let cents = under(
        &place,
        RUN_B,
        CENTS,
        "A price of the shop is kept in cents.",
        &["--amends", split(&cents).1, "--answers", &answers],
    );
    place.json(&["accept", &money, "--key", &ada]);
    let withdraw = |target: &str| {
        place.json(&[
            "withdraw",
            target,
            "--reason",
            "Said elsewhere.",
            "--provenance",
            "run-1",
        ]);
    };
    withdraw(&names);
    place.json(&["reject", &story, "--send-back", "--key", &ada]);
    let answers = format!("{}=Named it.", on_story.as_str().unwrap());
    let story = telling(
        &place,
        RUN_A,
        STORY,
        &[&status],
        &["--amends", split(&story).1, "--answers", &answers],
    );
    let tens = under(&place, "run-c", "carts-hold-ten", "A cart holds ten.", &[]);
    let carts = under(&place, "run-c", "carts-expire", "A cart expires.", &[]);
    place.json(&["reject", &shop, "--drop", "--key", &ada]);
    place.json(&["accept", "--correlation", RUN_B, "--key", &ada]);
    assert_eq!(place.show(&refund)["status"], "accepted");
    assert_eq!(place.show(&cents)["status"], "accepted");
    place.json(&["reject", &tens, &carts, "--drop", "--key", &ada]);
    withdraw(&story);

    let fold = Fold::new();
    for event in &fold::log(&place) {
        fold.fold(std::slice::from_ref(event));
        assert_eq!(fold.judgment(event.number), (true, None));
        support::held_to_the_judges_batches(
            &fold.tables,
            &format!("entry {}, {}", event.number, event.name),
        );
    }
    let (_, closed) = support::batches_by_sql(&fold.tables);
    let elaborations = closed
        .iter()
        .filter(|batch| batch["shape"] == "elaboration")
        .count();
    assert_eq!(elaborations, 2, "{closed:#?}");
}

/// One more version of an id costs as many reads, rows and statements where
/// 20 accepted versions carry the id as where 200 do.
#[test]
fn rows_of_an_elaboration_with_many_versions() {
    let counted = |accepted: usize| {
        let place = Place::new();
        let ada = place.made();
        let part = |at: usize| {
            entry(
                &format!("part-{at}"),
                &format!("The name of the part {at} is short."),
                boom::judge::RULES,
                Some(RUN),
            )
        };
        let versions: Vec<Entry> = (0..accepted).map(part).collect();
        fold::committed(&place, &versions);
        place.json(&["accept", "--correlation", RUN, "--key", &ada]);
        fold::committed(&place, &[part(accepted), part(accepted + 1)]);
        let events = fold::log(&place);
        let fold = Fold::new();
        fold.fold(&events);
        let folded = fold
            .fold(&[fold::next(&events, &part(accepted + 2))])
            .remove(0);
        assert_eq!(fold.judgment(folded.number), (true, None));
        let (waiting, _) = support::batches_by_sql(&fold.tables);
        assert_eq!(waiting.len(), 1, "{waiting:?}");
        assert_eq!(waiting[0]["versions"].as_array().unwrap().len(), 3);
        let reads: Vec<&fold::Read> = folded
            .reads
            .iter()
            .filter(|read| !read.sql.contains(" tree"))
            .collect();
        (
            reads.len(),
            reads.iter().map(|read| read.rows.len()).sum::<usize>(),
            folded.beside_the_tree().len(),
        )
    };
    assert_eq!(counted(20), counted(200));
}

// An act names an elaboration's batch by its id

/// ada's accept of `batches`, read up to entry `fixed`.
pub(super) fn accept_of(batches: Vec<Head>, fixed: u64) -> Asked {
    Asked {
        ending: Ending::Accept,
        batches,
        person: "ada".to_owned(),
        at: 1_763_424_000,
        fixed,
        reason: String::new(),
    }
}

/// The versions of the act that the judge writes for `asked`, or its
/// refusal.
pub(super) fn written(place: &Place, asked: &Asked) -> Result<Vec<String>, String> {
    match place.opened().read(|db| act::written(db, asked)) {
        Ok(written) => Ok(named_by(&serde_json::from_str(&written.signed).unwrap())),
        Err(boom::Failure::Refused(why) | boom::Failure::NotRun(why)) => Err(why),
    }
}

#[test]
fn act_on_an_elaborations_batch_by_its_id() {
    let place = Place::new();
    place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let status = place.proposed(STATUS, "A record never holds its status.");
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let fixed = place.log().len() as u64;
    let of_run_a = || Head::Correlation(RUN_A.to_owned());
    assert_eq!(
        written(&place, &accept_of(vec![of_run_a()], fixed)),
        Ok(vec![money.clone(), cents.clone()])
    );
    let ruling = Head::of(STATUS, status.as_str());
    assert_eq!(
        written(&place, &accept_of(vec![of_run_a(), ruling], fixed)),
        Ok(vec![money, cents, format!("{STATUS}@{status}")])
    );
    let refused = written(
        &place,
        &accept_of(vec![Head::Correlation("run-z".to_owned())], fixed),
    )
    .unwrap_err();
    assert!(refused.contains("run-z"), "{refused}");
}

/// The host's act names the batch by `correlation` alone, and gives the same
/// bytes in a list of one; a version proposed after `fixed` refuses it.
#[test]
fn act_through_the_host_by_the_id() {
    let place = Place::new();
    place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let fixed = place.log().len();
    let asked = |place: &Place, named: Value| {
        let mut asked = json!({
            "act": "accept",
            "person": "ada",
            "at": 1_763_424_000,
            "fixed": fixed,
        });
        asked
            .as_object_mut()
            .unwrap()
            .extend(named.as_object().unwrap().clone());
        place
            .opened()
            .read(|db| boom_judge::host::act(&asked.to_string(), db).map_err(boom::Failure::from))
    };
    let alone = asked(&place, json!({ "correlation": RUN_A })).unwrap();
    let listed = asked(&place, json!({ "batches": [{ "correlation": RUN_A }] })).unwrap();
    assert_eq!(alone, listed);
    let given: Value = serde_json::from_str(&alone).unwrap();
    let signed: Value = serde_json::from_str(given["signed"].as_str().unwrap()).unwrap();
    assert_eq!(named_by(&signed), [money, cents]);
    // The batch takes a version that the act's reader had not read.
    under(&place, RUN_A, REFUND, REFUND_WORDS, &[]);
    assert!(asked(&place, json!({ "correlation": RUN_A })).is_err());
}

// The accept of a correlation id takes the elaboration's versions

#[test]
fn accept_of_six_versions_in_one_sign() {
    let place = Place::new();
    let ada = place.made();
    let mut targets = Vec::new();
    for (name, statement) in [
        (MONEY, MONEY_WORDS),
        (CENTS, CENTS_WORDS),
        (REFUND, REFUND_WORDS),
        ("names-are-short", "A name is short."),
    ] {
        targets.push(under(&place, RUN, name, statement, &[]));
    }
    targets.push(telling(&place, RUN, STORY, &[&targets[0].clone()], &[]));
    targets.push(telling(&place, RUN, "the-shop", &[], &[]));
    let (signatures, entries) = (place.keys.signatures(), place.log().len());
    let answer = place.json(&["accept", "--correlation", RUN, "--key", &ada]);
    assert_eq!(answer["accepted"].as_array().unwrap().len(), 6, "{answer}");
    assert_eq!(place.keys.signatures(), signatures + 1);
    assert_eq!(place.log().len(), entries + 1);
    let signed = last(&place);
    assert_eq!(signed["act"], "accepted");
    assert_eq!(named_by(&signed), targets);
}

#[test]
fn accept_leaves_out_a_withdrawn_version() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN, MONEY, MONEY_WORDS, &[]);
    let refund = under(&place, RUN, REFUND, REFUND_WORDS, &[]);
    let cents = under(&place, RUN, CENTS, CENTS_WORDS, &[]);
    place.json(&[
        "withdraw",
        &refund,
        "--reason",
        "Said elsewhere.",
        "--provenance",
        "run-1",
    ]);
    place.json(&["accept", "--correlation", RUN, "--key", &ada]);
    assert_eq!(named_by(&last(&place)), [money, cents]);
}

/// An accept takes an id beside a ruling, after it, and one version of an
/// id as it takes several.
#[test]
fn accept_beside_a_ruling_and_of_one_version() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let refund = under(&place, RUN_B, REFUND, REFUND_WORDS, &[]);
    let status = format!(
        "{STATUS}@{}",
        place.proposed(STATUS, "A record never holds its status.")
    );
    place.json(&[
        "accept",
        &status,
        "--correlation",
        RUN_A,
        "--correlation",
        RUN_B,
        "--key",
        &ada,
    ]);
    assert_eq!(named_by(&last(&place)), [status, money, cents, refund]);
}

#[test]
fn accept_of_an_id_with_nothing_that_waits() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    place.json(&["accept", &money, "--key", &ada]);
    let (signatures, before) = (place.keys.signatures(), place.log());
    for id in ["run-z", RUN_A] {
        let outcome = place.run(&["accept", "--correlation", id, "--key", &ada]);
        refused(&outcome, &[id]);
    }
    let outcome = place.run(&["accept", "--waiting", "--correlation", RUN_A]);
    refused(&outcome, &["--waiting", "--correlation"]);
    assert_eq!(place.keys.signatures(), signatures);
    assert_eq!(place.log(), before);
}

/// Each command that boom gives quotes an id that a shell reads. The
/// program's end-to-end test runs such a command through a shell.
#[test]
fn accept_commands_quote_an_id() {
    for (id, argument) in [
        ("run-a", "--correlation run-a"),
        (
            "Ada's refunds; round 2",
            r"--correlation='Ada'\''s refunds; round 2'",
        ),
        ("$(touch ran)", "--correlation='$(touch ran)'"),
        ("-run", "--correlation='-run'"),
    ] {
        let place = Place::new();
        place.made();
        under(&place, id, MONEY, MONEY_WORDS, &[]);
        under(&place, id, CENTS, CENTS_WORDS, &[]);
        let answer = place.json(&["accept", "--waiting"]);
        let command = format!("boom accept {argument} --key <key>");
        assert_eq!(answer["command"], command.as_str());
        assert_eq!(answer["batches"][0]["command"], command.as_str());
    }
}

// The view "Waiting on you" gives an elaboration as one batch

/// `fields` sent as a form of the page to `waiting/act`, answered once the
/// act has ended.
pub(super) fn act_sent(page: &Served, fields: &[(&str, &str)]) -> Response {
    let encoded = |text: &str| -> String {
        text.bytes()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() {
                    char::from(byte).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect()
    };
    let body: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("{}={}", encoded(name), encoded(value)))
        .collect();
    page.send(
        "POST",
        &format!("/{}/waiting/act", page.token),
        &[
            ("Host", &page.host()),
            ("Origin", &format!("http://{}", page.host())),
        ],
        &body.join("&"),
    )
}

/// The section of the batch `at` in `html`.
pub(super) fn section<'a>(html: &'a str, at: &str) -> &'a str {
    let start = html
        .find(&format!("id=\"{at}\">\n<p class=\"hd\""))
        .unwrap_or_else(|| panic!("no batch {at}: {html}"));
    &html[start..start + html[start..].find("</section>").unwrap()]
}

/// The value of each field `name` of the forms in `html`.
pub(super) fn values<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
    let opening = format!("name=\"{name}\" value=\"");
    html.match_indices(&opening)
        .map(|(at, _)| {
            let rest = &html[at + opening.len()..];
            &rest[..rest.find('"').unwrap()]
        })
        .collect()
}

/// A store of ada's, whose key Boom's settings name, with three versions of
/// the id `run-a` that wait: their targets.
fn three_of_run_a(place: &Place) -> [String; 3] {
    let ada = place.made();
    place.settings_key(&ada);
    [
        under(place, RUN_A, MONEY, MONEY_WORDS, &[]),
        under(place, RUN_A, CENTS, CENTS_WORDS, &[]),
        telling(place, RUN_A, STORY, &[], &[]),
    ]
}

#[test]
fn view_gives_an_elaboration_as_one_batch() {
    let place = Place::new();
    let targets = three_of_run_a(&place);
    let page = served(&place, &[STORY]);
    let html = page.at("waiting").body;
    assert_eq!(html.matches("<section class=\"wait ").count(), 1, "{html}");
    let batch = section(&html, "elaboration-run-a");
    assert_eq!(values(batch, "batch"), ["elaboration-run-a"]);
    assert_eq!(values(batch, "pick"), ["elaboration-run-a"]);
    assert_eq!(values(batch, "act"), ["accept", "send-back", "drop"]);
    assert_eq!(values(batch, "version"), targets);
    assert!(batch.contains(TITLE), "{batch}");
    assert!(
        batch.contains(&format!("href=\"/{}/made-in/run-a\"", page.token)),
        "{batch}"
    );
}

#[test]
fn view_accepts_the_whole_elaboration() {
    let place = Place::new();
    let targets = three_of_run_a(&place);
    let page = served(&place, &[STORY]);
    let html = page.at("waiting").body;
    let given = values(&html, "version");
    let mut fields = vec![
        ("batch", "elaboration-run-a"),
        ("back", "/waiting"),
        ("act", "accept"),
        ("reason", ""),
    ];
    fields.extend(given.iter().map(|target| ("version", *target)));
    let (signatures, entries) = (place.keys.signatures(), place.log().len());
    let response = act_sent(&page, &fields);
    assert_eq!(response.status, 303);
    assert_eq!(place.keys.signatures(), signatures + 1);
    assert_eq!(place.log().len(), entries + 1);
    let signed = last(&place);
    assert_eq!(signed["act"], "accepted");
    assert_eq!(named_by(&signed), targets);
}

/// The id is text in the view, whatever it holds, and names the batch's
/// place in an address.
#[test]
fn view_writes_an_id_as_text() {
    let id = "<b>/a?b";
    let place = Place::new();
    let ada = place.made();
    place.settings_key(&ada);
    under(&place, id, MONEY, MONEY_WORDS, &[]);
    under(&place, id, CENTS, CENTS_WORDS, &[]);
    let page = served(&place, &["--correlation", id]);
    let html = page.at("waiting").body;
    assert!(!html.contains("<b>"), "{html}");
    let batch = section(&html, "elaboration-&lt;b&gt;/a?b");
    assert_eq!(values(batch, "batch"), ["elaboration-&lt;b&gt;/a?b"]);
    assert!(
        html.contains("href=\"#elaboration-%3Cb%3E%2Fa%3Fb\""),
        "{html}"
    );
    // An act that lacks a version goes back to that place.
    let response = act_sent(
        &page,
        &[
            ("batch", &format!("elaboration-{id}")),
            ("back", "/waiting"),
            ("act", "accept"),
            ("reason", ""),
        ],
    );
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/waiting#elaboration-%3Cb%3E%2Fa%3Fb", page.token).as_str())
    );
}

/// A version proposed after the page was drawn: the accept of the form asks
/// no key, and the batch's place says once that its versions changed, with
/// the reason typed and a form of the three.
#[test]
fn view_signs_no_version_that_its_form_did_not_give() {
    let place = Place::new();
    let ada = place.made();
    place.settings_key(&ada);
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let page = served(&place, &["--correlation", RUN_A]);
    assert_eq!(
        values(&page.at("waiting").body, "version"),
        [&money, &cents]
    );
    let refund = under(&place, RUN_A, REFUND, REFUND_WORDS, &[]);
    let (signatures, before) = (place.keys.signatures(), place.log());
    let response = act_sent(
        &page,
        &[
            ("batch", "elaboration-run-a"),
            ("back", "/waiting"),
            ("act", "accept"),
            ("reason", "Kept as I typed it."),
            ("version", &money),
            ("version", &cents),
        ],
    );
    assert_eq!(response.status, 303);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/waiting#elaboration-run-a", page.token).as_str())
    );
    assert_eq!(place.keys.signatures(), signatures);
    assert_eq!(place.log(), before);
    let html = page.at("waiting").body;
    assert!(html.contains("The batch's versions changed."), "{html}");
    assert!(html.contains("Kept as I typed it."), "{html}");
    assert_eq!(
        values(section(&html, "elaboration-run-a"), "version"),
        [&money, &cents, &refund]
    );
    let html = page.at("waiting").body;
    assert!(!html.contains("The batch's versions changed."), "{html}");
}

/// An elaboration stands in the one command for every batch, after the
/// rulings.
#[test]
fn view_gives_an_elaboration_in_the_command_for_every_batch() {
    let place = Place::new();
    place.made();
    under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let status = place.proposed(STATUS, "A record never holds its status.");
    let command = format!("boom accept {STATUS}@{status} --correlation run-a --key");
    let answer = place.json(&["accept", "--waiting"]);
    let given = answer["command"].as_str().unwrap();
    assert!(given.starts_with(&command), "{given}");
    let html = served(&place, &["--correlation", RUN_A]).at("waiting").body;
    assert!(html.contains(&command), "{html}");
}

// The page of a correlation id gives its batch

#[test]
fn page_of_an_elaboration_that_waits() {
    let place = Place::new();
    let ada = place.made();
    place.settings_key(&ada);
    let refund = under(&place, RUN_A, REFUND, REFUND_WORDS, &[]);
    place.json(&["accept", &refund, "--key", &ada]);
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &[]);
    let page = served(&place, &["--correlation", RUN_A]);
    assert!(
        page.url
            .ends_with(&format!("/{}/made-in/run-a", page.token)),
        "{}",
        page.url
    );
    let html = page.at("made-in/run-a").body;
    for (target, status) in [
        (&refund, "accepted"),
        (&money, "proposed"),
        (&cents, "proposed"),
    ] {
        let link = format!("<a href=\"/{}/claims/{target}\">", page.token);
        let at = html
            .find(&link)
            .unwrap_or_else(|| panic!("{target}: {html}"));
        let row = &html[at..at + html[at..].find("</li>").unwrap()];
        assert!(row.contains(status), "{row}");
    }
    assert_eq!(html.matches("<form class=\"round\"").count(), 1, "{html}");
    let given = values(&html, "version");
    assert_eq!(given, [&money, &cents]);
    // The page of a version in the batch links there.
    let of_money = page.at(&format!("claims/{money}")).body;
    assert!(
        of_money.contains("It waits with its elaboration"),
        "{of_money}"
    );
    let of_refund = page.at(&format!("claims/{refund}")).body;
    assert!(
        !of_refund.contains("It waits with its elaboration"),
        "{of_refund}"
    );
    // Its form accepts the two, and comes back to the page.
    let response = act_sent(
        &page,
        &[
            ("batch", "elaboration-run-a"),
            ("back", values(&html, "back")[0]),
            ("act", "accept"),
            ("reason", ""),
            ("version", &money),
            ("version", &cents),
        ],
    );
    assert_eq!(response.status, 303);
    assert_eq!(named_by(&last(&place)), [money, cents]);
    let after = page.at("made-in/run-a");
    assert_eq!(after.status, 200);
    assert!(!after.body.contains("<form class=\"round\""));
}

#[test]
fn page_of_an_id_that_no_version_carries() {
    let place = Place::new();
    place.made();
    let outcome = place.run(&["page", "--correlation", "run-z", "--no-open"]);
    refused(&outcome, &["run-z"]);
}

/// `boom page --correlation` takes no claim and no `--view`.
#[test]
fn page_of_an_id_takes_no_other_page() {
    let place = Place::new();
    place.made();
    under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    for beside in [&[MONEY][..], &["--view", "the-book"]] {
        let mut args = vec!["page", "--correlation", RUN_A, "--no-open"];
        args.extend(beside);
        refused(&place.run(&args), &["--correlation"]);
    }
}
