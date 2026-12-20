//! The drive's private list: an owner adds a name and removes one, each
//! by a signed act of rule set 9, no answer of boom gives a name of it,
//! and boom refuses a version that holds one
//! (boom-refuses-a-version-that-names-a-private-name,
//! public-design-names-no-client).

use std::path::Path;

use super::support;

use serde_json::json;
use support::Place;

/// An owner's add of `name` to the drive's private list, or its removal,
/// by `actor` under rule set `rules`, naming no read:
/// [`Place::append_by_hand`] gives it the read that boom would.
fn private_name_act(actor: &str, added: bool, name: &str, rules: u32) -> boom::entry::Entry {
    let name = name.to_owned();
    boom::entry::Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor: boom::entry::Actor::Person(actor.to_owned()),
        act: if added {
            boom::entry::Act::PrivateNameAdded { name }
        } else {
            boom::entry::Act::PrivateNameRemoved { name }
        },
    }
}

/// The names that the drive's private list holds, read from the store's
/// tables.
fn listed(place: &Place) -> Vec<String> {
    let state = place
        .opened()
        .state_for(&boom::store::Scope::default())
        .unwrap();
    state
        .private_list()
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The rows of the table `table` of the store's tables of this shape.
fn rows(place: &Place, table: &str) -> Vec<serde_json::Value> {
    boom::ledger::rows_of(&place.sqlite(), table).unwrap()
}

// The drive's private list is a table

/// ada, an owner, adds `Example Client` and `Pat Example`, entries 2 and
/// 3, and removes `Pat Example`, entry 4, each committed as another
/// program would: `private_names` holds a row for each, and a full replay
/// of the log gives the same list.
#[test]
fn a_table_of_the_list() {
    let place = Place::new();
    let ada = place.made();
    let ada_key = Some(Path::new(&ada));
    let rules = boom::judge::RULES;
    place.append_by_hand(
        &private_name_act("ada", true, "Example Client", rules),
        ada_key,
    );
    place.append_by_hand(
        &private_name_act("ada", true, "Pat Example", rules),
        ada_key,
    );
    place.append_by_hand(
        &private_name_act("ada", false, "Pat Example", rules),
        ada_key,
    );
    let log = place.log();
    assert!(log.iter().all(|entry| entry["counted"] == true), "{log:?}");
    assert_eq!(
        rows(&place, "private_names"),
        [
            json!(["example client", 2, null]),
            json!(["pat example", 3, 4])
        ]
    );
    assert_eq!(listed(&place), ["example client"]);
    let verified = place.json(&["verify"]);
    assert_eq!(verified["rebuilt"], json!([]), "{verified}");
    assert_eq!(verified["tree"], "holds");
}

/// Tables that a boom made whose tables had no `private_names` are built
/// again from the whole log once ada's add of `Example Client` reaches
/// the store from another machine.
#[test]
fn a_table_of_the_list_built_again() {
    let place = Place::new();
    let ada = place.made();
    let mut entry = private_name_act("ada", true, "Example Client", boom::judge::RULES);
    entry.read = Some(place.opened().reading("ada").unwrap());
    let signed = entry.signed_part();
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", signed.as_bytes());
    place
        .sqlite()
        .execute_batch("DROP TABLE private_names;")
        .unwrap();
    place.older_form();
    place.synced_by_hand(&[boom::entry::Event::of(&signed, Some(&signature), &[])]);
    assert_eq!(
        rows(&place, "private_names"),
        [json!(["example client", 2, null])]
    );
    assert_eq!(listed(&place), ["example client"]);
}

/// The name and the arguments of each of the store's events, in order, as
/// the event log holds them.
fn events(place: &Place) -> Vec<(String, serde_json::Value)> {
    let conn = place.eventlog();
    let mut statement = conn
        .prepare("SELECT name, argsJson FROM eventlog ORDER BY seqNumGlobal")
        .unwrap();
    statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap()
        .map(|row| {
            let (name, args) = row.unwrap();
            (name, serde_json::from_str(&args).unwrap())
        })
        .collect()
}

/// The signed part of the store's last event, as the event log holds it,
/// and its signature.
fn last_signed(place: &Place) -> (String, String, String) {
    let (name, args) = events(place).pop().unwrap();
    (
        name,
        args["signed"].as_str().unwrap().to_owned(),
        args["signature"].as_str().unwrap_or_default().to_owned(),
    )
}

/// Whether `text` holds `name` in any case.
fn holds(text: &str, name: &str) -> bool {
    text.to_lowercase().contains(&name.to_lowercase())
}

/// A store of ada, an owner, and bo, who is not: ada's key and bo's.
fn ada_and_bo(place: &Place) -> (String, String) {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    (ada, bo)
}

// An owner adds a name to the drive's private list

#[test]
fn an_owner_adds_a_name() {
    let place = Place::new();
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let (event, signed, signature) = last_signed(&place);
    assert_eq!(event, "v2.PrivateNameAdded");
    let ada_key = place.keys.public_key(Path::new(&ada));
    boom::sign::verify(&ada_key, signed.as_bytes(), &signature).unwrap();
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "private_name_added");
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(listed(&place), ["example client"]);
}

#[test]
fn a_name_added_by_a_person_who_is_not_an_owner() {
    let place = Place::new();
    let (_, bo) = ada_and_bo(&place);
    place.refused(
        &["private-names", "add", "Example Client", "--key", &bo],
        "only an owner adds a name to the drive's private list",
    );
    assert!(listed(&place).is_empty());
}

#[test]
fn a_name_added_again() {
    let place = Place::new();
    let ada = place.made();
    let first = place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let again = place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    assert_eq!(again, first);
    assert_eq!(
        place
            .acts()
            .iter()
            .filter(|act| *act == "private_name_added")
            .count(),
        1
    );
}

// An owner removes a name from the drive's private list

/// ada, an owner, adds `Example Client` and `Pat Example`: ada's key.
fn two_names(place: &Place) -> String {
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    place.json(&["private-names", "add", "Pat Example", "--key", &ada]);
    ada
}

#[test]
fn an_owner_removes_a_name() {
    let place = Place::new();
    let ada = two_names(&place);
    place.json(&["private-names", "remove", "Pat Example", "--key", &ada]);
    let (event, signed, signature) = last_signed(&place);
    assert_eq!(event, "v2.PrivateNameRemoved");
    let ada_key = place.keys.public_key(Path::new(&ada));
    boom::sign::verify(&ada_key, signed.as_bytes(), &signature).unwrap();
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "private_name_removed");
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(listed(&place), ["example client"]);
}

#[test]
fn a_name_that_the_list_never_held() {
    let place = Place::new();
    let ada = place.made();
    place.refused(
        &["private-names", "remove", "Pat Example", "--key", &ada],
        "the drive's private list holds no such name",
    );
}

#[test]
fn a_name_removed_again() {
    let place = Place::new();
    let ada = two_names(&place);
    let first = place.json(&["private-names", "remove", "Pat Example", "--key", &ada]);
    let again = place.json(&["private-names", "remove", "Pat Example", "--key", &ada]);
    assert_eq!(again, first);
    assert_eq!(
        place
            .acts()
            .iter()
            .filter(|act| *act == "private_name_removed")
            .count(),
        1
    );
}

#[test]
fn a_removed_name_added_again() {
    let place = Place::new();
    let ada = two_names(&place);
    place.json(&["private-names", "remove", "Pat Example", "--key", &ada]);
    let answer = place.json(&["private-names", "add", "Pat Example", "--key", &ada]);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "private_name_added");
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(answer["entry"], logged["number"]);
    assert_eq!(listed(&place), ["example client", "pat example"]);
    assert_eq!(
        rows(&place, "private_names"),
        [
            json!(["example client", 2, null]),
            json!(["pat example", 5, null])
        ]
    );
}

// Boom compares names in one form

#[test]
fn two_forms_of_one_name() {
    let place = Place::new();
    let ada = place.made();
    let first = place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let before = place.log();
    let again = place.json(&["private-names", "add", "  example   CLIENT ", "--key", &ada]);
    assert_eq!(again, first);
    assert_eq!(place.log(), before);
}

/// One case for each refusal of an add and of a removal of a private
/// name, in the order that the judge holds them, each committed as
/// another program would, and each reason that `boom log --json` gives
/// compared whole; no reason names a name
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_refusal_of_a_private_names_act() {
    let place = Place::new();
    let (ada, bo) = ada_and_bo(&place);
    let rules = boom::judge::RULES;
    place.append_by_hand(
        &private_name_act("ada", true, "Example Client", rules),
        Some(Path::new(&ada)),
    );
    let form = "a private name holds a letter or a digit and no control character, in 200 characters or less";
    let long = format!("Example {}", "x".repeat(193));
    assert_eq!(long.chars().count(), 201);
    let cases: Vec<(&str, &str, bool, &str, u32, &str)> = vec![
        (
            "an add of rule set 8",
            "ada",
            true,
            "Pat Example",
            8,
            "adding a private name comes with rule set 9: this one is of rule set 8",
        ),
        (
            "a removal of rule set 8",
            "ada",
            false,
            "Example Client",
            8,
            "removing a private name comes with rule set 9: this one is of rule set 8",
        ),
        (
            "an add by a person who is not an owner",
            "bo",
            true,
            "Pat Example",
            rules,
            "only an owner adds a name to the drive's private list",
        ),
        (
            "a removal by a person who is not an owner",
            "bo",
            false,
            "Example Client",
            rules,
            "only an owner removes a name from the drive's private list",
        ),
        (
            "an add by an agent",
            "agent",
            true,
            "Pat Example",
            rules,
            "only an owner adds a name to the drive's private list: a person's act needs their signature",
        ),
        (
            "a removal by an agent",
            "agent",
            false,
            "Example Client",
            rules,
            "only an owner removes a name from the drive's private list: a person's act needs their signature",
        ),
        (
            "an add of a name with a line break",
            "ada",
            true,
            "Pat\nExample",
            rules,
            form,
        ),
        (
            "a removal of a name with a line break",
            "ada",
            false,
            "Example\nClient",
            rules,
            form,
        ),
        (
            "an add of a name with no letter or digit",
            "ada",
            true,
            "-- __",
            rules,
            form,
        ),
        (
            "a removal of a name with no letter or digit",
            "ada",
            false,
            "-- __",
            rules,
            form,
        ),
        (
            "an add of a name of 201 characters",
            "ada",
            true,
            &long,
            rules,
            form,
        ),
        (
            "a removal of a name of 201 characters",
            "ada",
            false,
            &long,
            rules,
            form,
        ),
        (
            "a removal of a name that the list never held",
            "ada",
            false,
            "Pat Example",
            rules,
            "the drive's private list holds no such name",
        ),
    ];
    let mut failures = Vec::new();
    for (what, actor, added, name, rules, says) in cases {
        let (entry, key) = match actor {
            "agent" => {
                let mut entry = private_name_act("ada", added, name, rules);
                entry.actor = boom::entry::Actor::Agent {
                    provenance: "session:example".to_owned(),
                };
                (entry, None)
            }
            "bo" => (private_name_act(actor, added, name, rules), Some(&bo)),
            _ => (private_name_act(actor, added, name, rules), Some(&ada)),
        };
        place.append_by_hand(&entry, key.map(|key| Path::new(key.as_str())));
        let logged = place.log().pop().unwrap();
        let reason = logged["reason"].as_str().unwrap_or_default();
        if logged["counted"] != false || reason != says {
            failures.push(format!(
                "{what}: counted {} for {reason:?}, not refused for {says:?}",
                logged["counted"]
            ));
        }
        for name in ["Example", "Client", "Pat"] {
            if holds(reason, name) {
                failures.push(format!("{what}: its reason {reason:?} names {name}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(listed(&place), ["example client"]);
}

// A private name's act comes with rule set 9

#[test]
fn a_name_added_under_rule_set_8() {
    let place = Place::new();
    let ada = place.made();
    place.append_by_hand(
        &private_name_act("ada", true, "Example Client", 8),
        Some(Path::new(&ada)),
    );
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "private_name_added");
    assert_eq!(logged["rules"], 8);
    assert_eq!(logged["counted"], false);
    assert_eq!(
        logged["reason"],
        "adding a private name comes with rule set 9: this one is of rule set 8"
    );
    assert!(listed(&place).is_empty());
}

// A private name's act needs a store that speaks version 2

/// An add where the store speaks version 1 alone is refused naming
/// version 2, and appends nothing; every build of boom opens a store
/// speaking versions 1, 5, 6 and 7, which refuses it the same way
/// (boom-speaks-each-published-version-of-its-store-that-it-holds-whole).
#[test]
fn a_name_added_to_a_store_that_speaks_version_1_alone() {
    let mut place = Place::new();
    let ada = place.made();
    place.env.store_speaks = support::SPEAKS_1;
    let before = place.log();
    let outcome = place.run(&["private-names", "add", "Example Client", "--key", &ada]);
    assert_ne!(outcome.code, 0, "{outcome:?}");
    assert!(outcome.stderr.contains("version 2"), "{outcome:?}");
    assert!(!holds(&outcome.stderr, "Example Client"), "{outcome:?}");
    assert_eq!(place.log(), before);
    assert!(listed(&place).is_empty());
}

// No answer of boom gives a name of the list

#[test]
fn the_answer_of_an_add() {
    let place = Place::new();
    let ada = place.made();
    let outcome = place.run(&[
        "private-names",
        "add",
        "Example Client",
        "--key",
        &ada,
        "--json",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-private-names/1");
    assert_eq!(answer["act"], "added");
    assert_eq!(answer["entry"], 2);
    assert_eq!(answer["held"], 1);
    assert!(!holds(&outcome.stdout, "Example Client"), "{outcome:?}");
    assert!(!holds(&outcome.stderr, "Example Client"), "{outcome:?}");
    let words = place.run(&["private-names", "add", "Example Client", "--key", &ada]);
    assert_eq!(
        words.stdout,
        "the drive's private list holds the name, by entry 2; it holds 1 name\n"
    );
    assert!(!holds(&words.stderr, "Example Client"), "{words:?}");
}

#[test]
fn the_refusal_of_a_removal() {
    let place = Place::new();
    let ada = place.made();
    let outcome = place.refused(
        &["private-names", "remove", "Pat Example", "--key", &ada],
        "the drive's private list holds no such name",
    );
    assert!(!holds(&outcome.stdout, "Pat Example"), "{outcome:?}");
    assert!(!holds(&outcome.stderr, "Pat Example"), "{outcome:?}");
}

// A private name's entry names the name

/// An add and a removal commit the events `v2.PrivateNameAdded` and
/// `v2.PrivateNameRemoved`, of version 2 of boom's store, whose entries
/// count.
#[test]
fn a_private_names_events() {
    let place = Place::new();
    let ada = place.made();
    let before = events(&place).len();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    place.json(&["private-names", "remove", "Example Client", "--key", &ada]);
    let names: Vec<String> = events(&place)[before..]
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    assert_eq!(names, ["v2.PrivateNameAdded", "v2.PrivateNameRemoved"]);
    let log = place.log();
    for (entry, act) in log[before..]
        .iter()
        .zip(["private_name_added", "private_name_removed"])
    {
        assert_eq!(entry["act"], act);
        assert_eq!(entry["counted"], true, "{entry}");
    }
}

/// The signed part of ada's add, as the store's event holds it, names ada
/// and the name as she gave it, and its signature verifies by ada's key.
#[test]
fn a_private_names_add_read_back() {
    let place = Place::new();
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let (_, signed, signature) = last_signed(&place);
    assert!(signed.contains(r#""actor":{"person":"ada"}"#), "{signed}");
    assert!(signed.contains(r#""name":"Example Client""#), "{signed}");
    assert_eq!(
        boom::entry::held_to_definition("v2.PrivateNameAdded", &signed),
        Ok(())
    );
    let ada_key = place.keys.public_key(Path::new(&ada));
    boom::sign::verify(&ada_key, signed.as_bytes(), &signature).unwrap();
}

/// Another program's `v2.PrivateNameRemoved` whose signed part holds a
/// field `reason` counts for nothing, and its signed part fails
/// `private_name_removed_entry` at its root by `additionalProperties`.
#[test]
fn a_private_names_removal_with_a_field_that_it_does_not_hold() {
    let place = Place::new();
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let mut entry = private_name_act("ada", false, "Example Client", boom::judge::RULES);
    entry.read = Some(place.opened().reading("ada").unwrap());
    let signed = entry.signed_part().replace(
        r#""name":"Example Client""#,
        r#""reason":"settled","name":"Example Client""#,
    );
    let signature = place
        .keys
        .sign_with(Path::new(&ada), "boom", signed.as_bytes());
    place.commit_by_hand(&[boom::entry::Event::of(&signed, Some(&signature), &[])]);
    let (event, _, _) = last_signed(&place);
    assert_eq!(event, "v2.PrivateNameRemoved");
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(reason.contains("unknown field `reason`"), "{reason}");
    assert_eq!(
        boom::entry::held_to_definition("v2.PrivateNameRemoved", &signed),
        Err(
            "its signed part does not hold to private_name_removed_entry: its root fails `additionalProperties`"
                .to_owned()
        )
    );
    assert_eq!(listed(&place), ["example client"]);
}

// The commands of the drive's private list

#[test]
fn a_name_added_answered_as_json() {
    let place = Place::new();
    let ada = place.made();
    let outcome = place.run(&[
        "private-names",
        "add",
        "Example Client",
        "--key",
        &ada,
        "--json",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(
        answer,
        json!({
            "format": "boom-private-names/1",
            "store": place.location().display().to_string(),
            "act": "added",
            "entry": 2,
            "held": 1,
        })
    );
}

#[test]
fn a_name_removed_answered_as_json() {
    let place = Place::new();
    let ada = two_names(&place);
    let outcome = place.run(&[
        "private-names",
        "remove",
        "Example Client",
        "--key",
        &ada,
        "--json",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(
        answer,
        json!({
            "format": "boom-private-names/1",
            "store": place.location().display().to_string(),
            "act": "removed",
            "entry": 4,
            "held": 1,
        })
    );
}

// How a name matches

/// A generator of texts from a seed, the same each run.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }

    /// A few words that hold no word of the name.
    fn words(&mut self) -> String {
        const POOL: [&str; 12] = [
            "amount",
            "the",
            "currency",
            "names",
            "a",
            "store",
            "counterexample",
            "clientele",
            "box",
            "never",
            "and",
            "40.00",
        ];
        (0..self.below(5))
            .map(|_| POOL[self.below(POOL.len())])
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// A text of the generated words `seeded` gives, on `lines` lines, with
/// `form` written from the start of line `at`, between words.
fn with_name(seeded: &mut Seeded, lines: usize, at: usize, form: &str) -> String {
    let mut text = String::new();
    for line in 1..=lines {
        let before = seeded.words();
        let after = seeded.words();
        if line == at {
            text.push_str(&format!("{before} {form} {after}\n"));
        } else {
            text.push_str(&format!("{before}\n"));
        }
    }
    text
}

/// The places that the check finds in `text` as a body, while the list
/// holds `Example Client`.
fn found_in_body(text: &str) -> Vec<boom::private_names::Found> {
    let texts = [boom::private_names::Text {
        place: boom::private_names::Place::Body,
        text: text.to_owned(),
    }];
    boom::private_names::find(&["example client"], &texts).unwrap()
}

/// Texts among generated words that hold `Example Client` in another case,
/// with an accent, in the plural, split across two lines, or as a name of
/// code joined by a change of case, a hyphen or an underscore, each at a
/// generated line: the check names the line of the name's first word
/// (a-rule-over-every-input-is-one-property-test).
#[test]
fn every_form_of_a_name() {
    const FORMS: [&str; 11] = [
        "Example Client",
        "EXAMPLE CLIENT",
        "example client",
        "Example CLIENT",
        "Exämple Cliént",
        "Example Clients",
        "Example\nClient",
        "ExampleClient",
        "example-client",
        "example_client",
        "EXAMPLE_CLIENT",
    ];
    let mut seeded = Seeded(0x0b00_9e17);
    let mut failures = Vec::new();
    for _ in 0..400 {
        let form = FORMS[seeded.below(FORMS.len())];
        let lines = 1 + seeded.below(30);
        let at = 1 + seeded.below(lines);
        let text = with_name(&mut seeded, lines, at, form);
        let found = found_in_body(&text);
        let expected = [boom::private_names::Found {
            place: boom::private_names::Place::Body,
            line: at,
        }];
        if found != expected {
            failures.push(format!("{form:?} at line {at} of {text:?}: {found:?}"));
        }
        let lines_only = text.replace(form, "");
        if !found_in_body(&lines_only).is_empty() {
            failures.push(format!("the words alone of {text:?} name a place"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The list holds `Example Client`, and a body's line reads `a
/// counterexample of clientele`: the check names no place, and the
/// proposal counts.
#[test]
fn a_name_inside_a_longer_word() {
    let place = Place::new();
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let text = support::DECISION.replace(
        "This way.\n\n## Consequences",
        "a counterexample of clientele\n\n## Consequences",
    );
    assert!(found_in_body(&text).is_empty());
    let body = place.file("decision.md", &text);
    let answer = place.json(&[
        "propose",
        "decision",
        "one-way",
        "The shop takes one way.",
        "--body",
        &body,
        "--provenance",
        "run-1",
    ]);
    assert_eq!(answer["status"], "proposed", "{answer}");
    assert_eq!(place.log().pop().unwrap()["counted"], true);
}

// Boom reads an SVG image's text two times

/// An SVG figure of eight lines, whose line 7 is `<text>Example</text>`
/// and line 8 `<text>Client</text>`: neither line holds the name, and the
/// figure shows it.
const FIGURE: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\">\n<!-- a flow -->\n<g>\n<rect width=\"10\" height=\"10\"/>\n</g>\n<g>\n<text>Example</text>\n<text>Client</text>\n</g>\n</svg>\n";

/// The list holds `Example Client`, and a narrative's body names
/// `flow.svg`, whose elements split the name across lines 7 and 8: boom
/// refuses the proposal, naming line 7 of the image, and appends nothing.
#[test]
fn a_figures_text() {
    let place = Place::new();
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let folder = place.dir.path().join("narrative");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("flow.svg"), FIGURE).unwrap();
    let body = folder.join("narrative.md");
    std::fs::write(
        &body,
        "# The flow\n\nA request runs as the figure shows.\n\n![The flow](flow.svg)\n",
    )
    .unwrap();
    let outcome = place.refused(
        &[
            "propose",
            "narrative",
            "the-flow",
            "The flow",
            "--body",
            &support::path_arg(&body),
            "--provenance",
            "run-1",
        ],
        "line 7 of the image flow.svg holds a name from the drive's private list",
    );
    assert_eq!(
        outcome.stderr,
        "boom: refused: line 7 of the image flow.svg holds a name from the drive's private list: a public design names no client, machine or private person (public-design-names-no-client)\n"
    );
    assert!(!holds(&outcome.stderr, "Example Client"), "{outcome:?}");
}

// Boom refuses a version that holds a name of the list

/// The words of the refusal of a version whose `places` hold a name of the
/// list, as boom says them on its standard error.
fn refused_words(places: &[&str]) -> String {
    let places: Vec<String> = places
        .iter()
        .map(|place| format!("{place} holds a name from the drive's private list"))
        .collect();
    format!(
        "boom: refused: {}: a public design names no client, machine or private person (public-design-names-no-client)\n",
        places.join("; ")
    )
}

/// [`support::DECISION`] with each line of `lines`, `(number, words)`,
/// written in its place: a decision's body of sixteen lines.
fn decision_with(lines: &[(usize, &str)]) -> String {
    let mut written: Vec<String> = support::DECISION.lines().map(str::to_owned).collect();
    assert_eq!(written.len(), 16);
    for (number, words) in lines {
        written[number - 1] = (*words).to_owned();
    }
    written.join("\n") + "\n"
}

/// A store of ada, an owner, whose list holds `Example Client`: ada's key.
fn listed_client(place: &Place) -> String {
    let ada = place.made();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    ada
}

/// The arguments of an agent's proposal of the decision `one-way` with the
/// statement `statement` and the body in `body`.
fn decision_args<'a>(statement: &'a str, body: &'a str) -> Vec<&'a str> {
    vec![
        "propose",
        "decision",
        "one-way",
        statement,
        "--body",
        body,
        "--provenance",
        "run-1",
    ]
}

#[test]
fn a_body_that_names_a_client() {
    let place = Place::new();
    listed_client(&place);
    let body = place.file(
        "decision.md",
        &decision_with(&[(12, "We built this for Example Client.")]),
    );
    let outcome = place.refused(
        &decision_args("The shop takes one way.", &body),
        "line 12 of the body holds a name from the drive's private list",
    );
    assert_eq!(outcome.stderr, refused_words(&["line 12 of the body"]));
}

#[test]
fn a_persons_proposal() {
    let place = Place::new();
    let ada = listed_client(&place);
    let signed = place.keys.signatures();
    let outcome = place.refused(
        &[
            "propose",
            "invariant",
            "money-has-currency",
            "Every amount that example client pays names its currency.",
            "--key",
            &ada,
        ],
        "the statement holds a name from the drive's private list",
    );
    assert_eq!(outcome.stderr, refused_words(&["the statement"]));
    assert_eq!(place.keys.signatures(), signed, "the key signed");
    assert_eq!(place.keys.told(), "", "the key was asked to sign");
}

/// An accepted decision whose body names `Example Client` on line 4 is the
/// claim to keep of a supersession: once ada lists the name, boom
/// supersede, which copies its body, is refused at line 4 of the body.
#[test]
fn a_supersession_that_copies_the_body() {
    let place = Place::new();
    let ada = place.made();
    let body = place.file(
        "decision.md",
        &decision_with(&[(4, "We built this for Example Client.")]),
    );
    let keep = place.json(&[
        "propose",
        "decision",
        "one-way",
        "The shop takes one way.",
        "--body",
        &body,
        "--system",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("one-way", &keep, &ada);
    let other = place.decision_body();
    let duplicate = place.json(&[
        "propose",
        "decision",
        "a-single-way",
        "The shop takes a single way.",
        "--body",
        &other,
        "--system",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("a-single-way", &duplicate, &ada);
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let outcome = place.refused(
        &[
            "supersede",
            "a-single-way",
            "one-way",
            "--provenance",
            "run-2",
        ],
        "line 4 of the body holds a name from the drive's private list",
    );
    assert_eq!(outcome.stderr, refused_words(&["line 4 of the body"]));
}

// The texts of a version that boom reads

#[test]
fn the_name_of_a_claim() {
    let place = Place::new();
    listed_client(&place);
    let outcome = place.refused(
        &[
            "propose",
            "invariant",
            "example-client-pays-in-cents",
            "Every amount is in cents.",
            "--provenance",
            "run-1",
        ],
        "the claim's name holds a name from the drive's private list",
    );
    assert_eq!(outcome.stderr, refused_words(&["the claim's name"]));
}

/// One case for each text of a version that holds `Example Client` while
/// the list holds it, one for each place of `texts_of`: each is refused
/// naming its place, and appends nothing, its words compared whole
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn each_text_of_a_version() {
    let place = Place::new();
    let ada = place.made();
    let old = place.json(&[
        "propose",
        "invariant",
        "amounts-in-cents",
        "Every amount is in cents.",
        "--system",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("amounts-in-cents", &old, &ada);
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    let body = place.file("body.md", "# Cents\n\nExample Client pays in cents.\n");
    let folder = place.dir.path().join("figure");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("flow.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\">\n<title>The flow of Example Client</title>\n</svg>\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("narrative.md"),
        "# The flow\n\n![The flow](flow.svg)\n",
    )
    .unwrap();
    let narrative = support::path_arg(&folder.join("narrative.md"));
    let note = "0123456789ab=Example Client pays in cents now.".to_owned();
    let cases: Vec<(&str, Vec<&str>, &str)> = vec![
        (
            "the claim's name",
            vec![
                "propose",
                "invariant",
                "example-client-cents",
                "Every amount is in cents.",
                "--provenance",
                "run-1",
            ],
            "the claim's name",
        ),
        (
            "the statement",
            vec![
                "propose",
                "invariant",
                "cents",
                "Example Client pays in cents.",
                "--provenance",
                "run-1",
            ],
            "the statement",
        ),
        (
            "the body",
            vec![
                "propose",
                "invariant",
                "cents",
                "Every amount is in cents.",
                "--body",
                &body,
                "--provenance",
                "run-1",
            ],
            "line 3 of the body",
        ),
        (
            "the text of an SVG image",
            vec![
                "propose",
                "narrative",
                "the-flow",
                "The flow",
                "--body",
                &narrative,
                "--provenance",
                "run-1",
            ],
            "line 2 of the image flow.svg",
        ),
        (
            "the provenance",
            vec![
                "propose",
                "invariant",
                "cents",
                "Every amount is in cents.",
                "--provenance",
                "a run for Example Client",
            ],
            "the provenance",
        ),
        (
            "a term's old words",
            vec![
                "propose",
                "term",
                "payer",
                "The person who pays.",
                "--replaces",
                "example client",
                "--system",
                "--provenance",
                "run-1",
            ],
            "the old words",
        ),
        (
            "a context's paths",
            vec![
                "propose",
                "context",
                "billing",
                "The billing of the shop.",
                "--path",
                "shop:example_client/**",
                "--provenance",
                "run-1",
            ],
            "the paths",
        ),
        (
            "an origin as written",
            vec![
                "propose",
                "invariant",
                "cents",
                "Every amount is in cents.",
                "--origin",
                "git:shop@0123456789abcdef0123456789abcdef01234567:docs/ExampleClient.md",
                "--provenance",
                "run-1",
            ],
            "origin 1",
        ),
        (
            "the words of an answer",
            vec![
                "propose",
                "invariant",
                "cents",
                "Every amount is in cents.",
                "--answers",
                &note,
                "--provenance",
                "run-1",
            ],
            "the answer to note 0123456789ab",
        ),
        (
            "the reason of a supersession",
            vec![
                "supersede",
                "amounts-in-cents",
                "cents",
                "Every amount is in cents.",
                "--reason",
                "Example Client asked for it",
                "--provenance",
                "run-1",
            ],
            "the reason",
        ),
    ];
    let mut failures = Vec::new();
    for (what, args, place_words) in cases {
        let before = place.log();
        let outcome = place.run(&args);
        let says = refused_words(&[place_words]);
        if outcome.code != 2 || outcome.stderr != says {
            failures.push(format!(
                "{what}: exits {} saying {:?}, not 2 saying {says:?}",
                outcome.code, outcome.stderr
            ));
        }
        if place.log() != before {
            failures.push(format!("{what}: appended"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// The refusal names each place and never the name

#[test]
fn several_places() {
    let place = Place::new();
    listed_client(&place);
    let body = place.file(
        "decision.md",
        &decision_with(&[
            (3, "The shop of Example Client needs one way."),
            (9, "3. The way that example clients asked for."),
        ]),
    );
    let outcome = place.refused(
        &decision_args("Example Client takes one way.", &body),
        "the statement holds a name",
    );
    assert_eq!(
        outcome.stderr,
        refused_words(&["the statement", "line 3 of the body", "line 9 of the body"])
    );
    assert!(!holds(&outcome.stderr, "Example Client"), "{outcome:?}");
}

#[test]
fn a_marker_allows_no_name() {
    let place = Place::new();
    listed_client(&place);
    let body = place.file(
        "decision.md",
        &decision_with(&[(2, "boom: allow Example Client")]),
    );
    let outcome = place.refused(
        &decision_args("The shop takes one way.", &body),
        "line 2 of the body holds a name from the drive's private list",
    );
    assert_eq!(outcome.stderr, refused_words(&["line 2 of the body"]));
}

// The list binds only a version written after it

/// An agent proposes a decision whose body names `Example Client` on line
/// 12, then ada lists the name: gives ada's key, bo's key, the body and
/// the version.
fn proposed_before_listed(place: &Place) -> (String, String, String, String) {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let body = place.file(
        "decision.md",
        &decision_with(&[(12, "We built this for Example Client.")]),
    );
    let version = place.json(&decision_args("The shop takes one way.", &body))["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.json(&["private-names", "add", "Example Client", "--key", &ada]);
    (ada, bo, body, version)
}

#[test]
fn a_version_proposed_before_its_name_was_listed() {
    let place = Place::new();
    let (_, bo, _, version) = proposed_before_listed(&place);
    place.accepted("one-way", &version, &bo);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "accepted");
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(place.status("one-way", &version), "accepted");
}

#[test]
fn a_new_version_that_keeps_the_name() {
    let place = Place::new();
    let (_, bo, body, version) = proposed_before_listed(&place);
    place.accepted("one-way", &version, &bo);
    let mut args = decision_args("The shop takes one way, and keeps it.", &body);
    args.extend(["--amends", &version]);
    let outcome = place.refused(
        &args,
        "line 12 of the body holds a name from the drive's private list",
    );
    assert_eq!(outcome.stderr, refused_words(&["line 12 of the body"]));
}

/// The list holds `Example Client`, and an agent imports a folder of two
/// records whose `0003-billing.md` names it on line 5: boom refuses the
/// import whole, naming the record's file and the line as the file
/// numbers it, and appends nothing; a dry run is refused the same.
#[test]
fn an_import_of_a_record_that_names_a_client() {
    let place = Place::new();
    listed_client(&place);
    let dir = place.folder(
        "adr",
        &[
            (
                "0001-one-database.md",
                "# One database\n\nThe shop keeps one database.\n",
            ),
            (
                "0003-billing.md",
                "# Billing is in cents\n\n## Context\n\nWe built billing for Example Client.\n\n## Decision\n\nEvery amount is an integer of cents.\n",
            ),
        ],
    );
    let says = refused_words(&["0003-billing.md: line 5 of the body"]);
    for extra in [vec!["--provenance", "run-1"], vec!["--dry-run"]] {
        let mut args = vec!["import", "adr", dir.as_str(), "--repository", "shop"];
        args.extend(extra);
        let outcome = place.refused(
            &args,
            "0003-billing.md: line 5 of the body holds a name from the drive's private list",
        );
        assert_eq!(outcome.stderr, says, "{args:?}");
        assert!(!holds(&outcome.stdout, "Example Client"), "{outcome:?}");
    }
    assert!(!place.acts().contains(&"proposed".to_owned()));
}

// Boom refuses an intent's version that holds a name of the list

/// On a store that speaks versions 1, 2, 5, 6 and 7, an agent's intent whose
/// subject holds `Example Client` is refused, naming the subject and never
/// the name, and appends nothing.
#[test]
fn an_intent_whose_subject_names_a_client() {
    let place = Place::new();
    listed_client(&place);
    assert_eq!(place.location().speaks.0.versions, [1, 2, 5, 6, 7]);
    let outcome = place.refused(
        &[
            "intent",
            "propose",
            "checkout-in-under-a-minute",
            "Example Client completes checkout in under a minute.",
            "--provenance",
            "run-1",
        ],
        "the subject holds a name from the drive's private list",
    );
    assert_eq!(outcome.stderr, refused_words(&["the subject"]));
    assert!(!holds(&outcome.stderr, "Example Client"), "{outcome:?}");
}

/// On a store that speaks versions 1, 2, 5, 6 and 7, ada's split of a
/// proposed intent into `card-checkout`, whose subject holds `Example
/// Client`, is refused, naming the subject of `card-checkout` and never
/// the name, and no key signs.
#[test]
fn a_split_into_an_intent_whose_subject_names_a_client() {
    let place = Place::new();
    let ada = listed_client(&place);
    assert_eq!(place.location().speaks.0.versions, [1, 2, 5, 6, 7]);
    let proposed = place.json(&[
        "intent",
        "propose",
        "checkout-in-under-a-minute",
        "Users complete checkout in under a minute.",
        "--provenance",
        "run-1",
    ]);
    let version = proposed["version"].as_str().unwrap();
    let signed = place.keys.signatures();
    let outcome = place.refused(
        &[
            "intent",
            "split",
            &format!("checkout-in-under-a-minute@{version}"),
            "--into",
            "card-checkout=Example Client pays by card in under a minute.",
            "--into",
            "wallet-checkout=A wallet payment completes checkout in under a minute.",
            "--key",
            &ada,
        ],
        "the subject of card-checkout holds a name from the drive's private list",
    );
    assert_eq!(
        outcome.stderr,
        refused_words(&["the subject of card-checkout"])
    );
    assert!(!holds(&outcome.stderr, "Example Client"), "{outcome:?}");
    assert_eq!(place.keys.signatures(), signed, "the key signed");
    assert_eq!(place.keys.told(), "", "the key was asked to sign");
}
