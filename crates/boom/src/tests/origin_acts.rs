//! `boom acts`: each act on an origin's versions after a reader's
//! position, the versions that wait, and the position that the reader
//! saves next
//! (boom-acts-gives-each-act-on-an-origins-versions-after-a-readers-position).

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

/// The version of the target `target`.
fn version_of(target: &str) -> &str {
    target.split_once('@').unwrap().1
}

/// The narrative `boom-end-to-end` proposed from `ORIGIN`: its target.
fn story(place: &Place) -> String {
    let story = place.narrative(NAME, "Boom, end to end", NARRATIVE, &["--origin", ORIGIN]);
    format!("{NAME}@{}", story["version"].as_str().unwrap())
}

/// ada's note on a paragraph of `target`: its name.
fn noted(place: &Place, target: &str, paragraph: u64, words: &str) -> String {
    place.noted(target, paragraph, words)["note"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// `boom acts --origin <origin> --after <after> --json`.
fn acts(place: &Place, origin: &str, after: u64) -> Value {
    place.json(&["acts", "--origin", origin, "--after", &after.to_string()])
}

/// The entry of each act of an answer.
fn entries(answer: &Value) -> Vec<u64> {
    answer["acts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|act| act["entry"].as_u64().unwrap())
        .collect()
}

/// The name of each note of an act.
fn notes(act: &Value) -> Vec<&str> {
    act["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| note["note"].as_str().unwrap())
        .collect()
}

/// A person sends one version of three back and leaves two: the act is
/// there at once, while `boom wait` waits for the two.
#[test]
fn one_version_of_three_sent_back() {
    let place = Place::new();
    let ada = place.made();
    let story = story(&place);
    let second = proposed(&place, "a-second", "It is the second.", ORIGIN, &[]);
    let third = proposed(&place, "a-third", "It is the third.", ORIGIN, &[]);
    let note = noted(&place, &story, 2, DRIVE);
    place.json(&["reject", &story, "--send-back", "--key", &ada]);
    let before = place.log();
    let head = head(&place);
    let answer = acts(&place, ORIGIN, 0);
    let at = answer["acts"][0]["at"].clone();
    assert!(at.is_u64(), "{answer}");
    assert_eq!(
        answer,
        json!({
            "format": "boom-acts/1",
            "origin": ORIGIN,
            "correlation": null,
            "after": 0,
            "head": head,
            "stopped": null,
            "acts": [{
                "act": "sent_back", "entry": head, "person": "ada", "at": at,
                "reason": null, "versions": [story],
                "notes": [{"note": note, "claim": NAME, "version": version_of(&story),
                           "correlation": null,
                           "paragraph": 2, "selected": null, "words": DRIVE}],
            }],
            "waits": [second, third],
        })
    );
    assert_eq!(place.log(), before);
    let outcome = place.run(&["wait", "--origin", ORIGIN, "--timeout", "1s", "--json"]);
    assert_eq!(outcome.code, 5, "{outcome:?}");

    let outcome = place.run(&["acts", "--origin", ORIGIN]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(
        outcome.stdout,
        format!(
            "sent back by ada in entry {head}: {story}\n  \
             note {note} on {story}, paragraph 2: {DRIVE}\n\
             waits: {second}, {third}\n\
             head: {head}\n"
        )
    );
}

/// `boom wait` gives the acts of its round as `boom acts` gives them.
#[test]
fn the_acts_of_a_round_in_the_form_of_boom_wait() {
    let place = Place::new();
    let ada = place.made();
    let story = story(&place);
    let money = proposed(
        &place,
        MONEY,
        "Every amount names its currency.",
        ORIGIN,
        &[],
    );
    noted(&place, &story, 2, DRIVE);
    place.json(&["accept", &money, "--key", &ada]);
    place.json(&[
        "reject",
        &story,
        "--send-back",
        "--reason",
        "Say more.",
        "--key",
        &ada,
    ]);
    let answer = acts(&place, ORIGIN, 0);
    assert_eq!(answer["acts"].as_array().unwrap().len(), 2, "{answer}");
    assert_eq!(answer["acts"][1]["reason"], "Say more.");
    assert_eq!(answer["waits"], json!([]));
    let outcome = place.run(&["wait", "--origin", ORIGIN, "--json"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let waited: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(waited["acts"], answer["acts"]);
}

/// An accept, a withdrawal and a drop, with an entry of no origin among
/// them and a version that waits: a reader at each entry of the log gets
/// the acts after it.
#[test]
fn a_reader_at_each_position() {
    let place = Place::new();
    let ada = place.made();
    let first = proposed(&place, "a-first", "It is the first.", ORIGIN, &[]);
    place.json(&["accept", &first, "--key", &ada]);
    let accepted = head(&place);
    place.proposed("of-no-origin", "A claim of no origin.");
    let second = proposed(&place, "a-second", "It is the second.", ORIGIN, &[]);
    place.json(&[
        "withdraw",
        &second,
        "--reason",
        "A duplicate.",
        "--provenance",
        "run-1",
    ]);
    let withdrawn = head(&place);
    // A draft that its author replaces: the newer draft of the same origin
    // closes nothing.
    let draft = proposed(&place, "a-third", "It is the third.", ORIGIN, &[]);
    let newer = proposed(
        &place,
        "a-third",
        "It is the newer third.",
        ORIGIN,
        &["--amends", version_of(&draft)],
    );
    let answer = acts(&place, ORIGIN, withdrawn);
    assert_eq!(answer["acts"], json!([]), "{answer}");
    assert_eq!(answer["waits"], json!([newer]));
    place.json(&["reject", &newer, "--drop", "--key", &ada]);
    let dropped = head(&place);
    let waits = proposed(&place, "a-fourth", "It is the fourth.", ORIGIN, &[]);
    let head = head(&place);

    for after in 0..=head {
        let answer = acts(&place, ORIGIN, after);
        let expected: Vec<u64> = [accepted, withdrawn, dropped]
            .into_iter()
            .filter(|entry| *entry > after)
            .collect();
        assert_eq!(entries(&answer), expected, "after {after}: {answer}");
        assert_eq!(answer["waits"], json!([waits]), "after {after}");
        assert_eq!(answer["head"], head, "after {after}");
    }
    let answer = acts(&place, ORIGIN, 0);
    let withdrawal = &answer["acts"][1];
    assert_eq!(withdrawal["act"], "withdrawn");
    assert_eq!(withdrawal["person"], Value::Null);
    assert_eq!(withdrawal["reason"], "A duplicate.");
    assert_eq!(withdrawal["versions"], json!([second]));
    assert_eq!(answer["acts"][2]["act"], "dropped");
    assert_eq!(answer["acts"][2]["versions"], json!([newer]));
}

/// One send back over two origins, with a note on each: each origin reads
/// its own version and its own note.
#[test]
fn one_act_over_two_origins() {
    let place = Place::new();
    let ada = place.made();
    let story = story(&place);
    let money = proposed(
        &place,
        MONEY,
        "Every amount names its currency.",
        OTHER,
        &[],
    );
    let on_story = noted(&place, &story, 2, DRIVE);
    let on_money = noted(&place, &money, 0, "Say which amounts.");
    place.json(&["reject", &story, &money, "--send-back", "--key", &ada]);
    let entry = head(&place);
    for (origin, target, note) in [(ORIGIN, &story, &on_story), (OTHER, &money, &on_money)] {
        let answer = acts(&place, origin, 0);
        assert_eq!(entries(&answer), [entry], "{answer}");
        let act = &answer["acts"][0];
        assert_eq!(act["act"], "sent_back");
        assert_eq!(act["versions"], json!([target]));
        assert_eq!(notes(act), [note.as_str()]);
        assert_eq!(answer["waits"], json!([]));
    }
}

/// A note on the first draft, written once its newer draft waits, comes
/// with the send back of the newer draft.
#[test]
fn a_note_on_an_older_draft() {
    let place = Place::new();
    let ada = place.made();
    let draft = proposed(&place, MONEY, "An amount has a currency.", ORIGIN, &[]);
    let newer = proposed(
        &place,
        MONEY,
        "Every amount names its currency.",
        ORIGIN,
        &["--amends", version_of(&draft)],
    );
    let note = noted(&place, &draft, 0, "Which currency?");
    place.json(&["reject", &newer, "--send-back", "--key", &ada]);
    let answer = acts(&place, ORIGIN, 0);
    assert_eq!(answer["acts"].as_array().unwrap().len(), 1, "{answer}");
    let act = &answer["acts"][0];
    assert_eq!(act["versions"], json!([newer]));
    assert_eq!(notes(act), [note.as_str()]);
    assert_eq!(act["notes"][0]["version"], version_of(&draft));
}

/// A newer draft of another origin is an act on the draft's origin, and a
/// version that waits of its own.
#[test]
fn a_draft_replaced_from_another_origin() {
    let place = Place::new();
    place.made();
    let draft = proposed(&place, MONEY, "An amount has a currency.", ORIGIN, &[]);
    let newer = proposed(
        &place,
        MONEY,
        "Every amount names its currency.",
        OTHER,
        &["--amends", version_of(&draft)],
    );
    let answer = acts(&place, ORIGIN, 0);
    assert_eq!(entries(&answer), [head(&place)]);
    assert_eq!(answer["acts"][0]["act"], "superseded");
    assert_eq!(answer["acts"][0]["versions"], json!([draft]));
    assert_eq!(answer["waits"], json!([]));
    let other = acts(&place, OTHER, 0);
    assert_eq!(other["acts"], json!([]));
    assert_eq!(other["waits"], json!([newer]));
}

#[test]
fn an_origin_that_no_version_names() {
    let place = Place::new();
    place.made();
    let answer = acts(&place, ORIGIN, 0);
    assert_eq!(answer["acts"], json!([]));
    assert_eq!(answer["waits"], json!([]));
    assert_eq!(answer["head"], 1);
    let outcome = place.run(&["acts", "--origin", ORIGIN]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(
        outcome.stdout,
        format!("No act on {ORIGIN} after entry 0.\nhead: 1\n")
    );
}

/// The read of an origin's versions goes through the index of the edges'
/// origins, not over every edge of the store.
#[test]
fn the_versions_of_an_origin_are_read_through_an_index() {
    let fold = super::fold::Fold::new();
    let details: Vec<String> = fold
        .tables
        .prepare(&format!(
            "EXPLAIN QUERY PLAN {}",
            boom_judge::round::VERSIONS_OF_ORIGIN
        ))
        .unwrap()
        .query_map([ORIGIN], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(
        details
            .iter()
            .any(|detail| detail.starts_with("SEARCH edges USING INDEX edges_origin")),
        "{details:?}"
    );
}

/// One case for each refusal of `boom acts`'s input, each answer
/// compared whole (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_boom_acts_input() {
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
            "boom: refused: boom acts --origin names an elaboration, elaboration:<repository>/<name>, or a file in a commit, git:<repository>@<commit>:<path>: the-talk is neither\n",
        ),
    ];
    let before = place.log();
    let mut failures = Vec::new();
    for (what, args, says) in cases {
        let mut all = vec!["acts"];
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
