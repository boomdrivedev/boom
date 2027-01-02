//! A person's note on a paragraph of a version of any claim: an entry with
//! the person's name and no signature, open until a later version of the
//! claim answers it
//! (a-note-takes-no-touch-and-the-end-of-a-round-takes-one).

use super::support;

use boom::entry::{Act, Actor, Entry};
use boom_judge::act::{self, AskedOfNote};
use serde_json::{json, Value};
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

/// The amendment of `base` with `extra`, as `boom propose` answers it.
fn amend(place: &Place, base: &str, extra: &[&str]) -> boom::cli::Outcome {
    let file = place.file(
        "second.md",
        &format!("{NARRATIVE}\nA drive is a store with its runner.\n"),
    );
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
    place.run(&args)
}

/// The log's last entry, a note of `person` that counts and that no key
/// signed.
fn unsigned_note_of(place: &Place, person: &str) -> Value {
    let last = place.log().pop().unwrap();
    assert_eq!(last["act"], "noted", "{last}");
    assert_eq!(last["actor"], json!({"person": person}), "{last}");
    assert_eq!(last["rules"], boom::judge::RULES, "{last}");
    assert_eq!(last["signature"], Value::Null, "{last}");
    assert_eq!(last["counted"], true, "{last}");
    last
}

/// Boom's settings name chuck's key, and a note asks for none.
#[test]
fn a_note_written() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    place.settings_key(&chuck);
    let target = format!("{NAME}@{v1}");
    let signatures = place.keys.signatures();
    let outcome = place.run(&["note", &target, "--paragraph", "3", DRIVE]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(place.keys.signatures(), signatures, "a key signed");
    let last = unsigned_note_of(&place, "chuck");
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["name"], NAME);
    assert_eq!(signed["version"], v1);
    assert_eq!(signed["paragraph"], 3);
    assert_eq!(signed["words"], DRIVE);
    for absent in ["selected", "read_up_to", "signers_last_act"] {
        assert!(signed.get(absent).is_none(), "{absent}: {signed}");
    }
}

/// `--person` names the one of two persons who writes, whatever key Boom's
/// settings name.
#[test]
fn a_note_of_two_persons() {
    let place = Place::new();
    let ada = place.made();
    place.registered(&ada, "bo", 2);
    place.settings_key(&ada);
    let v1 = version(&place.narrative(NAME, TITLE, NARRATIVE, &[]));
    let target = format!("{NAME}@{v1}");
    let signatures = place.keys.signatures();
    let answer = place.json(&["note", &target, "--paragraph", "1", DRIVE, "--person", "bo"]);
    assert_eq!(answer["person"], "bo");
    assert_eq!(place.keys.signatures(), signatures, "a key signed");
    unsigned_note_of(&place, "bo");
}

/// Boom's settings name no key.
#[test]
fn a_note_with_no_key() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let answer = place.json(&["note", &format!("{NAME}@{v1}"), "--paragraph", "3", DRIVE]);
    assert_eq!(answer["person"], "chuck");
    unsigned_note_of(&place, "chuck");
}

/// `boom note` appends the signed part that the judge prepares for the same
/// note.
#[test]
fn the_commands_note_is_the_judges() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let asked = AskedOfNote {
        claim: NAME.to_owned(),
        version: v1.clone(),
        paragraph: 3,
        words: DRIVE.to_owned(),
        selected: Some("record".to_owned()),
        person: "chuck".to_owned(),
        at: place.env.clock.now(),
    };
    let prepared = place.opened().read(|db| act::noted(db, &asked)).unwrap();
    let answer = place.json(&[
        "note",
        &format!("{NAME}@{v1}"),
        "--paragraph",
        "3",
        "--selected",
        "record",
        DRIVE,
    ]);
    assert_eq!(answer["note"], prepared.note.as_str());
    let last = unsigned_note_of(&place, "chuck");
    assert_eq!(last["signed"], prepared.signed.as_str());
}

/// A note is judged by the rules that it was written under
/// (an-entry-is-judged-by-the-rules-it-was-written-under): a signed one and
/// one with no signature of each rule set that changed what a note
/// carries, and one of a person whom the store does not register, before a
/// replay of the whole log and after it.
#[test]
fn a_note_is_judged_by_its_rule_set() {
    const SIGNED: &str = "a note is signed by the person's key";
    const UNSIGNED: &str = "a note carries the person's name and no signature";
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let fingerprint = boom::narrative::fingerprints(NARRATIVE)[1].clone();
    // The rule set, the person, whether chuck's key signs the note, and why
    // it counts for nothing, where it does.
    let cases: [(u32, &str, bool, Option<&str>); 11] = [
        (1, "chuck", false, None),
        (1, "chuck", true, Some(UNSIGNED)),
        (2, "chuck", false, Some(SIGNED)),
        (2, "chuck", true, None),
        (5, "chuck", false, Some(SIGNED)),
        (5, "chuck", true, None),
        (10, "chuck", false, Some(SIGNED)),
        (10, "chuck", true, None),
        (11, "chuck", false, None),
        (11, "chuck", true, Some(UNSIGNED)),
        (11, "cy", false, Some("no person cy is registered")),
    ];
    let before = place.log().len();
    for (rules, person, signed, _) in cases {
        place.append_by_hand(
            &Entry {
                at: 1_763_424_500,
                rules,
                read: None,
                actor: Actor::Person(person.to_owned()),
                act: Act::Noted {
                    name: NAME.to_owned(),
                    version: v1.clone(),
                    paragraph: 2,
                    fingerprint: fingerprint.clone(),
                    words: format!("{person}, rule set {rules}, signed: {signed}."),
                    selected: None,
                },
            },
            signed.then(|| std::path::Path::new(&chuck)),
        );
    }
    let judged = |when: &str| {
        let log = place.log();
        let mut failures = Vec::new();
        for (entry, (rules, person, signed, why)) in log[before..].iter().zip(cases) {
            if entry["counted"] != why.is_none() || entry["reason"].as_str() != why {
                failures.push(format!(
                    "{when}, rule set {rules}, {person}, signed: {signed}: {entry}"
                ));
            }
        }
        assert_eq!(log.len(), before + cases.len());
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        let open = place.show(NAME)["notes"].as_array().unwrap().len();
        assert_eq!(open, cases.iter().filter(|case| case.3.is_none()).count());
    };
    judged("before the replay");
    assert_eq!(place.json(&["verify"])["rebuilt"], json!([]));
    judged("after the replay");
}

const MONEY: &str = "money-has-currency";

/// A note is taken on a version of any status, with no key.
#[test]
fn a_note_on_a_version_of_each_status() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let proposed = place.proposed("names-no-plan", "A claim names no plan.");
    let old = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &old, &chuck);
    let accepted = place.amended(MONEY, "Each amount names its currency.", &old);
    place.accepted(MONEY, &accepted, &chuck);
    let rejected = place.proposed("orders-are-paid-once", "An order is paid once.");
    place.json(&[
        "reject",
        &format!("orders-are-paid-once@{rejected}"),
        "--reason",
        "Not yet.",
        "--key",
        &chuck,
    ]);
    let withdrawn = place.proposed("amounts-in-cents", "Every amount is in cents.");
    place.json(&[
        "withdraw",
        &format!("amounts-in-cents@{withdrawn}"),
        "--reason",
        "A duplicate.",
        "--provenance",
        "run-1",
    ]);
    let signatures = place.keys.signatures();
    for (name, version, status) in [
        ("names-no-plan", &proposed, "proposed"),
        (MONEY, &accepted, "accepted"),
        (MONEY, &old, "superseded"),
        ("orders-are-paid-once", &rejected, "rejected"),
        ("amounts-in-cents", &withdrawn, "withdrawn"),
    ] {
        assert_eq!(place.status(name, version), status, "{name}@{version}");
        let entries = place.log().len();
        let target = format!("{name}@{version}");
        let outcome = place.run(&["note", &target, "--paragraph", "0", "Say more."]);
        assert_eq!(outcome.code, 0, "{status}: {outcome:?}");
        assert_eq!(place.log().len(), entries + 1, "{status}");
        unsigned_note_of(&place, "chuck");
        assert_eq!(place.status(name, version), status, "{name}@{version}");
    }
    assert_eq!(place.keys.signatures(), signatures, "a key signed");
}

/// An agent proposes `<v2>` on the draft that the person reads: their note
/// on `<v1>` stands, open, and holds the next version to an answer.
#[test]
fn a_note_on_an_older_draft() {
    let place = Place::new();
    place.made_by("chuck");
    let v1 = place.proposed(MONEY, "Every amount names its currency.");
    let v2 = place.amended(MONEY, "Each amount names its currency.", &v1);
    let note = place.json(&[
        "note",
        &format!("{MONEY}@{v1}"),
        "--paragraph",
        "0",
        "Which currency?",
    ])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    unsigned_note_of(&place, "chuck");
    let shown = place.show(MONEY)["notes"].clone();
    assert_eq!(shown.as_array().unwrap().len(), 1, "{shown}");
    assert_eq!(shown[0]["note"], note.as_str());
    assert_eq!(shown[0]["version"], v1.as_str());
    assert_eq!(shown[0]["status"], "open");
    place.refused(
        &[
            "propose",
            "invariant",
            MONEY,
            "An amount names its currency.",
            "--amends",
            &v2,
            "--provenance",
            "run-3",
        ],
        &note,
    );
}

/// Each command that keeps `--person` signs with no key, and its help says
/// so.
#[test]
fn a_person_is_named_only_where_no_key_signs() {
    let place = Place::new();
    for command in ["note", "send", "withdraw", "append"] {
        let help = place.run_bare(&[command, "--help"]).stdout;
        let words = help.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains("--person <NAME>"), "{command}: {help}");
        assert!(words.contains("since no key signs"), "{command}: {help}");
    }
}

#[test]
fn the_same_note_twice() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let target = format!("{NAME}@{v1}");
    let first = place.noted(&target, 3, DRIVE);
    let second = place.noted(&target, 3, DRIVE);
    assert_eq!(first["note"], second["note"]);
    assert_eq!(first["entry"], second["entry"]);
    assert_eq!(place.acts().iter().filter(|act| *act == "noted").count(), 1);
}

#[test]
fn a_note_from_an_agent() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let fingerprint = boom::sha256_hex(b"Boom keeps claims.")[..12].to_owned();
    place.append_by_hand(
        &Entry {
            at: 1_763_424_500,
            rules: boom::judge::RULES,
            read: None,
            actor: Actor::Agent {
                provenance: "run-1".to_owned(),
            },
            act: Act::Noted {
                name: NAME.to_owned(),
                version: v1.clone(),
                paragraph: 2,
                fingerprint,
                words: DRIVE.to_owned(),
                selected: None,
            },
        },
        None,
    );
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["counted"], false);
    assert!(
        last["reason"]
            .as_str()
            .unwrap()
            .contains("only a person writes a note"),
        "{last}"
    );
    assert_eq!(place.show(NAME)["notes"], json!([]));
}

// A withdrawal, a send and a note alone count with no signature

#[test]
fn an_unsigned_accept_counts_for_nothing() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    place.append_by_hand(&support::accept_entry("chuck", NAME, &v1), None);
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["counted"], false);
    assert_eq!(last["reason"], "a person's act needs their signature");
    assert_eq!(place.status(NAME, &v1), "proposed");
}

#[test]
fn a_signed_withdrawal_counts_for_nothing() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let version = place.json(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--key",
        &chuck,
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.append_by_hand(
        &Entry {
            at: 1_763_424_500,
            rules: boom::judge::RULES,
            read: None,
            actor: Actor::Person("chuck".to_owned()),
            act: Act::Withdrawn {
                versions: vec![boom::entry::Named {
                    name: "money-has-currency".to_owned(),
                    version: version.clone(),
                }],
                reason: "a duplicate".to_owned(),
            },
        },
        Some(std::path::Path::new(&chuck)),
    );
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["counted"], false, "{last}");
    assert_eq!(place.status("money-has-currency", &version), "proposed");
}

#[test]
fn a_note_on_a_paragraph_of_another_fingerprint() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    place.append_by_hand(
        &Entry {
            at: 1_763_424_500,
            rules: boom::judge::RULES,
            read: None,
            actor: Actor::Person("chuck".to_owned()),
            act: Act::Noted {
                name: NAME.to_owned(),
                version: v1,
                paragraph: 2,
                fingerprint: "000000000000".to_owned(),
                words: DRIVE.to_owned(),
                selected: None,
            },
        },
        None,
    );
    let last = place.log().last().unwrap().clone();
    assert_eq!(last["counted"], false, "{last}");
    // A replay of the whole log judges it the same way.
    place.json(&["verify"]);
    assert_eq!(place.show(NAME)["notes"], json!([]));
}

#[test]
fn an_amendment_answers_the_note() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let note = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let answer = format!("{note}=Section 10 now says it.");
    let outcome = amend(&place, &v1, &["--answers", &answer, "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let v2 = version(&serde_json::from_str(&outcome.stdout).unwrap());
    let shown = place.show(NAME);
    assert_eq!(shown["notes"][0]["note"], note);
    assert_eq!(shown["notes"][0]["status"], "answered");
    assert_eq!(
        shown["notes"][0]["answer"],
        json!({"version": v2, "words": "Section 10 now says it."})
    );
    let words = place.run(&["show", NAME]).stdout;
    assert!(
        words.contains(&format!("answered by {NAME}@{v2}: Section 10 now says it.")),
        "{words}"
    );
    // The answer is part of the version's content.
    assert_eq!(
        place.show(&format!("{NAME}@{v2}"))["answers"],
        json!([{"note": note, "words": "Section 10 now says it."}])
    );
}

#[test]
fn the_notes_on_an_old_draft() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let note = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let answer = format!("{note}=Section 10 now says it.");
    let outcome = amend(&place, &v1, &["--answers", &answer, "--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let v2 = version(&serde_json::from_str(&outcome.stdout).unwrap());
    // The draft that the note is on is superseded, and the new draft
    // answers its note.
    assert_eq!(place.show(&format!("{NAME}@{v1}"))["status"], "superseded");
    let shown = place.show(NAME);
    assert_eq!(shown["notes"][0]["status"], "answered");
    assert_eq!(shown["notes"][0]["answer"]["version"], v2.as_str());
}

#[test]
fn an_amendment_that_leaves_a_note_open() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let note = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = place.log();
    let outcome = amend(&place, &v1, &[]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    for words in [note.as_str(), "paragraph 3", DRIVE] {
        assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
    }
    assert_eq!(place.log(), before);
}

#[test]
fn the_answer_rejected() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let note = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let outcome = amend(
        &place,
        &v1,
        &["--answers", &format!("{note}=It does now."), "--json"],
    );
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let v2 = version(&serde_json::from_str(&outcome.stdout).unwrap());
    assert_eq!(place.show(NAME)["notes"][0]["status"], "answered");
    place.json(&[
        "reject",
        &format!("{NAME}@{v2}"),
        "--reason",
        "The answer does not say it.",
        "--key",
        &chuck,
    ]);
    let shown = place.show(NAME);
    assert_eq!(shown["notes"][0]["status"], "open");
    assert_eq!(shown["notes"][0]["answer"], Value::Null);
}

#[test]
fn the_answer_withdrawn() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let note = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let outcome = amend(
        &place,
        &v1,
        &["--answers", &format!("{note}=It does now."), "--json"],
    );
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let v2 = version(&serde_json::from_str(&outcome.stdout).unwrap());
    assert_eq!(place.show(NAME)["notes"][0]["status"], "answered");
    place.json(&[
        "withdraw",
        &format!("{NAME}@{v2}"),
        "--reason",
        "The answer does not say it.",
        "--provenance",
        "run-2",
    ]);
    let shown = place.show(NAME);
    assert_eq!(shown["notes"][0]["status"], "open");
    assert_eq!(shown["notes"][0]["answer"], Value::Null);
}

#[test]
fn a_note_of_another_narrative() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let other =
        version(&place.narrative("boom-for-a-reader", "Boom, for a reader", NARRATIVE, &[]));
    let note = place.noted(&format!("boom-for-a-reader@{other}"), 2, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = place.log();
    let outcome = amend(&place, &v1, &["--answers", &format!("{note}=Not here.")]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(outcome.stderr.contains(&note), "{outcome:?}");
    assert!(outcome.stderr.contains("boom-for-a-reader"), "{outcome:?}");
    assert_eq!(place.log(), before);
}

#[test]
fn an_answer_to_a_note_that_does_not_exist() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let outcome = amend(&place, &v1, &["--answers", "0123456789ab=No such note."]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains("no note has the name 0123456789ab"),
        "{outcome:?}"
    );
}

#[test]
fn a_note_answered_as_json() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let answer = place.noted(&format!("{NAME}@{v1}"), 1, DRIVE);
    assert_eq!(answer["format"], "boom-note/2");
    assert_eq!(answer["claim"], NAME);
    assert_eq!(answer["selected"], Value::Null);
    assert_eq!(answer["note"].as_str().unwrap().len(), 12);
    assert_eq!(
        answer["note"],
        boom::narrative::note_name(NAME, &v1, 1, DRIVE, "chuck", None)
    );
}

const BOOK: &str = "elaboration:boom/the-design-book";

/// The elaboration `boom/<name>` as a note gives it.
fn elaboration(name: &str) -> Value {
    json!({
        "repository": "boom",
        "name": name,
        "reference": format!("elaboration:boom/{name}"),
    })
}

/// The narrative `name`, proposed from `origin`, giving its version.
fn from(place: &Place, name: &str, origin: &str) -> String {
    version(&place.narrative(name, TITLE, NARRATIVE, &["--origin", origin]))
}

#[test]
fn a_note_reaches_the_elaboration_of_its_version() {
    let place = Place::new();
    place.made_by("chuck");
    let v1 = from(&place, NAME, BOOK);
    place.noted(&format!("{NAME}@{v1}"), 3, DRIVE);
    let shown = place.show(NAME);
    assert_eq!(
        shown["notes"][0]["elaboration"],
        elaboration("the-design-book")
    );
    assert_eq!(shown["notes"][0]["claim"], NAME);
    let at_version = place.show(&format!("{NAME}@{v1}"));
    assert_eq!(
        at_version["notes"][0]["elaboration"],
        elaboration("the-design-book")
    );
    let words = place.run(&["show", NAME]);
    assert!(
        words
            .stdout
            .contains(&format!("{DRIVE}\n  elaboration: {BOOK}\n  open\n")),
        "{words:?}"
    );
}

#[test]
fn a_note_on_a_version_of_no_elaboration() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    place.noted(&format!("{NAME}@{v1}"), 3, DRIVE);
    let shown = place.show(NAME);
    assert_eq!(shown["notes"][0]["elaboration"], Value::Null);
    let words = place.run(&["show", NAME]);
    assert!(!words.stdout.contains("elaboration:"), "{words:?}");
}

#[test]
fn each_note_keeps_the_elaboration_of_its_version() {
    let place = Place::new();
    place.made_by("chuck");
    let v1 = from(&place, NAME, "elaboration:boom/one");
    let first = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let answers = format!("{first}=Section 10 now says it.");
    let v2 = amend(
        &place,
        &v1,
        &["--origin", "elaboration:boom/two", "--answers", &answers],
    );
    assert_eq!(v2.code, 0, "{v2:?}");
    let v2 = version(&place.show(NAME)["newest"]);
    place.noted(&format!("{NAME}@{v2}"), 2, "Say what a store is.");
    let notes = place.show(NAME)["notes"].clone();
    assert_eq!(notes[0]["version"], v1);
    assert_eq!(notes[0]["elaboration"], elaboration("one"));
    assert_eq!(notes[1]["version"], v2);
    assert_eq!(notes[1]["elaboration"], elaboration("two"));
}

#[test]
fn the_open_notes_of_an_elaboration() {
    let place = Place::new();
    place.made_by("chuck");
    let open = from(&place, NAME, BOOK);
    let open_note = place.noted(&format!("{NAME}@{open}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let answered = from(&place, "change-records", BOOK);
    let answered_note = place.noted(&format!("change-records@{answered}"), 2, "Say more.")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let file = place.file("change-records-2.md", &format!("{NARRATIVE}\nMore.\n"));
    let answers = format!("{answered_note}=It says more.");
    let outcome = place.run(&[
        "propose",
        "narrative",
        "change-records",
        TITLE,
        "--body",
        &file,
        "--amends",
        &answered,
        "--origin",
        BOOK,
        "--answers",
        &answers,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let other = from(&place, "the-lineage", "elaboration:boom/other");
    place.noted(&format!("the-lineage@{other}"), 2, "Not this one.");
    let entries = place.log().len();
    let answer = place.json(&["query", "--elaboration", "boom/the-design-book"]);
    assert_eq!(answer["format"], "boom-query/3");
    assert_eq!(answer["claims"], json!([]));
    assert_eq!(answer["elaboration"], elaboration("the-design-book"));
    let notes = answer["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{answer}");
    assert_eq!(notes[0]["note"], open_note.as_str());
    assert_eq!(notes[0]["claim"], NAME);
    assert_eq!(notes[0]["version"], open);
    assert_eq!(notes[0]["paragraph"], 3);
    assert_eq!(notes[0]["person"], "chuck");
    assert_eq!(notes[0]["words"], DRIVE);
    assert_eq!(notes[0]["status"], "open");
    assert_eq!(notes[0]["elaboration"], elaboration("the-design-book"));
    let words = place.run(&["query", "--elaboration", "boom/the-design-book"]);
    assert!(
        words
            .stdout
            .starts_with(&format!("Boom: 1 open note of {BOOK}, at entry ")),
        "{words:?}"
    );
    assert_eq!(place.log().len(), entries);
}

#[test]
fn an_elaboration_with_no_open_note() {
    let place = Place::new();
    place.made_by("chuck");
    let answer = place.json(&["query", "--elaboration", "boom/nothing-yet"]);
    assert_eq!(answer["notes"], json!([]));
    assert_eq!(answer["repository"], Value::Null);
}

#[test]
fn an_elaboration_query_in_its_form() {
    let place = Place::new();
    place.made_by("chuck");
    for (extra, words) in [
        (
            vec!["--repository", "boom"],
            "boom query takes --elaboration or --repository, and not both",
        ),
        (
            vec!["--path", "boom:README.md"],
            "boom query takes --elaboration or --path, and not both",
        ),
        (
            vec!["--if-declared"],
            "boom query takes --elaboration or --if-declared, and not both",
        ),
    ] {
        let mut args = vec!["query", "--elaboration", "boom/the-design-book"];
        args.extend(extra);
        place.refused(&args, words);
    }
    place.refused(
        &["query", "--elaboration", "the-design-book"],
        "an elaboration is <repository>/<name>",
    );
}

// A note on any claim comes with rule set 5

const STATUS: &str = "status-read-from-events";
const RECORD: &str = "A record never holds its status.";

/// A store whose one person is chuck, with the invariant
/// `status-read-from-events` proposed by an agent, giving chuck's key and
/// its version.
fn one_invariant(place: &Place) -> (String, String) {
    let chuck = place.made_by("chuck");
    (chuck, place.proposed(STATUS, RECORD))
}

/// chuck's note of rule set `rules` on paragraph `paragraph` of
/// `name@version`, with `fingerprint` and `selected`, signed by chuck's
/// key where `rules` asks for it, and committed as another program would,
/// giving what `boom log` gives of it.
fn noted_by_hand(
    place: &Place,
    chuck: &str,
    rules: u32,
    (name, version): (&str, &str),
    (paragraph, fingerprint): (u64, &str),
    selected: Option<boom::entry::Selected>,
) -> Value {
    place.append_by_hand(
        &Entry {
            at: 1_763_424_500,
            rules,
            read: None,
            actor: Actor::Person("chuck".to_owned()),
            act: Act::Noted {
                name: name.to_owned(),
                version: version.to_owned(),
                paragraph,
                fingerprint: fingerprint.to_owned(),
                words: "Say which record.".to_owned(),
                selected,
            },
        },
        (boom::judge::READS..boom::judge::UNSIGNED_NOTES)
            .contains(&rules)
            .then(|| std::path::Path::new(chuck)),
    );
    place.log().pop().unwrap()
}

/// The reason that `boom log` gives an entry that counts for nothing.
fn refused_for(logged: &Value) -> &str {
    assert_eq!(logged["counted"], false, "{logged}");
    logged["reason"].as_str().unwrap()
}

/// The fingerprint of a statement, its paragraph 0.
fn statement_fingerprint(statement: &str) -> String {
    boom::sha256_hex(statement.as_bytes())[..12].to_owned()
}

#[test]
fn a_note_of_rule_set_4_on_an_invariant() {
    let place = Place::new();
    let (chuck, v1) = one_invariant(&place);
    let logged = noted_by_hand(
        &place,
        &chuck,
        4,
        (STATUS, &v1),
        (0, &statement_fingerprint(RECORD)),
        None,
    );
    let reason = refused_for(&logged);
    assert!(
        reason.contains("a note of rule set 4 is on a paragraph of a narrative's body"),
        "{reason}"
    );
}

#[test]
fn a_note_on_a_statement_of_another_fingerprint() {
    let place = Place::new();
    let (chuck, v1) = one_invariant(&place);
    let logged = noted_by_hand(
        &place,
        &chuck,
        boom::judge::RULES,
        (STATUS, &v1),
        (0, "000000000000"),
        None,
    );
    let reason = refused_for(&logged);
    assert!(
        reason.contains(&format!(
            "paragraph 0 of {STATUS}@{v1} has the fingerprint {}",
            statement_fingerprint(RECORD)
        )),
        "{reason}"
    );
    // The same note on the statement's own fingerprint counts.
    let logged = noted_by_hand(
        &place,
        &chuck,
        boom::judge::RULES,
        (STATUS, &v1),
        (0, &statement_fingerprint(RECORD)),
        None,
    );
    assert_eq!(logged["counted"], true, "{logged}");
}

#[test]
fn selected_words_that_the_paragraph_does_not_hold() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let fingerprint = boom::narrative::fingerprints(NARRATIVE)[1].clone();
    let logged = noted_by_hand(
        &place,
        &chuck,
        boom::judge::RULES,
        (NAME, &v1),
        (2, &fingerprint),
        Some(boom::entry::Selected {
            words: "always changed".to_owned(),
            before: String::new(),
            after: String::new(),
        }),
    );
    let reason = refused_for(&logged);
    assert!(
        reason.contains(&format!(
            "paragraph 2 of {NAME}@{v1} does not hold the selected words \"always changed\""
        )),
        "{reason}"
    );
}

#[test]
fn words_before_of_more_than_32_characters() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let fingerprint = boom::narrative::fingerprints(NARRATIVE)[1].clone();
    let logged = noted_by_hand(
        &place,
        &chuck,
        boom::judge::RULES,
        (NAME, &v1),
        (2, &fingerprint),
        Some(boom::entry::Selected {
            words: "claims".to_owned(),
            before: "x".repeat(33),
            after: String::new(),
        }),
    );
    let reason = refused_for(&logged);
    assert!(
        reason.contains("the words before selected words hold 32 characters or fewer"),
        "{reason}"
    );
}

/// The amendment of `status-read-from-events@<base>` of rule set
/// `rules`, answering `answers`, committed by hand as an agent's,
/// giving what `boom log` gives of it.
fn amended_by_hand(
    place: &Place,
    rules: u32,
    base: &str,
    answers: Vec<boom::claim::Answer>,
) -> Value {
    let mut amendment = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        STATUS,
        "A record never holds its status: the log does.",
        Vec::new(),
        None,
        Some(base.to_owned()),
        None,
    );
    amendment.answers = answers;
    amendment.version = amendment.fingerprint(None);
    place.append_by_hand(
        &Entry {
            at: 1_763_424_600,
            rules,
            read: None,
            actor: Actor::Agent {
                provenance: "an-old-boom".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(amendment),
                imported: None,
                attach: None,
                correlation: None,
            },
        },
        None,
    );
    place.log().pop().unwrap()
}

/// chuck's note of rule set 5 on the statement of
/// `status-read-from-events@<version>`, giving its name.
fn noted_on_the_statement(place: &Place, chuck: &str, version: &str) -> String {
    let logged = noted_by_hand(
        place,
        chuck,
        boom::judge::RULES,
        (STATUS, version),
        (0, &statement_fingerprint(RECORD)),
        None,
    );
    assert_eq!(logged["counted"], true, "{logged}");
    boom::narrative::note_name(STATUS, version, 0, "Say which record.", "chuck", None)
}

#[test]
fn a_version_of_rule_set_4_of_an_invariant_that_answers_a_note() {
    let place = Place::new();
    let (chuck, v1) = one_invariant(&place);
    let note = noted_on_the_statement(&place, &chuck, &v1);
    let logged = amended_by_hand(
        &place,
        4,
        &v1,
        vec![boom::claim::Answer {
            note,
            words: "It names the record now.".to_owned(),
        }],
    );
    let reason = refused_for(&logged);
    assert!(
        reason.contains("only a narrative answers notes under rule set 4"),
        "{reason}"
    );
}

#[test]
fn a_version_of_rule_set_4_of_an_invariant_with_a_note_open() {
    let place = Place::new();
    let (chuck, v1) = one_invariant(&place);
    let note = noted_on_the_statement(&place, &chuck, &v1);
    let logged = amended_by_hand(&place, 4, &v1, Vec::new());
    assert_eq!(logged["counted"], true, "{logged}");
    let state = place.opened().state().unwrap();
    let open: Vec<&str> = state
        .open_notes(STATUS)
        .iter()
        .map(|open| open.name.as_str())
        .collect();
    assert_eq!(open, [note.as_str()]);
}

// A note on any claim's paragraph, and the words selected in it

/// A decision's body, whose context has four paragraphs. Paragraph 2 holds `the
/// log` two times.
const LOG_BODY: &str = concat!("## Context\n\nBoom keeps every claim in the log, and the log is *never* changed.\n\nName the other option.\n\nWe take this one.\n", support::after_context!());

const LOGGED: &str = "boom-keeps-its-log";

/// A store whose one person is chuck, the key of Boom's settings, with
/// the decision `boom-keeps-its-log` proposed with [`LOG_BODY`], giving
/// its version.
fn one_decision(place: &Place) -> String {
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let body = place.file("log.md", LOG_BODY);
    place.json(&[
        "propose",
        "decision",
        LOGGED,
        "Boom keeps its log.",
        "--body",
        &body,
        "--provenance",
        "run-3",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The signed part of the last entry of the log.
fn last_signed(place: &Place) -> Value {
    let last = place.log().pop().unwrap();
    assert_eq!(last["counted"], true, "{last}");
    serde_json::from_str(last["signed"].as_str().unwrap()).unwrap()
}

#[test]
fn a_note_on_an_invariants_statement() {
    let place = Place::new();
    let (chuck, v1) = one_invariant(&place);
    place.settings_key(&chuck);
    let target = format!("{STATUS}@{v1}");
    let answer = place.json(&["note", &target, "--paragraph", "0", "Say which record."]);
    assert_eq!(answer["paragraph"], 0, "{answer}");
    let signed = last_signed(&place);
    assert_eq!(signed["act"], "noted");
    assert_eq!(signed["actor"], json!({"person": "chuck"}));
    assert_eq!(signed["paragraph"], 0);
    assert_eq!(signed["fingerprint"], statement_fingerprint(RECORD));
}

#[test]
fn a_note_on_a_paragraph_of_a_decisions_body() {
    let place = Place::new();
    let v1 = one_decision(&place);
    let target = format!("{LOGGED}@{v1}");
    place.json(&[
        "note",
        &target,
        "--paragraph",
        "2",
        "Name the other option.",
    ]);
    let signed = last_signed(&place);
    assert_eq!(signed["paragraph"], 2);
    assert_eq!(
        signed["fingerprint"],
        boom::narrative::fingerprints(LOG_BODY)[1]
    );
}

#[test]
fn words_selected_in_a_paragraph() {
    let place = Place::new();
    let v1 = one_decision(&place);
    let target = format!("{LOGGED}@{v1}");
    let answer = place.json(&[
        "note",
        &target,
        "--paragraph",
        "2",
        "--selected",
        "never changed",
        "Say who could change it.",
    ]);
    let selected = json!({
        "words": "never changed",
        "before": "in the log, and the log is ",
        "after": ".",
    });
    assert_eq!(answer["selected"], selected, "{answer}");
    assert_eq!(last_signed(&place)["selected"], selected);
}

#[test]
fn words_selected_in_a_statement() {
    let place = Place::new();
    let (chuck, v1) = one_invariant(&place);
    place.settings_key(&chuck);
    let target = format!("{STATUS}@{v1}");
    place.json(&[
        "note",
        &target,
        "--paragraph",
        "0",
        "--selected",
        "status",
        "Which status?",
    ]);
    assert_eq!(
        last_signed(&place)["selected"],
        json!({
            "words": "status",
            "before": "A record never holds its ",
            "after": ".",
        })
    );
}

#[test]
fn the_same_words_on_other_selected_words() {
    let place = Place::new();
    let v1 = one_decision(&place);
    let target = format!("{LOGGED}@{v1}");
    let note = |selected: &str| {
        place.json(&[
            "note",
            &target,
            "--paragraph",
            "2",
            "--selected",
            selected,
            "Say who.",
        ])["note"]
            .clone()
    };
    assert_ne!(note("never changed"), note("every claim"));
    assert_eq!(place.acts().iter().filter(|act| *act == "noted").count(), 2);
}

#[test]
fn a_note_with_no_selected_words_keeps_its_name() {
    let place = Place::new();
    let (chuck, v1) = one_narrative(&place);
    let fingerprint = boom::narrative::fingerprints(NARRATIVE)[2].clone();
    let logged = noted_by_hand(&place, &chuck, 4, (NAME, &v1), (3, &fingerprint), None);
    assert_eq!(logged["counted"], true, "{logged}");
    let content = json!([NAME, v1, 3, "Say which record.", "chuck"]).to_string();
    let named_under_4 = boom::sha256_hex(content.as_bytes())[..12].to_owned();
    assert_eq!(place.show(NAME)["notes"][0]["note"], named_under_4);
}

/// One case for each refusal of `boom note`'s input, each answer
/// compared whole (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_boom_notes_input() {
    let place = Place::new();
    let decision = one_decision(&place);
    let status = place.proposed(STATUS, RECORD);
    let body: String = (1..=12).map(|n| format!("Paragraph {n}.\n\n")).collect();
    let narrative = version(&place.narrative(NAME, TITLE, &body, &[]));
    let logged = format!("{LOGGED}@{decision}");
    let invariant = format!("{STATUS}@{status}");
    let twelve = format!("{NAME}@{narrative}");
    let chuck = place.key_of("chuck");
    let cases: Vec<(&str, Vec<&str>, String)> = vec![
        (
            "a version that the store does not hold",
            vec!["status-read-from-events@000000000000", "--paragraph", "0", DRIVE],
            "boom: refused: the store holds no version status-read-from-events@000000000000: the claim status-read-from-events has no version 000000000000\n".to_owned(),
        ),
        (
            "a paragraph the version does not have",
            vec![&twelve, "--paragraph", "40", DRIVE],
            format!("boom: refused: {twelve} has its statement, paragraph 0, and 12 paragraphs: it has no paragraph 40\n"),
        ),
        (
            "a paragraph of a claim with no body",
            vec![&invariant, "--paragraph", "1", DRIVE],
            format!("boom: refused: {invariant} has its statement, paragraph 0, alone: it has no paragraph 1\n"),
        ),
        (
            "empty words",
            vec![&logged, "--paragraph", "2", "  "],
            "boom: refused: a note holds words: this one is empty\n".to_owned(),
        ),
        (
            "empty selected words",
            vec![&logged, "--paragraph", "2", "--selected", " ", DRIVE],
            format!("boom: refused: paragraph 2 of {logged} holds no empty words: select one word or more\n"),
        ),
        (
            "words the paragraph does not hold",
            vec![&logged, "--paragraph", "2", "--selected", "always changed", DRIVE],
            format!("boom: refused: paragraph 2 of {logged} does not hold \"always changed\"\n"),
        ),
        (
            "words the paragraph holds twice",
            vec![&logged, "--paragraph", "2", "--selected", "the log", DRIVE],
            format!("boom: refused: paragraph 2 of {logged} holds \"the log\" 2 times: select more words, so that the paragraph holds them one time\n"),
        ),
        (
            "a person not registered",
            vec![&logged, "--paragraph", "2", DRIVE, "--person", "cy"],
            "boom: refused: cy is not registered in this store: --person names a person it registers\n".to_owned(),
        ),
        (
            "an agent",
            vec![&logged, "--paragraph", "2", DRIVE, "--provenance", "run-1"],
            "boom: refused: only a person writes a note: boom note takes no --provenance\n".to_owned(),
        ),
        (
            "a key given",
            vec![&logged, "--paragraph", "2", DRIVE, "--key", &chuck],
            "boom: refused: error: unexpected argument '--key' found\n\n  tip: to pass '--key' as a value, use '-- --key'\n\nUsage: boom note --paragraph <N> <TARGET> <WORDS>\n\nFor more information, try '--help'.\n".to_owned(),
        ),
    ];
    let signatures = place.keys.signatures();
    let mut failures = Vec::new();
    let mut refused = |cases: Vec<(&str, Vec<&str>, String)>| {
        let before = place.log();
        for (what, args, says) in cases {
            let mut args = args;
            args.insert(0, "note");
            let outcome = place.run(&args);
            if outcome.code != 2 || outcome.stderr != says {
                failures.push(format!(
                    "{what}: exit {} saying {:?}, not exit 2 saying {says:?}",
                    outcome.code, outcome.stderr
                ));
            }
        }
        assert_eq!(place.log(), before);
    };
    refused(cases);
    assert_eq!(place.keys.signatures(), signatures, "a key signed");
    place.registered(&chuck, "bo", 2);
    refused(vec![(
        "two persons and no --person",
        vec![&logged, "--paragraph", "2", DRIVE],
        "boom: refused: the store registers 2 persons: --person names the person who writes\n"
            .to_owned(),
    )]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// A version of any claim answers the open notes of its claim

/// chuck's note on the statement of `status-read-from-events@<v1>`, by
/// boom note, giving its name.
fn noted_on_status(place: &Place, v1: &str) -> String {
    place.noted(&format!("{STATUS}@{v1}"), 0, "Say which record.")["note"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn an_amendment_of_an_invariant_answers_its_note() {
    let place = Place::new();
    let (_, v1) = one_invariant(&place);
    let note = noted_on_status(&place, &v1);
    let answer = place.json(&[
        "propose",
        "invariant",
        STATUS,
        "A record never holds its status: the log does.",
        "--amends",
        &v1,
        "--answers",
        &format!("{note}=It names the record now."),
        "--provenance",
        "run-2",
    ]);
    let v2 = answer["version"].as_str().unwrap();
    let shown = place.show(STATUS)["notes"][0].clone();
    assert_eq!(shown["note"], note.as_str());
    assert_eq!(shown["status"], "answered");
    assert_eq!(
        shown["answer"],
        json!({ "version": v2, "words": "It names the record now." })
    );
}

#[test]
fn an_amendment_of_a_decision_that_leaves_a_note_open() {
    let place = Place::new();
    let v1 = one_decision(&place);
    let note = place.json(&[
        "note",
        &format!("{LOGGED}@{v1}"),
        "--paragraph",
        "2",
        "Name the other option.",
    ])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let body = place.file("log-2.md", &format!("{LOG_BODY}\nWe weighed one more.\n"));
    let outcome = place.refused(
        &[
            "propose",
            "decision",
            LOGGED,
            "Boom keeps its log.",
            "--body",
            &body,
            "--amends",
            &v1,
            "--provenance",
            "run-4",
        ],
        &note,
    );
    for words in ["paragraph 2", "Name the other option."] {
        assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
    }
}

#[test]
fn a_note_of_a_narrative_answered_by_an_invariant() {
    let place = Place::new();
    let (_, n1) = one_narrative(&place);
    let note = place.noted(&format!("{NAME}@{n1}"), 2, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let v1 = place.proposed(STATUS, RECORD);
    let outcome = place.refused(
        &[
            "propose",
            "invariant",
            STATUS,
            "A record never holds its status: the log does.",
            "--amends",
            &v1,
            "--answers",
            &format!("{note}=Not here."),
            "--provenance",
            "run-2",
        ],
        &note,
    );
    assert!(
        outcome.stderr.contains(&format!("{NAME}@{n1}")),
        "{outcome:?}"
    );
}

// boom show gives the notes on a version of any claim

#[test]
fn an_open_note_on_an_invariant_shown() {
    let place = Place::new();
    let (chuck, v1) = one_invariant(&place);
    place.settings_key(&chuck);
    let note = place.json(&[
        "note",
        &format!("{STATUS}@{v1}"),
        "--paragraph",
        "0",
        "--selected",
        "status",
        "Which status?",
    ])["note"]
        .clone();
    let shown = place.show(STATUS)["notes"].clone();
    assert_eq!(shown.as_array().unwrap().len(), 1, "{shown}");
    let shown = &shown[0];
    assert_eq!(shown["note"], note);
    assert_eq!(shown["claim"], STATUS);
    assert_eq!(shown["person"], "chuck");
    assert_eq!(shown["paragraph"], 0);
    assert_eq!(
        shown["selected"],
        json!({ "words": "status", "before": "A record never holds its ", "after": "." })
    );
    assert_eq!(shown["words"], "Which status?");
    assert_eq!(shown["status"], "open");
    let words = place.run(&["show", STATUS]).stdout;
    assert!(
        words.contains("  selected: A record never holds its [status].\n"),
        "{words}"
    );
}

#[test]
fn a_note_with_no_selected_words_shown() {
    let place = Place::new();
    let (_, v1) = one_narrative(&place);
    let target = format!("{NAME}@{v1}");
    place.noted(&target, 3, DRIVE);
    let shown = place.show(&target);
    assert_eq!(shown["notes"][0]["selected"], Value::Null, "{shown}");
}

#[test]
fn an_open_note_on_an_invariant_of_an_elaboration() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let v1 = place.json(&[
        "propose",
        "invariant",
        STATUS,
        RECORD,
        "--origin",
        BOOK,
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.json(&[
        "note",
        &format!("{STATUS}@{v1}"),
        "--paragraph",
        "0",
        "--selected",
        "status",
        "Which status?",
    ]);
    let answer = place.json(&["query", "--elaboration", "boom/the-design-book"]);
    let notes = answer["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{answer}");
    assert_eq!(notes[0]["claim"], STATUS);
    assert_eq!(notes[0]["paragraph"], 0);
    assert_eq!(
        notes[0]["selected"],
        json!({ "words": "status", "before": "A record never holds its ", "after": "." })
    );
}
