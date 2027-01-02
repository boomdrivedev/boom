//! A person ends a round on a waiting batch by a send back with its open
//! notes or a drop, each a reject that their key signs one time, and the
//! judge holds a send back to the notes that it leaves open
//! (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop,
//! a-send-back-names-each-note-that-its-reject-leaves-open).

use super::support;

use std::path::Path;

use boom::entry::{Act, Actor, Entry, Named, Round};
use serde_json::Value;
use support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const DRIVE: &str = "Say what a drive is.";

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// A store whose one person is chuck, with the narrative `boom-end-to-end`
/// proposed, giving chuck's key and its version.
fn one_narrative(place: &Place) -> (String, String) {
    let chuck = place.made_by("chuck");
    let answer = place.narrative(NAME, TITLE, NARRATIVE, &[]);
    (chuck, version(&answer))
}

/// chuck's note on paragraph `paragraph` of `target`, giving its name.
fn noted(place: &Place, target: &str, paragraph: u64, words: &str) -> String {
    place.noted(target, paragraph, words)["note"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// An agent's next version of `boom-end-to-end` on `base`, with
/// `extra`, giving its version.
fn amended(place: &Place, base: &str, line: &str, extra: &[&str]) -> String {
    let file = place.file("next.md", &format!("{NARRATIVE}\n{line}\n"));
    let mut args = vec![
        "propose",
        "narrative",
        NAME,
        TITLE,
        "--body",
        &file,
        "--amends",
        base,
        "--provenance",
        "run-2",
    ];
    args.extend(extra);
    version(&place.json(&args))
}

/// chuck's reject of `name@version` of the rule set `rules`, with
/// `round` and `reason`.
fn chucks_reject(
    name: &str,
    version: &str,
    rules: u32,
    round: Option<Round>,
    reason: &str,
) -> Entry {
    Entry {
        at: 1_763_424_900,
        rules,
        read: None,
        actor: Actor::Person("chuck".to_owned()),
        act: Act::Rejected {
            versions: vec![Named {
                name: name.to_owned(),
                version: version.to_owned(),
            }],
            reason: reason.to_owned(),
            round,
        },
    }
}

/// The log's last entry, which counts for nothing, with its reason.
fn refused_last(place: &Place) -> String {
    let log = place.log();
    let last = log.last().unwrap();
    assert_eq!(last["act"], "rejected", "{last}");
    assert_eq!(last["counted"], false, "{last}");
    last["reason"].as_str().unwrap().to_owned()
}

#[test]
fn a_note_of_another_narrative() {
    let place = Place::new();
    let (chuck, v) = one_narrative(&place);
    let other = version(&place.narrative("change-records", "Change records", NARRATIVE, &[]));
    let note = noted(&place, &format!("change-records@{other}"), 2, DRIVE);
    place.append_by_hand(
        &chucks_reject(
            NAME,
            &v,
            boom::judge::RULES,
            Some(Round::SendBack {
                notes: vec![note.clone()],
            }),
            "",
        ),
        Some(Path::new(&chuck)),
    );
    let reason = refused_last(&place);
    assert!(
        reason.contains(&format!(
            "{note} is on change-records@{other}, which it does not reject"
        )),
        "{reason}"
    );
    assert_eq!(place.status(NAME, &v), "proposed");
}

#[test]
fn a_round_under_rule_set_3() {
    let place = Place::new();
    let (chuck, v) = one_narrative(&place);
    place.append_by_hand(
        &chucks_reject(NAME, &v, 3, Some(Round::Drop), "Not now."),
        Some(Path::new(&chuck)),
    );
    let reason = refused_last(&place);
    assert!(
        reason
            .contains("a reject says its round, drop, from rule set 4: this one is of rule set 3"),
        "{reason}"
    );
    assert_eq!(place.status(NAME, &v), "proposed");
}

#[test]
fn a_note_answered_by_a_version_that_stands() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let note = noted(&place, &format!("{NAME}@{v1}"), 3, DRIVE);
    let answers = format!("{note}=Section 10 says it.");
    let v2 = amended(&place, &v1, "A drive is a store.", &["--answers", &answers]);
    place.accepted(NAME, &v2, &chuck);
    let v3 = amended(&place, &v2, "A drive has a runner.", &[]);
    place.append_by_hand(
        &chucks_reject(
            NAME,
            &v3,
            boom::judge::RULES,
            Some(Round::SendBack {
                notes: vec![note.clone()],
            }),
            "",
        ),
        Some(Path::new(&chuck)),
    );
    let reason = refused_last(&place);
    assert!(
        reason.contains(&format!(
            "a send back names the notes that its reject leaves open: {note} is answered by {NAME}@{v2}"
        )),
        "{reason}"
    );
    assert_eq!(place.status(NAME, &v3), "proposed");
}

/// The signed part of the log's last entry, read as JSON.
fn last_signed(place: &Place) -> Value {
    let log = place.log();
    let last = log.last().unwrap();
    assert_eq!(last["counted"], true, "{last}");
    serde_json::from_str(last["signed"].as_str().unwrap()).unwrap()
}

/// A store whose narrative `boom-end-to-end` has chuck's notes on its
/// paragraphs 2 and 3, giving chuck's key, its version and the notes.
fn two_open_notes(place: &Place) -> (String, String, [String; 2]) {
    let (chuck, v) = one_narrative(place);
    let target = format!("{NAME}@{v}");
    let first = noted(place, &target, 2, "Name the claim.");
    let second = noted(place, &target, 3, DRIVE);
    (chuck, v, [first, second])
}

#[test]
fn a_narrative_with_two_open_notes() {
    let place = Place::new();
    let (chuck, v, [first, second]) = two_open_notes(&place);
    let signatures = place.keys.signatures();
    let entries = place.log().len();
    let answer = place.json(&[
        "reject",
        &format!("{NAME}@{v}"),
        "--send-back",
        "--key",
        &chuck,
    ]);
    assert_eq!(place.keys.signatures(), signatures + 1);
    assert_eq!(place.log().len(), entries + 1);
    let signed = last_signed(&place);
    assert_eq!(signed["act"], "rejected");
    assert_eq!(signed["round"], "send_back");
    assert_eq!(signed["notes"], serde_json::json!([first, second]));
    assert_eq!(place.status(NAME, &v), "rejected");
    assert_eq!(answer["format"], "boom-reject/4");
    assert_eq!(answer["round"], "send_back");
    assert_eq!(answer["reason"], Value::Null);
    assert_eq!(
        answer["notes"],
        serde_json::json!([
            {"note": first, "claim": NAME, "version": v, "correlation": null, "paragraph": 2, "selected": null, "words": "Name the claim."},
            {"note": second, "claim": NAME, "version": v, "correlation": null, "paragraph": 3, "selected": null, "words": DRIVE},
        ])
    );
}

#[test]
fn a_note_whose_answer_is_sent_back() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let note = noted(&place, &format!("{NAME}@{v1}"), 3, DRIVE);
    let answers = format!("{note}=Section 10 says it.");
    let v2 = amended(&place, &v1, "A drive is a store.", &["--answers", &answers]);
    assert_eq!(place.show(NAME)["notes"][0]["status"], "answered");
    let answer = place.json(&[
        "reject",
        &format!("{NAME}@{v2}"),
        "--send-back",
        "--key",
        &chuck,
    ]);
    assert_eq!(answer["notes"][0]["note"], note.as_str());
    assert_eq!(answer["notes"][0]["version"], v1.as_str());
    assert_eq!(last_signed(&place)["notes"], serde_json::json!([note]));
    let shown = place.show(NAME);
    assert_eq!(shown["notes"][0]["note"], note.as_str());
    assert_eq!(shown["notes"][0]["status"], "open");
}

/// A note on `<v1>` that no version answers and one on `<v2>`, neither with
/// a signature: the send back of `<v2>` names both under one signature
/// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one).
#[test]
fn notes_with_no_signature() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let v2 = amended(&place, &v1, "A drive is a store.", &[]);
    let signatures = place.keys.signatures();
    let first = noted(&place, &format!("{NAME}@{v1}"), 2, "Name the claim.");
    let second = noted(&place, &format!("{NAME}@{v2}"), 3, DRIVE);
    let log = place.log();
    for note in &log[log.len() - 2..] {
        assert_eq!(note["act"], "noted", "{note}");
        assert_eq!(note["signature"], Value::Null, "{note}");
    }
    assert_eq!(place.keys.signatures(), signatures, "a note asked a key");
    place.json(&[
        "reject",
        &format!("{NAME}@{v2}"),
        "--send-back",
        "--key",
        &chuck,
    ]);
    assert_eq!(place.keys.signatures(), signatures + 1);
    let signed = last_signed(&place);
    assert_eq!(signed["round"], "send_back");
    assert_eq!(signed["notes"], serde_json::json!([first, second]));
    assert!(place.log().last().unwrap()["signature"].is_string());
}

#[test]
fn the_notes_before_the_key() {
    let place = Place::new();
    let (chuck, v, [first, second]) = two_open_notes(&place);
    let told = place.keys.told().len();
    let outcome = place.run(&[
        "reject",
        &format!("{NAME}@{v}"),
        "--send-back",
        "--key",
        &chuck,
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let told = place.keys.told()[told..].to_owned();
    assert_eq!(
        told,
        format!(
            "The send back takes 1 version and 2 notes:\n  {first} {NAME}@{v} paragraph 2: Name the claim.\n  {second} {NAME}@{v} paragraph 3: {DRIVE}\n"
        )
    );
}

#[test]
fn no_note_and_no_reason() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let v = place.proposed("money-has-currency", "Every amount names its currency.");
    let signatures = place.keys.signatures();
    place.refused(
        &["reject", &format!("money-has-currency@{v}"), "--send-back"],
        "a send back names an open note or gives its reason",
    );
    assert_eq!(place.keys.signatures(), signatures);
}

#[test]
fn no_note_and_a_reason() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let v = place.proposed("money-has-currency", "Every amount names its currency.");
    let answer = place.json(&[
        "reject",
        &format!("money-has-currency@{v}"),
        "--send-back",
        "--reason",
        "Name the currency's code.",
    ]);
    assert_eq!(answer["round"], "send_back");
    assert_eq!(answer["notes"], serde_json::json!([]));
    let signed = last_signed(&place);
    assert_eq!(signed["round"], "send_back");
    assert_eq!(signed.get("notes"), None);
    assert_eq!(signed["reason"], "Name the currency's code.");
}

#[test]
fn a_drop_with_no_reason() {
    let place = Place::new();
    let (chuck, v) = one_narrative(&place);
    noted(&place, &format!("{NAME}@{v}"), 2, DRIVE);
    place.settings_key(&chuck);
    let answer = place.json(&["reject", &format!("{NAME}@{v}"), "--drop"]);
    assert_eq!(answer["format"], "boom-reject/4");
    assert_eq!(answer["round"], "drop");
    assert_eq!(answer["reason"], Value::Null);
    assert_eq!(answer["notes"], serde_json::json!([]));
    let signed = last_signed(&place);
    assert_eq!(signed["round"], "drop");
    assert_eq!(signed.get("notes"), None);
    assert_eq!(signed["reason"], "");
    assert_eq!(place.status(NAME, &v), "rejected");
    assert_eq!(place.show(&format!("{NAME}@{v}"))["reason"], Value::Null);
}

#[test]
fn a_drop_and_a_send_back() {
    let place = Place::new();
    let (chuck, v) = one_narrative(&place);
    place.refused(
        &[
            "reject",
            &format!("{NAME}@{v}"),
            "--drop",
            "--send-back",
            "--key",
            &chuck,
        ],
        "a reject drops or sends back, not both",
    );
}

#[test]
fn a_reject_that_says_neither() {
    let place = Place::new();
    let (chuck, v) = one_narrative(&place);
    let answer = place.json(&[
        "reject",
        &format!("{NAME}@{v}"),
        "--reason",
        "stray",
        "--key",
        &chuck,
    ]);
    assert_eq!(answer["format"], "boom-reject/4");
    assert_eq!(answer["round"], Value::Null);
    assert_eq!(answer["notes"], serde_json::json!([]));
    assert_eq!(answer["reason"], "stray");
    let signed = last_signed(&place);
    assert_eq!(signed.get("round"), None);
    assert_eq!(signed.get("notes"), None);
}
