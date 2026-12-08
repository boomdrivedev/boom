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

// The notes of a version's page

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";

/// A decision's body of four paragraphs.
const LOG_BODY: &str = "## Context\n\nBoom keeps every claim in the log, and the log is *never* changed.\n\nName the other option.\n\nWe take this one.\n";

/// The judge's page of `claim@version` as JSON.
fn judges_page(place: &Place, claim: &str, version: &str) -> Value {
    place
        .opened()
        .read(|conn| boom_judge::page::page(conn, claim, version, "blob:sha256-"))
        .unwrap()
        .expect("the judge gives a page")
        .json()
}

/// The names of the notes of each paragraph of `page`, by number.
fn noted(page: &Value) -> Vec<(u64, Vec<String>)> {
    page["paragraphs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|paragraph| {
            let names = paragraph["notes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|note| note["note"].as_str().unwrap().to_owned())
                .collect();
            (paragraph["number"].as_u64().unwrap(), names)
        })
        .collect()
}

/// The paragraphs of `page` that give the note `name`.
fn paragraphs_giving(page: &Value, name: &str) -> Vec<u64> {
    noted(page)
        .into_iter()
        .filter(|(_, names)| names.iter().any(|named| named == name))
        .map(|(number, _)| number)
        .collect()
}

/// The narrative `boom-end-to-end` proposed with [`support::NARRATIVE`],
/// giving its version.
fn one_narrative(place: &Place) -> String {
    place.narrative(NAME, TITLE, support::NARRATIVE, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_note_at_its_paragraph() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let v1 = one_narrative(&place);
    let target = format!("{NAME}@{v1}");
    let name = place.json(&["note", &target, "--paragraph", "3", "Say how."])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let page = judges_page(&place, NAME, &v1);
    assert_eq!(paragraphs_giving(&page, &name), [3], "{page}");
    let note = &page["paragraphs"][3]["notes"][0];
    assert_eq!(note["person"], "chuck");
    assert_eq!(note["words"], "Say how.");
    assert_eq!(note["status"], "open");
    assert_eq!(page["others"], json!([]));
}

#[test]
fn a_note_on_an_invariants_statement() {
    let place = Place::new();
    let (_, v1) = one_invariant(&place);
    let name = noted_on_status(&place, &v1);
    let page = judges_page(&place, STATUS, &v1);
    assert_eq!(paragraphs_giving(&page, &name), [0], "{page}");
    assert_eq!(
        page["paragraphs"][0]["notes"][0]["selected"]["words"],
        "status"
    );
}

#[test]
fn two_notes_on_one_paragraph() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let ada = place.registered(&chuck, "ada", 2);
    let body = place.file("log.md", LOG_BODY);
    let v1 = place.json(&[
        "propose",
        "decision",
        "boom-keeps-its-log",
        "Boom keeps its log.",
        "--body",
        &body,
        "--provenance",
        "run-3",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let target = format!("boom-keeps-its-log@{v1}");
    let mut names = Vec::new();
    for (person, key) in [("chuck", &chuck), ("ada", &ada)] {
        let answer = place.json(&[
            "note",
            &target,
            "--paragraph",
            "2",
            &format!("{person} asks which log."),
            "--person",
            person,
            "--key",
            key,
        ]);
        names.push(answer["note"].as_str().unwrap().to_owned());
    }
    let page = judges_page(&place, "boom-keeps-its-log", &v1);
    let at_two = noted(&page)
        .into_iter()
        .find(|(number, _)| *number == 2)
        .unwrap()
        .1;
    assert_eq!(at_two, names, "{page}");
    assert_eq!(page["paragraphs"][2]["notes"][0]["person"], "chuck");
    assert_eq!(page["paragraphs"][2]["notes"][1]["person"], "ada");
}

#[test]
fn a_version_with_no_note() {
    let place = Place::new();
    let (_, v1) = one_invariant(&place);
    let page = judges_page(&place, STATUS, &v1);
    for paragraph in page["paragraphs"].as_array().unwrap() {
        assert_eq!(paragraph["notes"], json!([]), "{page}");
    }
    assert_eq!(page["others"], json!([]));
}

/// ada's note on paragraph 2 of the narrative's `<v1>` and `<v2>`, which
/// answers it, giving `<v1>`, `<v2>` and the note's name.
fn answered_by_the_next_version(place: &Place) -> (String, String, String) {
    let ada = place.made_by("ada");
    place.settings_key(&ada);
    let v1 = one_narrative(place);
    let target = format!("{NAME}@{v1}");
    let name = place.json(&["note", &target, "--paragraph", "2", "Say which claims."])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let v2 = place.narrative(
        NAME,
        TITLE,
        &format!(
            "{}\nA drive is a store with its runner.\n",
            support::NARRATIVE
        ),
        &[
            "--amends",
            &v1,
            "--answers",
            &format!("{name}=Named them."),
            "--provenance",
            "run-2",
        ],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    (v1, v2, name)
}

#[test]
fn a_note_answered_by_the_next_version() {
    let place = Place::new();
    let (v1, v2, name) = answered_by_the_next_version(&place);
    let page = judges_page(&place, NAME, &v2);
    assert_eq!(paragraphs_giving(&page, &name), Vec::<u64>::new(), "{page}");
    let others = page["others"].as_array().unwrap();
    assert_eq!(others.len(), 1, "{page}");
    let other = &others[0];
    assert_eq!(other["note"], name.as_str());
    assert_eq!(other["version"], v1.as_str());
    assert_eq!(other["paragraph_words"], "Boom keeps claims.");
    assert_eq!(other["status"], "answered");
    assert_eq!(other["answer"]["version"], v2.as_str());
}

#[test]
fn the_note_on_its_own_versions_page() {
    let place = Place::new();
    let (v1, _, name) = answered_by_the_next_version(&place);
    let page = judges_page(&place, NAME, &v1);
    assert_eq!(paragraphs_giving(&page, &name), [2], "{page}");
    assert_eq!(page["others"], json!([]));
}

// The open notes of a waiting batch

/// The batches that wait on `accepter`, as the judge gives them through
/// its host.
fn waiting(place: &Place, accepter: &str) -> Vec<Value> {
    let text = place
        .opened()
        .read(|conn| boom_judge::host::waiting(accepter, conn))
        .unwrap();
    serde_json::from_str::<Value>(&text)
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

/// The batch whose head is `claim@version` among `batches`.
fn batch_of<'a>(batches: &'a [Value], claim: &str, version: &str) -> &'a Value {
    batches
        .iter()
        .find(|batch| batch["claim"] == claim && batch["version"] == version)
        .unwrap_or_else(|| panic!("no batch of {claim}@{version}: {batches:?}"))
}

/// The narrative's next version, amending `base` with one more paragraph
/// and the answers `answers`, each `<note>=<words>`, giving its version.
fn next_narrative(place: &Place, base: &str, extra: &str, answers: &[String]) -> String {
    let mut args = vec!["--amends", base, "--provenance", "run-2"];
    for answer in answers {
        args.extend(["--answers", answer.as_str()]);
    }
    place.narrative(
        NAME,
        TITLE,
        &format!("{}\n{extra}\n", support::NARRATIVE),
        &args,
    )["version"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A note by the one person of the store on paragraph `paragraph` of
/// `target`, giving its name.
fn note_on(place: &Place, target: &str, paragraph: u64, words: &str) -> String {
    place.noted(target, paragraph, words)["note"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_narrative_batch_with_two_open_notes() {
    let place = Place::new();
    let ada = place.made_by("ada");
    let v1 = one_narrative(&place);
    place.accepted(NAME, &v1, &ada);
    let target = format!("{NAME}@{v1}");
    let second = note_on(&place, &target, 2, "Say which claims.");
    let third = note_on(&place, &target, 3, "Say how.");
    let v2 = next_narrative(
        &place,
        &v1,
        "A drive is a store with its runner.",
        &[
            format!("{second}=Named them."),
            format!("{third}=Said how."),
        ],
    );
    let batches = waiting(&place, "ada");
    let notes = batch_of(&batches, NAME, &v2)["notes"].as_array().unwrap();
    let names: Vec<&str> = notes
        .iter()
        .map(|note| note["note"].as_str().unwrap())
        .collect();
    assert_eq!(names, [second.as_str(), third.as_str()], "{notes:?}");
    assert_eq!(notes[0]["paragraph"], 2);
    for note in notes {
        assert_eq!(note["answer"]["version"], v2.as_str(), "{note}");
    }
}

#[test]
fn a_note_that_an_accepted_version_answers() {
    let place = Place::new();
    let ada = place.made_by("ada");
    let v1 = one_narrative(&place);
    let note = note_on(&place, &format!("{NAME}@{v1}"), 2, "Say which claims.");
    let v2 = next_narrative(
        &place,
        &v1,
        "A drive is a store with its runner.",
        &[format!("{note}=Named them.")],
    );
    place.accepted(NAME, &v2, &ada);
    let v3 = next_narrative(&place, &v2, "A runner runs a drive.", &[]);
    let batches = waiting(&place, "ada");
    assert_eq!(batch_of(&batches, NAME, &v3)["notes"], json!([]));
}

#[test]
fn a_note_on_the_version_that_waits() {
    let place = Place::new();
    let (_, v1) = one_invariant(&place);
    let name = noted_on_status(&place, &v1);
    let batches = waiting(&place, "chuck");
    let batch = batch_of(&batches, STATUS, &v1);
    assert_eq!(batch["shape"], "ruling");
    let notes = batch["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{batch}");
    assert_eq!(notes[0]["note"], name.as_str());
    assert_eq!(notes[0]["status"], "open");
}

#[test]
fn a_batch_with_no_note() {
    let place = Place::new();
    let (_, v1) = one_invariant(&place);
    let batches = waiting(&place, "chuck");
    assert_eq!(batch_of(&batches, STATUS, &v1)["notes"], json!([]));
}
