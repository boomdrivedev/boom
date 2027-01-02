//! The check of a new entry: the words that somebody wrote keep each path,
//! a secret's form in an entry is refused, alone and through boom host, and
//! an act on a key holds its key
//! (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).

use boom::entry::{Act, Actor, Blob, Entry, Event};
use boom::host;
use serde_json::{json, Value};

use super::host::Serving;
use super::support::{path_arg, Place};

pub(super) const MONEY: &str = "money-has-currency";

/// A made-up token with an issuer's opening, joined here so that no file of
/// the tree holds a secret's form.
pub(super) fn token() -> String {
    ["ghp_", "0a1B2c3D4e5F6g7H8i9J", "0k1L2m3N4o5P6q7R"].concat()
}

/// A made-up run of 40 mixed letters and digits, with no known opening.
pub(super) fn run_of_40() -> String {
    let run = ["aB3dE5fG7hJ9kL2mN4pQ", "6rS8tU1vW3xY5zA7bC9d"].concat();
    assert_eq!(run.len(), 40);
    run
}

/// Asserts that `words` hold no eight characters of `secret` that follow
/// each other.
pub(super) fn repeats_none(words: &str, secret: &str) {
    let secret: Vec<char> = secret.chars().collect();
    for part in secret.windows(8) {
        let part: String = part.iter().collect();
        assert!(
            !words.contains(&part),
            "the words repeat a part of the secret"
        );
    }
}

/// Asserts that `outcome` is a refusal, exit 2, whose words hold each of
/// `named` and no part of `secret`.
pub(super) fn refused_naming(outcome: &boom::cli::Outcome, named: &[&str], secret: &str) {
    repeats_none(&outcome.stdout, secret);
    repeats_none(&outcome.stderr, secret);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    for words in named {
        assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
    }
}

/// The event of an agent's proposal of the assumption `name`, with `body`
/// carried where one is given. An assumption's body may hold any text, so a
/// next version of it meets this check and not the one of a rule's words.
pub(super) fn proposal(name: &str, statement: &str, body: Option<&str>) -> Event {
    let entry = Entry {
        at: 1_763_424_120,
        rules: boom::judge::RULES,
        read: None,
        actor: Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(boom::claim::Proposal::new(
                boom::claim::Kind::Assumption,
                name,
                statement,
                Vec::new(),
                body.map(|body| boom::sha256_hex(body.as_bytes())),
                None,
                None,
            )),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    let blobs: Vec<Blob> = body.iter().map(|body| Blob::of(body.as_bytes())).collect();
    Event::of(&entry.signed_part(), None, &blobs)
}

/// Puts `event` in the place's store past boom's check, as an older boom
/// committed it.
pub(super) fn held_from_before(place: &Place, event: &Event) {
    place.committed_unchecked(vec![event
        .input(boom::checkers::own())
        .expect("the event holds to its schema")]);
}

/// What `boom host` of the place's folder answers a program that asks it to
/// commit `event` after the entry `base`: the words of its refusal.
pub(super) fn refused_by_host(place: &Place, base: u64, event: &Event) -> String {
    let mut client =
        host::Client::connect(&host::socket(&place.store), &host::Identity::own()).unwrap();
    let refused = client
        .commit_raw(
            "local",
            base,
            vec![json!({"name": event.name, "args": event.args()})],
        )
        .unwrap_err();
    match refused {
        boom::Failure::Refused(why) => why,
        boom::Failure::NotRun(why) => panic!("not run: {why}"),
    }
}

/// `boom propose` of `money-has-currency` with `statement`.
fn proposing(place: &Place, statement: &str) -> boom::cli::Outcome {
    place.run(&[
        "propose",
        "invariant",
        MONEY,
        statement,
        "--provenance",
        "run-1",
    ])
}

// Words that somebody wrote keep their paths

#[test]
fn a_path_in_each_kind_of_words() {
    let place = Place::new();
    let ada = place.made();
    let body = "# Money\n\nThe till is in /Users/ada/work/shop/till.rs.\n";
    let proposed = place.json(&[
        "propose",
        "assumption",
        MONEY,
        "Every amount of /Users/ada/work/shop names its currency.",
        "--body",
        &place.file("money.md", body),
        "--provenance",
        "a run in /Users/ada/work/shop",
    ]);
    let target = format!("{MONEY}@{}", proposed["version"].as_str().unwrap());
    let note = "Name the file, as ~/notes/money.md does.";
    place.json(&["note", &target, "--paragraph", "0", note]);
    let reason = "It is said in ~/notes already.";
    place.json(&["reject", &target, "--reason", reason, "--key", &ada]);

    let log = place.log();
    let signed: Vec<Value> = log
        .iter()
        .map(|entry| serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap())
        .collect();
    assert_eq!(
        signed[1]["actor"]["agent"]["provenance"]
            .as_str()
            .or(signed[1]["actor"]["provenance"].as_str()),
        Some("a run in /Users/ada/work/shop"),
        "{}",
        signed[1]
    );
    assert_eq!(signed[2]["words"], note);
    assert_eq!(signed[3]["reason"], reason);
    let given: Vec<String> = log
        .iter()
        .map(|entry| entry["signed"].as_str().unwrap().to_owned())
        .collect();
    let held: Vec<String> = place.rows().into_iter().map(|(_, signed)| signed).collect();
    assert_eq!(given, held);
    let shown = place.show(&target);
    assert_eq!(
        shown["statement"],
        "Every amount of /Users/ada/work/shop names its currency."
    );
    assert_eq!(shown["body"], body);
}

#[test]
fn an_event_with_a_path_that_a_store_holds() {
    let place = Place::new();
    let ada = place.made();
    held_from_before(
        &place,
        &proposal(
            MONEY,
            "Every amount of /Users/ada/work names a currency.",
            None,
        ),
    );
    let version = place.show(MONEY)["versions"][0]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    for args in [&["log"][..], &["show", MONEY], &["verify"]] {
        let outcome = place.run(args);
        assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
    }
    place.accepted(MONEY, &version, &ada);
    assert_eq!(place.status(MONEY, &version), "accepted");
}

// A secret's form in an entry

#[test]
fn a_proposal_whose_statement_holds_a_token() {
    for secret in [token(), run_of_40()] {
        let place = Place::new();
        place.made();
        let rows = place.rows();
        let outcome = proposing(&place, &format!("Every amount names {secret}."));
        refused_naming(&outcome, &["v1.Proposed", "statement`"], &secret);
        assert_eq!(place.rows(), rows);
    }
}

#[test]
fn a_proposal_through_boom_host_whose_statement_holds_a_token() {
    let place = Place::new();
    place.made();
    let rows = place.rows();
    let serving = Serving::of(&place.store, None);
    let outcome = proposing(&place, &format!("Every amount names {}.", token()));
    refused_naming(&outcome, &["v1.Proposed", "statement`"], &token());
    drop(serving);
    assert_eq!(place.rows(), rows);
}

#[test]
fn a_program_that_asks_boom_host_with_a_token() {
    let place = Place::new();
    place.made();
    let rows = place.rows();
    let serving = Serving::of(&place.store, None);
    let event = proposal(MONEY, &format!("Every amount names {}.", token()), None);
    let why = refused_by_host(&place, 1, &event);
    repeats_none(&why, &token());
    assert!(
        why.contains("v1.Proposed") && why.contains("`/signed`"),
        "{why}"
    );
    drop(serving);
    assert_eq!(place.rows(), rows);
}

/// A secret in a field's name is refused, and the refusal, which cannot give
/// the field, names what holds it.
#[test]
fn a_field_whose_name_is_a_token() {
    let mut signed: Value =
        serde_json::from_str(&proposal(MONEY, "A claim holds.", None).signed).unwrap();
    signed["claim"][token()] = json!("a value");
    let event = Event::of(&signed.to_string(), None, &[]);
    let why = boom::fit::check(&event, boom::fit::Bodies::New, boom::checkers::own()).unwrap_err();
    repeats_none(&why, &token());
    assert!(why.contains("`/claim`"), "{why}");
}

// An act on a key

#[test]
fn keys_on_a_fresh_store() {
    let place = Place::new();
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let second = place.key("bo-second", 3);
    place.json(&["key", "add", "bo", &format!("{second}.pub"), "--key", &ada]);
    let line = |key: &str| boom::sign::key_line(&place.keys.public_key(std::path::Path::new(key)));
    let shown = place.json(&["key", "show"]).to_string();
    for key in [&ada, &bo, &second] {
        assert!(shown.contains(&line(key)), "{key}: {shown}");
    }
    place.json(&["key", "remove", "bo", &format!("{bo}.pub"), "--key", &ada]);
    assert_eq!(
        place.event_names(),
        [
            "v1.Registered",
            "v1.Registered",
            "v2.KeyAdded",
            "v2.KeyRemoved"
        ]
    );
    assert!(place.log().iter().all(|entry| entry["counted"] == true));
}

#[test]
fn a_token_or_a_path_in_an_act_on_a_key() {
    let place = Place::new();
    let ada = place.made();
    let second = place.keys.security_key("ada-second", 3);
    let rows = place.rows();
    let added = |person: &str| {
        let entry = Entry {
            at: 1_763_424_120,
            rules: boom::judge::RULES,
            read: Some(place.opened().reading("ada").unwrap()),
            actor: Actor::Person("ada".to_owned()),
            act: Act::KeyAdded {
                person: person.to_owned(),
                key: boom::sign::key_line(&place.keys.public_key(&second)),
            },
        };
        let signed = entry.signed_part();
        let signature = place
            .keys
            .sign_with(std::path::Path::new(&ada), "boom", signed.as_bytes());
        Event::of(&signed, Some(&signature), &[])
    };
    let refusal = |person: &str| {
        let refused = place.opened().commit_events(&[added(person)]).unwrap_err();
        match refused {
            boom::Failure::Refused(why) => why,
            boom::Failure::NotRun(why) => panic!("not run: {why}"),
        }
    };
    let why = refusal(&token());
    repeats_none(&why, &token());
    assert!(
        why.contains("v2.KeyAdded") && why.contains("`/person`"),
        "{why}"
    );
    let path = path_arg(&place.dir.path().join("keys"));
    let why = refusal(&path);
    assert!(why.contains("v2.KeyAdded"), "{why}");
    assert_eq!(place.rows(), rows);
    // The same act with a person's name in place of the token is taken.
    place.commit_by_hand(&[added("ada")]);
    assert_eq!(place.log().pop().unwrap()["counted"], true);
}
