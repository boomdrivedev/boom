//! The signed part of a person's note, which boom's judge prepares from
//! the store's tables alone, with no bytes to sign: a writer appends it as
//! written, with no signature, and it counts; and a note that would count
//! for nothing, which the judge refuses, saying why
//! (a-note-takes-no-touch-and-the-end-of-a-round-takes-one).

use boom::Failure;
use boom_judge::act::{self, AskedOfNote, PreparedNote};
use serde_json::{json, Value};

use super::intent_acts::{stopping, Stale};
use super::support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const MONEY: &str = "money-has-currency";
const DRIVE: &str = "Say what a drive is.";

/// The time of each note that a test asks for.
const AT: u64 = 1_763_424_000;

/// ada's note [`DRIVE`] on paragraph `paragraph` of `claim@version`.
fn asked(claim: &str, version: &str, paragraph: u64) -> AskedOfNote {
    AskedOfNote {
        claim: claim.to_owned(),
        version: version.to_owned(),
        paragraph,
        words: DRIVE.to_owned(),
        selected: None,
        person: "ada".to_owned(),
        at: AT,
    }
}

/// What the judge prepares for `asked` from the place's tables.
fn prepared(place: &Place, asked: &AskedOfNote) -> Result<PreparedNote, Failure> {
    place.opened().read(|db| act::noted(db, asked))
}

/// A store whose one person is ada, with a narrative of `body` proposed,
/// giving its version.
fn one_narrative(place: &Place, body: &str) -> String {
    place.made();
    place.narrative(NAME, "Boom, end to end", body, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_note_on_a_paragraph() {
    let place = Place::new();
    let version = one_narrative(&place, NARRATIVE);
    let note = prepared(&place, &asked(NAME, &version, 3)).unwrap();
    assert_eq!(note.repeats, None);
    let signed: Value = serde_json::from_str(&note.signed).unwrap();
    // The whole signed part, so it names neither `read_up_to` nor
    // `signers_last_act`.
    assert_eq!(
        signed,
        json!({
            "format": "boom-entry/1",
            "act": "noted",
            "at": AT,
            "rules": boom::judge::RULES,
            "actor": {"person": "ada"},
            "name": NAME,
            "version": version,
            "paragraph": 3,
            "fingerprint": boom::narrative::fingerprints(NARRATIVE)[2],
            "words": DRIVE,
        })
    );
    place.commit_by_hand(&[boom::entry::Event::of(&note.signed, None, &[])]);
    let last = place.log().pop().unwrap();
    assert_eq!(last["signed"], note.signed.as_str());
    assert_eq!(last["signature"], Value::Null);
    assert_eq!(last["counted"], true, "{last}");
    assert_eq!(place.show(NAME)["notes"][0]["note"], note.note.as_str());
    // The log holds the note now, so the same one adds nothing.
    let again = prepared(&place, &asked(NAME, &version, 3)).unwrap();
    assert_eq!(again.note, note.note);
    assert_eq!(again.repeats, last["number"].as_u64());
}

#[test]
fn a_note_on_an_older_draft() {
    let place = Place::new();
    place.made();
    let v1 = place.proposed(MONEY, "Every amount names its currency.");
    place.amended(MONEY, "Each amount names its currency.", &v1);
    let note = prepared(&place, &asked(MONEY, &v1, 0)).unwrap();
    let signed: Value = serde_json::from_str(&note.signed).unwrap();
    assert_eq!(signed["name"], MONEY);
    assert_eq!(signed["version"], v1.as_str());
    assert_eq!(signed["paragraph"], 0);
}

/// One case for each note that would count for nothing, each refusal
/// compared whole (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_a_note() {
    const BODY: &str = "# The log\n\nThe log keeps claims, and the log keeps notes.\n";
    let place = Place::new();
    let version = one_narrative(&place, BODY);
    let target = format!("{NAME}@{version}");
    let on_two = asked(NAME, &version, 2);
    let selecting = |words: &str| AskedOfNote {
        selected: Some(words.to_owned()),
        ..on_two.clone()
    };
    let cases = [
        (
            "an unregistered person",
            AskedOfNote {
                person: "cy".to_owned(),
                ..on_two.clone()
            },
            "no person cy is registered".to_owned(),
        ),
        (
            "a version not held",
            asked(NAME, "000000000000", 2),
            format!("the store holds no version {NAME}@000000000000: the claim {NAME} has no version 000000000000"),
        ),
        (
            "a claim not held",
            asked(MONEY, &version, 0),
            format!("the store holds no version {MONEY}@{version}: no claim has the name {MONEY}"),
        ),
        (
            "a paragraph past the last",
            asked(NAME, &version, 40),
            format!("{target} has its statement, paragraph 0, and 2 paragraphs: it has no paragraph 40"),
        ),
        (
            "words of spaces alone",
            AskedOfNote {
                words: "  ".to_owned(),
                ..on_two.clone()
            },
            "a note holds words: this one is empty".to_owned(),
        ),
        (
            "selected words that the paragraph lacks",
            selecting("always"),
            format!("paragraph 2 of {target} does not hold \"always\""),
        ),
        (
            "selected words that it holds two times",
            selecting("log keeps"),
            format!("paragraph 2 of {target} holds \"log keeps\" 2 times: select more words, so that the paragraph holds them one time"),
        ),
    ];
    let mut failures = Vec::new();
    for (what, asked, says) in cases {
        match prepared(&place, &asked) {
            Err(Failure::Refused(why)) if why == says => {}
            other => failures.push(format!("{what}: {other:?}, not a refusal saying {says:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// From stopped tables the judge gives no signed part, and names the event
/// that stopped them.
#[test]
fn a_note_from_stopped_tables() {
    let place = Place::new();
    let version = one_narrative(&place, NARRATIVE);
    let answer = place
        .opened()
        .read(|db| act::noted(&Stale(db), &asked(NAME, &version, 3)));
    match answer {
        Err(Failure::NotRun(why)) => assert_eq!(why, stopping().words()),
        other => panic!("the judge prepares no note from stopped tables: {other:?}"),
    }
}
