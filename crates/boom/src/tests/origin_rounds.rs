//! `boom rounds`: each round of an origin that ended after a reader's
//! position, the round that goes on, and the position that the reader
//! saves next
//! (boom-rounds-gives-the-rounds-of-an-origin-after-a-readers-position,
//! a-round-of-an-origin-ends-when-none-of-its-versions-waits).

use super::support;

use serde_json::{json, Value};
use support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const MONEY: &str = "money-has-currency";
const ORIGIN: &str = "elaboration:boom/the-talk";
const OTHER: &str = "elaboration:boom/another-talk";
const DRIVE: &str = "Say what a drive is.";

/// The number of the log's last entry.
fn head(place: &Place) -> u64 {
    place.log().last().unwrap()["number"].as_u64().unwrap()
}

/// An agent's proposal of the invariant `name` from `origin`, with
/// `extra`: its target.
fn proposed(place: &Place, name: &str, statement: &str, origin: &str, extra: &[&str]) -> String {
    let mut args = vec![
        "propose",
        "invariant",
        name,
        statement,
        "--origin",
        origin,
        "--provenance",
        "run-1",
    ];
    args.extend(extra);
    let answer = place.json(&args);
    format!("{name}@{}", answer["version"].as_str().unwrap())
}

fn withdrawn(place: &Place, target: &str) {
    place.json(&[
        "withdraw",
        target,
        "--reason",
        "A duplicate.",
        "--provenance",
        "run-1",
    ]);
}

/// `boom rounds --origin <origin> --after <after> --json`.
fn rounds(place: &Place, origin: &str, after: u64) -> Value {
    place.json(&["rounds", "--origin", origin, "--after", &after.to_string()])
}

/// The first and the last entry of each round of an answer.
fn places(answer: &Value) -> Vec<(u64, u64)> {
    answer["rounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|round| {
            (
                round["began_in"].as_u64().unwrap(),
                round["ended_in"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// A round of an accept and a send back: a narrative and a ruling of
/// `ORIGIN`, the ruling accepted, the narrative sent back with one note.
/// Gives ada's key, the narrative's target, the ruling's, the note, and
/// the round's first and last entry.
fn an_accept_and_a_send_back(place: &Place) -> (String, String, String, String, (u64, u64)) {
    let ada = place.made();
    let story = place.narrative(NAME, "Boom, end to end", NARRATIVE, &["--origin", ORIGIN]);
    let story = format!("{NAME}@{}", story["version"].as_str().unwrap());
    let began = head(place);
    let money = proposed(
        place,
        MONEY,
        "Every amount names its currency.",
        ORIGIN,
        &[],
    );
    let note = place.noted(&story, 2, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    place.json(&["accept", &money, "--key", &ada]);
    place.json(&["reject", &story, "--send-back", "--key", &ada]);
    let ended = head(place);
    (ada, story, money, note, (began, ended))
}

#[test]
fn a_round_of_an_accept_and_a_send_back() {
    let place = Place::new();
    let (_, story, money, note, (began, ended)) = an_accept_and_a_send_back(&place);
    let before = place.log();
    let answer = rounds(&place, ORIGIN, 0);
    let version = story.split_once('@').unwrap().1;
    let at = answer["rounds"][0]["acts"][0]["at"].clone();
    assert!(at.is_u64(), "{answer}");
    assert_eq!(
        answer,
        json!({
            "format": "boom-rounds/1",
            "origin": ORIGIN,
            "after": 0,
            "head": ended,
            "stopped": null,
            "rounds": [{
                "began_in": began,
                "ended_in": ended,
                "ended": "sent_back",
                "acts": [
                    {"act": "accepted", "entry": ended - 1, "person": "ada", "at": at,
                     "reason": null, "versions": [money], "notes": []},
                    {"act": "sent_back", "entry": ended, "person": "ada", "at": at,
                     "reason": null, "versions": [story],
                     "notes": [{"note": note, "claim": NAME, "version": version,
                                "paragraph": 2, "selected": null, "words": DRIVE}]},
                ],
            }],
            "waits": null,
        })
    );
    assert_eq!(place.log(), before);
    // `boom wait` gives the same round, act for act.
    let outcome = place.run(&["wait", "--origin", ORIGIN, "--json"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let waited: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(waited["ended"], answer["rounds"][0]["ended"]);
    assert_eq!(waited["acts"], answer["rounds"][0]["acts"]);
}

/// Three rounds that ended and one that goes on, with an entry of no
/// round after each: a reader at each entry of the log gets the rounds
/// that ended after it, and the round that goes on.
#[test]
fn three_ended_rounds_and_one_that_waits_from_each_position() {
    let place = Place::new();
    let (ada, _, _, _, first) = an_accept_and_a_send_back(&place);
    place.proposed("of-no-origin", "A claim of no origin.");
    // The second: a version that its author withdraws.
    let target = proposed(&place, "a-second", "It is the second.", ORIGIN, &[]);
    let began = head(&place);
    withdrawn(&place, &target);
    let second = (began, head(&place));
    // The third: a draft that its author replaces, and its newer draft
    // dropped. The newer draft keeps the round.
    let draft = proposed(&place, "a-third", "It is the third.", ORIGIN, &[]);
    let began = head(&place);
    let base = draft.split_once('@').unwrap().1;
    let newer = proposed(
        &place,
        "a-third",
        "It is the newer third.",
        ORIGIN,
        &["--amends", base],
    );
    place.json(&["reject", &newer, "--drop", "--key", &ada]);
    let third = (began, head(&place));
    // The one that goes on.
    let waits = proposed(&place, "a-fourth", "It is the fourth.", ORIGIN, &[]);
    let fourth = head(&place);
    place.proposed("of-no-origin-too", "Another claim of no origin.");
    let head = head(&place);

    let all = [first, second, third];
    for after in 0..=head {
        let answer = rounds(&place, ORIGIN, after);
        let expected: Vec<(u64, u64)> = all
            .iter()
            .copied()
            .filter(|(_, ended)| *ended > after)
            .collect();
        assert_eq!(places(&answer), expected, "after {after}: {answer}");
        assert_eq!(
            answer["waits"],
            json!({"began_in": fourth, "versions": [waits]}),
            "after {after}"
        );
        assert_eq!(answer["head"], head, "after {after}");
    }
    let answer = rounds(&place, ORIGIN, 0);
    let ends: Vec<&str> = answer["rounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|round| round["ended"].as_str().unwrap())
        .collect();
    assert_eq!(ends, ["sent_back", "dropped", "dropped"]);
    let withdrawal = &answer["rounds"][1]["acts"][0];
    assert_eq!(withdrawal["act"], "withdrawn");
    assert_eq!(withdrawal["person"], Value::Null);
    assert_eq!(withdrawal["reason"], "A duplicate.");
    let acts = answer["rounds"][2]["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 1, "{answer}");
    assert_eq!(acts[0]["act"], "dropped");
    assert_eq!(acts[0]["versions"], json!([newer]));
}

/// A newer draft of another origin ends the round of the draft's origin,
/// and starts one of its own.
#[test]
fn a_draft_replaced_from_another_origin() {
    let place = Place::new();
    place.made();
    let draft = proposed(&place, MONEY, "An amount has a currency.", ORIGIN, &[]);
    let began = head(&place);
    let base = draft.split_once('@').unwrap().1;
    let newer = proposed(
        &place,
        MONEY,
        "Every amount names its currency.",
        OTHER,
        &["--amends", base],
    );
    let answer = rounds(&place, ORIGIN, 0);
    assert_eq!(places(&answer), [(began, began + 1)]);
    assert_eq!(answer["rounds"][0]["ended"], "dropped");
    assert_eq!(answer["rounds"][0]["acts"][0]["act"], "superseded");
    assert_eq!(answer["waits"], Value::Null);
    let other = rounds(&place, OTHER, 0);
    assert_eq!(other["rounds"], json!([]));
    assert_eq!(
        other["waits"],
        json!({"began_in": began + 1, "versions": [newer]})
    );
}

#[test]
fn an_origin_that_no_version_names() {
    let place = Place::new();
    place.made();
    let answer = rounds(&place, ORIGIN, 0);
    assert_eq!(answer["rounds"], json!([]));
    assert_eq!(answer["waits"], Value::Null);
    assert_eq!(answer["head"], 1);
    let outcome = place.run(&["rounds", "--origin", ORIGIN]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(
        outcome.stdout,
        format!("No round of {ORIGIN} ended after entry 0.\nhead: 1\n")
    );
}

#[test]
fn the_rounds_said() {
    let place = Place::new();
    let (_, story, money, note, (began, ended)) = an_accept_and_a_send_back(&place);
    let next = proposed(&place, "the-next", "It is the next.", ORIGIN, &[]);
    let outcome = place.run(&["rounds", "--origin", ORIGIN]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(
        outcome.stdout,
        format!(
            "entries {began} to {ended}: the round on {ORIGIN} ended: sent back.\n\
             accepted by ada in entry {}: {money}\n\
             sent back by ada in entry {ended}: {story}\n  \
             note {note} on {story}, paragraph 2: {DRIVE}\n\
             from entry {next_entry}: the round on {ORIGIN} goes on: {next} waits.\n\
             head: {next_entry}\n",
            ended - 1,
            next_entry = ended + 1,
        )
    );
}

/// One case for each refusal of `boom rounds`'s input, each answer
/// compared whole (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_boom_rounds_input() {
    let place = Place::new();
    place.made();
    let cases: [(&str, &[&str], &str); 3] = [
        (
            "a position after the log",
            &["--origin", ORIGIN, "--after", "24"],
            "boom: refused: --after 24 names an entry after the log: the log ends at entry 1\n",
        ),
        (
            "a position that is not a number",
            &["--origin", ORIGIN, "--after", "twelve"],
            "boom: refused: error: invalid value 'twelve' for '--after <ENTRY>': --after is the number of an entry, a whole number of 0 or more: twelve is not\n\nFor more information, try '--help'.\n",
        ),
        (
            "an origin of another form",
            &["--origin", "the-talk"],
            "boom: refused: boom rounds --origin names an elaboration, elaboration:<repository>/<name>, or a file in a commit, git:<repository>@<commit>:<path>: the-talk is neither\n",
        ),
    ];
    let before = place.log();
    let mut failures = Vec::new();
    for (what, args, says) in cases {
        let mut all = vec!["rounds"];
        all.extend(args);
        let outcome = place.run(&all);
        if outcome.code != 2 || outcome.stderr != says {
            failures.push(format!(
                "{what}: exit {} saying {:?}, not exit 2 saying {says:?}",
                outcome.code, outcome.stderr
            ));
        }
    }
    assert_eq!(place.log(), before);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
