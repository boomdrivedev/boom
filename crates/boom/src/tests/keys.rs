//! A person's keys: an owner adds a key to a person and removes one,
//! each by a signed act of rule set 8, and a person's act counts by a key
//! that they held at its place
//! (an-owner-adds-or-removes-a-persons-key-by-a-signed-act,
//! a-persons-act-counts-only-by-a-key-they-held-at-its-place).

use std::path::Path;

use super::support;

use support::Place;

/// An owner's add of `key` to `person`, or its removal, by `actor` under
/// rule set `rules`, naming no read: [`Place::append_by_hand`] gives it
/// the read that boom would.
fn key_act(actor: &str, added: bool, person: &str, key: &str, rules: u32) -> boom::entry::Entry {
    let person = person.to_owned();
    let key = key.to_owned();
    boom::entry::Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor: boom::entry::Actor::Person(actor.to_owned()),
        act: if added {
            boom::entry::Act::KeyAdded { person, key }
        } else {
            boom::entry::Act::KeyRemoved { person, key }
        },
    }
}

/// The public key of the key at `key`, as an OpenSSH line with no comment.
fn line(place: &Place, key: &str) -> String {
    boom::sign::key_line(&place.keys.public_key(Path::new(key)))
}

/// The keys that `person` holds now, each as an OpenSSH line, read from
/// the store's tables.
fn held(place: &Place, person: &str) -> Vec<String> {
    let state = place
        .opened()
        .state_for(&boom::store::Scope::default())
        .unwrap();
    state.persons[person]
        .held()
        .map(|held| boom::sign::key_line(&held.key))
        .collect()
}

/// A store of ada, an owner, bo and cy, each registered with a security
/// key, where ada added bo's passkey's key to bo, entry 4, and removed bo's
/// security key, entry 5: ada's key, bo's security key, bo's passkey and
/// cy's key.
struct Keys {
    ada: String,
    bo: String,
    bo_passkey: String,
    cy: String,
}

fn bo_with_a_passkey(place: &Place) -> Keys {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let cy = place.registered(&ada, "cy", 3);
    let bo_passkey = place.passkey("bo-passkey", 4);
    let rules = boom::judge::RULES;
    let ada_key = Some(Path::new(&ada));
    place.append_by_hand(
        &key_act("ada", true, "bo", &line(place, &bo_passkey), rules),
        ada_key,
    );
    place.append_by_hand(
        &key_act("ada", false, "bo", &line(place, &bo), rules),
        ada_key,
    );
    let log = place.log();
    assert_eq!(log.len(), 5);
    assert!(log.iter().all(|entry| entry["counted"] == true), "{log:?}");
    Keys {
        ada,
        bo,
        bo_passkey,
        cy,
    }
}

/// One case for each refusal of an add or a removal of a key, in the order
/// that the judge holds them, each committed as another program would and
/// each reason that `boom log --json` gives compared whole
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_a_keys_act() {
    let place = Place::new();
    let keys = bo_with_a_passkey(&place);
    let new = place.key("dan", 9);
    let plain = support::path_arg(&place.keys.plain_key("plain", 10));
    let (new, plain) = (line(&place, &new), line(&place, &plain));
    let (bo, bo_passkey, cy) = (
        line(&place, &keys.bo),
        line(&place, &keys.bo_passkey),
        line(&place, &keys.cy),
    );
    let rules = boom::judge::RULES;
    let cases: Vec<(&str, &str, bool, &str, &str, u32, String)> = vec![
        (
            "a key of a type that boom does not register",
            "ada",
            true,
            "bo",
            &plain,
            rules,
            "a key of type ssh-ed25519 signs without showing its person present; boom registers sk-ssh-ed25519@openssh.com and sk-ecdsa-sha2-nistp256@openssh.com".to_owned(),
        ),
        (
            "an add of rule set 7",
            "ada",
            true,
            "bo",
            &new,
            7,
            "adding a key comes with rule set 8: this one is of rule set 7".to_owned(),
        ),
        (
            "a removal of rule set 7",
            "ada",
            false,
            "bo",
            &bo_passkey,
            7,
            "removing a key comes with rule set 8: this one is of rule set 7".to_owned(),
        ),
        (
            "an add by someone not an owner",
            "cy",
            true,
            "cy",
            &new,
            rules,
            "only an owner adds a key to a person".to_owned(),
        ),
        (
            "a removal by someone not an owner",
            "cy",
            false,
            "bo",
            &bo_passkey,
            rules,
            "only an owner removes a person's key".to_owned(),
        ),
        (
            "an add to a person that the store does not register",
            "ada",
            true,
            "dan",
            &new,
            rules,
            "no person dan is registered".to_owned(),
        ),
        (
            "a removal from a person that the store does not register",
            "ada",
            false,
            "dan",
            &new,
            rules,
            "no person dan is registered".to_owned(),
        ),
        (
            "a key that the person holds",
            "ada",
            true,
            "bo",
            &bo_passkey,
            rules,
            "repeats entry 4".to_owned(),
        ),
        (
            "a key that another person holds",
            "ada",
            true,
            "bo",
            &cy,
            rules,
            "that key is registered to cy".to_owned(),
        ),
        (
            "a key that an entry removed",
            "ada",
            true,
            "cy",
            &bo,
            rules,
            "that key was removed from bo by entry 5, and boom never registers a removed key again"
                .to_owned(),
        ),
        (
            "a key removed from the person already",
            "ada",
            false,
            "bo",
            &bo,
            rules,
            "repeats entry 5".to_owned(),
        ),
        (
            "a key that the person never held",
            "ada",
            false,
            "bo",
            &cy,
            rules,
            "bo holds no such key".to_owned(),
        ),
        (
            "the person's last key",
            "ada",
            false,
            "cy",
            &cy,
            rules,
            "cy holds no other key, and a person holds one key at least".to_owned(),
        ),
    ];
    let mut failures = Vec::new();
    for (what, actor, added, person, key, rules, says) in cases {
        let signer = if actor == "ada" { &keys.ada } else { &keys.cy };
        place.append_by_hand(
            &key_act(actor, added, person, key, rules),
            Some(Path::new(signer)),
        );
        let logged = place.log().pop().unwrap();
        let reason = logged["reason"].as_str().unwrap_or_default();
        if logged["counted"] != false || reason != says {
            failures.push(format!(
                "{what}: counted {} for {reason:?}, not refused for {says:?}",
                logged["counted"]
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(held(&place, "bo"), [bo_passkey]);
    assert_eq!(held(&place, "cy"), [cy]);
}

/// Another program's `key_added` of rule set 7, signed by ada, an owner,
/// that adds bo's passkey's key to bo, counts for nothing.
#[test]
fn a_key_added_under_rule_set_7() {
    let place = Place::new();
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let passkey = place.passkey("bo-passkey", 4);
    place.append_by_hand(
        &key_act("ada", true, "bo", &line(&place, &passkey), 7),
        Some(Path::new(&ada)),
    );
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "key_added");
    assert_eq!(logged["rules"], 7);
    assert_eq!(logged["counted"], false);
    assert_eq!(
        logged["reason"],
        "adding a key comes with rule set 8: this one is of rule set 7"
    );
    assert_eq!(held(&place, "bo"), [line(&place, &bo)]);
}

/// Another program commits ada's add of bo's passkey's key, her removal of
/// bo's security key, and then bo's accept signed by the removed security
/// key with bo present: the accept counts for nothing, and the version
/// stays proposed.
#[test]
fn a_removed_keys_act_committed_by_another_program() {
    let place = Place::new();
    let keys = bo_with_a_passkey(&place);
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.append_by_hand(
        &support::accept_entry("bo", "money-has-currency", &version),
        Some(Path::new(&keys.bo)),
    );
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "accepted");
    assert_eq!(logged["counted"], false);
    assert_eq!(
        logged["reason"],
        "it is signed by a key removed from bo by entry 5"
    );
    assert_eq!(place.status("money-has-currency", &version), "proposed");
}

// An owner adds a key to a person

/// A store of ada, an owner, and bo, registered with bo's security key,
/// with bo's passkey made: ada's key, bo's security key and bo's passkey.
fn bo_registered(place: &Place) -> (String, String, String) {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let passkey = place.passkey("bo-passkey", 4);
    (ada, bo, passkey)
}

/// The public key file of the key at `key`, as an argument.
fn public(key: &str) -> String {
    format!("{key}.pub")
}

#[test]
fn a_passkeys_key_added() {
    let place = Place::new();
    let (ada, bo, passkey) = bo_registered(&place);
    place.json(&["key", "add", "bo", &public(&passkey), "--key", &ada]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "key_added");
    assert_eq!(logged["counted"], true);
    assert_eq!(logged["actor"], serde_json::json!({ "person": "ada" }));
    let signed: serde_json::Value =
        serde_json::from_str(logged["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["person"], "bo");
    assert_eq!(signed["key"], line(&place, &passkey));
    assert_eq!(
        held(&place, "bo"),
        [line(&place, &bo), line(&place, &passkey)]
    );
}

#[test]
fn a_key_added_by_someone_not_an_owner() {
    let place = Place::new();
    let (_, bo, passkey) = bo_registered(&place);
    place.refused(
        &["key", "add", "bo", &public(&passkey), "--key", &bo],
        "only an owner adds a key to a person",
    );
}

#[test]
fn a_key_added_to_a_person_that_the_store_does_not_register() {
    let place = Place::new();
    let (ada, _, _) = bo_registered(&place);
    let cy = place.key("cy", 3);
    place.refused(
        &["key", "add", "cy", &public(&cy), "--key", &ada],
        "no person cy is registered",
    );
}

#[test]
fn a_key_added_that_another_person_holds() {
    let place = Place::new();
    let (ada, bo, _) = bo_registered(&place);
    place.registered(&ada, "cy", 3);
    place.refused(
        &["key", "add", "cy", &public(&bo), "--key", &ada],
        "that key is registered to bo",
    );
}

#[test]
fn a_key_added_again() {
    let place = Place::new();
    let (ada, _, passkey) = bo_registered(&place);
    let first = place.json(&["key", "add", "bo", &public(&passkey), "--key", &ada]);
    let again = place.json(&["key", "add", "bo", &public(&passkey), "--key", &ada]);
    assert_eq!(again, first);
    assert_eq!(
        place
            .acts()
            .iter()
            .filter(|act| *act == "key_added")
            .count(),
        1
    );
}

// An owner removes a person's key

/// [`bo_registered`], with bo's passkey's key added to bo by ada.
fn bo_with_two_keys(place: &Place) -> (String, String, String) {
    let (ada, bo, passkey) = bo_registered(place);
    place.json(&["key", "add", "bo", &public(&passkey), "--key", &ada]);
    (ada, bo, passkey)
}

#[test]
fn a_security_key_removed_by_its_fingerprint() {
    let place = Place::new();
    let (ada, bo, passkey) = bo_with_two_keys(&place);
    let fingerprint = boom::sign::fingerprint(&place.keys.public_key(Path::new(&bo)));
    place.json(&["key", "remove", "bo", &fingerprint, "--key", &ada]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "key_removed");
    assert_eq!(logged["counted"], true);
    assert_eq!(logged["actor"], serde_json::json!({ "person": "ada" }));
    let signed: serde_json::Value =
        serde_json::from_str(logged["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["person"], "bo");
    assert_eq!(signed["key"], line(&place, &bo));
    assert_eq!(held(&place, "bo"), [line(&place, &passkey)]);
}

#[test]
fn a_key_removed_by_its_public_key_file() {
    let place = Place::new();
    let (ada, bo, passkey) = bo_with_two_keys(&place);
    place.json(&["key", "remove", "bo", &public(&passkey), "--key", &ada]);
    let signed: serde_json::Value =
        serde_json::from_str(place.log().pop().unwrap()["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["act"], "key_removed");
    assert_eq!(signed["key"], line(&place, &passkey));
    assert_eq!(held(&place, "bo"), [line(&place, &bo)]);
}

#[test]
fn the_persons_last_key() {
    let place = Place::new();
    let (ada, bo, _) = bo_registered(&place);
    place.refused(
        &["key", "remove", "bo", &public(&bo), "--key", &ada],
        "bo holds no other key, and a person holds one key at least",
    );
}

#[test]
fn a_key_that_the_person_never_held() {
    let place = Place::new();
    let (ada, _, _) = bo_with_two_keys(&place);
    let cy = place.key("cy", 3);
    place.refused(
        &["key", "remove", "bo", &public(&cy), "--key", &ada],
        "bo holds no such key",
    );
}

#[test]
fn a_key_removed_again() {
    let place = Place::new();
    let (ada, bo, _) = bo_with_two_keys(&place);
    let first = place.json(&["key", "remove", "bo", &public(&bo), "--key", &ada]);
    let again = place.json(&["key", "remove", "bo", &public(&bo), "--key", &ada]);
    assert_eq!(again, first);
    assert_eq!(
        place
            .acts()
            .iter()
            .filter(|act| *act == "key_removed")
            .count(),
        1
    );
}

#[test]
fn a_key_removed_by_someone_not_an_owner() {
    let place = Place::new();
    let (_, bo, passkey) = bo_with_two_keys(&place);
    place.refused(
        &["key", "remove", "bo", &public(&bo), "--key", &passkey],
        "only an owner removes a person's key",
    );
}

/// With Boom's settings naming ada's key, `boom key add` with no `--key`
/// signs with it, one time.
#[test]
fn a_key_added_with_no_key() {
    let place = Place::new();
    let (ada, _, passkey) = bo_registered(&place);
    place.settings_key(&ada);
    let before = place.keys.signatures();
    place.json(&["key", "add", "bo", &public(&passkey)]);
    assert_eq!(place.keys.signatures(), before + 1);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "key_added");
    assert_eq!(logged["actor"], serde_json::json!({ "person": "ada" }));
    assert_eq!(logged["counted"], true);
}

/// `boom key add` refuses a plain key, naming its type and the types that
/// boom registers.
#[test]
fn a_plain_key_file_added() {
    let place = Place::new();
    let (ada, _, _) = bo_registered(&place);
    let plain = support::path_arg(&place.keys.plain_key("plain", 10));
    let refused = place.refused(
        &["key", "add", "bo", &public(&plain), "--key", &ada],
        "a key of type ssh-ed25519",
    );
    assert!(
        refused.stderr.contains(
            "boom registers sk-ssh-ed25519@openssh.com and sk-ecdsa-sha2-nistp256@openssh.com"
        ),
        "{refused:?}"
    );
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

/// An add and a removal commit the events `v2.KeyAdded` and
/// `v2.KeyRemoved`, of version 2 of boom's store, whose entries count.
#[test]
fn a_keys_events() {
    let place = Place::new();
    let (ada, bo, passkey) = bo_registered(&place);
    let before = event_names(&place).len();
    place.json(&["key", "add", "bo", &public(&passkey), "--key", &ada]);
    place.json(&["key", "remove", "bo", &public(&bo), "--key", &ada]);
    assert_eq!(
        event_names(&place)[before..],
        ["v2.KeyAdded", "v2.KeyRemoved"]
    );
    let log = place.log();
    for (entry, act) in log[before..].iter().zip(["key_added", "key_removed"]) {
        assert_eq!(entry["act"], act);
        assert_eq!(entry["counted"], true, "{entry}");
    }
}

/// On a store as every build of boom opens it, a key's add and its removal
/// each append one event, `v2.KeyAdded` and `v2.KeyRemoved`, whose entry
/// counts (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[test]
fn a_keys_events_where_the_store_offers_each_event() {
    let place = Place::new();
    let (ada, bo, passkey) = bo_registered(&place);
    assert_eq!(place.location().speaks.0.names, boom::events::NAMES);
    for (args, event) in [
        (
            ["key", "add", "bo", &public(&passkey), "--key", &ada],
            "v2.KeyAdded",
        ),
        (
            ["key", "remove", "bo", &public(&bo), "--key", &ada],
            "v2.KeyRemoved",
        ),
    ] {
        let before = place.event_names();
        place.json(&args);
        let after = place.event_names();
        assert_eq!(after.len(), before.len() + 1, "{args:?}");
        assert_eq!(after.last().map(String::as_str), Some(event));
        let entry = place.log().pop().unwrap();
        assert_eq!(entry["counted"], true, "{entry}");
    }
    assert_eq!(held(&place, "bo"), [line(&place, &passkey)]);
}

/// A key's add and its removal, where the store offers the events of
/// version 1 alone, are each refused, naming their event, and append
/// nothing.
#[test]
fn a_keys_events_where_the_store_offers_version_1_alone() {
    let mut place = Place::new();
    let (ada, bo, passkey) = bo_registered(&place);
    place.json(&["key", "add", "bo", &public(&passkey), "--key", &ada]);
    let another = place.passkey("bo-passkey-2", 5);
    place.env.store_speaks = super::support::SPEAKS_1;
    for (args, event) in [
        (
            ["key", "add", "bo", &public(&another), "--key", &ada],
            "v2.KeyAdded",
        ),
        (
            ["key", "remove", "bo", &public(&bo), "--key", &ada],
            "v2.KeyRemoved",
        ),
    ] {
        let before = place.log();
        let outcome = place.run(&args);
        assert_ne!(outcome.code, 0, "{args:?}: {outcome:?}");
        assert!(outcome.stderr.contains(event), "{args:?}: {outcome:?}");
        assert_eq!(place.log(), before, "{args:?}");
    }
    assert_eq!(
        held(&place, "bo"),
        [line(&place, &bo), line(&place, &passkey)]
    );
}

/// Ada's removal of bo's security key with a field `reason`, signed whole by
/// her key, as the sync brings it: it counts, `boom key show` gives bo's
/// passkey's key alone as held, and the signed part fails
/// `key_removed_entry` by `additionalProperties`.
#[test]
fn a_keys_removal_with_a_field_that_it_does_not_hold() {
    let place = Place::new();
    let (ada, bo, passkey) = bo_with_two_keys(&place);
    let removal = boom::entry::Entry {
        read: Some(place.opened().reading("ada").unwrap()),
        ..key_act("ada", false, "bo", &line(&place, &bo), boom::judge::RULES)
    }
    .signed_part();
    let signed = removal.replace(r#""person":"bo""#, r#""reason":"lost","person":"bo""#);
    assert_ne!(signed, removal);
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", signed.as_bytes());
    place.synced_by_hand(&[boom::entry::Event::of(&signed, Some(&signature), &[])]);
    assert_eq!(
        event_names(&place).last().map(String::as_str),
        Some("v2.KeyRemoved")
    );
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    let shown = place.json(&["key", "show", "bo"]);
    let standing: Vec<&str> = shown["persons"][0]["keys"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|key| key["removed_in"].is_null())
        .map(|key| key["key"].as_str().unwrap())
        .collect();
    assert_eq!(standing, [line(&place, &passkey)]);
    assert_eq!(
        boom::entry::held_to_definition("v2.KeyRemoved", &signed),
        Err(
            "its signed part does not hold to key_removed_entry: its root fails `additionalProperties`"
                .to_owned()
        )
    );
}

/// The signed part of ada's add names ada, bo and the passkey's key with no
/// comment, and its signature verifies by ada's key.
#[test]
fn a_keys_add_read_back() {
    let place = Place::new();
    let (ada, _, passkey) = bo_registered(&place);
    place.json(&["key", "add", "bo", &public(&passkey), "--key", &ada]);
    let logged = place.log().pop().unwrap();
    let signed = logged["signed"].as_str().unwrap();
    assert!(signed.contains(r#""actor":{"person":"ada"}"#), "{signed}");
    assert!(signed.contains(r#""person":"bo""#), "{signed}");
    let key = line(&place, &passkey);
    assert_eq!(key.split(' ').count(), 2, "{key}");
    assert!(signed.contains(&format!(r#""key":"{key}""#)), "{signed}");
    let ada_key = place.keys.public_key(Path::new(&ada));
    boom::sign::verify(
        &ada_key,
        signed.as_bytes(),
        logged["signature"].as_str().unwrap(),
    )
    .unwrap();
}

// boom key show gives the persons' keys

/// `boom key show bo --json` of a store where ada registered bo with bo's
/// security key and added bo's passkey's key gives both, each held.
#[test]
fn a_person_with_two_keys() {
    let place = Place::new();
    let (_, bo, passkey) = bo_with_two_keys(&place);
    let answer = place.json(&["key", "show", "bo"]);
    assert_eq!(answer["format"], "boom-keys/1");
    let persons = answer["persons"].as_array().unwrap();
    assert_eq!(persons.len(), 1, "{answer}");
    assert_eq!(persons[0]["person"], "bo");
    let keys: Vec<(&str, &serde_json::Value)> = persons[0]["keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| (key["key"].as_str().unwrap(), &key["removed_in"]))
        .collect();
    let (bo, passkey) = (line(&place, &bo), line(&place, &passkey));
    assert_eq!(
        keys,
        [
            (bo.as_str(), &serde_json::Value::Null),
            (passkey.as_str(), &serde_json::Value::Null)
        ]
    );
}

/// [`bo_with_two_keys`], with bo's security key removed by ada.
fn bo_with_a_removed_key(place: &Place) -> (String, String, String) {
    let (ada, bo, passkey) = bo_with_two_keys(place);
    place.json(&["key", "remove", "bo", &public(&bo), "--key", &ada]);
    (ada, bo, passkey)
}

#[test]
fn the_keys_of_a_person() {
    let place = Place::new();
    let (_, bo, passkey) = bo_with_a_removed_key(&place);
    let before = place.log();
    let answer = place.json(&["key", "show", "bo"]);
    assert_eq!(place.log(), before);
    let bo_key = place.keys.public_key(Path::new(&bo));
    let passkey_key = place.keys.public_key(Path::new(&passkey));
    assert_eq!(
        answer,
        serde_json::json!({
            "format": "boom-keys/1",
            "persons": [{
                "person": "bo",
                "owner": false,
                "keys": [
                    {
                        "key": boom::sign::key_line(&bo_key),
                        "type": "sk-ssh-ed25519@openssh.com",
                        "fingerprint": boom::sign::fingerprint(&bo_key),
                        "added_in": 2,
                        "removed_in": 4,
                    },
                    {
                        "key": boom::sign::key_line(&passkey_key),
                        "type": "sk-ecdsa-sha2-nistp256@openssh.com",
                        "fingerprint": boom::sign::fingerprint(&passkey_key),
                        "added_in": 3,
                        "removed_in": null,
                    },
                ],
            }],
        })
    );
    let said = place.run(&["key", "show"]);
    assert_eq!(said.code, 0, "{said:?}");
    assert_eq!(
        said.stdout,
        format!(
            "ada, an owner\n  sk-ssh-ed25519@openssh.com {}, registered by entry 1\nbo\n  sk-ssh-ed25519@openssh.com {}, registered by entry 2, removed by entry 4\n  sk-ecdsa-sha2-nistp256@openssh.com {}, added by entry 3\n",
            boom::sign::fingerprint(&place.keys.public_key(Path::new(&place.key_of("ada")))),
            boom::sign::fingerprint(&bo_key),
            boom::sign::fingerprint(&passkey_key),
        )
    );
}

#[test]
fn the_keys_of_a_person_that_the_store_does_not_register() {
    let place = Place::new();
    bo_registered(&place);
    place.refused(&["key", "show", "cy"], "no person cy is registered");
}

/// The rows of the table `table` of the store's tables of this shape.
fn rows(place: &Place, table: &str) -> Vec<serde_json::Value> {
    boom::ledger::rows_of(&place.sqlite(), table).unwrap()
}

#[test]
fn a_key_added_and_a_key_removed_in_the_tables() {
    let place = Place::new();
    let (_, bo, passkey) = bo_with_a_removed_key(&place);
    let persons = rows(&place, "persons");
    assert!(
        persons.contains(&serde_json::json!(["bo", 0, 2])),
        "{persons:?}"
    );
    let keys: Vec<serde_json::Value> = rows(&place, "keys")
        .into_iter()
        .filter(|row| row[1] == "bo")
        .collect();
    let mut expected = vec![
        serde_json::json!([line(&place, &bo), "bo", 2, 4]),
        serde_json::json!([line(&place, &passkey), "bo", 3, null]),
    ];
    expected.sort_by_key(|row| row[0].as_str().unwrap().to_owned());
    assert_eq!(keys, expected);
}

/// Tables that a boom made whose `persons` held each person's key are
/// built again from the whole log, and `keys` holds the key of each
/// registration.
#[test]
fn tables_of_the_older_shape() {
    let place = Place::new();
    let (ada, bo, _) = bo_registered(&place);
    place
        .sqlite()
        .execute_batch("DROP TABLE keys; ALTER TABLE persons ADD COLUMN key TEXT;")
        .unwrap();
    place.older_form();
    let answer = place.json(&["key", "show"]);
    let keys: Vec<(&str, &str)> = answer["persons"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|person| {
            person["keys"].as_array().unwrap().iter().map(move |key| {
                (
                    person["person"].as_str().unwrap(),
                    key["key"].as_str().unwrap(),
                )
            })
        })
        .collect();
    let (ada, bo) = (line(&place, &ada), line(&place, &bo));
    assert_eq!(keys, [("ada", ada.as_str()), ("bo", bo.as_str())]);
}

/// One case for each refusal of the input of `boom key add`, `boom key
/// remove` and `boom key show`, each answer compared whole
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_boom_keys_input() {
    let place = Place::new();
    let (ada, _, _) = bo_with_two_keys(&place);
    let not_a_key = place.file("not-a-key.pub", "not a key\n");
    let plain = public(&support::path_arg(&place.keys.plain_key("plain", 10)));
    let unknown = "SHA256:47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU";
    let cases: Vec<(&str, Vec<&str>, String)> = vec![
        (
            "a file that is not a public key",
            vec!["add", "bo", &not_a_key, "--key", &ada],
            format!("boom: refused: the public key {not_a_key} cannot be read: it is not an OpenSSH public key: Base64 encoding error: invalid Base64 encoding\n"),
        ),
        (
            "a fingerprint that none of the person's keys has",
            vec!["remove", "bo", unknown, "--key", &ada],
            format!("boom: refused: bo holds no key {unknown}\n"),
        ),
        (
            "a person that the store does not register",
            vec!["show", "cy"],
            "boom: refused: no person cy is registered\n".to_owned(),
        ),
        (
            "a key whose type boom does not register",
            vec!["add", "bo", &plain, "--key", &ada],
            "boom: refused: a key of type ssh-ed25519 signs without showing its person present; boom registers sk-ssh-ed25519@openssh.com and sk-ecdsa-sha2-nistp256@openssh.com\n".to_owned(),
        ),
    ];
    let before = place.log();
    let mut failures = Vec::new();
    for (what, args, says) in cases {
        let mut args = args;
        args.insert(0, "key");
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

// A person's act counts by a key held at its place

#[test]
fn signed_at_the_machine_and_with_a_passkey() {
    let place = Place::new();
    let (_, bo, passkey) = bo_with_two_keys(&place);
    let first = place.proposed("money-has-currency", "Every amount names its currency.");
    let second = place.proposed("amounts-in-cents", "Every amount is kept in cents.");
    place.accepted("money-has-currency", &first, &bo);
    place.accepted("amounts-in-cents", &second, &passkey);
    let log = place.log();
    for entry in &log[log.len() - 2..] {
        assert_eq!(entry["act"], "accepted");
        assert_eq!(entry["actor"], serde_json::json!({ "person": "bo" }));
        assert_eq!(entry["counted"], true, "{entry}");
    }
    assert_eq!(place.status("money-has-currency", &first), "accepted");
    assert_eq!(place.status("amounts-in-cents", &second), "accepted");
    assert_eq!(place.run(&["verify"]).code, 0);
}

#[test]
fn signed_by_a_removed_key() {
    let place = Place::new();
    let (_, bo, _) = bo_with_a_removed_key(&place);
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let target = format!("money-has-currency@{version}");
    place.refused(
        &["accept", &target, "--key", &bo],
        &format!("the key {bo} was removed from bo by entry 4"),
    );
}

#[test]
fn an_act_before_the_removal() {
    let place = Place::new();
    let (ada, bo, _) = bo_with_two_keys(&place);
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &bo);
    let accept = place.log().len() - 1;
    place.json(&["key", "remove", "bo", &public(&bo), "--key", &ada]);
    assert_eq!(place.status("money-has-currency", &version), "accepted");
    assert_eq!(place.log()[accept]["counted"], true);
    assert_eq!(place.run(&["verify"]).code, 0);
}

// A removed key is never registered again

#[test]
fn a_removed_key_added_again() {
    let place = Place::new();
    let (ada, bo, _) = bo_with_a_removed_key(&place);
    place.refused(
        &["key", "add", "bo", &public(&bo), "--key", &ada],
        "that key was removed from bo by entry 4",
    );
}

#[test]
fn a_removed_key_registered_to_another_person() {
    let place = Place::new();
    let (ada, bo, _) = bo_with_a_removed_key(&place);
    place.refused(
        &["register", "cy", &public(&bo), "--key", &ada],
        "that key was removed from bo by entry 4",
    );
}

/// A registration of bo, registered already, with a key that bo does not
/// hold says that `boom key add` adds a key.
#[test]
fn a_person_registered_again_with_another_key() {
    let place = Place::new();
    let (ada, _, passkey) = bo_registered(&place);
    place.refused(
        &["register", "bo", &public(&passkey), "--key", &ada],
        "bo is registered already, by entry 2; boom key add adds a key to them",
    );
}

/// `boom init` run again with a key that an owner added to ada, the first
/// owner, answers as the first did.
#[test]
fn made_again_with_a_key_added_to_the_first_owner() {
    let place = Place::new();
    let ada = place.made();
    let first = place.json(&["init", "--person", "ada", "--key", &ada]);
    let second = place.key("ada-second", 5);
    place.json(&["key", "add", "ada", &public(&second), "--key", &ada]);
    let before = place.log();
    let again = place.json(&["init", "--person", "ada", "--key", &second]);
    assert_eq!(again, first);
    assert_eq!(place.log(), before);
}
