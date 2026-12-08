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
