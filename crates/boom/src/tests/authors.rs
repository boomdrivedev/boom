//! The author of each version that a person's accept or reject names,
//! which boom's judge gives from the store's tables alone, so the cloud's
//! typed method refuses a member's act on their own proposal with no copy
//! of the judge
//! (a-boom-record-is-accepted-only-by-a-member-who-may-accept-it).

use boom::entry::{Act, Actor, Entry, Named};
use boom_judge::act::{self, Asked, Authored, Authors, Ending};
use serde_json::json;

use super::support::{Place, NARRATIVE};

const MONEY: &str = "money-has-currency";
const STATUS: &str = "status-read-from-events";
const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";

/// The agent of the place's proposals.
fn agent() -> Actor {
    Actor::Agent {
        provenance: "run-1".to_owned(),
    }
}

/// The signed part of chuck's act that ends the round on the batch headed
/// by `claim@version`, as the judge writes it.
fn chucks(place: &Place, ending: Ending, claim: &str, version: &str) -> String {
    let asked = Asked {
        ending,
        claim: claim.to_owned(),
        version: version.to_owned(),
        person: "chuck".to_owned(),
        at: 1_763_424_000,
        fixed: place.opened().last().unwrap(),
        reason: String::new(),
    };
    place
        .opened()
        .read(|db| act::written(db, &asked))
        .unwrap()
        .signed
}

/// What the judge gives for the authors of `signed`.
fn authors(place: &Place, signed: &str) -> Result<Authors, boom::Failure> {
    place.opened().read(|db| act::authors(db, signed))
}

/// The words of the judge's refusal to give the authors of `signed`.
fn refused(place: &Place, signed: &str) -> String {
    match authors(place, signed) {
        Err(boom::Failure::Refused(why)) => why,
        other => panic!("the judge gives {other:?}"),
    }
}

fn authored(claim: &str, version: &str, author: Actor) -> Authored {
    Authored {
        claim: claim.to_owned(),
        version: version.to_owned(),
        author,
    }
}

#[test]
fn the_accept_of_an_agents_ruling() {
    let place = Place::new();
    place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let signed = chucks(&place, Ending::Accept, MONEY, &money);
    assert_eq!(
        authors(&place, &signed).unwrap(),
        Authors {
            person: "chuck".to_owned(),
            versions: vec![authored(MONEY, &money, agent())],
            by_author: false,
        }
    );
    let text = place
        .opened()
        .read(|db| boom_judge::host::authors(&signed, db))
        .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&text).unwrap(),
        json!({
            "person": "chuck",
            "versions": [{
                "claim": MONEY,
                "version": money,
                "author": {"agent": {"provenance": "run-1"}},
            }],
            "by_author": false,
        })
    );
}

#[test]
fn the_send_back_of_a_narratives_batch() {
    let place = Place::new();
    place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.noted(&format!("{NAME}@{story}"), 2, "Name the claim.");
    let signed = chucks(&place, Ending::SendBack, NAME, &story);
    assert_eq!(
        authors(&place, &signed).unwrap(),
        Authors {
            person: "chuck".to_owned(),
            versions: vec![
                authored(NAME, &story, agent()),
                authored(STATUS, &status, agent()),
            ],
            by_author: false,
        }
    );
}

#[test]
fn the_drop_of_a_persons_own_proposal() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let money = place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Every amount names its currency.",
        "--key",
        &chuck,
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let signed = chucks(&place, Ending::Drop, MONEY, &money);
    assert_eq!(
        authors(&place, &signed).unwrap(),
        Authors {
            person: "chuck".to_owned(),
            versions: vec![authored(MONEY, &money, Actor::Person("chuck".to_owned()))],
            by_author: true,
        }
    );
}

#[test]
fn a_version_that_the_tables_do_not_hold() {
    let place = Place::new();
    place.made_by("chuck");
    place.proposed(MONEY, "Every amount names its currency.");
    let signed = Entry {
        at: 1_763_424_000,
        rules: boom::judge::RULES,
        read: None,
        actor: Actor::Person("chuck".to_owned()),
        act: Act::Accepted {
            versions: vec![Named {
                name: MONEY.to_owned(),
                version: "000000000000".to_owned(),
            }],
        },
    }
    .signed_part();
    assert_eq!(
        refused(&place, &signed),
        "the log holds no money-has-currency@000000000000"
    );
}

#[test]
fn a_signed_part_of_another_act() {
    let place = Place::new();
    place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.noted(&format!("{MONEY}@{money}"), 0, "Which currency?");
    let note = place.log().pop().unwrap();
    assert_eq!(note["act"], "noted");
    let why = refused(&place, note["signed"].as_str().unwrap());
    assert!(
        why.starts_with("only an accept or a reject names the versions that it answers"),
        "{why}"
    );
}
