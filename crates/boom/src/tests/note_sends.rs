//! A person sends every note not yet sent on versions that no round waits
//! on in one act, an entry with the person's name and no key, which
//! changes no claim; and a reader reads the sends after its own position
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act,
//! a-send-names-only-its-persons-notes-not-yet-sent,
//! a-reader-keeps-its-own-position).

use super::support;

use std::path::Path;

use boom::entry::{Act, Actor, Entry};
use serde_json::Value;
use support::{Place, NARRATIVE};

const STATUS: &str = "status-read-from-events";
const RECORD: &str = "A record never holds its status: the log does.";
const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const WHICH: &str = "Say which record.";

/// A send of `notes` by `actor` under the rule set `rules`, as another
/// program writes it.
fn sent_entry(actor: Actor, rules: u32, notes: &[&str]) -> Entry {
    Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor,
        act: Act::Sent {
            notes: notes.iter().map(|note| (*note).to_owned()).collect(),
        },
    }
}

fn chuck() -> Actor {
    Actor::Person("chuck".to_owned())
}

/// The note's name in an answer of `boom note`.
fn note_of(answer: &Value) -> String {
    answer["note"].as_str().unwrap().to_owned()
}

/// A store whose one person is chuck, with `status-read-from-events`
/// accepted and chuck's note on its statement, giving chuck's key, the
/// version and the note.
fn one_note_on_an_accepted_version(place: &Place) -> (String, String, String) {
    let chuck = place.made_by("chuck");
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &chuck);
    let note = note_of(&place.noted(&format!("{STATUS}@{v1}"), 0, WHICH));
    (chuck, v1, note)
}

/// Commits `entry` as another program does, signed with `key` where one is
/// given, and gives the entry as `boom log --json` gives it.
fn appended(place: &Place, entry: &Entry, key: Option<&str>) -> Value {
    place.append_by_hand(entry, key.map(Path::new));
    place.log().pop().unwrap()
}

/// Asserts that `logged` counts for nothing for a reason that holds
/// `words`.
fn refused_for(logged: &Value, words: &str) {
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap_or_default();
    assert!(reason.contains(words), "{reason:?} says no {words:?}");
}

// The judge holds a send to the person's notes not yet sent

#[test]
fn a_send_of_an_agent() {
    let place = Place::new();
    let (_, _, note) = one_note_on_an_accepted_version(&place);
    let agent = Actor::Agent {
        provenance: "run-9".to_owned(),
    };
    let logged = appended(&place, &sent_entry(agent, 6, &[&note]), None);
    refused_for(&logged, "only a person sends notes");
}

#[test]
fn a_signed_send() {
    let place = Place::new();
    let (chuck_key, _, note) = one_note_on_an_accepted_version(&place);
    let logged = appended(&place, &sent_entry(chuck(), 6, &[&note]), Some(&chuck_key));
    refused_for(&logged, "a send carries the person's name and no signature");
}

#[test]
fn a_send_of_rule_set_5() {
    let place = Place::new();
    let (_, _, note) = one_note_on_an_accepted_version(&place);
    let logged = appended(&place, &sent_entry(chuck(), 5, &[&note]), None);
    refused_for(&logged, "a send comes with rule set 6");
}

#[test]
fn a_note_of_another_person() {
    let place = Place::new();
    let ada = place.made();
    place.registered(&ada, "chuck", 2);
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &ada);
    let note = note_of(&place.json(&[
        "note",
        &format!("{STATUS}@{v1}"),
        "--paragraph",
        "0",
        WHICH,
        "--person",
        "ada",
        "--key",
        &ada,
    ]));
    let logged = appended(&place, &sent_entry(chuck(), 6, &[&note]), None);
    refused_for(&logged, "a send names only its person's notes");
}

#[test]
fn a_note_sent_before() {
    let place = Place::new();
    let (_, _, note) = one_note_on_an_accepted_version(&place);
    let first = appended(&place, &sent_entry(chuck(), 6, &[&note]), None);
    assert_eq!(first["counted"], true, "{first}");
    let second = appended(&place, &sent_entry(chuck(), 6, &[&note]), None);
    refused_for(
        &second,
        &format!("{note} was sent in entry {}", first["number"]),
    );
}

#[test]
fn a_note_on_a_version_that_waits() {
    let place = Place::new();
    place.made_by("chuck");
    let v = place.proposed(STATUS, RECORD);
    let note = note_of(&place.noted(&format!("{STATUS}@{v}"), 0, WHICH));
    let logged = appended(&place, &sent_entry(chuck(), 6, &[&note]), None);
    refused_for(&logged, &format!("a round waits on {STATUS}@{v}"));
}

#[test]
fn a_send_of_no_note() {
    let place = Place::new();
    one_note_on_an_accepted_version(&place);
    let logged = appended(&place, &sent_entry(chuck(), 6, &[]), None);
    refused_for(&logged, "a send names a note at least");
}

// The table notes keeps the entry that sent each note

/// The `sent_in` of the row of `note` in the table `notes`.
fn sent_in(place: &Place, note: &str) -> Option<u64> {
    let db = place.sqlite();
    db.0.query_row(
        "SELECT sent_in FROM notes WHERE name = ?",
        rusqlite::params![note],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn a_notes_row_names_the_entry_that_sent_it() {
    let place = Place::new();
    let (chuck_key, _, note) = one_note_on_an_accepted_version(&place);
    assert_eq!(sent_in(&place, &note), None);
    let send = appended(&place, &sent_entry(chuck(), 6, &[&note]), None);
    assert_eq!(send["counted"], true, "{send}");
    assert_eq!(sent_in(&place, &note), send["number"].as_u64());

    let file = place.file("narrative.md", NARRATIVE);
    let answer = place.json(&[
        "propose",
        "narrative",
        NAME,
        TITLE,
        "--body",
        &file,
        "--provenance",
        "run-1",
    ]);
    let v = answer["version"].as_str().unwrap().to_owned();
    let on_narrative = note_of(&place.noted(&format!("{NAME}@{v}"), 2, "Name the claim."));
    assert_eq!(sent_in(&place, &on_narrative), None);
    place.json(&[
        "reject",
        &format!("{NAME}@{v}"),
        "--send-back",
        "--key",
        &chuck_key,
    ]);
    let back = place.log().pop().unwrap();
    assert_eq!(back["counted"], true, "{back}");
    assert_eq!(sent_in(&place, &on_narrative), back["number"].as_u64());
}

// The judge crate reads the notes not yet sent and the sends

#[test]
fn the_judge_reads_the_notes_not_yet_sent_and_the_sends() {
    let place = Place::new();
    let (_, v1, first) = one_note_on_an_accepted_version(&place);
    let second = note_of(&place.noted(&format!("{STATUS}@{v1}"), 0, "Say which log."));
    let db = place.sqlite();
    let unsent = boom::sends::unsent(&db, "chuck").unwrap();
    let names: Vec<&str> = unsent.iter().map(|note| note.note.as_str()).collect();
    assert_eq!(names, [first.as_str(), second.as_str()]);
    assert_eq!(
        unsent[0].json(),
        serde_json::json!({
            "note": first,
            "claim": STATUS,
            "version": v1,
            "paragraph": 0,
            "selected": null,
            "words": WHICH,
            "person": "chuck",
            "elaboration": null,
        })
    );
    assert!(boom::sends::unsent(&db, "ada").unwrap().is_empty());
    let none = boom::sends::sends(&db, 0).unwrap();
    assert!(none.sends.is_empty());
    assert_eq!(none.head, place.log().len() as u64);
    drop(db);

    let send = appended(&place, &sent_entry(chuck(), 6, &[&first, &second]), None);
    assert_eq!(send["counted"], true, "{send}");
    let number = send["number"].as_u64().unwrap();
    let db = place.sqlite();
    assert!(boom::sends::unsent(&db, "chuck").unwrap().is_empty());
    let read = boom::sends::sends(&db, 0).unwrap();
    assert_eq!(read.head, place.log().len() as u64);
    assert_eq!(read.head, number);
    assert_eq!(read.sends.len(), 1);
    let json = read.sends[0].json();
    assert_eq!(json["entry"], number);
    assert_eq!(json["person"], "chuck");
    assert_eq!(json["at"], 1_763_424_600);
    assert_eq!(json["notes"][0], unsent[0].json());
    assert_eq!(json["notes"][1], unsent[1].json());
    assert!(boom::sends::sends(&db, number).unwrap().sends.is_empty());
}
