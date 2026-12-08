//! The notes that Boom's judge gives, each in its one form of a note:
//! a note as shown, the notes of a version's page and the open notes of
//! a waiting batch
//! (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).

use super::support;

use boom::notes::Shown;
use serde_json::{json, Value};
use support::Place;

const STATUS: &str = "status-read-from-events";
const RECORD: &str = "A record never holds its status.";

/// A store whose one person is chuck, the key of Boom's settings, with
/// the invariant `status-read-from-events` proposed by an agent, giving
/// chuck's key and its version.
fn one_invariant(place: &Place) -> (String, String) {
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    (chuck, place.proposed(STATUS, RECORD))
}

/// chuck's note on the statement of `status-read-from-events@<version>`
/// that selects `status`, giving its name.
fn noted_on_status(place: &Place, version: &str) -> String {
    let answer = place.json(&[
        "note",
        &format!("{STATUS}@{version}"),
        "--paragraph",
        "0",
        "Say which record.",
        "--selected",
        "status",
    ]);
    answer["note"].as_str().unwrap().to_owned()
}

/// The judge's note `name` as JSON, read from the store's state.
fn judges_note(place: &Place, name: &str) -> Value {
    let state = place.opened().state().unwrap();
    Shown::of(&state, &state.notes[name]).json()
}

#[test]
fn an_open_note_as_json() {
    let place = Place::new();
    let (_, v1) = one_invariant(&place);
    let name = noted_on_status(&place, &v1);
    let note = judges_note(&place, &name);
    assert_eq!(note["note"], name.as_str());
    assert_eq!(note["claim"], STATUS);
    assert_eq!(note["version"], v1.as_str());
    assert_eq!(note["paragraph"], 0);
    assert_eq!(note["selected"]["words"], "status", "{note}");
    assert_eq!(note["person"], "chuck");
    assert_eq!(note["words"], "Say which record.");
    assert_eq!(note["status"], "open");
    assert_eq!(note["answer"], Value::Null);
    // `boom show` gives the same note.
    assert_eq!(place.show(STATUS)["notes"], json!([note]));
}

#[test]
fn an_answered_note_as_json() {
    let place = Place::new();
    let (_, v1) = one_invariant(&place);
    let name = noted_on_status(&place, &v1);
    let answer = place.json(&[
        "propose",
        "invariant",
        STATUS,
        "A record never holds its status: the log does.",
        "--amends",
        &v1,
        "--answers",
        &format!("{name}=Named the record."),
        "--provenance",
        "run-2",
    ]);
    let v2 = answer["version"].as_str().unwrap();
    let note = judges_note(&place, &name);
    assert_eq!(note["status"], "answered");
    assert_eq!(
        note["answer"],
        json!({"version": v2, "words": "Named the record."})
    );
    assert_eq!(place.show(STATUS)["notes"], json!([note]));
}
