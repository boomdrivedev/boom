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
const ORDERS_SUBJECT: &str = "Each order ships within a day.";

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

// The commands of an intent, and what the store holds of it

/// The state of the intent `name` as the store's tables hold it.
fn state_of(place: &Place, name: &str) -> String {
    intent_row(place, name).expect("the store holds the intent")[1]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The words of the intent `name`, its accepted version, where it has
/// some.
fn words_of(place: &Place, name: &str) -> Option<String> {
    intent_row(place, name).expect("the store holds the intent")[2]
        .as_str()
        .map(str::to_owned)
}

/// The row of `intent_versions` of `name@version`: `[name, version,
/// base, subject, body, split_from, proposer, proposed_in, status,
/// answer, answered_by, answered_in]`.
fn version_row(place: &Place, name: &str, version: &str) -> Value {
    rows(place, "intent_versions")
        .into_iter()
        .find(|row| row[0] == name && row[1] == version)
        .expect("the store holds the version")
}

/// The status of `name@version` as the store's tables hold it.
fn status_of(place: &Place, name: &str, version: &str) -> String {
    version_row(place, name, version)[8]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The names of the store's events, in order.
fn event_names(place: &Place) -> Vec<String> {
    let conn = place.eventlog();
    let mut statement = conn
        .prepare("SELECT name FROM eventlog ORDER BY seqNumGlobal")
        .unwrap();
    statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// An agent's version of `name`, amending `amends` where given, giving
/// its answer.
fn agent_proposes(place: &Place, name: &str, subject: &str, amends: Option<&str>) -> Value {
    let mut args = vec!["intent", "propose", name, subject, "--provenance", "run-1"];
    if let Some(amends) = amends {
        args.extend(["--amends", amends]);
    }
    place.json(&args)
}

/// A person's version of `name`, signed with `key`, amending `amends`
/// where given, giving its answer.
fn person_proposes(
    place: &Place,
    name: &str,
    subject: &str,
    amends: Option<&str>,
    key: &str,
) -> Value {
    let mut args = vec!["intent", "propose", name, subject, "--key", key];
    if let Some(amends) = amends {
        args.extend(["--amends", amends]);
    }
    place.json(&args)
}

/// The version an answer names.
fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

// An intent is a record of its own with versions

/// An agent's first version, with a body: one `v6.IntentProposed` event,
/// its version the fingerprint of its content, and its body kept by its
/// fingerprint.
#[test]
fn a_first_version() {
    let place = Place::new();
    place.made();
    let body = place.file("intent.md", "Checkout takes one page and one tap.\n");
    let outcome = place.run(&[
        "intent",
        "propose",
        CHECKOUT,
        CHECKOUT_SUBJECT,
        "--body",
        &body,
        "--provenance",
        "run-1",
        "--json",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(
        event_names(&place).last().map(String::as_str),
        Some("v6.IntentProposed")
    );
    assert_eq!(
        event_names(&place)
            .iter()
            .filter(|name| *name == "v6.IntentProposed")
            .count(),
        1
    );
    let fingerprint = boom::sha256_hex(b"Checkout takes one page and one tap.\n");
    let made = boom::intent::version(
        CHECKOUT,
        None,
        CHECKOUT_SUBJECT,
        Some(fingerprint.clone()),
        None,
    );
    assert_eq!(answer["version"], made.version.as_str());
    assert_eq!(
        version_row(&place, CHECKOUT, &made.version)[4],
        fingerprint.as_str()
    );
    assert!(rows(&place, "blobs")
        .iter()
        .any(|row| row[0] == fingerprint.as_str()));
}

/// The same version proposed again appends nothing and gives the same
/// version.
#[test]
fn the_same_version_twice() {
    let place = Place::new();
    place.made();
    let first = agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None);
    let before = place.log();
    let again = agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None);
    assert_eq!(again["version"], first["version"]);
    assert_eq!(again["entry"], first["entry"]);
    assert_eq!(place.log(), before);
}

/// A subject of two lines is refused: a subject is one line.
#[test]
fn a_subject_of_two_lines() {
    let place = Place::new();
    place.made();
    place.refused(
        &[
            "intent",
            "propose",
            CHECKOUT,
            "Users complete checkout.\nIn under a minute.",
            "--provenance",
            "run-1",
        ],
        "an intent's subject is one line",
    );
}

/// A name that is not kebab case is refused.
#[test]
fn a_name_that_is_not_kebab_case() {
    let place = Place::new();
    place.made();
    place.refused(
        &[
            "intent",
            "propose",
            "Checkout_Fast",
            CHECKOUT_SUBJECT,
            "--provenance",
            "run-1",
        ],
        "an intent's name is kebab case",
    );
}

/// An intent and a claim may share a name: `boom show` still gives the
/// claim.
#[test]
fn an_intent_and_a_claim_of_one_name() {
    let place = Place::new();
    place.made();
    let claim = place.proposed("checkout-is-fast", "Checkout answers in a second.");
    agent_proposes(&place, "checkout-is-fast", "Checkout is fast.", None);
    let shown = place.show("checkout-is-fast");
    assert_eq!(shown["kind"], "invariant", "{shown}");
    assert_eq!(place.status("checkout-is-fast", &claim), "proposed");
    assert_eq!(state_of(&place, "checkout-is-fast"), "proposed");
}

// An agent's version waits for a person's answer

/// An agent's first version: the intent and the version are proposed,
/// and the entry names an agent with its provenance and no signature.
#[test]
fn an_agents_first_version() {
    let place = Place::new();
    place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    assert_eq!(state_of(&place, CHECKOUT), "proposed");
    assert_eq!(status_of(&place, CHECKOUT, &v), "proposed");
    let entry = place.log().pop().unwrap();
    assert_eq!(entry["act"], "intent_proposed");
    assert_eq!(entry["actor"]["agent"]["provenance"], "run-1");
    assert_eq!(entry["signature"], Value::Null);
}

/// A proposal with neither `--provenance` nor `--key` is refused.
#[test]
fn no_provenance() {
    let place = Place::new();
    place.made();
    place.refused(
        &["intent", "propose", CHECKOUT, CHECKOUT_SUBJECT],
        "an agent's proposal names its provenance",
    );
}

// A person's own version is their accept

/// ada's own first version is in progress at once, its version accepted
/// and the intent's words.
#[test]
fn a_person_opens_an_intent() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    assert_eq!(state_of(&place, ORDERS), "in_progress");
    assert_eq!(words_of(&place, ORDERS), Some(v.clone()));
    assert_eq!(status_of(&place, ORDERS, &v), "accepted");
}

/// ada's version that amends the words of an intent in progress is
/// accepted and its words, and the intent stays in progress.
#[test]
fn a_person_sharpens_an_intents_words() {
    let place = Place::new();
    let ada = place.made();
    let v1 = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    let v2 = version(&person_proposes(
        &place,
        ORDERS,
        "Each order ships within a day, weekends too.",
        Some(&v1),
        &ada,
    ));
    assert_eq!(status_of(&place, ORDERS, &v2), "accepted");
    assert_eq!(words_of(&place, ORDERS), Some(v2));
    assert_eq!(state_of(&place, ORDERS), "in_progress");
}

// A new version amends the intent's newest version

/// A draft that waits is superseded by a newer draft that amends it.
#[test]
fn a_draft_replaced_by_a_newer_draft() {
    let place = Place::new();
    place.made();
    let v1 = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let v2 = version(&agent_proposes(
        &place,
        CHECKOUT,
        "Users complete checkout in 50 seconds.",
        Some(&v1),
    ));
    assert_eq!(status_of(&place, CHECKOUT, &v1), "superseded");
    assert_eq!(status_of(&place, CHECKOUT, &v2), "proposed");
    assert_eq!(state_of(&place, CHECKOUT), "proposed");
}

/// A version that amends an older version than the newest is refused,
/// naming the newest.
#[test]
fn an_amendment_of_an_older_version() {
    let place = Place::new();
    let ada = place.made();
    let v1 = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    let v2 = version(&person_proposes(
        &place,
        ORDERS,
        "Each order ships within a day, weekends too.",
        Some(&v1),
        &ada,
    ));
    place.refused(
        &[
            "intent",
            "propose",
            ORDERS,
            "Each order ships the same day.",
            "--amends",
            &v1,
            "--provenance",
            "run-1",
        ],
        &format!("amends its newest version, {v2}"),
    );
}

/// A first version of a name that an intent holds is refused.
#[test]
fn a_first_version_of_a_name_that_an_intent_holds() {
    let place = Place::new();
    place.made();
    agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None);
    place.refused(
        &[
            "intent",
            "propose",
            CHECKOUT,
            "Checkout is fast.",
            "--provenance",
            "run-2",
        ],
        &format!("an intent holds the name {CHECKOUT}"),
    );
}

/// A version that amends the version of a rejected intent is refused.
#[test]
fn a_new_version_of_a_rejected_intent() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    place.json(&["intent", "reject", CHECKOUT, "--key", &ada]);
    assert_eq!(state_of(&place, CHECKOUT), "rejected");
    place.refused(
        &[
            "intent",
            "propose",
            CHECKOUT,
            "Checkout is fast.",
            "--amends",
            &v,
            "--provenance",
            "run-1",
        ],
        &format!("the intent {CHECKOUT} is rejected"),
    );
}

// An act on an intent is answered with its state

/// An agent's version answered as JSON: `boom-intent-act/1`, the version
/// and the intent proposed, and the command of a person's accept.
#[test]
fn an_agents_version_answered_as_json() {
    let place = Place::new();
    place.made();
    let answer = agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None);
    let v = version(&answer);
    assert_eq!(answer["format"], "boom-intent-act/1");
    assert_eq!(answer["act"], "intent_proposed");
    assert_eq!(answer["intent"], CHECKOUT);
    assert_eq!(answer["status"], "proposed");
    assert_eq!(answer["state"], "proposed");
    assert_eq!(
        answer["accept"],
        format!("boom intent accept {CHECKOUT}@{v} --key <key>")
    );
    assert_eq!(answer["entry"], 2);
}

/// ada's accept answered as JSON: the answer, the version accepted, the
/// intent in progress, and no accept to give.
#[test]
fn an_accept_answered_as_json() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let answer = place.json(&[
        "intent",
        "accept",
        &format!("{CHECKOUT}@{v}"),
        "--key",
        &ada,
    ]);
    assert_eq!(answer["format"], "boom-intent-act/1");
    assert_eq!(answer["act"], "intent_answered");
    assert_eq!(answer["status"], "accepted");
    assert_eq!(answer["state"], "in_progress");
    assert_eq!(answer["accept"], Value::Null);
}

/// A store that speaks version 1 alone refuses an intent's version,
/// naming version 6, and appends nothing
/// (boom-speaks-each-published-version-of-its-store-that-it-holds-whole).
#[test]
fn an_intents_act_where_the_store_speaks_version_1_alone() {
    let mut place = Place::new();
    place.made();
    place.env.store_speaks = super::support::SPEAKS_1;
    let before = place.log();
    let outcome = place.run(&[
        "intent",
        "propose",
        CHECKOUT,
        CHECKOUT_SUBJECT,
        "--provenance",
        "run-1",
    ]);
    assert_ne!(outcome.code, 0, "{outcome:?}");
    assert!(outcome.stderr.contains("version 6"), "{outcome:?}");
    assert_eq!(place.log(), before);
}

// A person answers a version that waits

/// ada's accept of an agent's version that waits: the version is
/// accepted and the intent's words, and the intent is in progress.
#[test]
fn an_accept() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let outcome = place.run(&[
        "intent",
        "accept",
        &format!("{CHECKOUT}@{v}"),
        "--key",
        &ada,
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(status_of(&place, CHECKOUT, &v), "accepted");
    assert_eq!(words_of(&place, CHECKOUT), Some(v.clone()));
    assert_eq!(state_of(&place, CHECKOUT), "in_progress");
    let row = version_row(&place, CHECKOUT, &v);
    assert_eq!(row[9], "accept");
    assert_eq!(row[10], "ada");
}

/// ada's reject of an agent's first version that waits: the version and
/// the intent are rejected.
#[test]
fn a_reject_of_a_proposed_intent() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let answer = place.json(&[
        "intent",
        "reject",
        &format!("{CHECKOUT}@{v}"),
        "--key",
        &ada,
    ]);
    assert_eq!(answer["status"], "rejected");
    assert_eq!(answer["state"], "rejected");
    assert_eq!(status_of(&place, CHECKOUT, &v), "rejected");
    assert_eq!(state_of(&place, CHECKOUT), "rejected");
    let row = version_row(&place, CHECKOUT, &v);
    assert_eq!(row[9], "reject");
}

/// ada's reject of an agent's new words of an intent in progress: the
/// version is rejected, and the intent stays in progress with its words.
#[test]
fn a_reject_of_new_words() {
    let place = Place::new();
    let ada = place.made();
    let v1 = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    let v2 = version(&agent_proposes(
        &place,
        ORDERS,
        "Each order ships the same day.",
        Some(&v1),
    ));
    place.json(&["intent", "reject", ORDERS, "--key", &ada]);
    assert_eq!(status_of(&place, ORDERS, &v2), "rejected");
    assert_eq!(state_of(&place, ORDERS), "in_progress");
    assert_eq!(words_of(&place, ORDERS), Some(v1));
}

/// An accept of a version that is accepted, which ada did not answer, is
/// refused, naming its status.
#[test]
fn an_answer_to_a_version_that_does_not_wait() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    place.refused(
        &["intent", "accept", &format!("{ORDERS}@{v}"), "--key", &ada],
        "is accepted and waits on no answer",
    );
}

// An act on an intent repeated adds nothing

/// ada's mark done run again appends nothing, and gives the intent as
/// done.
#[test]
fn a_mark_done_repeated() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    let first = place.json(&["intent", "done", ORDERS, "--key", &ada]);
    let again = place.json(&["intent", "done", &format!("{ORDERS}@{v}"), "--key", &ada]);
    assert_eq!(again["state"], "done");
    assert_eq!(again["entry"], first["entry"]);
    assert_eq!(
        place
            .acts()
            .iter()
            .filter(|act| *act == "intent_marked_done")
            .count(),
        1
    );
}

// A person's act signs with the key of the settings

/// With Boom's settings naming ada's key, `boom intent accept` with no
/// `--key` signs with it, one time, and the answer names ada.
#[test]
fn an_accept_of_an_intent_with_no_key() {
    let place = Place::new();
    let ada = place.made();
    place.settings_key(&ada);
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let before = place.keys.signatures();
    let outcome = place.run(&["intent", "accept", &format!("{CHECKOUT}@{v}")]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(place.keys.signatures(), before + 1);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "intent_answered");
    assert_eq!(logged["actor"], serde_json::json!({ "person": "ada" }));
    assert_eq!(logged["counted"], true);
}

/// With Boom's settings naming ada's key, `boom intent propose` with
/// neither `--key` nor `--provenance` is refused, and no key signs: it
/// takes only `--key`.
#[test]
fn an_intent_proposed_with_no_key() {
    let place = Place::new();
    let ada = place.made();
    place.settings_key(&ada);
    let before = place.keys.signatures();
    place.refused(
        &["intent", "propose", CHECKOUT, CHECKOUT_SUBJECT],
        "an agent's proposal names its provenance",
    );
    assert_eq!(place.keys.signatures(), before);
}

// A split replaces a proposed intent with two

const CARD: &str = "card-checkout-in-under-a-minute";
const WALLET: &str = "wallet-checkout-in-under-a-minute";

/// ada's split of the version `v` of `checkout-in-under-a-minute` into
/// two intents, giving its answer.
fn split(place: &Place, ada: &str, v: &str) -> Value {
    place.json(&[
        "intent",
        "split",
        &format!("{CHECKOUT}@{v}"),
        "--into",
        &format!("{CARD}=A card payment completes checkout in under a minute."),
        "--into",
        &format!("{WALLET}=A wallet payment completes checkout in under a minute."),
        "--key",
        ada,
    ])
}

/// The one version of the intent `name`, as the store holds it.
fn only_version(place: &Place, name: &str) -> Value {
    let versions: Vec<Value> = rows(place, "intent_versions")
        .into_iter()
        .filter(|row| row[0] == name)
        .collect();
    assert_eq!(versions.len(), 1, "{versions:?}");
    versions[0].clone()
}

/// ada's split of an agent's first version that waits: one
/// `v7.IntentAnswered` event, the intent split, and the two new intents
/// proposed, each with a version split from the version answered.
#[test]
fn a_split() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let events = event_names(&place).len();
    let answer = split(&place, &ada, &v);
    assert_eq!(answer["act"], "intent_answered");
    assert_eq!(answer["status"], "rejected");
    assert_eq!(answer["state"], "split");
    let names = event_names(&place);
    assert_eq!(names.len(), events + 1);
    assert_eq!(names.last().map(String::as_str), Some("v7.IntentAnswered"));
    assert_eq!(state_of(&place, CHECKOUT), "split");
    assert_eq!(status_of(&place, CHECKOUT, &v), "rejected");
    for made in [CARD, WALLET] {
        assert_eq!(state_of(&place, made), "proposed");
        let row = only_version(&place, made);
        assert_eq!(row[5], format!("{CHECKOUT}@{v}"));
        assert_eq!(row[4], Value::Null);
        assert_eq!(row[8], "proposed");
    }
}

/// ada, who split an intent, accepts one of the two: it is in progress.
#[test]
fn an_accept_by_the_person_who_split() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    split(&place, &ada, &v);
    let answer = place.json(&["intent", "accept", CARD, "--key", &ada]);
    assert_eq!(answer["state"], "in_progress");
    assert_eq!(state_of(&place, CARD), "in_progress");
    assert_eq!(state_of(&place, WALLET), "proposed");
}

// Boom refuses a split it cannot make

/// A split of the version that waits of an intent in progress is
/// refused: only a proposed intent is split.
#[test]
fn a_split_of_an_intent_in_progress() {
    let place = Place::new();
    let ada = place.made();
    let v1 = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    let v2 = version(&agent_proposes(
        &place,
        ORDERS,
        "Each order ships the same day.",
        Some(&v1),
    ));
    place.refused(
        &[
            "intent",
            "split",
            &format!("{ORDERS}@{v2}"),
            "--into",
            "orders-ship-by-road=Each order by road ships within a day.",
            "--into",
            "orders-ship-by-air=Each order by air ships within a day.",
            "--key",
            &ada,
        ],
        "only a proposed intent is split",
    );
}

/// A split with one `--into` is refused: a split makes two intents.
#[test]
fn a_split_into_one_intent() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    place.refused(
        &[
            "intent",
            "split",
            &format!("{CHECKOUT}@{v}"),
            "--into",
            &format!("{CARD}=A card payment completes checkout in under a minute."),
            "--key",
            &ada,
        ],
        "a split makes two intents",
    );
}

/// A split into a name that an intent holds is refused, naming it.
#[test]
fn a_split_into_a_name_that_an_intent_holds() {
    let place = Place::new();
    let ada = place.made();
    person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada);
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    place.refused(
        &[
            "intent",
            "split",
            &format!("{CHECKOUT}@{v}"),
            "--into",
            &format!("{ORDERS}=Each order ships within a day."),
            "--into",
            &format!("{WALLET}=A wallet payment completes checkout in under a minute."),
            "--key",
            &ada,
        ],
        &format!("an intent holds {ORDERS}"),
    );
}

// A person marks an intent done, reopens it or cancels it

/// ada opens `orders-ship-in-a-day`, giving her key and its words.
fn opened(place: &Place) -> (String, String) {
    let ada = place.made();
    let v = version(&person_proposes(place, ORDERS, ORDERS_SUBJECT, None, &ada));
    (ada, v)
}

/// ada's mark done, then her reopen, of the words of an intent in
/// progress: done after the first, in progress after the second.
#[test]
fn marked_done_then_reopened() {
    let place = Place::new();
    let (ada, v1) = opened(&place);
    let done = place.json(&["intent", "done", &format!("{ORDERS}@{v1}"), "--key", &ada]);
    assert_eq!(done["act"], "intent_marked_done");
    assert_eq!(state_of(&place, ORDERS), "done");
    let reopened = place.json(&["intent", "reopen", &format!("{ORDERS}@{v1}"), "--key", &ada]);
    assert_eq!(reopened["act"], "intent_reopened");
    assert_eq!(reopened["state"], "in_progress");
    assert_eq!(state_of(&place, ORDERS), "in_progress");
}

/// ada's cancel of an intent in progress: it is canceled.
#[test]
fn canceled() {
    let place = Place::new();
    let (ada, v1) = opened(&place);
    let canceled = place.json(&["intent", "cancel", &format!("{ORDERS}@{v1}"), "--key", &ada]);
    assert_eq!(canceled["act"], "intent_canceled");
    assert_eq!(state_of(&place, ORDERS), "canceled");
}

/// A mark done of a proposed intent is refused, naming its state.
#[test]
fn a_proposed_intent_marked_done() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let refused = place.refused(
        &["intent", "done", &format!("{CHECKOUT}@{v}"), "--key", &ada],
        "only an intent in progress is marked done",
    );
    assert!(
        refused
            .stderr
            .contains(&format!("the intent {CHECKOUT} is proposed")),
        "{refused:?}"
    );
}

/// A reopen of a canceled intent is refused, naming its state.
#[test]
fn a_canceled_intent_reopened() {
    let place = Place::new();
    let (ada, v1) = opened(&place);
    place.json(&["intent", "cancel", ORDERS, "--key", &ada]);
    let refused = place.refused(
        &["intent", "reopen", &format!("{ORDERS}@{v1}"), "--key", &ada],
        "only a done intent is reopened",
    );
    assert!(
        refused
            .stderr
            .contains(&format!("the intent {ORDERS} is canceled")),
        "{refused:?}"
    );
}

/// A mark done that names a version that is no longer the intent's words
/// is refused, naming its words.
#[test]
fn an_act_on_words_that_are_no_longer_the_intents() {
    let place = Place::new();
    let (ada, v1) = opened(&place);
    let v2 = version(&person_proposes(
        &place,
        ORDERS,
        "Each order ships within a day, weekends too.",
        Some(&v1),
        &ada,
    ));
    place.refused(
        &["intent", "done", &format!("{ORDERS}@{v1}"), "--key", &ada],
        &format!("the words of {ORDERS} are {v2}"),
    );
}

// Only a person's act moves an intent

/// An agent's version of a done intent leaves it done with its words,
/// and the version waits.
#[test]
fn an_agents_version_of_a_done_intent() {
    let place = Place::new();
    let (ada, v1) = opened(&place);
    place.json(&["intent", "done", ORDERS, "--key", &ada]);
    let v2 = version(&agent_proposes(
        &place,
        ORDERS,
        "Each order ships the same day.",
        Some(&v1),
    ));
    assert_eq!(state_of(&place, ORDERS), "done");
    assert_eq!(words_of(&place, ORDERS), Some(v1));
    assert_eq!(status_of(&place, ORDERS, &v2), "proposed");
}

/// A `v7.IntentAnswered` event that says accept, whose actor is an agent
/// and whose signature is null, committed by another program, counts for
/// nothing: only a person answers an intent.
#[test]
fn an_answer_with_no_signature() {
    let place = Place::new();
    place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let entry = Entry {
        at: 1_763_424_700,
        rules: boom::judge::RULES,
        read: None,
        actor: Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: Act::IntentAnswered {
            name: CHECKOUT.to_owned(),
            version: v.clone(),
            answer: boom::entry::IntentAnswer::Accept,
            into: Vec::new(),
        },
    };
    let mut args = Event::of(&entry.signed_part(), None, &[]).args();
    // The event's schema asks a person's answer to name how far its
    // signer had read: another program writes it as it likes.
    let mut signed: Value = serde_json::from_str(args["signed"].as_str().unwrap()).unwrap();
    signed["read_up_to"] = serde_json::json!({"number": 1, "head": "ab".repeat(32)});
    signed["signers_last_act"] = Value::Null;
    args["signed"] = Value::String(signed.to_string());
    let event = Event::read("v7.IntentAnswered", &args).unwrap();
    place.commit_by_hand(&[event]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("only a person answers an intent"),
        "{reason}"
    );
    assert_eq!(state_of(&place, CHECKOUT), "proposed");
}

/// A `v6.IntentAnswered` event that says yes, in the words that version
/// 7 replaces, committed by another program, counts for nothing: boom
/// reads a person's answer to an intent's version only as a
/// `v7.IntentAnswered`, and the intent stays proposed
/// (a-person-accepts-rejects-or-splits-an-intents-version).
#[test]
fn an_answer_of_version_6() {
    let place = Place::new();
    place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let signed = serde_json::json!({
        "format": "boom-entry/1",
        "act": "intent_answered",
        "at": 1_763_424_700,
        "rules": boom::judge::RULES,
        "actor": {"person": "ada"},
        "read_up_to": {"number": 2, "head": "ab".repeat(32)},
        "signers_last_act": null,
        "name": CHECKOUT,
        "version": v,
        "answer": "yes",
    });
    let args = serde_json::json!({
        "signed": signed.to_string(),
        "signature": null,
        "blobs": [],
        "files": [],
    });
    let before = place.log().len();
    place
        .opened()
        .commit_inputs(vec![boom::ledger::raw("v6.IntentAnswered", args).unwrap()])
        .unwrap();
    let log = place.log();
    assert_eq!(log.len(), before + 1);
    let logged = log.last().unwrap();
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("its event v6.IntentAnswered is none that boom reads"),
        "{reason}"
    );
    assert_eq!(state_of(&place, CHECKOUT), "proposed");
    assert_eq!(status_of(&place, CHECKOUT, &v), "proposed");
}

// An intent's act is an event of version 6, and an answer of version 7

/// An agent's proposal of an intent, and ada's accept, mark done, reopen
/// and cancel of it: four events of version 6 and the accept of version 7,
/// each an entry that counts.
#[test]
fn an_intents_events() {
    let place = Place::new();
    let ada = place.made();
    let before = event_names(&place).len();
    agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None);
    for act in ["accept", "done", "reopen", "cancel"] {
        place.json(&["intent", act, CHECKOUT, "--key", &ada]);
    }
    assert_eq!(
        event_names(&place)[before..],
        [
            "v6.IntentProposed",
            "v7.IntentAnswered",
            "v6.IntentMarkedDone",
            "v6.IntentReopened",
            "v6.IntentCanceled",
        ]
    );
    let log = place.log();
    for (entry, act) in log[before..].iter().zip([
        "intent_proposed",
        "intent_answered",
        "intent_marked_done",
        "intent_reopened",
        "intent_canceled",
    ]) {
        assert_eq!(entry["act"], act);
        assert_eq!(entry["counted"], true, "{entry}");
    }
}

// The intents are tables

/// An agent's proposal of `checkout-in-under-a-minute` and ada's accept:
/// `intents` holds it in progress with its words, and `intent_versions`
/// its version accepted, by ada's accept in its entry.
#[test]
fn an_intent_answered_in_the_tables() {
    let place = Place::new();
    let ada = place.made();
    let v = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let accept = place.json(&["intent", "accept", CHECKOUT, "--key", &ada]);
    let row = intent_row(&place, CHECKOUT).unwrap();
    assert_eq!(row[1], "in_progress");
    assert_eq!(row[2], v.as_str());
    let held = version_row(&place, CHECKOUT, &v);
    assert_eq!(held[8], "accepted");
    assert_eq!(held[9], "accept");
    assert_eq!(held[10], "ada");
    assert_eq!(held[11], accept["entry"]);
}

/// An invariant proposed with two `--intent`: `claim_intents` holds two
/// rows for its version, at positions 0 and 1, in the order given.
#[test]
fn a_claim_that_names_two_intents_in_the_tables() {
    let place = Place::new();
    let ada = place.made();
    let v1 = version(&person_proposes(&place, ORDERS, ORDERS_SUBJECT, None, &ada));
    let v2 = version(&agent_proposes(&place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let claim = place.json(&[
        "propose",
        "invariant",
        "each-order-ships-in-a-day",
        "Each order ships within a day of its payment.",
        "--intent",
        &format!("{ORDERS}@{v1}"),
        "--intent",
        &format!("{CHECKOUT}@{v2}"),
        "--provenance",
        "run-1",
    ]);
    let rows = rows(&place, "claim_intents");
    let version = claim["version"].as_str().unwrap();
    assert_eq!(
        rows,
        [
            serde_json::json!(["each-order-ships-in-a-day", "", version, 0, ORDERS, v1]),
            serde_json::json!(["each-order-ships-in-a-day", "", version, 1, CHECKOUT, v2]),
        ]
    );
}

// boom intents lists the intents with their state and claims

/// ada's `orders-ship-in-a-day` in progress, an agent's
/// `checkout-in-under-a-minute` that waits, and an invariant that names
/// `orders-ship-in-a-day@<v1>`: the words of ada's intent, the agent's
/// version and the invariant's.
fn with_two_intents_and_a_claim(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let v1 = version(&person_proposes(place, ORDERS, ORDERS_SUBJECT, None, &ada));
    let waiting = version(&agent_proposes(place, CHECKOUT, CHECKOUT_SUBJECT, None));
    let claim = place.json(&[
        "propose",
        "invariant",
        "each-order-ships-in-a-day",
        "Each order ships within a day of its payment.",
        "--intent",
        ORDERS,
        "--provenance",
        "run-1",
    ]);
    (v1, waiting, version(&claim))
}

/// `boom intents --json` gives ada's intent in progress with its words and
/// the invariant under its claims, then the agent's intent, proposed, with
/// no words and its version waiting.
#[test]
fn two_intents_and_a_claim() {
    let place = Place::new();
    let (v1, waiting, claim) = with_two_intents_and_a_claim(&place);
    let before = place.log();
    let answer = place.json(&["intents"]);
    assert_eq!(answer["format"], "boom-intents/1");
    let intents = answer["intents"].as_array().unwrap();
    assert_eq!(intents.len(), 2, "{answer}");
    assert_eq!(intents[0]["name"], ORDERS);
    assert_eq!(intents[0]["state"], "in_progress");
    assert_eq!(
        intents[0]["words"],
        serde_json::json!({"version": v1, "subject": ORDERS_SUBJECT})
    );
    assert_eq!(intents[0]["waiting"], Value::Null);
    assert_eq!(
        intents[0]["claims"],
        serde_json::json!([{
            "claim": "each-order-ships-in-a-day",
            "kind": "invariant",
            "version": claim,
            "status": "proposed",
            "intent_version": v1,
        }])
    );
    assert_eq!(intents[1]["name"], CHECKOUT);
    assert_eq!(intents[1]["state"], "proposed");
    assert_eq!(intents[1]["words"], Value::Null);
    assert_eq!(
        intents[1]["waiting"],
        serde_json::json!({"version": waiting, "subject": CHECKOUT_SUBJECT})
    );
    assert_eq!(intents[1]["claims"], serde_json::json!([]));
    assert_eq!(place.log(), before);
}

/// `boom intents --state in_progress` gives the intent in progress alone.
#[test]
fn the_intents_of_one_state() {
    let place = Place::new();
    with_two_intents_and_a_claim(&place);
    let answer = place.json(&["intents", "--state", "in_progress"]);
    let names: Vec<&str> = answer["intents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|intent| intent["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, [ORDERS]);
}

/// `boom intents` of a store with no intent gives none.
#[test]
fn a_store_with_no_intent() {
    let place = Place::new();
    place.made();
    let answer = place.json(&["intents"]);
    assert_eq!(answer["intents"], serde_json::json!([]));
}

// boom intent show gives one intent

/// An agent's version with a body, and ada's accept: `boom intent show`
/// gives the intent in progress, its version with its body's text,
/// accepted, and the proposal and the accept as its acts.
#[test]
fn an_intent_shown() {
    let place = Place::new();
    let ada = place.made();
    let body = place.file("intent.md", "Checkout takes one page and one tap.\n");
    let v = version(&place.json(&[
        "intent",
        "propose",
        CHECKOUT,
        CHECKOUT_SUBJECT,
        "--body",
        &body,
        "--provenance",
        "run-1",
    ]));
    place.json(&["intent", "accept", CHECKOUT, "--key", &ada]);
    let shown = place.json(&["intent", "show", CHECKOUT]);
    assert_eq!(shown["format"], "boom-intent/1");
    assert_eq!(shown["state"], "in_progress");
    let versions = shown["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0]["version"], v.as_str());
    assert_eq!(
        versions[0]["body"],
        "Checkout takes one page and one tap.\n"
    );
    assert_eq!(versions[0]["status"], "accepted");
    assert_eq!(versions[0]["answer"], "accept");
    let acts: Vec<(&str, Value)> = shown["acts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|act| (act["act"].as_str().unwrap(), act["person"].clone()))
        .collect();
    assert_eq!(
        acts,
        [
            ("intent_proposed", Value::Null),
            ("intent_answered", Value::String("ada".to_owned())),
        ]
    );
}

/// `boom intent show` of a name that no intent holds is refused.
#[test]
fn a_name_that_no_intent_holds() {
    let place = Place::new();
    place.made();
    place.refused(
        &["intent", "show", "no-such-intent"],
        "no intent holds the name no-such-intent",
    );
}

// boom intent acts gives the acts after a reader's position

/// The log: ada's registration, two claims, an agent's intent as entry
/// 4, a claim, ada's accept as entry 6, two claims, ada's mark done as entry
/// 9 and a claim as entry 10.
fn acts_at_their_entries(place: &Place) {
    let ada = place.made();
    place.proposed("money-has-currency", "Every amount names its currency.");
    place.proposed(
        "refund-within-payment",
        "A refund stays within its payment.",
    );
    let four = agent_proposes(place, CHECKOUT, CHECKOUT_SUBJECT, None);
    assert_eq!(four["entry"], 4);
    place.proposed("prices-are-shown", "Each price is shown with its tax.");
    let six = place.json(&["intent", "accept", CHECKOUT, "--key", &ada]);
    assert_eq!(six["entry"], 6);
    place.proposed("orders-are-paid", "Each order is paid before it ships.");
    place.proposed("carts-expire", "A cart expires after a day.");
    let nine = place.json(&["intent", "done", CHECKOUT, "--key", &ada]);
    assert_eq!(nine["entry"], 9);
    place.proposed("receipts-are-sent", "Each paid order sends a receipt.");
    assert_eq!(place.log().len(), 10);
}

/// `boom intent acts --after 6` gives the mark done of entry 9 alone, and
/// the head 10, and writes nothing.
#[test]
fn the_acts_after_a_position() {
    let place = Place::new();
    acts_at_their_entries(&place);
    let before = place.log();
    let answer = place.json(&["intent", "acts", "--after", "6"]);
    assert_eq!(answer["format"], "boom-intent-acts/1");
    assert_eq!(answer["head"], 10);
    let acts = answer["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 1, "{answer}");
    assert_eq!(acts[0]["entry"], 9);
    assert_eq!(acts[0]["act"], "intent_marked_done");
    assert_eq!(acts[0]["person"], "ada");
    assert_eq!(acts[0]["intent"], CHECKOUT);
    assert_eq!(place.log(), before);
}

/// `boom intent acts --after 10` at the head gives no act, and the head.
#[test]
fn a_reader_at_the_head() {
    let place = Place::new();
    acts_at_their_entries(&place);
    let answer = place.json(&["intent", "acts", "--after", "10"]);
    assert_eq!(answer["acts"], serde_json::json!([]));
    assert_eq!(answer["head"], 10);
}

/// An intent's entry after the position that counts for nothing is not
/// among the acts.
#[test]
fn an_act_that_counts_for_nothing() {
    let place = Place::new();
    place.made();
    let intent = first_version(CHECKOUT, CHECKOUT_SUBJECT);
    place.commit_by_hand(&[Event::of(
        &agents_proposal(&intent, boom::judge::PRIVATE_NAMES).signed_part(),
        None,
        &[],
    )]);
    assert_eq!(place.log().pop().unwrap()["counted"], false);
    let answer = place.json(&["intent", "acts", "--after", "1"]);
    assert_eq!(answer["acts"], serde_json::json!([]));
    assert_eq!(answer["head"], 2);
}

// boom intent acts refuses a position it cannot read

/// `--after six` is refused: `--after` is the number of an entry.
#[test]
fn a_position_that_is_not_a_number() {
    let place = Place::new();
    place.made();
    place.refused(
        &["intent", "acts", "--after", "six"],
        "--after is the number of an entry",
    );
}

/// `--after 40` on a log that ends at entry 10 is refused, naming its last
/// entry.
#[test]
fn a_position_after_the_log() {
    let place = Place::new();
    acts_at_their_entries(&place);
    place.refused(
        &["intent", "acts", "--after", "40", "--json"],
        "the log ends at entry 10",
    );
}
