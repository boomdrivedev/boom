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

// boom send sends every note not yet sent

/// `boom send` with `args`, answered as JSON.
fn sent(place: &Place, args: &[&str]) -> Value {
    let mut all = vec!["send"];
    all.extend(args);
    place.json(&all)
}

/// The names of the notes of a send's answer.
fn names(answer: &Value) -> Vec<String> {
    answer["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| note["note"].as_str().unwrap().to_owned())
        .collect()
}

/// Runs `boom send` with `args`, asserting that it says no note of
/// `person` waits to be sent and appends nothing.
fn nothing_to_send(place: &Place, args: &[&str], person: &str) {
    let before = place.log();
    let mut all = vec!["send"];
    all.extend(args);
    let outcome = place.run(&all);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(
        outcome.stdout,
        format!("No note of {person} waits to be sent.\n")
    );
    assert_eq!(place.log(), before);
}

#[test]
fn a_note_on_an_accepted_version() {
    let place = Place::new();
    let (_, v1, note) = one_note_on_an_accepted_version(&place);
    let answer = sent(&place, &[]);
    assert_eq!(names(&answer), [note.clone()]);
    assert_eq!(answer["notes"][0]["claim"], STATUS);
    assert_eq!(answer["notes"][0]["version"], v1.as_str());
    assert_eq!(answer["notes"][0]["paragraph"], 0);
}

#[test]
fn a_note_on_a_version_that_waits_is_not_sent() {
    let place = Place::new();
    place.made_by("chuck");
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
    place.noted(&format!("{NAME}@{v}"), 2, "Name the claim.");
    nothing_to_send(&place, &[], "chuck");
}

#[test]
fn a_note_on_a_version_accepted_after_it() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v = place.proposed("money-has-currency", "Every amount names its currency.");
    let note = note_of(&place.noted(&format!("money-has-currency@{v}"), 0, "Which currency?"));
    nothing_to_send(&place, &[], "chuck");
    place.accepted("money-has-currency", &v, &chuck);
    assert_eq!(names(&sent(&place, &[])), [note]);
}

#[test]
fn a_note_that_a_send_back_named() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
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
    let note = note_of(&place.noted(&format!("{NAME}@{v}"), 2, "Name the claim."));
    let back = place.json(&[
        "reject",
        &format!("{NAME}@{v}"),
        "--send-back",
        "--key",
        &chuck,
    ]);
    assert_eq!(back["notes"][0]["note"], note.as_str());
    nothing_to_send(&place, &[], "chuck");
}

#[test]
fn a_note_that_a_version_answers() {
    let place = Place::new();
    let (_, v1, note) = one_note_on_an_accepted_version(&place);
    place.json(&[
        "propose",
        "invariant",
        STATUS,
        "A record never holds its status: the log of the store does.",
        "--amends",
        &v1,
        "--answers",
        &format!("{note}=It names the log of the store now."),
        "--provenance",
        "run-2",
    ]);
    nothing_to_send(&place, &[], "chuck");
}

#[test]
fn a_note_on_a_dropped_version() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v = place.proposed("amounts-in-cents", "Every amount is kept in cents.");
    let note = note_of(&place.noted(&format!("amounts-in-cents@{v}"), 0, "Which amounts?"));
    place.json(&[
        "reject",
        &format!("amounts-in-cents@{v}"),
        "--drop",
        "--key",
        &chuck,
    ]);
    assert_eq!(place.status("amounts-in-cents", &v), "rejected");
    assert_eq!(names(&sent(&place, &[])), [note]);
}

#[test]
fn another_persons_note_is_not_sent() {
    let place = Place::new();
    let ada = place.made();
    place.registered(&ada, "chuck", 2);
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &ada);
    place.json(&[
        "note",
        &format!("{STATUS}@{v1}"),
        "--paragraph",
        "0",
        WHICH,
        "--person",
        "ada",
        "--key",
        &ada,
    ]);
    nothing_to_send(&place, &["--person", "chuck"], "chuck");
}

/// A store whose one person is chuck, with notes on two accepted
/// versions, giving the notes in the order written.
fn two_notes_on_accepted_versions(place: &Place) -> [String; 2] {
    let (chuck, _, first) = one_note_on_an_accepted_version(place);
    let v = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &v, &chuck);
    let second = note_of(&place.noted(&format!("money-has-currency@{v}"), 0, "Which currency?"));
    [first, second]
}

#[test]
fn two_notes_sent() {
    let place = Place::new();
    let [first, second] = two_notes_on_accepted_versions(&place);
    let signatures = place.keys.signatures();
    let entries = place.log().len();
    let answer = sent(&place, &[]);
    assert_eq!(place.keys.signatures(), signatures);
    let log = place.log();
    assert_eq!(log.len(), entries + 1);
    let last = log.last().unwrap();
    assert_eq!(last["act"], "sent");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    assert_eq!(last["signature"], Value::Null);
    assert_eq!(last["counted"], true, "{last}");
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["notes"], serde_json::json!([first, second]));
    assert_eq!(answer["format"], "boom-send/1");
    assert_eq!(answer["person"], "chuck");
    assert_eq!(answer["sent"], last["number"]);
    assert_eq!(names(&answer), [first, second]);
}

#[test]
fn the_notes_said() {
    let place = Place::new();
    let [first, second] = two_notes_on_accepted_versions(&place);
    let outcome = place.run(&["send"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let number = place.log().len();
    let lines: Vec<&str> = outcome.stdout.lines().collect();
    assert_eq!(
        lines[0],
        format!("The send of chuck takes 2 notes, by entry {number}:")
    );
    assert_eq!(lines.len(), 3, "{}", outcome.stdout);
    let v1 = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let v = place.show("money-has-currency")["accepted"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        lines[1],
        format!("  {first} {STATUS}@{v1} paragraph 0: {WHICH}")
    );
    assert_eq!(
        lines[2],
        format!("  {second} money-has-currency@{v} paragraph 0: Which currency?")
    );
}

#[test]
fn nothing_to_send_as_json() {
    let place = Place::new();
    place.made_by("chuck");
    let before = place.log();
    let outcome = place.run(&["send", "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stderr, "No note of chuck waits to be sent.\n");
    let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["sent"], Value::Null);
    assert_eq!(answer["notes"], serde_json::json!([]));
    assert_eq!(place.log(), before);
}

#[test]
fn a_send_again() {
    let place = Place::new();
    two_notes_on_accepted_versions(&place);
    sent(&place, &[]);
    nothing_to_send(&place, &[], "chuck");
}

// A send changes no claim

#[test]
fn the_claims_after_a_send() {
    let place = Place::new();
    let (_, v1, note) = one_note_on_an_accepted_version(&place);
    sent(&place, &[]);
    let shown = place.show(STATUS);
    assert_eq!(shown["accepted"], v1.as_str());
    assert_eq!(place.status(STATUS, &v1), "accepted");
    assert_eq!(shown["notes"][0]["note"], note.as_str());
    assert_eq!(shown["notes"][0]["status"], "open");
}

// A send counts with the person's name and no signature

#[test]
fn an_unsigned_send_of_rule_set_6() {
    let place = Place::new();
    let (_, _, note) = one_note_on_an_accepted_version(&place);
    let logged = appended(&place, &sent_entry(chuck(), 6, &[&note]), None);
    assert_eq!(logged["counted"], true, "{logged}");
    nothing_to_send(&place, &[], "chuck");
}

#[test]
fn a_send_with_no_signature() {
    let place = Place::new();
    one_note_on_an_accepted_version(&place);
    // Boom's settings name no key.
    assert!(!place
        .env
        .xdg_config_home
        .as_ref()
        .unwrap()
        .join("boom/config.toml")
        .exists());
    sent(&place, &[]);
    let last = place.log().pop().unwrap();
    assert_eq!(last["act"], "sent");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    assert_eq!(last["signature"], Value::Null);
    assert_eq!(last["counted"], true, "{last}");
}

#[test]
fn a_sends_event() {
    let place = Place::new();
    one_note_on_an_accepted_version(&place);
    let events = place.log().len();
    sent(&place, &[]);
    let name: String = place
        .eventlog()
        .query_row(
            "SELECT name FROM eventlog ORDER BY seqNumGlobal DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(name, "v1.Sent");
    let log = place.log();
    assert_eq!(log.len(), events + 1);
    assert_eq!(log.last().unwrap()["act"], "sent");
    assert_eq!(log.last().unwrap()["counted"], true);
}

// boom send refuses a person it cannot name

/// One case for each refusal of `boom send`'s input, each answer compared
/// whole (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_boom_sends_input() {
    let place = Place::new();
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &ada);
    for (person, key) in [("ada", &ada), ("bo", &bo)] {
        place.json(&[
            "note",
            &format!("{STATUS}@{v1}"),
            "--paragraph",
            "0",
            WHICH,
            "--person",
            person,
            "--key",
            key,
        ]);
    }
    let cases: Vec<(&str, Vec<&str>, String)> = vec![
        (
            "a person not registered",
            vec!["--person", "cy"],
            "boom: refused: cy is not registered in this store: --person names a person it registers\n".to_owned(),
        ),
        (
            "two persons and no --person",
            vec![],
            "boom: refused: the store registers 2 persons: --person names the person who sends\n".to_owned(),
        ),
        (
            "a key given",
            vec!["--person", "bo", "--key", &bo],
            "boom: refused: error: unexpected argument '--key' found\n\nUsage: boom send --person <NAME>\n\nFor more information, try '--help'.\n".to_owned(),
        ),
    ];
    let before = place.log();
    let mut failures = Vec::new();
    for (what, args, says) in cases {
        let mut args = args;
        args.insert(0, "send");
        let outcome = place.run(&args);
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

// boom sends gives the sends after a reader's position

/// A store whose one person is chuck, with two sends of chuck's, each of
/// one note, and one entry after the second: the numbers of the two sends
/// and the notes they sent.
fn two_sends(place: &Place) -> ((u64, String), (u64, String)) {
    let (chuck, _, first) = one_note_on_an_accepted_version(place);
    sent(place, &[]);
    let first_entry = place.log().len() as u64;
    let v = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &v, &chuck);
    let second = note_of(&place.noted(&format!("money-has-currency@{v}"), 0, "Which currency?"));
    sent(place, &[]);
    let second_entry = place.log().len() as u64;
    place.proposed("amounts-in-cents", "Every amount is kept in cents.");
    ((first_entry, first), (second_entry, second))
}

#[test]
fn the_sends_after_a_position() {
    let place = Place::new();
    let ((first_entry, _), (second_entry, second)) = two_sends(&place);
    let head = place.log().len() as u64;
    let before = place.log();
    let answer = place.json(&["sends", "--after", &first_entry.to_string()]);
    assert_eq!(answer["format"], "boom-sends/1");
    assert_eq!(answer["after"], first_entry);
    assert_eq!(answer["head"], head);
    let sends = answer["sends"].as_array().unwrap();
    assert_eq!(sends.len(), 1, "{answer}");
    assert_eq!(sends[0]["entry"], second_entry);
    assert_eq!(sends[0]["person"], "chuck");
    assert_eq!(sends[0]["notes"][0]["note"], second.as_str());
    assert_eq!(sends[0]["notes"][0]["words"], "Which currency?");
    assert_eq!(place.log(), before);
    let every = place.json(&["sends"]);
    assert_eq!(every["after"], 0);
    assert_eq!(every["sends"].as_array().unwrap().len(), 2);
}

#[test]
fn a_reader_at_the_head() {
    let place = Place::new();
    two_sends(&place);
    let head = place.log().len() as u64;
    let answer = place.json(&["sends", "--after", &head.to_string()]);
    assert_eq!(answer["sends"], serde_json::json!([]));
    assert_eq!(answer["head"], head);
}

#[test]
fn a_send_that_counts_for_nothing_is_not_given() {
    let place = Place::new();
    let ((_, first), (second_entry, _)) = two_sends(&place);
    let refused = appended(&place, &sent_entry(chuck(), 6, &[&first]), None);
    assert_eq!(refused["counted"], false, "{refused}");
    let answer = place.json(&["sends", "--after", &second_entry.to_string()]);
    assert_eq!(answer["sends"], serde_json::json!([]));
    assert_eq!(answer["head"], refused["number"]);
}

#[test]
fn the_sends_said() {
    let place = Place::new();
    let ((first_entry, first), _) = two_sends(&place);
    let outcome = place.run(&["sends", "--after", &(first_entry - 1).to_string()]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let v1 = place.show(STATUS)["accepted"].as_str().unwrap().to_owned();
    let lines: Vec<&str> = outcome.stdout.lines().collect();
    assert_eq!(
        lines[0],
        format!("entry {first_entry}: chuck sent 1 note at 2025-11-18 00:00 UTC")
    );
    assert_eq!(
        lines[1],
        format!("  {first} {STATUS}@{v1} paragraph 0: {WHICH}")
    );
    assert_eq!(
        lines.last().unwrap(),
        &format!("head: {}", place.log().len())
    );
}

/// One case for each refusal of `boom sends --after`, each answer
/// compared whole (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_boom_sends_after() {
    let place = Place::new();
    two_sends(&place);
    let head = place.log().len();
    let past = (head + 24).to_string();
    let cases: Vec<(&str, Vec<&str>, String)> = vec![
        (
            "a position that is not a number",
            vec!["--after", "twelve"],
            "boom: refused: error: invalid value 'twelve' for '--after <ENTRY>': --after is the number of an entry, a whole number of 0 or more: twelve is not\n\nFor more information, try '--help'.\n".to_owned(),
        ),
        (
            "a position after the log",
            vec!["--after", &past],
            format!("boom: refused: --after {past} names an entry after the log: the log ends at entry {head}\n"),
        ),
    ];
    let before = place.log();
    let mut failures = Vec::new();
    for (what, args, says) in cases {
        let mut args = args;
        args.insert(0, "sends");
        let outcome = place.run(&args);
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
