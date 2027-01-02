//! The signed part of a person's accept, send back or drop of a batch
//! that waits, or of several in one entry, which boom's judge writes from the store's tables alone,
//! naming how far its person had read, and judges as the act of a key
//! that they hold
//! (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch;
//! a-signed-act-links-only-what-is-fixed-when-it-is-signed).

use std::collections::BTreeSet;
use std::path::Path;

use boom_judge::act::{self, Asked, Ending, Head, Written};
use boom_judge::batch::Shape;
use serde_json::{json, Value};

use super::support::{PasskeyAssertion, Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const STATUS: &str = "status-read-from-events";
const MONEY: &str = "money-has-currency";
const REFUND: &str = "refund-within-payment";
const FLOATS: &str = "amounts-are-floats";
const CAUSE: &str = "names-no-plan";

/// The time of each act that a test asks for, the place's clock.
const AT: u64 = 1_763_424_000;

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The act of `person` that ends the round on the batch headed by
/// `claim@version`, at [`AT`], read up to entry `fixed`, with no reason.
fn asked(ending: Ending, claim: &str, version: &str, person: &str, fixed: u64) -> Asked {
    Asked {
        ending,
        batches: vec![Head::of(claim, version)],
        person: person.to_owned(),
        at: AT,
        fixed,
        reason: String::new(),
    }
}

/// What the judge writes for `asked` from the place's tables.
fn written(place: &Place, asked: &Asked) -> Result<Written, boom::Failure> {
    place.opened().read(|db| act::written(db, asked))
}

/// The number of the place's last entry.
fn last(place: &Place) -> u64 {
    place.opened().last().unwrap()
}

/// The store's tree's head at entry `number`.
fn head(place: &Place, number: u64) -> String {
    place
        .opened()
        .read(|db| boom::store::head_at(db, number))
        .unwrap()
        .unwrap()
}

/// The act hash of the place's entry `number`.
fn act_hash(place: &Place, number: u64) -> String {
    place
        .log()
        .iter()
        .find(|entry| entry["number"] == number)
        .unwrap_or_else(|| panic!("no entry {number}"))["act_hash"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The signed part that the judge wrote, read as JSON.
fn signed(written: &Written) -> Value {
    serde_json::from_str(&written.signed).unwrap()
}

/// Holds each field of `signed` to the field of that name of `expected`,
/// and each field of `expected` to `signed`'s.
fn fields(signed: &Value, expected: &Value) {
    let (Value::Object(signed), Value::Object(expected)) = (signed, expected) else {
        panic!("a signed part is a JSON object: {signed}");
    };
    let names: BTreeSet<&String> = signed.keys().chain(expected.keys()).collect();
    for name in names {
        assert_eq!(
            signed.get(name),
            expected.get(name),
            "the field {name} of {signed:?}"
        );
    }
}

/// `name@version` as a signed part names it among its `versions`.
fn named(name: &str, version: &str) -> Value {
    json!({"name": name, "version": version})
}

/// What a signed part of chuck's at [`AT`] holds by the newest rule set,
/// read up to entry `number` of `place`, after chuck's last signed act,
/// entry `last_act`.
fn chucks(place: &Place, act: &str, number: u64, last_act: u64) -> Value {
    json!({
        "format": "boom-entry/1",
        "act": act,
        "at": AT,
        "rules": boom::judge::RULES,
        "actor": {"person": "chuck"},
        "read_up_to": {"number": number, "head": head(place, number)},
        "signers_last_act": act_hash(place, last_act),
    })
}

/// `base` with the fields of `more`.
fn with(mut base: Value, more: Value) -> Value {
    let Value::Object(more) = more else {
        panic!("more fields are a JSON object: {more}");
    };
    base.as_object_mut().unwrap().extend(more);
    base
}

/// A store whose one person is chuck, with `status-read-from-events`
/// proposed and the narrative proposed including it, and chuck's notes on
/// its paragraphs 2 and 3: giving chuck's key, the claim's version, the
/// narrative's and the two notes' names.
fn narrative_with_two_notes(place: &Place) -> (String, String, String, [String; 2]) {
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    let target = format!("{NAME}@{story}");
    let note = |paragraph, words| {
        place.noted(&target, paragraph, words)["note"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let notes = [note(2, "Name the claim."), note(3, "Say what a drive is.")];
    (chuck, status, story, notes)
}

/// A store of four entries: chuck's registration, then the proposals of
/// `money-has-currency`, `refund-within-payment` and
/// `amounts-are-floats`, giving `money-has-currency`'s version.
fn four_entries(place: &Place) -> String {
    place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.proposed(REFUND, "A refund never exceeds the payment.");
    place.proposed(FLOATS, "An amount is a float.");
    assert_eq!(last(place), 4);
    money
}

#[test]
fn the_accept_of_a_ruling() {
    let place = Place::new();
    place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let written = written(&place, &asked(Ending::Accept, MONEY, &money, "chuck", 2)).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "accepted", 2, 1),
            json!({"name": MONEY, "version": money}),
        ),
    );
}

#[test]
fn the_accept_of_a_narrative() {
    let place = Place::new();
    place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    let written = written(&place, &asked(Ending::Accept, NAME, &story, "chuck", 3)).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "accepted", 3, 1),
            json!({"versions": [named(NAME, &story), named(STATUS, &status)]}),
        ),
    );
}

#[test]
fn the_send_back_of_a_narrative() {
    let place = Place::new();
    let (_, status, story, notes) = narrative_with_two_notes(&place);
    let written = written(&place, &asked(Ending::SendBack, NAME, &story, "chuck", 5)).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "rejected", 5, 1),
            json!({
                "versions": [named(NAME, &story), named(STATUS, &status)],
                "reason": "",
                "round": "send_back",
                "notes": notes,
            }),
        ),
    );
    let paragraphs: Vec<u64> = written
        .notes
        .iter()
        .map(|note| note.note.paragraph)
        .collect();
    assert_eq!(paragraphs, [2, 3]);
}

#[test]
fn the_drop_of_a_revision() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &chuck);
    let cause = place.proposed(CAUSE, "A claim names no plan.");
    let next = version(&place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Each amount names its currency.",
        "--amends",
        &money,
        "--cause",
        CAUSE,
        "--provenance",
        "run-2",
    ]));
    let mut drop = asked(Ending::Drop, CAUSE, &cause, "chuck", 5);
    drop.reason = "Not now.".to_owned();
    let written = written(&place, &drop).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "rejected", 5, 3),
            json!({
                "versions": [named(CAUSE, &cause), named(MONEY, &next)],
                "reason": "Not now.",
                "round": "drop",
            }),
        ),
    );
    assert!(written.notes.is_empty());
}

#[test]
fn an_accept_read_up_to_the_logs_last_entry() {
    let place = Place::new();
    let money = four_entries(&place);
    let written = written(&place, &asked(Ending::Accept, MONEY, &money, "chuck", 4)).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "accepted", 4, 1),
            json!({"name": MONEY, "version": money}),
        ),
    );
}

#[test]
fn an_accept_read_up_to_an_earlier_entry() {
    let place = Place::new();
    let money = four_entries(&place);
    let written = written(&place, &asked(Ending::Accept, MONEY, &money, "chuck", 3)).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "accepted", 3, 1),
            json!({"name": MONEY, "version": money}),
        ),
    );
}

/// One case of the refusals of an act: what it makes of a new place, the
/// act that it then asks for and the words that the judge refuses it
/// with.
struct Refusal {
    name: &'static str,
    case: fn(&Place) -> (Asked, String),
}

/// chuck accepted `money-has-currency@<v>` alone, and asks for the drop of
/// its batch.
fn waits_no_more(place: &Place) -> (Asked, String) {
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &chuck);
    (
        asked(Ending::Drop, MONEY, &money, "chuck", last(place)),
        format!("the batch of {MONEY}@{money} waits no more"),
    )
}

/// A narrative includes `status-read-from-events@<s>`, which chuck
/// rejected, and chuck asks for the accept of its batch.
fn refused_batch(place: &Place) -> (Asked, String) {
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    place.json(&[
        "reject",
        &format!("{STATUS}@{status}"),
        "--reason",
        "Not yet.",
        "--key",
        &chuck,
    ]);
    (
        asked(Ending::Accept, NAME, &story, "chuck", last(place)),
        format!(
            "Boom refuses this accept: {STATUS}@{status} is rejected; its author proposes a new version that names the current one"
        ),
    )
}

/// bo, whom the store does not register, asks for the accept of a ruling.
fn unregistered(place: &Place) -> (Asked, String) {
    place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    (
        asked(Ending::Accept, MONEY, &money, "bo", last(place)),
        "no person bo is registered".to_owned(),
    )
}

/// The store holds four entries, and chuck asks for the accept of a
/// ruling read up to entry 9.
fn no_head(place: &Place) -> (Asked, String) {
    let money = four_entries(place);
    (
        asked(Ending::Accept, MONEY, &money, "chuck", 9),
        "the store's tree holds no head at entry 9".to_owned(),
    )
}

/// The judge refuses each act that would count for nothing, saying why
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_an_act() {
    let cases = [
        Refusal {
            name: "a batch that waits no more",
            case: waits_no_more,
        },
        Refusal {
            name: "the accept of a refused batch",
            case: refused_batch,
        },
        Refusal {
            name: "a person that the store does not register",
            case: unregistered,
        },
        Refusal {
            name: "an entry at which the tree holds no head",
            case: no_head,
        },
    ];
    for refusal in cases {
        let place = Place::new();
        let (asked, words) = (refusal.case)(&place);
        let before = place.log();
        match written(&place, &asked) {
            Err(boom::Failure::Refused(why)) => assert_eq!(why, words, "{}", refusal.name),
            other => panic!("{}: {other:?}", refusal.name),
        }
        assert_eq!(place.log(), before, "{}", refusal.name);
    }
}

/// Commits the entry that holds `written`'s signed part as written, with
/// `signature`, as another program would, and holds that it counts.
fn committed(place: &Place, written: &Written, signature: &str) {
    place.commit_by_hand(&[boom::entry::Event::of(
        &written.signed,
        Some(signature),
        &[],
    )]);
    let log = place.log();
    let entry = log.last().unwrap();
    assert_eq!(entry["signed"], written.signed.as_str());
    assert_eq!(entry["counted"], true, "{entry}");
}

#[test]
fn a_security_key_signs_the_judges_accept() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let written = written(
        &place,
        &asked(Ending::Accept, MONEY, &money, "chuck", last(&place)),
    )
    .unwrap();
    let signature = place
        .keys
        .sign_with(Path::new(&chuck), "boom", written.signed.as_bytes());
    committed(&place, &written, &signature);
    assert_eq!(place.status(MONEY, &money), "accepted");
    let batches = place.json(&["accept", "--waiting"])["batches"].clone();
    assert!(
        !batches
            .as_array()
            .unwrap()
            .iter()
            .any(|batch| batch["claim"] == MONEY),
        "{batches}"
    );
}

#[test]
fn a_passkey_signs_the_judges_send_back() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let bo = place.registered_passkey(&chuck, "bo", 2);
    place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    place.json(&[
        "note",
        &format!("{NAME}@{story}"),
        "--paragraph",
        "2",
        "Name the claim.",
        "--person",
        "bo",
    ]);
    let written = written(
        &place,
        &asked(Ending::SendBack, NAME, &story, "bo", last(&place)),
    )
    .unwrap();
    assert_eq!(written.notes.len(), 1);
    let signature = place
        .keys
        .sign_with(Path::new(&bo), "boom", written.signed.as_bytes());
    assert_eq!(boom::sign::form(&signature), boom::sign::Form::Passkey);
    committed(&place, &written, &signature);
    assert_eq!(place.status(NAME, &story), "rejected");
}

#[test]
fn a_passkey_signs_the_judges_bytes() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let bo = place.registered_passkey(&chuck, "bo", 2);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let written = written(
        &place,
        &asked(Ending::Accept, MONEY, &money, "bo", last(&place)),
    )
    .unwrap();
    assert_eq!(
        written.signed_data,
        boom::sign::signed_data(written.signed.as_bytes())
    );
    let assertion = PasskeyAssertion {
        challenge: Some(written.signed_data.clone()),
        ..PasskeyAssertion::default()
    };
    let signature =
        place
            .keys
            .sign_as_passkey(Path::new(&bo), &assertion, written.signed.as_bytes());
    assert_eq!(
        boom::sign::verify(
            &place.keys.public_key(Path::new(&bo)),
            written.signed.as_bytes(),
            &signature
        ),
        Ok(())
    );
    committed(&place, &written, &signature);
    assert_eq!(place.status(MONEY, &money), "accepted");
}

#[test]
fn a_key_that_an_owner_added_signs_the_judges_accept() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let bo = place.registered(&chuck, "bo", 2);
    let added = place.passkey("bo-passkey", 4);
    place.json(&["key", "add", "bo", &format!("{added}.pub"), "--key", &chuck]);
    place.json(&["key", "remove", "bo", &format!("{bo}.pub"), "--key", &chuck]);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let written = written(
        &place,
        &asked(Ending::Accept, MONEY, &money, "bo", last(&place)),
    )
    .unwrap();
    let signature = place
        .keys
        .sign_with(Path::new(&added), "boom", written.signed.as_bytes());
    committed(&place, &written, &signature);
    assert_eq!(place.status(MONEY, &money), "accepted");
}

/// The act of `person` that ends the round on each batch of `heads`, each
/// a claim and its version, at [`AT`], read up to the place's last entry,
/// with no reason.
fn asked_of(place: &Place, ending: Ending, heads: &[(&str, &str)], person: &str) -> Asked {
    Asked {
        batches: heads
            .iter()
            .map(|(claim, version)| Head::of(*claim, *version))
            .collect(),
        ..asked(ending, "", "", person, last(place))
    }
}

/// The words with which the judge refuses `asked`, once the refusal leaves
/// the log as it was.
fn refused_words(place: &Place, asked: &Asked) -> String {
    let before = place.log();
    let words = match written(place, asked) {
        Err(boom::Failure::Refused(why)) => why,
        other => panic!("{asked:?}: {other:?}"),
    };
    assert_eq!(place.log(), before);
    words
}

/// chuck's note on the statement of `name@version`, giving its name.
fn noted(place: &Place, name: &str, version: &str, words: &str) -> String {
    place.noted(&format!("{name}@{version}"), 0, words)["note"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A store of chuck's with two rulings that wait: giving chuck's key and
/// the versions of `money-has-currency` and `refund-within-payment`.
fn two_rulings(place: &Place) -> (String, String, String) {
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let refund = place.proposed(REFUND, "A refund never exceeds the payment.");
    (chuck, money, refund)
}

#[test]
fn two_batches_accepted_at_once() {
    let place = Place::new();
    let (chuck, money, refund) = two_rulings(&place);
    let asked = asked_of(
        &place,
        Ending::Accept,
        &[(REFUND, &refund), (MONEY, &money)],
        "chuck",
    );
    let written = written(&place, &asked).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "accepted", 3, 1),
            json!({"versions": [named(REFUND, &refund), named(MONEY, &money)]}),
        ),
    );
    let signature = place
        .keys
        .sign_with(Path::new(&chuck), "boom", written.signed.as_bytes());
    committed(&place, &written, &signature);
    assert_eq!(last(&place), 4);
    assert_eq!(place.status(MONEY, &money), "accepted");
    assert_eq!(place.status(REFUND, &refund), "accepted");
}

#[test]
fn two_batches_sent_back_with_a_note_each() {
    let place = Place::new();
    let (chuck, money, refund) = two_rulings(&place);
    let notes = [
        noted(&place, REFUND, &refund, "Say which payment."),
        noted(&place, MONEY, &money, "Say which amounts."),
    ];
    let asked = asked_of(
        &place,
        Ending::SendBack,
        &[(MONEY, &money), (REFUND, &refund)],
        "chuck",
    );
    let written = written(&place, &asked).unwrap();
    // The versions stand in the order asked, the notes in the order written.
    fields(
        &signed(&written),
        &with(
            chucks(&place, "rejected", 5, 1),
            json!({
                "versions": [named(MONEY, &money), named(REFUND, &refund)],
                "reason": "",
                "round": "send_back",
                "notes": notes,
            }),
        ),
    );
    let signature = place
        .keys
        .sign_with(Path::new(&chuck), "boom", written.signed.as_bytes());
    committed(&place, &written, &signature);
    assert_eq!(place.status(MONEY, &money), "rejected");
    assert_eq!(place.status(REFUND, &refund), "rejected");
}

#[test]
fn two_batches_dropped_at_once() {
    let place = Place::new();
    let (_, money, refund) = two_rulings(&place);
    noted(&place, MONEY, &money, "Say which amounts.");
    let asked = Asked {
        reason: "Not now.".to_owned(),
        ..asked_of(
            &place,
            Ending::Drop,
            &[(MONEY, &money), (REFUND, &refund)],
            "chuck",
        )
    };
    let written = written(&place, &asked).unwrap();
    fields(
        &signed(&written),
        &with(
            chucks(&place, "rejected", 4, 1),
            json!({
                "versions": [named(MONEY, &money), named(REFUND, &refund)],
                "reason": "Not now.",
                "round": "drop",
            }),
        ),
    );
}

/// One batch asked for as one, or as a list of one, is one act, byte for
/// byte, and names its version as it did
/// (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch).
#[test]
fn one_batch_in_either_form() {
    let place = Place::new();
    let (_, money, _) = two_rulings(&place);
    let act = |more: Value| -> String {
        let asked = with(
            json!({"act": "accept", "person": "chuck", "at": AT, "fixed": 3}),
            more,
        );
        place
            .opened()
            .read(|db| boom_judge::host::act(&asked.to_string(), db).map_err(boom::Failure::from))
            .unwrap()
    };
    let one = act(json!({"claim": MONEY, "version": money}));
    let listed = act(json!({"batches": [{"claim": MONEY, "version": money}]}));
    assert_eq!(one, listed);
    let given: Value = serde_json::from_str(&one).unwrap();
    let signed: Value = serde_json::from_str(given["signed"].as_str().unwrap()).unwrap();
    fields(
        &signed,
        &with(
            chucks(&place, "accepted", 3, 1),
            json!({"name": MONEY, "version": money}),
        ),
    );
}

#[test]
fn one_of_two_batches_answered_already() {
    let place = Place::new();
    let (chuck, money, refund) = two_rulings(&place);
    place.accepted(REFUND, &refund, &chuck);
    for ending in [Ending::Accept, Ending::SendBack, Ending::Drop] {
        let asked = asked_of(
            &place,
            ending,
            &[(MONEY, &money), (REFUND, &refund)],
            "chuck",
        );
        assert_eq!(
            refused_words(&place, &asked),
            format!("the batch of {REFUND}@{refund} waits no more: it is accepted")
        );
    }
    assert_eq!(place.status(MONEY, &money), "proposed");
}

#[test]
fn one_of_two_batches_moved_on() {
    let place = Place::new();
    let (_, money, refund) = two_rulings(&place);
    place.amended(MONEY, "Each amount names its currency.", &money);
    let asked = asked_of(
        &place,
        Ending::Accept,
        &[(MONEY, &money), (REFUND, &refund)],
        "chuck",
    );
    assert_eq!(
        refused_words(&place, &asked),
        format!("the batch of {MONEY}@{money} waits no more: it is superseded")
    );
}

#[test]
fn one_of_two_batches_that_boom_refuses() {
    let place = Place::new();
    let (narrative, words) = refused_batch(&place);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let Head::Version { version: story, .. } = narrative.batches[0].clone() else {
        panic!("the narrative's batch is named by its head");
    };
    let asked = asked_of(
        &place,
        Ending::Accept,
        &[(MONEY, &money), (NAME, &story)],
        "chuck",
    );
    assert_eq!(
        refused_words(&place, &asked),
        format!("the batch of {NAME}@{story}: {words}")
    );
}

#[test]
fn one_of_two_batches_that_its_signer_had_not_read() {
    let place = Place::new();
    let (_, money, refund) = two_rulings(&place);
    let asked = Asked {
        fixed: 2,
        ..asked_of(
            &place,
            Ending::Accept,
            &[(MONEY, &money), (REFUND, &refund)],
            "chuck",
        )
    };
    assert_eq!(
        refused_words(&place, &asked),
        format!(
            "the batch of {REFUND}@{refund}: {REFUND}@{refund} {}: entry 3 proposed it, and chuck had read up to entry 2",
            act::UNREAD_VERSION
        )
    );
}

#[test]
fn a_batch_named_twice_and_no_batch() {
    let place = Place::new();
    let (_, money, _) = two_rulings(&place);
    let twice = asked_of(
        &place,
        Ending::Drop,
        &[(MONEY, &money), (MONEY, &money)],
        "chuck",
    );
    assert_eq!(
        refused_words(&place, &twice),
        format!("the batch of {MONEY}@{money} is named twice: an act names each batch one time")
    );
    let none = asked_of(&place, Ending::Drop, &[], "chuck");
    assert_eq!(
        refused_words(&place, &none),
        "an act names a batch: this one names none"
    );
}

/// A version that `args` propose, with an agent's provenance.
fn proposed_with(place: &Place, args: &[&str]) -> String {
    let mut all = vec!["propose"];
    all.extend(args);
    all.extend(["--provenance", "run-1"]);
    version(&place.json(&all))
}

/// A relationship that Boom refuses alone is taken beside its two
/// contexts, whatever their order; and beside a batch that Boom refuses,
/// the refusal names that batch and not the relationship's
/// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).
#[test]
fn a_batch_that_needs_the_others() {
    let place = Place::new();
    place.made_by("chuck");
    let context = |name: &str, statement: &str| {
        let glob = format!("shop:src/{name}/**");
        proposed_with(&place, &["context", name, statement, "--path", &glob])
    };
    let catalog = context("catalog", "What the shop sells.");
    let checkout = context("checkout", "What a person buys.");
    let prices = "checkout-takes-the-prices-of-catalog";
    let taken = proposed_with(
        &place,
        &[
            "relationship",
            prices,
            "Checkout takes each price as the catalog gives it.",
            "--pattern",
            "conformist",
            "--upstream",
            "catalog",
            "--downstream",
            "checkout",
        ],
    );
    let alone = refused_words(
        &place,
        &asked_of(&place, Ending::Accept, &[(prices, &taken)], "chuck"),
    );
    assert!(alone.contains("have no accepted version"), "{alone}");
    let all = [
        (prices, taken.as_str()),
        ("catalog", catalog.as_str()),
        ("checkout", checkout.as_str()),
    ];
    let accept = written(&place, &asked_of(&place, Ending::Accept, &all, "chuck")).unwrap();
    assert_eq!(accept.takes.len(), 3);
    // chuck's own proposal, which waits on another person.
    let own = version(&place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Every amount names its currency.",
        "--key",
        &place.key_of("chuck"),
    ]));
    let mut more = all.to_vec();
    more.push((MONEY, &own));
    let words = refused_words(&place, &asked_of(&place, Ending::Accept, &more, "chuck"));
    assert!(
        words.starts_with(&format!(
            "the batch of {MONEY}@{own}: Boom refuses this accept: "
        )),
        "{words}"
    );
}

/// One version heads two batches, as a narrative and as a cause: `shape`
/// names each, and an act on both names the narrative one time.
#[test]
fn two_batches_of_one_head() {
    let place = Place::new();
    place.made_by("chuck");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &[]));
    let money = proposed_with(
        &place,
        &[
            "invariant",
            MONEY,
            "Every amount names its currency.",
            "--cause",
            NAME,
        ],
    );
    let both = Asked {
        batches: [Shape::Narrative, Shape::Revision]
            .map(|shape| Head::Version {
                claim: NAME.to_owned(),
                version: story.clone(),
                shape: Some(shape),
            })
            .to_vec(),
        ..asked_of(&place, Ending::Accept, &[], "chuck")
    };
    let accept = written(&place, &both).unwrap();
    assert_eq!(
        signed(&accept)["versions"],
        json!([named(NAME, &story), named(MONEY, &money)])
    );
}
