//! A member's accept, send back and drop of a batch that waits, as the
//! cloud's typed method writes them under the member's own permission:
//! the signed part that boom's judge writes, signed by the member's
//! passkey as a browser signs, in a `v2.Accepted` or `v2.Rejected`
//! event, which boom judges and materializes as the act of version 1. A
//! person's act on a machine stays `v1.Accepted` or `v1.Rejected`, which
//! their host reports, whatever versions the store speaks
//! (a-members-act-on-a-batch-is-written-by-a-typed-method-under-their-own-permission,
//! a-boom-record-is-accepted-only-by-a-member-who-may-accept-it).

use std::path::Path;

use boom_judge::act::{self, Asked, Ending, Written};
use serde_json::Value;

use super::support::{PasskeyAssertion, Place, NARRATIVE};

const MONEY: &str = "money-has-currency";
const STATUS: &str = "status-read-from-events";
const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";

/// The act of `person` that ends the round on the batch headed by
/// `claim@version`, read up to the store's last entry.
fn written(place: &Place, ending: Ending, claim: &str, version: &str, person: &str) -> Written {
    let asked = Asked {
        ending,
        claim: claim.to_owned(),
        version: version.to_owned(),
        person: person.to_owned(),
        at: 1_763_424_000,
        fixed: place.opened().last().unwrap(),
        reason: String::new(),
    };
    place.opened().read(|db| act::written(db, &asked)).unwrap()
}

/// The signature of `signed` that the passkey at `key` makes as a
/// browser does, its challenge the bytes that the judge gives.
fn passkey_signed(place: &Place, key: &str, signed: &str) -> String {
    let assertion = PasskeyAssertion {
        challenge: Some(boom::sign::signed_data(signed.as_bytes())),
        ..PasskeyAssertion::default()
    };
    let signature = place
        .keys
        .sign_as_passkey(Path::new(key), &assertion, signed.as_bytes());
    assert_eq!(boom::sign::form(&signature), boom::sign::Form::Passkey);
    signature
}

/// The event `name` that holds `signed` and its `signature`, as the
/// cloud's typed method writes it.
fn cloud_event(name: &str, signed: &str, signature: &str) -> boom::entry::Event {
    boom::entry::Event {
        name: name.to_owned(),
        ..boom::entry::Event::of(signed, Some(signature), &[])
    }
}

/// The name of the store's last event, as its event log holds it.
fn last_event(place: &Place) -> String {
    place.event_names().pop().unwrap()
}

/// A store that ada owns, where bo holds a passkey, giving ada's key
/// and bo's passkey.
fn bo_with_a_passkey(place: &Place) -> (String, String) {
    let ada = place.made_by("ada");
    let bo = place.registered_passkey(&ada, "bo", 2);
    (ada, bo)
}

/// The narrative proposed by an agent, including `status-read-from-events`,
/// and bo's note on its paragraph 2: giving the narrative's version and the
/// note's name.
fn narrative_with_bos_note(place: &Place) -> (String, String) {
    place.proposed(STATUS, "A record never holds its status.");
    let story = place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let note = place.json(&[
        "note",
        &format!("{NAME}@{story}"),
        "--paragraph",
        "2",
        "Name the claim.",
        "--person",
        "bo",
    ])["note"]
        .as_str()
        .unwrap()
        .to_owned();
    (story, note)
}

#[test]
fn a_members_accept_as_the_cloud_writes_it() {
    let place = Place::new();
    let (_, bo) = bo_with_a_passkey(&place);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let written = written(&place, Ending::Accept, MONEY, &money, "bo");
    let signature = passkey_signed(&place, &bo, &written.signed);
    place.synced_by_hand(&[cloud_event("v2.Accepted", &written.signed, &signature)]);
    assert_eq!(last_event(&place), "v2.Accepted");
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["act"], "accepted");
    assert_eq!(entry["signed"], written.signed.as_str());
    assert_eq!(entry["counted"], true, "{entry}");
    assert_eq!(place.status(MONEY, &money), "accepted");
}

#[test]
fn a_members_send_back_as_the_cloud_writes_it() {
    let place = Place::new();
    let (_, bo) = bo_with_a_passkey(&place);
    let (story, note) = narrative_with_bos_note(&place);
    let written = written(&place, Ending::SendBack, NAME, &story, "bo");
    let signed: Value = serde_json::from_str(&written.signed).unwrap();
    assert_eq!(signed["round"], "send_back");
    assert_eq!(signed["notes"], serde_json::json!([note]));
    let signature = passkey_signed(&place, &bo, &written.signed);
    place.synced_by_hand(&[cloud_event("v2.Rejected", &written.signed, &signature)]);
    assert_eq!(last_event(&place), "v2.Rejected");
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["act"], "rejected");
    assert_eq!(entry["counted"], true, "{entry}");
    assert_eq!(place.status(NAME, &story), "rejected");
    let sent_in: Option<i64> = place
        .sqlite()
        .0
        .query_row(
            "SELECT sent_in FROM notes WHERE name = ?",
            [note.as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(sent_in, entry["number"].as_i64());
}

/// Ada's accept of the ruling that she proposed with her key, signed by
/// her key and written as the cloud writes a member's accept, counts for
/// nothing: the ruling waits on another person.
#[test]
fn a_members_accept_of_their_own_proposal() {
    let place = Place::new();
    let ada = place.made_by("ada");
    place.registered_passkey(&ada, "bo", 2);
    let proposed = place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Every amount names its currency.",
        "--key",
        &ada,
    ]);
    let money = proposed["version"].as_str().unwrap().to_owned();
    // The judge writes no accept of a batch that waits on another
    // person, so the accept is its drop's entry with the act of an
    // accept, as a page that the judge does not write for would send.
    let dropped = written(&place, Ending::Drop, MONEY, &money, "ada");
    let boom::entry::Act::Rejected { versions, .. } = &dropped.entry.act else {
        panic!("a drop is a reject: {:?}", dropped.entry.act);
    };
    let accept = boom::entry::Entry {
        act: boom::entry::Act::Accepted {
            versions: versions.clone(),
        },
        ..dropped.entry.clone()
    }
    .signed_part();
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", accept.as_bytes());
    place.synced_by_hand(&[cloud_event("v2.Accepted", &accept, &signature)]);
    assert_eq!(last_event(&place), "v2.Accepted");
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["act"], "accepted");
    assert_eq!(entry["counted"], false, "{entry}");
    let reason = entry["reason"].as_str().unwrap();
    assert!(reason.contains("waits on another person"), "{reason}");
    assert_eq!(place.status(MONEY, &money), "proposed");
}

/// `signed` with a field `name` added at its end, which holds `value`, each
/// other byte as it was.
fn with_field(signed: &str, name: &str, value: &str) -> String {
    let open = signed
        .strip_suffix('}')
        .expect("a signed part is an object");
    format!("{open},{}:{}}}", Value::from(name), Value::from(value))
}

/// Bo's accept with a field `seen_on` that boom does not know, signed whole
/// by bo's passkey: it counts, the ruling is accepted, and `boom log
/// --json` gives the signed part as written.
#[test]
fn an_accept_with_a_field_that_boom_does_not_know() {
    let place = Place::new();
    let (_, bo) = bo_with_a_passkey(&place);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let written = written(&place, Ending::Accept, MONEY, &money, "bo");
    let signed = with_field(&written.signed, "seen_on", "a phone");
    let signature = passkey_signed(&place, &bo, &signed);
    place.synced_by_hand(&[cloud_event("v2.Accepted", &signed, &signature)]);
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["act"], "accepted");
    assert_eq!(entry["counted"], true, "{entry}");
    assert_eq!(entry["signed"], signed.as_str());
    assert_eq!(place.status(MONEY, &money), "accepted");
}

/// Bo's accept to which `seen_on` was added after bo's passkey signed it
/// counts for nothing: the passkey's challenge is of the signed part whole,
/// the field that boom does not know among it.
#[test]
fn a_field_added_after_the_signature() {
    let place = Place::new();
    let (_, bo) = bo_with_a_passkey(&place);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let written = written(&place, Ending::Accept, MONEY, &money, "bo");
    let signature = passkey_signed(&place, &bo, &written.signed);
    let signed = with_field(&written.signed, "seen_on", "a phone");
    place.synced_by_hand(&[cloud_event("v2.Accepted", &signed, &signature)]);
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["counted"], false, "{entry}");
    let reason = entry["reason"].as_str().unwrap();
    assert!(
        reason.contains("does not name webauthn.get, the challenge of its signed part"),
        "{reason}"
    );
    assert_eq!(place.status(MONEY, &money), "proposed");
}

/// A `v2.Rejected` event whose signed part holds a field `by`, signed with
/// the rest, counts, and its signed part fails version 2's `rejected_entry`
/// at its root by `additionalProperties`.
#[test]
fn a_version_2_reject_with_a_field_that_it_does_not_hold() {
    let place = Place::new();
    let (_, bo) = bo_with_a_passkey(&place);
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let dropped = written(&place, Ending::Drop, MONEY, &money, "bo");
    let signed = with_field(&dropped.signed, "by", "the cloud");
    let signature = passkey_signed(&place, &bo, &signed);
    place.synced_by_hand(&[cloud_event("v2.Rejected", &signed, &signature)]);
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["counted"], true, "{entry}");
    assert_eq!(
        boom::entry::held_to_definition("v2.Rejected", &signed),
        Err(
            "its signed part does not hold to rejected_entry: its root fails `additionalProperties`"
                .to_owned()
        )
    );
    assert_eq!(place.status(MONEY, &money), "rejected");
}

/// chuck's accept with `boom accept` is a `v1.Accepted` event, which
/// chuck's host reports, though the store offers version 2's.
#[test]
fn an_accept_on_a_machine_where_the_store_offers_version_2() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    assert!(place.location().speaks.0.names.contains(&"v2.Accepted"));
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let events = place.opened().last().unwrap();
    place.accepted(MONEY, &money, &chuck);
    assert_eq!(place.opened().last().unwrap(), events + 1);
    assert_eq!(last_event(&place), "v1.Accepted");
    assert_eq!(place.status(MONEY, &money), "accepted");
}

/// chuck's send back with `boom reject --send-back` is a `v1.Rejected`
/// event whose signed part says `send_back`, though the store speaks
/// versions 1 and 2.
#[test]
fn a_send_back_on_a_machine_where_the_store_speaks_version_2() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    assert!(place.location().speaks.0.names.contains(&"v2.Rejected"));
    place.proposed(STATUS, "A record never holds its status.");
    let story = place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let target = format!("{NAME}@{story}");
    place.noted(&target, 2, "Name the claim.");
    let events = place.opened().last().unwrap();
    place.json(&["reject", &target, "--send-back", "--key", &chuck]);
    assert_eq!(place.opened().last().unwrap(), events + 1);
    assert_eq!(last_event(&place), "v1.Rejected");
    let entry = place.log().pop().unwrap();
    let signed: Value = serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["round"], "send_back");
    assert_eq!(entry["counted"], true, "{entry}");
}
