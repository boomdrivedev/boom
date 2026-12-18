//! The log: entries committed and never edited, numbered in order, proved
//! by the store's hash tree, and each judged as the store's tables are
//! made (events-are-appended-never-changed).

use super::support;

use support::Place;

const MONEY: &str = "Every amount names its currency.";

#[test]
fn a_proposal_and_its_accept_are_two_entries() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", MONEY);
    let before = place.log();
    place.accepted("money-has-currency", &version, &ada);
    let after = place.log();
    assert_eq!(after.len(), 3);
    assert_eq!(after[1]["act"], "proposed");
    assert_eq!(after[2]["act"], "accepted");
    assert_eq!(after[1], before[1], "the proposal is as it was");
}

#[test]
fn a_clock_set_back_changes_no_status() {
    let mut place = Place::new();
    let ada = place.made();
    place.at(2_000_000_000);
    let version = place.proposed("money-has-currency", MONEY);
    place.at(1_000_000_000);
    place.accepted("money-has-currency", &version, &ada);
    let log = place.log();
    assert!(log[2]["at"].as_u64() < log[1]["at"].as_u64());
    assert_eq!(place.status("money-has-currency", &version), "accepted");
}

#[test]
fn every_entry_names_its_format() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", MONEY);
    place.accepted("money-has-currency", &version, &ada);
    let other = place.proposed(
        "refund-within-payment",
        "A refund never exceeds the payment.",
    );
    place.json(&[
        "reject",
        &format!("refund-within-payment@{other}"),
        "--reason",
        "Partial refunds are out of scope.",
        "--key",
        &ada,
    ]);
    let log = place.log();
    assert_eq!(log.len(), 5);
    for entry in &log {
        assert_eq!(entry["format"], "boom-entry/1", "{entry}");
    }
    assert_eq!(place.json(&["log"])["format"], "boom-log/2");
}

#[test]
fn entries_are_numbered_from_one_in_order() {
    let place = Place::new();
    place.made();
    let first = place.proposed("money-has-currency", MONEY);
    let second = place.proposed(
        "refund-within-payment",
        "A refund never exceeds the payment.",
    );
    let log = place.log();
    let numbers: Vec<u64> = log
        .iter()
        .map(|entry| entry["number"].as_u64().unwrap())
        .collect();
    assert_eq!(numbers, [1, 2, 3]);
    assert_eq!(log[0]["act"], "registered");
    let version = |entry: &serde_json::Value| {
        let signed: serde_json::Value =
            serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
        signed["claim"]["version"].as_str().unwrap().to_owned()
    };
    assert_eq!(version(&log[1]), first);
    assert_eq!(version(&log[2]), second);
}

#[test]
fn each_entry_gives_its_leaf_and_the_tree_its_head() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", MONEY);
    place.accepted("money-has-currency", &version, &ada);
    let log = place.json(&["log"]);
    assert_eq!(log["format"], "boom-log/2");
    let entries = log["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 3);
    let leaves: Vec<String> = entries
        .iter()
        .map(|entry| {
            assert!(entry.get("hash").is_none(), "{entry}");
            assert!(entry.get("prev").is_none(), "{entry}");
            entry["leaf"].as_str().unwrap().to_owned()
        })
        .collect();
    let head = boom::tree::root(&leaves);
    assert_eq!(log["head"], serde_json::json!({"number": 3, "hash": head}));
    assert_eq!(place.json(&["verify"])["head"]["hash"], head);
}

#[test]
fn each_entry_has_an_act_hash_and_no_two_the_same() {
    let place = Place::new();
    place.three_entries();
    let log = place.log();
    let mut hashes: Vec<&str> = log
        .iter()
        .map(|entry| {
            let act_hash = entry["act_hash"].as_str().unwrap();
            assert_eq!(
                act_hash,
                boom::sha256_hex(entry["signed"].as_str().unwrap().as_bytes())
            );
            act_hash
        })
        .collect();
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), 3);
}

#[test]
fn an_entry_of_rule_set_0_gives_the_hash_of_its_signed_part() {
    let place = Place::new();
    place.made();
    let entry = boom::entry::Entry {
        rules: 0,
        ..support::accept_entry("ada", "money-has-currency", "000000000000")
    };
    let signed = place.append_by_hand(&entry, None);
    assert!(!signed.contains("\"rules\""), "{signed}");
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["rules"], 0);
    assert_eq!(logged["act_hash"], boom::sha256_hex(signed.as_bytes()));
}

#[test]
fn the_act_hash_leaves_out_the_place_and_the_leaf_does_not() {
    let first = Place::new();
    first.made();
    first.proposed("money-has-currency", MONEY);
    let second = Place::new();
    second.made();
    second.proposed(
        "refund-within-payment",
        "A refund never exceeds the payment.",
    );
    let proposal = first.log()[1].clone();
    // The same signed part, at another number after other entries.
    second.commit_by_hand(&[boom::entry::Event::of(
        proposal["signed"].as_str().unwrap(),
        None,
        &[],
    )]);
    let moved = second.log()[2].clone();
    assert_eq!(moved["number"], 3);
    assert_eq!(moved["act_hash"], proposal["act_hash"]);
    assert_ne!(moved["leaf"], proposal["leaf"]);
}

#[test]
fn the_same_events_give_the_same_head() {
    let place = Place::new();
    place.three_entries();
    let copy = Place::new();
    support::copy_folder(&place.store, &copy.store);
    assert_eq!(
        copy.json(&["verify"])["head"],
        place.json(&["verify"])["head"]
    );
}

#[test]
fn an_entrys_words_changed_is_found_by_verify() {
    let place = Place::new();
    place.three_entries();
    place.alter_event(2, "its currency", "any currency");
    let rows = place.rows();
    // A command answers from the tables, and reads no event of the log.
    let shown = place.run(&["show", "money-has-currency"]);
    assert_eq!(shown.code, 0, "{shown:?}");
    let outcome = place.run(&["verify"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("is altered: entry 2 "),
        "{outcome:?}"
    );
    assert!(outcome.stdout.is_empty(), "{outcome:?}");
    assert_eq!(place.rows(), rows);
}

#[test]
fn the_head_entrys_words_changed_is_found_by_verify() {
    let place = Place::new();
    place.three_entries();
    place.alter_event(3, "the payment", "any payment");
    let rows = place.rows();
    let outcome = place.run(&["verify"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("is altered: entry 3 "),
        "{outcome:?}"
    );
    assert!(outcome.stdout.is_empty(), "{outcome:?}");
    assert_eq!(place.rows(), rows);
}

#[test]
fn an_entry_removed_is_found_by_verify() {
    let place = Place::new();
    place.three_entries();
    let removed = place
        .eventlog()
        .execute("DELETE FROM eventlog WHERE seqNumGlobal = 2", [])
        .unwrap();
    assert_eq!(removed, 1);
    let rows = place.rows();
    let outcome = place.run(&["verify"]);
    assert_eq!(outcome.code, 3, "{outcome:?}");
    assert!(
        outcome.stderr.contains("is altered: entry 2 "),
        "{outcome:?}"
    );
    assert_eq!(place.rows(), rows);
}

#[test]
fn an_accept_written_by_hand_counts_for_nothing() {
    let place = Place::new();
    place.made();
    let version = place.proposed("money-has-currency", MONEY);
    place.append_by_hand(
        &support::accept_entry("ada", "money-has-currency", &version),
        None,
    );
    assert_eq!(place.status("money-has-currency", &version), "proposed");
    let accepted = place.log().pop().unwrap();
    assert_eq!(accepted["act"], "accepted");
    assert_eq!(accepted["counted"], false);
    assert_eq!(accepted["reason"], "a person's act needs their signature");
    let words = place.run(&["log"]);
    assert!(
        words
            .stdout
            .contains(&format!(
                "3 accepted money-has-currency@{version} by ada, not counted: a person's act needs their signature"
            )),
        "{words:?}"
    );
}

#[test]
fn an_accept_by_a_key_no_one_registered_counts_for_nothing() {
    let place = Place::new();
    place.made();
    let version = place.proposed("money-has-currency", MONEY);
    let cy = place.keys.security_key("cy", 3);
    place.append_by_hand(
        &support::accept_entry("ada", "money-has-currency", &version),
        Some(&cy),
    );
    assert_eq!(place.status("money-has-currency", &version), "proposed");
    let accepted = place.log().pop().unwrap();
    assert_eq!(accepted["counted"], false);
    assert_eq!(accepted["reason"], "its key is not registered");
}

#[test]
fn each_line_names_the_version_of_its_act() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", MONEY);
    place.accepted("money-has-currency", &version, &ada);
    let words = place.run(&["log"]).stdout;
    let lines: Vec<&str> = words.lines().collect();
    assert_eq!(lines[0], "1 registered by ada", "{words}");
    assert!(
        lines[1].starts_with(&format!(
            "2 proposed money-has-currency@{version} by an agent"
        )),
        "{words}"
    );
    assert_eq!(
        lines[2],
        format!("3 accepted money-has-currency@{version} by ada")
    );
    let entries = place.log();
    assert_eq!(entries[0]["target"], serde_json::Value::Null);
    assert_eq!(
        entries[1]["target"],
        format!("money-has-currency@{version}")
    );
    assert_eq!(
        entries[2]["target"],
        format!("money-has-currency@{version}")
    );
}

#[test]
fn an_entry_number_shows_the_version_it_names() {
    let place = Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", MONEY);
    place.accepted("money-has-currency", &version, &ada);
    let by_name = place.show(&format!("money-has-currency@{version}"));
    assert_eq!(place.show("2"), by_name);
    assert_eq!(place.show("3"), by_name);
    place.refused(&["show", "1"], "entry 1 names no version");
    place.refused(&["show", "9"], "the log has no entry 9");
}

#[test]
fn a_note_is_an_entry() {
    let place = Place::new();
    place.made_by("chuck");
    let version = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let proposed = place.log().last().unwrap().clone();
    place.noted(
        &format!("boom-end-to-end@{version}"),
        2,
        "Say what a claim is.",
    );
    let log = place.log();
    let at = log.len() - 1;
    assert_eq!(log[at]["act"], "noted");
    assert_eq!(log[at - 1]["act"], "proposed");
    assert_eq!(log[at - 1], proposed, "the proposal is as it was");
    let words = place.run(&["log"]).stdout;
    assert!(
        words.contains(&format!("noted boom-end-to-end@{version} by chuck")),
        "{words}"
    );
    // The views agree with a replay of the whole log.
    assert_eq!(place.json(&["verify"])["rebuilt"], serde_json::json!([]));
}

/// `boom log` gives ada's add of a name to the drive's private list by its
/// number, its act and its owner, and `boom log --json` gives the entry
/// with no signed part and no signature: neither answer holds the name
/// (boom-refuses-a-version-that-names-a-private-name).
#[test]
fn a_private_names_entry_in_the_log() {
    let place = Place::new();
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let words = place.run(&["log"]);
    assert_eq!(words.code, 0, "{words:?}");
    assert_eq!(
        words.stdout.lines().last(),
        Some("2 private_name_added by ada"),
        "{words:?}"
    );
    let json = place.run(&["log", "--json"]);
    assert_eq!(json.code, 0, "{json:?}");
    let answer: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
    let entry = &answer["entries"][1];
    assert_eq!(entry["number"], 2);
    assert_eq!(entry["act"], "private_name_added");
    assert_eq!(entry["actor"], serde_json::json!({ "person": "ada" }));
    assert_eq!(entry["rules"], boom::judge::RULES);
    assert_eq!(entry["counted"], true);
    assert_eq!(entry["reason"], serde_json::Value::Null);
    assert_eq!(entry["signed"], serde_json::Value::Null);
    assert_eq!(entry["signature"], serde_json::Value::Null);
    for field in ["leaf", "act_hash", "at"] {
        assert!(!entry[field].is_null(), "{field}: {entry}");
    }
    for said in [&words.stdout, &words.stderr, &json.stdout, &json.stderr] {
        assert!(!said.to_lowercase().contains("example client"), "{said}");
    }
}

// Each line of an intent's entry names the intent version

const CHECKOUT: &str = "checkout-in-under-a-minute";

/// An agent's proposal of `checkout-in-under-a-minute` as entry 2, and
/// ada's accept of it as entry 3: ada's key and the version.
fn an_intent_accepted(place: &Place) -> (String, String) {
    let ada = place.made();
    let proposed = place.json(&[
        "intent",
        "propose",
        CHECKOUT,
        "Users complete checkout in under a minute.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(proposed["entry"], 2);
    let version = proposed["version"].as_str().unwrap().to_owned();
    let accept = place.json(&["intent", "accept", CHECKOUT, "--key", &ada]);
    assert_eq!(accept["entry"], 3);
    (ada, version)
}

#[test]
fn an_intents_proposal_and_its_accept() {
    let place = Place::new();
    let (_, version) = an_intent_accepted(&place);
    let log = place.run(&["log"]);
    assert_eq!(log.code, 0, "{log:?}");
    let lines: Vec<&str> = log.stdout.lines().collect();
    assert!(
        lines[1].starts_with(&format!(
            "2 intent_proposed {CHECKOUT}@{version} by an agent"
        )),
        "{log:?}"
    );
    assert_eq!(
        lines[2],
        format!("3 intent_answered {CHECKOUT}@{version} accept by ada")
    );
}

#[test]
fn a_splits_line() {
    let place = Place::new();
    let ada = place.made();
    let proposed = place.json(&[
        "intent",
        "propose",
        CHECKOUT,
        "Users complete checkout in under a minute.",
        "--provenance",
        "run-1",
    ]);
    let v = proposed["version"].as_str().unwrap();
    place.json(&[
        "intent",
        "split",
        &format!("{CHECKOUT}@{v}"),
        "--into",
        "card-checkout-in-under-a-minute=A card payment completes checkout in under a minute.",
        "--into",
        "wallet-checkout-in-under-a-minute=A wallet payment completes checkout in under a minute.",
        "--key",
        &ada,
    ]);
    let card = place.json(&["intent", "show", "card-checkout-in-under-a-minute"])["waiting"]
        ["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let wallet = place.json(&["intent", "show", "wallet-checkout-in-under-a-minute"])["waiting"]
        ["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let log = place.run(&["log"]);
    let last = log.stdout.lines().last().unwrap().to_owned();
    assert_eq!(
        last,
        format!(
            "3 intent_answered {CHECKOUT}@{v} split into card-checkout-in-under-a-minute@{card}, wallet-checkout-in-under-a-minute@{wallet} by ada"
        )
    );
}

#[test]
fn an_intents_entry_as_json() {
    let place = Place::new();
    let (_, version) = an_intent_accepted(&place);
    let log = place.log();
    let target = format!("{CHECKOUT}@{version}");
    for entry in &log[1..] {
        assert_eq!(entry["target"], target.as_str(), "{entry}");
        assert_eq!(entry["targets"], serde_json::json!([target]), "{entry}");
    }
    assert_eq!(log[2]["act"], "intent_answered");
}
