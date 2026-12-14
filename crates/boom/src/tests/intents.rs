//! Each intent of a drive, apart from the claims: its versions, a
//! person's and an agent's acts on it, the rules of its state, and the
//! commands that write it, list it and give its acts after a reader's
//! position (boom-keeps-each-intent; an-intent-is-a-record-of-booms-own;
//! an-intent-is-proposed-in-progress-done-or-canceled).

use boom::entry::{Act, Actor, Entry, Event, IntentVersion};
use serde_json::Value;

use super::support::Place;

const CHECKOUT: &str = "checkout-in-under-a-minute";
const CHECKOUT_SUBJECT: &str = "Users complete checkout in under a minute.";
const ORDERS: &str = "orders-ship-in-a-day";

/// An agent's first version of `name`, with `subject`.
fn first_version(name: &str, subject: &str) -> IntentVersion {
    boom::intent::version(name, None, subject, None, None)
}

/// An agent's proposal of `intent`, of rule set `rules`.
fn agents_proposal(intent: &IntentVersion, rules: u32) -> Entry {
    Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor: Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: Act::IntentProposed {
            intent: Box::new(intent.clone()),
        },
    }
}

/// The rows of the store's table `table`, each as JSON in the order of
/// its columns.
fn rows(place: &Place, table: &str) -> Vec<Value> {
    boom::ledger::rows_of(&place.sqlite(), table).unwrap()
}

/// The row of `intents` of the intent `name`: `[name, state, words,
/// first_in, changed_in]`.
fn intent_row(place: &Place, name: &str) -> Option<Value> {
    rows(place, "intents")
        .into_iter()
        .find(|row| row[0] == name)
}

// The store's tables of an intent

/// A store whose tables a boom made before its tables held the intents
/// builds them again from the whole log, the first time the new boom
/// opens it, and an agent's proposal of an intent that reaches it from
/// another machine is in `intents` as proposed.
#[test]
fn the_tables_built_again() {
    let place = Place::new();
    place.made();
    let money = place.proposed("money-has-currency", "Every amount names its currency.");
    place.older_form();
    let intent = first_version(CHECKOUT, CHECKOUT_SUBJECT);
    let signed = agents_proposal(&intent, boom::judge::RULES).signed_part();
    place.synced_by_hand(&[Event::of(&signed, None, &[])]);
    let row = intent_row(&place, CHECKOUT).expect("the intent is in the tables");
    assert_eq!(row[1], "proposed");
    assert_eq!(row[2], Value::Null);
    assert_eq!(place.status("money-has-currency", &money), "proposed");
    let versions = rows(&place, "intent_versions");
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0][1], intent.version.as_str());
    assert_eq!(versions[0][8], "proposed");
}

// Rule set 10 brings the entries of an intent

/// An agent's `v6.IntentProposed` event of rule set 9, committed by
/// another program, counts for nothing: an entry of an intent comes with
/// rule set 10.
#[test]
fn an_intents_proposal_of_rule_set_9() {
    let place = Place::new();
    place.made();
    let intent = first_version(CHECKOUT, CHECKOUT_SUBJECT);
    let signed = agents_proposal(&intent, boom::judge::PRIVATE_NAMES).signed_part();
    place.commit_by_hand(&[Event::of(&signed, None, &[])]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "intent_proposed");
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("an entry of an intent comes with rule set 10"),
        "{reason}"
    );
    assert_eq!(intent_row(&place, CHECKOUT), None);
}

/// A `v5.Proposed` event of rule set 9 whose claim names an intent
/// version that the log holds, committed by another program, counts for
/// nothing: a version names its intents from rule set 10.
#[test]
fn a_version_that_names_its_intents_of_rule_set_9() {
    let place = Place::new();
    place.made();
    let intent = first_version(ORDERS, "Each order ships within a day.");
    place.commit_by_hand(&[Event::of(
        &agents_proposal(&intent, boom::judge::RULES).signed_part(),
        None,
        &[],
    )]);
    assert_eq!(place.log().pop().unwrap()["counted"], true);
    let mut claim = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        "each-order-ships-in-a-day",
        "Each order ships within a day.",
        Vec::new(),
        None,
        None,
        None,
    );
    claim.intents = vec![format!("{ORDERS}@{}", intent.version)];
    claim.version = claim.fingerprint(None);
    let entry = Entry {
        at: 1_763_424_700,
        rules: boom::judge::PRIVATE_NAMES,
        read: None,
        actor: Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
        },
    };
    let event = Event::of(&entry.signed_part(), None, &[]);
    assert_eq!(event.name, "v5.Proposed");
    place.commit_by_hand(&[event]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("a version names its intents from rule set 10"),
        "{reason}"
    );
    assert!(rows(&place, "claim_intents").is_empty());
}
