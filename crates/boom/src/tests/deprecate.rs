//! `boom deprecate` takes one or more accepted claims of any kind out of
//! force with one act that a person's key signs, all of them or none, with
//! a reason and nothing in their place
//! (boom-supersede-retires-an-accepted-claim). The person reads first each
//! claim, the reason and what still names the claim. Each reader of accepted
//! claims leaves a deprecated one out, and `boom show` gives who took it out
//! of force, when and why.

use std::path::Path;

use super::support;

use boom::entry::{Act, Actor, Entry, Event, Named};
use serde_json::{json, Value};
use support::{Place, NARRATIVE, RETIRED};

const WHY: &str = "The shop gives no refund any more.";
const MONEY: &str = "money-has-currency";
const JOINS: &str = "checkout-conforms-to-catalog";

/// `<name>@<version>` as its two parts.
fn parts(claim: &str) -> (&str, &str) {
    claim.split_once('@').unwrap()
}

fn status(place: &Place, claim: &str) -> String {
    let (name, version) = parts(claim);
    place.status(name, version)
}

/// `boom deprecate` of `claims` with [`WHY`] and ada's key, as JSON.
fn deprecated(place: &Place, ada: &str, claims: &[&str]) -> Value {
    let mut args = vec!["deprecate"];
    args.extend(claims);
    args.extend(["--reason", WHY, "--key", ada]);
    place.json(&args)
}

/// Another program's entry, of `actor` and the rule set `rules`, that
/// deprecates `claims`.
fn by_hand(actor: Actor, claims: &[&str], rules: u32) -> Entry {
    Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor,
        act: Act::Deprecated {
            versions: claims
                .iter()
                .map(|claim| {
                    let (name, version) = parts(claim);
                    Named {
                        name: name.to_owned(),
                        version: version.to_owned(),
                    }
                })
                .collect(),
            reason: WHY.to_owned(),
        },
    }
}

/// The names of the claims that the answer of a list gives.
fn names(answer: &Value) -> Vec<String> {
    answer["claims"]
        .as_array()
        .unwrap()
        .iter()
        .map(|claim| claim["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn one_act_takes_three_claims_out_of_force() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let (log, signatures) = (place.log(), place.keys.signatures());
    let answer = deprecated(&place, &ada, &[&three[0], &three[1], &three[2]]);
    assert_eq!(answer["format"], "boom-deprecate/1");
    assert_eq!(answer["by"], "ada");
    assert_eq!(answer["reason"], WHY);
    let given: Vec<(String, &str)> = answer["deprecated"]
        .as_array()
        .unwrap()
        .iter()
        .map(|claim| {
            (
                format!(
                    "{}@{}",
                    claim["claim"].as_str().unwrap(),
                    claim["version"].as_str().unwrap()
                ),
                claim["status"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        given,
        three.clone().map(|claim| (claim, "deprecated")),
        "{answer}"
    );
    assert_eq!(place.keys.signatures(), signatures + 1, "one touch");
    let after = place.log();
    assert_eq!(after.len(), log.len() + 1, "one entry");
    assert_eq!(after[..log.len()], log[..]);
    assert_eq!(after[log.len()]["act"], "deprecated");
    assert_eq!(after[log.len()]["counted"], true, "{after:?}");
    assert_eq!(place.event_names().last().unwrap(), "v8.Deprecated");
    for claim in &three {
        assert_eq!(status(&place, claim), "deprecated");
        assert_eq!(place.show(parts(claim).0)["accepted"], Value::Null);
    }
    assert_eq!(
        place.json(&["verify"])["rebuilt"],
        json!([]),
        "the views the act wrote are those a replay builds"
    );
}

#[test]
fn a_claim_that_moved_on_leaves_all_in_force() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let (name, version) = parts(&three[1]);
    let newer = place.amended(
        name,
        "A refund names the payment that it gives back.",
        version,
    );
    place.accepted(name, &newer, &ada);
    let (log, signatures) = (place.log(), place.keys.signatures());
    let outcome = place.run(&[
        "deprecate",
        &three[0],
        &three[1],
        &three[2],
        "--reason",
        WHY,
        "--key",
        &ada,
    ]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    for words in [
        format!("{} is superseded", three[1]),
        format!("{name}@{newer} is accepted"),
    ] {
        assert!(outcome.stderr.contains(&words), "{words}: {outcome:?}");
    }
    assert_eq!(place.keys.signatures(), signatures, "no key signed");
    assert_eq!(place.log(), log, "no entry");
    for claim in [&three[0], &three[2]] {
        assert_eq!(status(&place, claim), "accepted");
    }
    assert_eq!(place.status(name, &newer), "accepted");
}

#[test]
fn a_version_that_waits_and_a_claim_deprecated_before() {
    let place = Place::new();
    let ada = place.made();
    let waits = format!(
        "{MONEY}@{}",
        place.proposed(MONEY, "Every amount names its currency.")
    );
    let refused = |words: &str| {
        let outcome = place.run(&["deprecate", &waits, "--reason", WHY, "--key", &ada]);
        assert_eq!(outcome.code, 2, "{outcome:?}");
        assert!(
            outcome.stderr.contains(&format!("{waits} is {words}")),
            "{words}: {outcome:?}"
        );
    };
    refused("proposed");
    place.json(&["accept", &waits, "--key", &ada]);
    deprecated(&place, &ada, &[&waits]);
    refused("deprecated");
}

#[test]
fn no_agent_and_no_reason() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let log = place.log();
    for (args, words) in [
        (
            vec!["--reason", WHY, "--provenance", "run-1"],
            "only a person deprecates a claim",
        ),
        (vec!["--reason", WHY], "only a person deprecates a claim"),
        (vec!["--key", &ada], "a deprecation gives its reason"),
        (
            vec!["--reason", "One line.\nTwo.", "--key", &ada],
            "a reason is one line",
        ),
    ] {
        let mut all = vec!["deprecate", &three[0]];
        all.extend(&args);
        let outcome = place.run(&all);
        assert_eq!(outcome.code, 2, "{args:?}: {outcome:?}");
        assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
    }
    assert_eq!(place.log(), log);
    assert_eq!(status(&place, &three[0]), "accepted");
}

/// An agent's act, which the event's definition has no form for, is refused
/// at a commit, naming the field's place, and the log stays as it was.
#[test]
fn an_agents_act_is_refused_at_a_commit() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let log = place.log();
    let agent = Actor::Agent {
        provenance: "another-program".to_owned(),
    };
    let signed = by_hand(agent, &[&three[0]], boom::judge::RULES).signed_part();
    let refused = place
        .opened()
        .commit_events(&[Event::of(&signed, None, &[])])
        .unwrap_err();
    let boom::Failure::Refused(why) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(
        why,
        "the event v8.Deprecated holds a field that boom does not know in its entry, /signed: /actor/agent"
    );
    assert_eq!(place.log(), log);
    assert_eq!(status(&place, &three[0]), "accepted");
}

/// A person's act with no signature and a person's of rule set 15, each
/// committed by another program, count for nothing.
#[test]
fn another_programs_acts_that_count_for_nothing() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let person = || Actor::Person("ada".to_owned());
    let rules = boom::judge::RULES;
    for (entry, key) in [
        (by_hand(person(), &[&three[0]], rules), None),
        (by_hand(person(), &[&three[0]], 15), Some(Path::new(&ada))),
    ] {
        place.append_by_hand(&entry, key);
        let logged = place.log().pop().unwrap();
        assert_eq!(logged["act"], "deprecated");
        assert_eq!(logged["counted"], false, "{logged}");
        assert_eq!(status(&place, &three[0]), "accepted");
    }
    place.append_by_hand(
        &by_hand(person(), &[&three[0]], rules),
        Some(Path::new(&ada)),
    );
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(status(&place, &three[0]), "deprecated");
}

#[test]
fn each_reader_leaves_a_deprecated_claim_out() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let shop = ["--repository", "shop"];
    let rules = || {
        let outcome = place.run(&["rules", shop[0], shop[1]]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        outcome.stdout
    };
    for (_, name, ..) in RETIRED {
        assert!(rules().contains(name), "{name}");
    }
    let entry = deprecated(&place, &ada, &[&three[0], &three[2]])["entry"]
        .as_u64()
        .unwrap();
    let (left, stays) = ([RETIRED[0].1, RETIRED[2].1], RETIRED[1].1);
    let given = rules();
    for name in left {
        assert!(!given.contains(name), "{given}");
    }
    assert!(given.contains(stays), "{given}");
    assert_eq!(names(&place.json(&["query", shop[0], shop[1]])), [stays]);
    assert!(names(&place.json(&["search", "refund", "--all"]))
        .iter()
        .all(|name| name == stays));
    // The text of the rules changed by the act.
    let changed = boom::store::Store::open(&place.location())
        .unwrap()
        .read(|db| {
            boom::store::rules_changed_in(
                db,
                "shop",
                &[],
                &[
                    boom::claim::Kind::Invariant,
                    boom::claim::Kind::Decision,
                    boom::claim::Kind::Assumption,
                ],
            )
        })
        .unwrap();
    assert_eq!(changed, entry);
}

#[test]
fn show_says_who_when_and_why() {
    let place = Place::new();
    let ada = place.made();
    let claim = place.three_of_shop(&ada)[0].clone();
    assert!(
        place.show(&claim).get("deprecated").is_none(),
        "an accepted version has no such field"
    );
    let entry = deprecated(&place, &ada, &[&claim])["entry"].clone();
    let shown = place.show(&claim);
    assert_eq!(shown["status"], "deprecated");
    assert_eq!(shown["accepted_by"], "ada");
    assert_eq!(shown["rejected_by"], Value::Null);
    assert_eq!(shown["reason"], Value::Null);
    let act = &shown["deprecated"];
    assert_eq!(act["by"], "ada");
    assert_eq!(act["entry"], entry);
    assert_eq!(act["reason"], WHY);
    assert!(act["at"].as_u64().is_some_and(|at| at > 0), "{act}");
    let of_claim = place.show(parts(&claim).0);
    assert_eq!(of_claim["versions"][0]["deprecated"], *act);
    for target in [claim.as_str(), parts(&claim).0] {
        let words = place.run(&["show", target]).stdout;
        assert!(words.contains("; deprecated by ada on "), "{words}");
        assert!(
            words.contains(&format!(" in entry {entry}: {WHY}")),
            "{words}"
        );
    }
}

#[test]
fn the_person_reads_what_leaves_and_what_still_names_it() {
    let place = Place::new();
    let ada = place.made();
    let three = place.three_of_shop(&ada);
    let rests = place.of_shop(
        "invariant",
        "a-refund-has-one-clerk",
        "Each refund has one clerk.",
        &["--source", &three[0]],
    );
    let story = place.narrative(
        "refunds-end-to-end",
        "Refunds, end to end",
        NARRATIVE,
        &["--includes", &three[0]],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let story = format!("refunds-end-to-end@{story}");
    place.json(&["accept", &story, "--key", &ada]);
    let (name, version) = parts(&three[0]);
    let newer = place.amended(name, "No refund is over its order.", version);
    let before = place.keys.told().len();
    let answer = deprecated(&place, &ada, &[&three[0], &three[2]]);
    let told = place.keys.told()[before..].to_owned();
    let mut at = 0;
    for words in [
        "This act takes 2 claims out of force".to_owned(),
        format!("invariant {}\n    {}\n", three[0], RETIRED[0].2),
        format!("invariant {rests}, proposed, names it as its source\n"),
        format!("invariant {name}@{newer}, proposed, amends it\n"),
        format!("narrative {story}, accepted, includes it\n"),
        format!("decision {}\n    {}\n", three[2], RETIRED[2].2),
        format!("Why: {WHY}\n"),
    ] {
        let found = told[at..]
            .find(&words)
            .unwrap_or_else(|| panic!("{words} after {at}: {told}"));
        at += found;
    }
    let named: Vec<&str> = answer["deprecated"][0]["named_by"]
        .as_array()
        .unwrap()
        .iter()
        .map(|by| by["how"].as_str().unwrap())
        .collect();
    assert_eq!(named, ["source", "amends", "includes"]);
    assert_eq!(answer["deprecated"][1]["named_by"], json!([]));
    // What names it stays as it is, its link out of date.
    assert_eq!(status(&place, &rests), "proposed");
    assert_eq!(status(&place, &story), "accepted");
    let words = place.run(&["show", &story]).stdout;
    assert!(
        words.contains(&format!("out of date: {name} is deprecated")),
        "{words}"
    );
    let edge = &place.show(&story)["includes"][0];
    assert_eq!(edge["out_of_date"], true, "{edge}");
    assert_eq!(edge["superseded_by"], Value::Null, "{edge}");
}

#[test]
fn a_deprecated_claim_comes_back_as_a_first_version() {
    let place = Place::new();
    let ada = place.made();
    let claim = format!(
        "{MONEY}@{}",
        place.proposed(MONEY, "Every amount names its currency.")
    );
    place.json(&["accept", &claim, "--key", &ada]);
    deprecated(&place, &ada, &[&claim]);
    let outcome = place.run(&[
        "propose",
        "invariant",
        MONEY,
        "Every price names its currency.",
        "--amends",
        parts(&claim).1,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains("left force, deprecated"),
        "{outcome:?}"
    );
    let first = place.proposed(MONEY, "Every price names its currency.");
    place.accepted(MONEY, &first, &ada);
    assert_eq!(place.show(MONEY)["accepted"], first.as_str());
    assert_eq!(status(&place, &claim), "deprecated");
    assert_eq!(place.json(&["verify"])["rebuilt"], json!([]));
}

#[test]
fn a_context_goes_with_each_relationship_that_names_it() {
    let place = Place::new();
    let ada = super::relationships::two_contexts(&place);
    let standing = |name: &str| {
        format!(
            "{name}@{}",
            place.show(name)["accepted"].as_str().expect("accepted")
        )
    };
    let joins = super::relationships::proposed(&place, JOINS, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted(JOINS, &joins, &ada);
    let (catalog, joins) = (standing("catalog"), standing(JOINS));
    let outcome = place.run(&["deprecate", &catalog, "--reason", WHY, "--key", &ada]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains(&format!("the relationship {joins}")),
        "{outcome:?}"
    );
    assert_eq!(status(&place, &catalog), "accepted");
    deprecated(&place, &ada, &[&catalog, &joins]);
    for claim in [&catalog, &joins] {
        assert_eq!(status(&place, claim), "deprecated");
    }
    assert_eq!(standing("checkout").split('@').next(), Some("checkout"));
    assert_eq!(place.json(&["verify"])["rebuilt"], json!([]));
}

#[test]
fn a_narrative_leaves_the_book() {
    let place = Place::new();
    let ada = place.made();
    let story = place.narrative("refunds-end-to-end", "Refunds", NARRATIVE, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("refunds-end-to-end", &story, &ada);
    let held = || {
        place
            .opened()
            .read(|db| {
                Ok(db
                    .rows(
                        "SELECT name FROM book WHERE name = 'refunds-end-to-end'",
                        &[],
                    )?
                    .len())
            })
            .unwrap()
    };
    assert_eq!(held(), 1);
    deprecated(&place, &ada, &[&format!("refunds-end-to-end@{story}")]);
    assert_eq!(held(), 0);
    assert_eq!(place.json(&["verify"])["rebuilt"], json!([]));
}
