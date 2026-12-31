//! `boom wait`: it reads the store until the person's round on a
//! version, or on each version of an origin, ends, and gives what ended
//! it to the tool that runs the work
//! (boom-wait-returns-when-the-persons-round-ends,
//! a-round-of-an-origin-ends-when-none-of-its-versions-waits).

use super::support;

use std::time::Duration;

use serde_json::{json, Value};
use support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const MONEY: &str = "money-has-currency";
const ORIGIN: &str = "elaboration:boom/the-round";
const DRIVE: &str = "Say what a drive is.";

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// A place whose `boom wait` reads the store every 10 milliseconds.
fn place() -> Place {
    let mut place = Place::new();
    place.env.wait_poll = Duration::from_millis(10);
    place
}

/// `boom wait <args>` on the place's store, its outcome.
fn wait(place: &Place, args: &[&str]) -> boom::cli::Outcome {
    let mut all = vec!["wait"];
    all.extend(args);
    place.run(&all)
}

/// `boom wait <args> --json`, its exit code and its answer.
fn wait_json(place: &Place, args: &[&str]) -> (u8, Value) {
    let mut all = args.to_vec();
    all.push("--json");
    let outcome = wait(place, &all);
    let answer = serde_json::from_str(&outcome.stdout)
        .unwrap_or_else(|error| panic!("{error}: {outcome:?}"));
    (outcome.code, answer)
}

/// `boom wait <args> --json` started in a thread of its own, on the
/// place's store, which reads it while the test acts.
fn waiting(place: &Place, args: &[&str]) -> std::thread::JoinHandle<(u8, Value)> {
    let mut all: Vec<String> = vec!["wait".to_owned()];
    all.extend(args.iter().map(|arg| (*arg).to_owned()));
    all.extend(["--json".to_owned(), "--store".to_owned(), place.store_arg()]);
    let env = place.env.clone();
    let keys = place.dir.path().join("keys");
    let handle = std::thread::spawn(move || {
        let keys = support::SoftKeys::new(&keys);
        let outcome = boom::cli::run(all.iter().map(String::as_str), &keys, &env);
        let answer = serde_json::from_str(&outcome.stdout)
            .unwrap_or_else(|error| panic!("{error}: {outcome:?}"));
        (outcome.code, answer)
    });
    // It reads the store and waits before the test acts.
    std::thread::sleep(Duration::from_millis(200));
    assert!(!handle.is_finished(), "boom wait ended before the act");
    handle
}

/// ada's store with `money-has-currency` proposed, giving ada's key and
/// its version.
fn one_ruling(place: &Place) -> (String, String) {
    let ada = place.made();
    let money = place.proposed(MONEY, "Every amount names its currency.");
    (ada, money)
}

/// ada's store with the narrative `boom-end-to-end` proposed, giving
/// ada's key and its version.
fn one_narrative(place: &Place, extra: &[&str]) -> (String, String) {
    let ada = place.made();
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, extra));
    (ada, story)
}

/// The one act of a round's answer.
fn one_act(answer: &Value) -> &Value {
    let acts = answer["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 1, "{answer}");
    &acts[0]
}

#[test]
fn a_version_accepted_already() {
    let place = place();
    let (ada, money) = one_ruling(&place);
    place.accepted(MONEY, &money, &ada);
    let target = format!("{MONEY}@{money}");
    let (code, answer) = wait_json(&place, &[&target]);
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["format"], "boom-wait/1");
    assert_eq!(answer["version"], target.as_str());
    assert_eq!(answer["origin"], Value::Null);
    assert_eq!(answer["ended"], "accepted");
    let act = one_act(&answer);
    assert_eq!(act["act"], "accepted");
    assert_eq!(act["person"], "ada");
    assert_eq!(act["versions"], json!([target]));
    assert_eq!(answer["waiting"], json!([]));
}

#[test]
fn the_person_accepts_while_boom_wait_waits() {
    let place = place();
    let (ada, money) = one_ruling(&place);
    let target = format!("{MONEY}@{money}");
    let handle = waiting(&place, &[&target]);
    place.accepted(MONEY, &money, &ada);
    let (code, answer) = handle.join().unwrap();
    assert_eq!(code, 0, "{answer}");
    let act = one_act(&answer);
    assert_eq!(act["act"], "accepted");
    assert_eq!(act["person"], "ada");
}

#[test]
fn an_accept_while_boom_wait_waits_with_no_boom_host() {
    let place = place();
    let (ada, money) = one_ruling(&place);
    let target = format!("{MONEY}@{money}");
    let before = place.log().len();
    let handle = waiting(&place, &[&target]);
    let outcome = place.run(&["accept", &target, "--key", &ada]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let (code, _) = handle.join().unwrap();
    assert_eq!(code, 0);
    let acts: Vec<String> = place.acts();
    assert_eq!(acts.len(), before + 1, "{acts:?}");
    assert_eq!(acts.last().unwrap(), "accepted");
}

#[test]
fn a_newer_draft() {
    let place = place();
    let (ada, v1) = one_ruling(&place);
    let v2 = place.amended(MONEY, "Each amount names its currency.", &v1);
    place.json(&["reject", &format!("{MONEY}@{v2}"), "--drop", "--key", &ada]);
    let (code, answer) = wait_json(&place, &[&format!("{MONEY}@{v1}")]);
    assert_eq!(code, 4, "{answer}");
    assert_eq!(answer["ended"], "dropped");
    let act = one_act(&answer);
    assert_eq!(act["act"], "dropped");
    assert_eq!(act["versions"], json!([format!("{MONEY}@{v2}")]));
}

/// ada's store with a narrative and a ruling that name the origin
/// `elaboration:boom/the-round`, and ada's note on the narrative's
/// paragraph 2: giving ada's key, the narrative's version, the ruling's
/// and the note.
fn one_origin(place: &Place) -> (String, String, String, String) {
    let (ada, story) = one_narrative(place, &["--origin", ORIGIN]);
    let money = version(&place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Every amount names its currency.",
        "--origin",
        ORIGIN,
        "--provenance",
        "run-1",
    ]));
    let note = place.noted(&format!("{NAME}@{story}"), 2, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    (ada, story, money, note)
}

#[test]
fn the_rounds_of_an_origin() {
    let place = place();
    let (ada, story, money, note) = one_origin(&place);
    // Two batches of one origin: the ruling accepted, the narrative waits.
    place.accepted(MONEY, &money, &ada);
    let (code, answer) = wait_json(&place, &["--origin", ORIGIN, "--timeout", "1s"]);
    assert_eq!(code, 5, "{answer}");
    assert_eq!(answer["origin"], ORIGIN);
    assert_eq!(answer["waiting"], json!([format!("{NAME}@{story}")]));
    // The round ends on its last version.
    place.json(&[
        "reject",
        &format!("{NAME}@{story}"),
        "--send-back",
        "--key",
        &ada,
    ]);
    let (code, answer) = wait_json(&place, &["--origin", ORIGIN]);
    assert_eq!(code, 3, "{answer}");
    assert_eq!(answer["ended"], "sent_back");
    let acts = answer["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 2, "{answer}");
    assert_eq!(acts[0]["act"], "accepted");
    assert_eq!(acts[0]["versions"], json!([format!("{MONEY}@{money}")]));
    assert_eq!(acts[1]["act"], "sent_back");
    assert_eq!(acts[1]["versions"], json!([format!("{NAME}@{story}")]));
    assert_eq!(acts[1]["notes"][0]["note"], note.as_str());
    // The next round: the narrative's next version answers the note.
    let next = version(&place.narrative(
        NAME,
        TITLE,
        &format!("{NARRATIVE}\nA drive is a store with its runner.\n"),
        &[
            "--amends",
            &story,
            "--origin",
            ORIGIN,
            "--answers",
            &format!("{note}=Paragraph 6 says it."),
        ],
    ));
    place.accepted(NAME, &next, &ada);
    let (code, answer) = wait_json(&place, &["--origin", ORIGIN]);
    assert_eq!(code, 0, "{answer}");
    let act = one_act(&answer);
    assert_eq!(act["act"], "accepted");
    assert_eq!(act["versions"], json!([format!("{NAME}@{next}")]));
}

#[test]
fn an_accept_and_a_drop_of_one_origin() {
    let place = place();
    let (ada, story, money, _) = one_origin(&place);
    place.accepted(MONEY, &money, &ada);
    place.json(&[
        "reject",
        &format!("{NAME}@{story}"),
        "--drop",
        "--key",
        &ada,
    ]);
    let (code, answer) = wait_json(&place, &["--origin", ORIGIN]);
    assert_eq!(code, 0, "{answer}");
    assert_eq!(answer["ended"], "accepted");
    let acts = answer["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 2, "{answer}");
    assert_eq!(acts[0]["act"], "accepted");
    assert_eq!(acts[1]["act"], "dropped");
}

/// One accept of the two batches of one origin ends its round with one
/// act, which closed both.
#[test]
fn one_act_on_two_batches_of_one_origin() {
    let place = place();
    let (ada, story, money, _) = one_origin(&place);
    let (story, money) = (format!("{NAME}@{story}"), format!("{MONEY}@{money}"));
    place.json(&["accept", &money, &story, "--key", &ada]);
    let (code, answer) = wait_json(&place, &["--origin", ORIGIN]);
    assert_eq!(code, 0, "{answer}");
    let act = one_act(&answer);
    assert_eq!(act["act"], "accepted");
    // In the order proposed, whatever the order of the act.
    assert_eq!(act["versions"], json!([story, money]));
}

/// One send back of two batches of two origins ends the round of each: each
/// gives the one act with its own version alone, and with the note on its
/// own claim alone (boom-wait-returns-when-the-persons-round-ends@c621cf291eae).
#[test]
fn one_act_on_two_batches_of_two_origins() {
    const OTHER: &str = "elaboration:boom/the-other-round";
    let place = place();
    let (ada, story) = one_narrative(&place, &["--origin", ORIGIN]);
    let money = version(&place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Every amount names its currency.",
        "--origin",
        OTHER,
        "--provenance",
        "run-1",
    ]));
    let (story, money) = (format!("{NAME}@{story}"), format!("{MONEY}@{money}"));
    place.noted(&story, 2, DRIVE);
    place.noted(&money, 0, "Say which amounts.");
    place.json(&["reject", &story, &money, "--send-back", "--key", &ada]);
    let entry = place.log().last().unwrap()["number"].clone();
    for (origin, target, claim) in [(ORIGIN, &story, NAME), (OTHER, &money, MONEY)] {
        let (code, answer) = wait_json(&place, &["--origin", origin]);
        assert_eq!(code, 3, "{answer}");
        let act = one_act(&answer);
        assert_eq!(act["act"], "sent_back");
        assert_eq!(act["entry"], entry);
        assert_eq!(act["versions"], json!([target]));
        let claims: Vec<&Value> = act["notes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|note| &note["claim"])
            .collect();
        assert_eq!(claims, [claim]);
    }
}

#[test]
fn a_send_back() {
    let place = place();
    let (ada, story) = one_narrative(&place, &[]);
    let target = format!("{NAME}@{story}");
    place.json(&[
        "reject",
        &target,
        "--send-back",
        "--reason",
        "Say more.",
        "--key",
        &ada,
    ]);
    assert_eq!(wait(&place, &[&target]).code, 3);
}

#[test]
fn a_drop() {
    let place = place();
    let (ada, story) = one_narrative(&place, &[]);
    let target = format!("{NAME}@{story}");
    place.json(&["reject", &target, "--drop", "--key", &ada]);
    assert_eq!(wait(&place, &[&target]).code, 4);
}

#[test]
fn a_withdrawal() {
    let place = place();
    let (_, story) = one_narrative(&place, &[]);
    let target = format!("{NAME}@{story}");
    place.json(&[
        "withdraw",
        &target,
        "--reason",
        "A duplicate.",
        "--provenance",
        "run-1",
    ]);
    let (code, answer) = wait_json(&place, &[&target]);
    assert_eq!(code, 4, "{answer}");
    assert_eq!(answer["ended"], "dropped");
    let act = one_act(&answer);
    assert_eq!(act["act"], "withdrawn");
    assert_eq!(act["reason"], "A duplicate.");
    assert_eq!(act["person"], Value::Null);
}

#[test]
fn a_reject_that_says_neither() {
    let place = place();
    let (ada, story) = one_narrative(&place, &[]);
    let target = format!("{NAME}@{story}");
    place.json(&["reject", &target, "--reason", "stray", "--key", &ada]);
    let (code, answer) = wait_json(&place, &[&target]);
    assert_eq!(code, 4, "{answer}");
    assert_eq!(answer["ended"], "dropped");
    let act = one_act(&answer);
    assert_eq!(act["act"], "rejected");
    assert_eq!(act["reason"], "stray");
}

/// chuck's store with the narrative `boom-end-to-end` proposed, chuck's
/// notes on its paragraphs 2 and 3, and chuck's send back of it: giving
/// the target, its version and the notes.
fn sent_back_with_two_notes(place: &Place) -> (String, String, [String; 2]) {
    let chuck = place.made_by("chuck");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &[]));
    let target = format!("{NAME}@{story}");
    let note = |paragraph: u64, words: &str| {
        place.noted(&target, paragraph, words)["note"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let notes = [note(2, "Name the claim."), note(3, DRIVE)];
    place.json(&["reject", &target, "--send-back", "--key", &chuck]);
    (target, story, notes)
}

#[test]
fn a_send_back_with_two_notes() {
    let place = place();
    let (target, story, [first, second]) = sent_back_with_two_notes(&place);
    let (code, answer) = wait_json(&place, &[&target]);
    assert_eq!(code, 3, "{answer}");
    assert_eq!(answer["format"], "boom-wait/1");
    assert_eq!(answer["ended"], "sent_back");
    let act = one_act(&answer);
    assert_eq!(act["act"], "sent_back");
    assert_eq!(act["person"], "chuck");
    assert_eq!(act["reason"], Value::Null);
    assert_eq!(act["versions"], json!([target]));
    assert_eq!(
        act["notes"],
        json!([
            {"note": first, "claim": NAME, "version": story, "correlation": null, "paragraph": 2, "selected": null, "words": "Name the claim."},
            {"note": second, "claim": NAME, "version": story, "correlation": null, "paragraph": 3, "selected": null, "words": DRIVE},
        ])
    );
    let entry = act["entry"].as_u64().unwrap();
    assert_eq!(place.log().last().unwrap()["number"], entry);
}

#[test]
fn the_words_of_a_send_back() {
    let place = place();
    let (target, _, [first, second]) = sent_back_with_two_notes(&place);
    let outcome = wait(&place, &[&target]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    let entry = place.log().last().unwrap()["number"].clone();
    assert_eq!(
        outcome.stdout,
        format!(
            "Boom: the round on {target} ended: sent back.\nsent back by chuck in entry {entry}: {target}\n  note {first} on {target}, paragraph 2: Name the claim.\n  note {second} on {target}, paragraph 3: {DRIVE}\n"
        )
    );
}

const STATUS: &str = "status-read-from-events";

#[test]
fn a_send_back_of_an_invariant_with_a_note_on_selected_words() {
    let place = place();
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let target = format!("{STATUS}@{status}");
    let note = place.json(&[
        "note",
        &target,
        "--paragraph",
        "0",
        "--selected",
        "status",
        "Which status?",
    ])["note"]
        .clone();
    place.json(&["reject", &target, "--send-back", "--key", &chuck]);
    let (code, answer) = wait_json(&place, &[&target]);
    assert_eq!(code, 3, "{answer}");
    let act = one_act(&answer);
    assert_eq!(
        act["notes"],
        json!([{
            "note": note,
            "claim": STATUS,
            "version": status,
            "correlation": null,
            "paragraph": 0,
            "selected": {"words": "status", "before": "A record never holds its ", "after": "."},
            "words": "Which status?",
        }])
    );
    let outcome = wait(&place, &[&target]);
    assert!(
        outcome
            .stdout
            .contains("Which status?\n    selected: A record never holds its [status].\n"),
        "{outcome:?}"
    );
}

#[test]
fn a_note_with_no_selected_words() {
    let place = place();
    let (target, _, _) = sent_back_with_two_notes(&place);
    let (code, answer) = wait_json(&place, &[&target]);
    assert_eq!(code, 3, "{answer}");
    let act = one_act(&answer);
    assert_eq!(act["notes"][1]["paragraph"], 3);
    assert_eq!(act["notes"][1]["selected"], Value::Null);
}

#[test]
fn the_time_ends() {
    let place = place();
    let (_, story) = one_narrative(&place, &[]);
    let target = format!("{NAME}@{story}");
    let started = std::time::Instant::now();
    let (code, answer) = wait_json(&place, &[&target, "--timeout", "1s"]);
    assert!(started.elapsed() >= Duration::from_secs(1));
    assert_eq!(code, 5, "{answer}");
    assert_eq!(answer["ended"], Value::Null);
    assert_eq!(answer["acts"], json!([]));
    assert_eq!(answer["waiting"], json!([target]));
}

#[test]
fn no_store() {
    let place = place();
    let (code, answer) = wait_json(&place, &[&format!("{MONEY}@5d1c3b2a9f8e")]);
    assert_eq!(code, 3, "{answer}");
    assert_eq!(answer["format"], "boom-not-run/1");
}

/// One case for each refusal of `boom wait`'s input, each answer
/// compared whole (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_boom_waits_input() {
    let place = place();
    one_ruling(&place);
    let cases: [(&str, &[&str], &str); 5] = [
        (
            "a version that the store does not hold",
            &["money-has-currency@000000000000"],
            "boom: refused: the claim money-has-currency has no version 000000000000\n",
        ),
        (
            "an origin of another form",
            &["--origin", "the-round"],
            "boom: refused: boom wait --origin names an elaboration, elaboration:<repository>/<name>, or a file in a commit, git:<repository>@<commit>:<path>: the-round is neither\n",
        ),
        (
            "a time of another form",
            &["money-has-currency@000000000000", "--timeout", "soon"],
            "boom: refused: a timeout is a whole number with s, m or h, as 30s, 9m or 1h: soon is not\n",
        ),
        (
            "a target and --origin together",
            &["money-has-currency@000000000000", "--origin", ORIGIN],
            "boom: refused: boom wait waits on a version, on --origin or on --correlation: one, and not two of them\n",
        ),
        (
            "neither",
            &[],
            "boom: refused: boom wait names a version, <name>@<version>, --origin <origin> or --correlation <id>\n",
        ),
    ];
    let before = place.log();
    let mut failures = Vec::new();
    for (what, args, says) in cases {
        let outcome = wait(&place, args);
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
