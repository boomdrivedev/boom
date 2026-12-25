//! `boom supersede` proposes a version that supersedes the accepted
//! version of another claim, by a new claim or by an accepted claim of
//! the same kind (boom-supersede-retires-an-accepted-claim), and `boom
//! propose --supersedes` one that supersedes several. The version names
//! each accepted version that it supersedes, with the reason, a person's
//! accept takes each of them out of force or none, and the person reads
//! first what the accept takes out of force. A claim that left force comes
//! back as a first version.

use super::support;

use support::Place;

const BILLING: &str = "billing-owns-invoices";
const WRITERS: &str = "invoice-writers";
const BILLING_WORDS: &str = "Only billing writes invoices.";
const WRITERS_WORDS: &str = "Only billing and refunds write invoices.";
const REASON: &str = "Refunds issue their own credit notes.";

fn at(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}

/// An agent's proposal of a first version of the invariant `name` with
/// `extra`, giving its version.
fn proposed(place: &Place, name: &str, statement: &str, extra: &[&str]) -> String {
    let mut args = vec!["propose", "invariant", name, statement];
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    place.json(&args)["version"].as_str().unwrap().to_owned()
}

/// A store with ada, and `billing-owns-invoices@<b1>`, an invariant that
/// binds `shop`, accepted by ada; gives ada's key and `<b1>`.
fn billing_in_shop(place: &Place) -> (String, String) {
    let ada = place.made();
    let b1 = proposed(place, BILLING, BILLING_WORDS, &["--repository", "shop"]);
    place.accepted(BILLING, &b1, &ada);
    (ada, b1)
}

// A version names the accepted version that it supersedes.

#[test]
fn a_version_no_longer_accepted_from_another_program() {
    let place = Place::new();
    let (ada, b1) = billing_in_shop(&place);
    let b2 = place.amended(BILLING, "Billing alone writes invoices.", &b1);
    place.accepted(BILLING, &b2, &ada);
    let mut claim = boom::claim::Proposal::new(
        boom::claim::Kind::Invariant,
        WRITERS,
        WRITERS_WORDS,
        Vec::new(),
        None,
        None,
        None,
    );
    claim.supersedes = Some(boom::claim::Supersedes::List(vec![
        boom::claim::Supersession {
            claim: at(BILLING, &b1),
            reason: Some(REASON.to_owned()),
        },
    ]));
    claim.version = claim.fingerprint(None);
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "another-program".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    place.append_by_hand(&entry, None);
    let proposed = place.log().pop().unwrap();
    assert_eq!(proposed["counted"], false, "{proposed}");
    let reason = proposed["reason"].as_str().unwrap();
    assert!(
        reason.contains(&format!("{} is accepted", at(BILLING, &b2))),
        "{reason}"
    );
    let shown = place.run(&["show", WRITERS]);
    assert_eq!(shown.code, 2, "{shown:?}");
    assert_eq!(place.status(BILLING, &b2), "accepted");
}

/// The names of the claims `boom query --repository <repository>` gives.
fn queried(place: &Place, repository: &str) -> Vec<String> {
    place.json(&["query", "--repository", repository])["claims"]
        .as_array()
        .unwrap()
        .iter()
        .map(|claim| claim["name"].as_str().unwrap().to_owned())
        .collect()
}

/// `boom supersede billing-owns-invoices invoice-writers` with the
/// statement of invoice-writers, the reason and `extra`, by an agent.
fn superseded_by_writers(place: &Place, extra: &[&str]) -> serde_json::Value {
    let mut args = vec![
        "supersede",
        BILLING,
        WRITERS,
        WRITERS_WORDS,
        "--reason",
        REASON,
        "--provenance",
        "run-2",
    ];
    args.extend(extra);
    place.json(&args)
}

// boom supersede proposes a version that supersedes an accepted claim.

#[test]
fn a_proposal_that_waits() {
    let place = Place::new();
    let (_, b1) = billing_in_shop(&place);
    let entries = place.log().len();
    let outcome = place.run(&[
        "supersede",
        BILLING,
        WRITERS,
        WRITERS_WORDS,
        "--reason",
        REASON,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(
        outcome
            .stdout
            .contains(&format!("supersedes: {}", at(BILLING, &b1))),
        "{outcome:?}"
    );
    assert_eq!(place.acts().len(), entries + 1);
    assert_eq!(place.acts().last().unwrap(), "proposed");
    let shown = place.show(WRITERS);
    let w1 = shown["versions"][0]["version"].as_str().unwrap().to_owned();
    assert_eq!(place.status(WRITERS, &w1), "proposed");
    assert_eq!(place.status(BILLING, &b1), "accepted");
    assert_eq!(queried(&place, "shop"), [BILLING]);
}

#[test]
fn a_supersession_answered_as_json() {
    let place = Place::new();
    let (_, b1) = billing_in_shop(&place);
    let answer = superseded_by_writers(&place, &[]);
    assert_eq!(answer["format"], "boom-supersede/1");
    assert_eq!(answer["claim"], WRITERS);
    let w1 = answer["version"].as_str().unwrap();
    assert_eq!(w1.len(), 12);
    assert_eq!(answer["status"], "proposed");
    assert_eq!(answer["supersedes"], BILLING);
    assert_eq!(answer["supersedes_version"], b1.as_str());
    assert_eq!(answer["reason"], REASON);
    assert_eq!(
        answer["accept"],
        format!("boom accept {} --key <key>", at(WRITERS, w1))
    );
}

#[test]
fn a_claim_with_no_accepted_version() {
    let place = Place::new();
    place.made();
    proposed(&place, "cash-only", "We take cash only.", &["--system"]);
    place.refused(
        &[
            "supersede",
            "cash-only",
            "bank-transfers",
            "We take bank transfers.",
            "--reason",
            "No till takes cash.",
            "--provenance",
            "run-2",
        ],
        "cash-only has no accepted version to supersede",
    );
}

#[test]
fn a_claim_that_supersedes_itself() {
    let place = Place::new();
    billing_in_shop(&place);
    let outcome = place.refused(
        &[
            "supersede",
            BILLING,
            BILLING,
            "--reason",
            "a duplicate",
            "--provenance",
            "run-2",
        ],
        "a claim does not supersede itself",
    );
    assert!(
        outcome.stderr.contains("boom propose --amends"),
        "{outcome:?}"
    );
}

// A supersession by a new claim.

#[test]
fn a_new_claim_replaces_an_invariant() {
    let place = Place::new();
    let (_, b1) = billing_in_shop(&place);
    let answer = place.json(&[
        "supersede",
        BILLING,
        WRITERS,
        WRITERS_WORDS,
        "--reason",
        REASON,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["claim"], WRITERS);
    assert_eq!(answer["kind"], "invariant");
    assert_eq!(answer["base"], serde_json::Value::Null);
    assert_eq!(answer["repositories"], serde_json::json!(["shop"]));
    assert_eq!(answer["supersedes"], BILLING);
    assert_eq!(answer["supersedes_version"], b1.as_str());
    assert_eq!(answer["reason"], REASON);
}

#[test]
fn a_new_claim_of_another_kind() {
    let place = Place::new();
    let (_, b1) = billing_in_shop(&place);
    let body = place.decision_body();
    let answer = place.json(&[
        "supersede",
        BILLING,
        WRITERS,
        "Refunds write their own credit notes.",
        "--kind",
        "decision",
        "--body",
        &body,
        "--reason",
        REASON,
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["kind"], "decision");
    assert_eq!(answer["supersedes_version"], b1.as_str());
    let version = answer["version"].as_str().unwrap();
    let shown = place.show(&at(WRITERS, version));
    assert_eq!(shown["kind"], "decision");
    assert_eq!(shown["body"], support::DECISION, "{shown}");
}

#[test]
fn a_new_claim_with_no_statement() {
    let place = Place::new();
    billing_in_shop(&place);
    place.refused(
        &[
            "supersede",
            BILLING,
            WRITERS,
            "--reason",
            REASON,
            "--provenance",
            "run-2",
        ],
        "a new claim gives its statement",
    );
}

// A version names the accepted version that it supersedes.

#[test]
fn a_term_superseded() {
    let place = Place::new();
    let ada = place.made();
    let answer = place.json(&[
        "propose",
        "term",
        "owner",
        "A person who registers persons.",
        "--repository",
        "shop",
        "--provenance",
        "run-1",
    ]);
    place.accepted("owner", answer["version"].as_str().unwrap(), &ada);
    place.refused(
        &[
            "supersede",
            "owner",
            "registrar",
            "A person who grants roles.",
            "--reason",
            "The same person.",
            "--provenance",
            "run-2",
        ],
        "only an invariant, a decision or an assumption is superseded",
    );
}

// A supersession by an accepted claim of the same kind.

const KEEP: &str = "tests-as-units";
const KEEP_WORDS: &str = "A tool's logic is tested as units.";
const DUPLICATE: &str = "tests-as-units-too";
const DUPLICATE_WORDS: &str = "A tool's logic is tested as units, too.";

/// A store with ada, and the invariants `tests-as-units@<k1>`, with a body
/// and two sources, and `tests-as-units-too@<d1>`, each accepted and
/// binding the whole system; gives ada's key, `<k1>`, `<d1>` and the two
/// sources.
fn duplicates(place: &Place) -> (String, String, String, [String; 2]) {
    let ada = place.made();
    let sources = [
        ("money-has-currency", "Every amount names its currency."),
        (
            "status-read-from-events",
            "A record never holds its status.",
        ),
    ]
    .map(|(name, words)| at(name, &proposed(place, name, words, &["--system"])));
    let body = place.file("units.md", support::BODY);
    let k1 = proposed(
        place,
        KEEP,
        KEEP_WORDS,
        &[
            "--system",
            "--body",
            &body,
            "--source",
            &sources[0],
            "--source",
            &sources[1],
        ],
    );
    place.accepted(KEEP, &k1, &ada);
    let d1 = proposed(place, DUPLICATE, DUPLICATE_WORDS, &["--system"]);
    place.accepted(DUPLICATE, &d1, &ada);
    (ada, k1, d1, sources)
}

#[test]
fn a_duplicate_retired_by_the_claim_to_keep() {
    let place = Place::new();
    let (_, k1, d1, sources) = duplicates(&place);
    let answer = place.json(&[
        "supersede",
        DUPLICATE,
        KEEP,
        "--reason",
        "a duplicate",
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["format"], "boom-supersede/1");
    assert_eq!(answer["claim"], KEEP);
    assert_eq!(answer["base"], k1.as_str());
    assert_eq!(answer["source"], serde_json::json!(sources));
    assert_eq!(answer["repositories"], serde_json::json!([]));
    assert_eq!(answer["contexts"], serde_json::json!([]));
    assert_eq!(answer["supersedes"], DUPLICATE);
    assert_eq!(answer["supersedes_version"], d1.as_str());
    assert_eq!(answer["reason"], "a duplicate");
    let k2 = answer["version"].as_str().unwrap();
    assert_ne!(k2, k1);
    let kept = place.show(&at(KEEP, &k1));
    let shown = place.show(&at(KEEP, k2));
    assert_eq!(shown["statement"], KEEP_WORDS);
    assert_eq!(shown["body_fingerprint"], kept["body_fingerprint"]);
    assert_eq!(
        shown["body_fingerprint"],
        boom::sha256_hex(support::BODY.as_bytes()).as_str()
    );
    assert_eq!(shown["body"], support::BODY);
    assert_eq!(place.status(KEEP, &k1), "accepted");
    assert_eq!(place.status(DUPLICATE, &d1), "accepted");
}

#[test]
fn new_words_for_the_claim_to_keep() {
    let place = Place::new();
    let (_, k1, d1, sources) = duplicates(&place);
    let words = "Unit tests prove a tool's logic.";
    let answer = place.json(&[
        "supersede",
        DUPLICATE,
        KEEP,
        words,
        "--reason",
        "a duplicate",
        "--provenance",
        "run-2",
    ]);
    assert_eq!(answer["base"], k1.as_str());
    assert_eq!(answer["source"], serde_json::json!(sources));
    assert_eq!(answer["supersedes_version"], d1.as_str());
    let shown = place.show(&at(KEEP, answer["version"].as_str().unwrap()));
    assert_eq!(shown["statement"], words);
    assert_eq!(shown["body"], support::BODY);
}

#[test]
fn an_accepted_claim_of_another_kind() {
    let place = Place::new();
    let (ada, ..) = duplicates(&place);
    let cents = place.proposed_decision("amounts-in-cents", "Amounts are in cents.");
    place.accepted("amounts-in-cents", &cents, &ada);
    place.refused(
        &[
            "supersede",
            DUPLICATE,
            "amounts-in-cents",
            "--reason",
            "a duplicate",
            "--provenance",
            "run-2",
        ],
        "amounts-in-cents is a decision and tests-as-units-too an invariant",
    );
    place.refused(
        &[
            "supersede",
            DUPLICATE,
            KEEP,
            "--kind",
            "decision",
            "--reason",
            "a duplicate",
            "--provenance",
            "run-2",
        ],
        "--kind decision: tests-as-units is an invariant",
    );
}

// The accept of a supersession takes the claim it names out of force.

/// The names of the claims `boom search <words> --all` gives.
fn searched(place: &Place, words: &[&str]) -> Vec<String> {
    let mut args = vec!["search"];
    args.extend(words);
    args.push("--all");
    place.json(&args)["claims"]
        .as_array()
        .unwrap()
        .iter()
        .map(|claim| claim["name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_new_claim_accepted() {
    let place = Place::new();
    let (ada, b1) = billing_in_shop(&place);
    let w1 = superseded_by_writers(&place, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = place.log();
    let answer = place.accepted(WRITERS, &w1, &ada);
    assert_eq!(answer["status"], "accepted");
    assert_eq!(place.status(WRITERS, &w1), "accepted");
    assert_eq!(place.status(BILLING, &b1), "superseded");
    assert_eq!(place.show(BILLING)["accepted"], serde_json::Value::Null);
    assert_eq!(queried(&place, "shop"), [WRITERS]);
    let log = place.log();
    assert_eq!(log.len(), before.len() + 1);
    assert_eq!(log[..before.len()], before[..]);
    assert!(log.iter().all(|entry| entry["counted"] == true), "{log:?}");
    assert_eq!(
        place.json(&["verify"])["rebuilt"],
        serde_json::json!([]),
        "the views an accept wrote are those a replay builds"
    );
}

#[test]
fn the_duplicate_leaves_force() {
    let place = Place::new();
    let (ada, k1, d1, _) = duplicates(&place);
    assert_eq!(searched(&place, &["units,", "too"]), [DUPLICATE]);
    let k2 = place.json(&[
        "supersede",
        DUPLICATE,
        KEEP,
        "--reason",
        "a duplicate",
        "--provenance",
        "run-2",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let answer = place.accepted(KEEP, &k2, &ada);
    assert_eq!(answer["status"], "accepted");
    assert_eq!(place.status(KEEP, &k2), "accepted");
    assert_eq!(place.status(KEEP, &k1), "superseded");
    assert_eq!(place.status(DUPLICATE, &d1), "superseded");
    let queried: Vec<(String, String)> = place.json(&["query", "--repository", "shop"])["claims"]
        .as_array()
        .unwrap()
        .iter()
        .map(|claim| {
            (
                claim["name"].as_str().unwrap().to_owned(),
                claim["version"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert!(
        queried.contains(&(KEEP.to_owned(), k2.clone())),
        "{queried:?}"
    );
    assert!(
        queried.iter().all(|(name, _)| name != DUPLICATE),
        "{queried:?}"
    );
    assert!(searched(&place, &["units,", "too"]).is_empty());
    assert_eq!(place.json(&["verify"])["rebuilt"], serde_json::json!([]));
}

#[test]
fn the_claim_named_moved_on() {
    let place = Place::new();
    let (ada, b1) = billing_in_shop(&place);
    let w1 = superseded_by_writers(&place, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let b2 = place.amended(BILLING, "Billing alone writes invoices.", &b1);
    place.accepted(BILLING, &b2, &ada);
    let signatures = place.keys.signatures();
    let outcome = place.refused(
        &["accept", &at(WRITERS, &w1), "--key", &ada],
        &format!("{} is accepted", at(BILLING, &b2)),
    );
    assert!(outcome.stderr.contains(&at(WRITERS, &w1)), "{outcome:?}");
    assert_eq!(place.keys.signatures(), signatures);
    assert_eq!(place.status(WRITERS, &w1), "proposed");
}

#[test]
fn one_accept_names_both_claims() {
    let place = Place::new();
    let (ada, b1) = billing_in_shop(&place);
    let w1 = superseded_by_writers(&place, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let b2 = place.amended(BILLING, "Billing alone writes invoices.", &b1);
    let signatures = place.keys.signatures();
    let outcome = place.refused(
        &[
            "accept",
            &at(WRITERS, &w1),
            &at(BILLING, &b2),
            "--key",
            &ada,
        ],
        "not both",
    );
    for named in [at(WRITERS, &w1), at(BILLING, &b2)] {
        assert!(outcome.stderr.contains(&named), "{named}: {outcome:?}");
    }
    assert_eq!(place.keys.signatures(), signatures);
    assert_eq!(place.status(WRITERS, &w1), "proposed");
    assert_eq!(place.status(BILLING, &b2), "proposed");
}

// boom supersede answers the notes of the claim that it versions.

/// The duplicates, with ada's note on the statement of `<k1>`, open;
/// gives `<k1>` and the note's name.
fn a_note_on_the_claim_to_keep(place: &Place) -> (String, String) {
    let (_, k1, _, _) = duplicates(place);
    let note = place.noted(&at(KEEP, &k1), 0, "Say which units.")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    (k1, note)
}

#[test]
fn a_supersession_that_answers_a_note() {
    let place = Place::new();
    let (_, note) = a_note_on_the_claim_to_keep(&place);
    let answer = place.json(&[
        "supersede",
        DUPLICATE,
        KEEP,
        "--answers",
        &format!("{note}=It says units now."),
        "--reason",
        "a duplicate",
        "--provenance",
        "run-2",
    ]);
    let k2 = answer["version"].as_str().unwrap();
    let state = place.opened().state().unwrap();
    let (by, words) = state
        .answer_of(&state.notes[&note])
        .expect("the version answers the note");
    assert_eq!(by.proposal.version, k2);
    assert_eq!(words, "It says units now.");
}

#[test]
fn a_supersession_that_leaves_a_note_open() {
    let place = Place::new();
    let (_, note) = a_note_on_the_claim_to_keep(&place);
    let outcome = place.refused(
        &[
            "supersede",
            DUPLICATE,
            KEEP,
            "--reason",
            "a duplicate",
            "--provenance",
            "run-2",
        ],
        &note,
    );
    for words in ["paragraph 0", "Say which units."] {
        assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
    }
}

#[test]
fn a_supersession_with_no_reason() {
    let place = Place::new();
    billing_in_shop(&place);
    place.refused(
        &[
            "supersede",
            BILLING,
            WRITERS,
            WRITERS_WORDS,
            "--provenance",
            "run-2",
        ],
        "a supersession gives its reason, with --reason",
    );
}

#[test]
fn a_reason_of_two_lines() {
    let place = Place::new();
    billing_in_shop(&place);
    place.refused(
        &[
            "supersede",
            BILLING,
            WRITERS,
            WRITERS_WORDS,
            "--reason",
            "Refunds issue\ntheir own credit notes.",
            "--provenance",
            "run-2",
        ],
        "one line",
    );
}

/// Two runs with one reason give one version and one entry, and a third
/// run with another reason a second version.
#[test]
fn the_reason_is_part_of_the_content() {
    let place = Place::new();
    billing_in_shop(&place);
    let ran = |reason: &str| {
        place.json(&[
            "supersede",
            BILLING,
            WRITERS,
            WRITERS_WORDS,
            "--reason",
            reason,
            "--provenance",
            "run-2",
        ])["version"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let first = ran(REASON);
    let entries = place.log().len();
    assert_eq!(ran(REASON), first);
    assert_eq!(place.log().len(), entries);
    assert_ne!(ran("Refunds are written by refunds."), first);
    assert_eq!(place.log().len(), entries + 1);
}

/// The statements that `boom rules --repository shop` prints.
fn rules_of_shop(place: &Place) -> String {
    let outcome = place.run(&["rules", "--repository", "shop"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    outcome.stdout
}

/// `<name>@<version>` as its two parts.
fn parts(claim: &str) -> (&str, &str) {
    claim.split_once('@').unwrap()
}

/// The status of `claim`, `<name>@<version>`.
fn status(place: &Place, claim: &str) -> String {
    let (name, version) = parts(claim);
    place.status(name, version)
}

// boom propose names each claim that a version supersedes.

mod propose {
    use super::super::support::{Place, RETIRING, RETIRING_WORDS};
    use super::{parts, status};
    use serde_json::{json, Value};

    const TOTAL: &str = "no-refund-over-the-total";

    /// The arguments of an agent's proposal of `refund-within-payment` with
    /// one `--supersedes` for each of `supersedes`.
    fn args<'a>(supersedes: &[&'a str]) -> Vec<&'a str> {
        let mut args = vec![
            "propose",
            "invariant",
            RETIRING,
            RETIRING_WORDS,
            "--repository",
            "shop",
            "--provenance",
            "run-2",
        ];
        for one in supersedes {
            args.extend(["--supersedes", one]);
        }
        args
    }

    /// A store with ada and `no-refund-over-the-total@<n1>`, an accepted
    /// invariant of `shop`; gives ada's key and the claim.
    fn total(place: &Place) -> (String, String) {
        let ada = place.made();
        let claim = place.of_shop("invariant", TOTAL, "No refund is over the total.", &[]);
        place.json(&["accept", &claim, "--key", &ada]);
        (ada, claim)
    }

    #[test]
    fn six_rules_in_one_amendment() {
        let place = Place::new();
        let ada = place.made();
        let claims = [
            ("invariant", "refunds-name-a-payment"),
            ("invariant", "refunds-are-positive"),
            ("decision", "refunds-are-checked-by-hand"),
            ("invariant", "refunds-stop-at-the-total"),
            ("assumption", "payments-settle-in-a-day"),
            ("invariant", "refunds-follow-payments"),
        ]
        .map(|(kind, name)| {
            let claim = place.of_shop(kind, name, &format!("What {name} says."), &[]);
            place.json(&["accept", &claim, "--key", &ada]);
            claim
        });
        let base = place.of_shop("invariant", RETIRING, "A refund has a payment.", &[]);
        place.json(&["accept", &base, "--key", &ada]);
        let given: Vec<String> = claims
            .iter()
            .enumerate()
            .map(|(at, claim)| format!("{claim}=Reason {at}."))
            .collect();
        let entries = place.log().len();
        let mut args = vec![
            "propose",
            "invariant",
            RETIRING,
            RETIRING_WORDS,
            "--amends",
            parts(&base).1,
            "--provenance",
            "run-2",
        ];
        for one in &given {
            args.extend(["--supersedes", one]);
        }
        let answer = place.json(&args);
        let log = place.log();
        assert_eq!(log.len(), entries + 1);
        let signed = place.last_signed();
        assert_eq!(signed["act"], "proposed");
        let written: Vec<Value> = claims
            .iter()
            .enumerate()
            .map(|(at, claim)| json!({"claim": claim, "reason": format!("Reason {at}.")}))
            .collect();
        assert_eq!(signed["claim"]["supersedes"], Value::Array(written));
        let listed: Vec<Value> = claims
            .iter()
            .enumerate()
            .map(|(at, claim)| {
                let (name, version) = parts(claim);
                json!({"claim": name, "version": version, "reason": format!("Reason {at}.")})
            })
            .collect();
        assert_eq!(answer["supersedes"], Value::Array(listed));
        for claim in &claims {
            assert_eq!(status(&place, claim), "accepted", "{claim}");
        }
    }

    #[test]
    fn a_reason_that_holds_an_equals_sign() {
        let place = Place::new();
        let (_, n1) = total(&place);
        place.json(&args(&[&format!("{n1}=total = payment, so it follows.")]));
        assert_eq!(
            place.last_signed()["claim"]["supersedes"],
            json!([{"claim": n1, "reason": "total = payment, so it follows."}])
        );
    }

    #[test]
    fn a_claim_named_two_times() {
        let place = Place::new();
        let (_, n1) = total(&place);
        let one = format!("{n1}=It follows.");
        let outcome = place.refused(&args(&[&one, &one]), "one time");
        assert!(outcome.stderr.contains(TOTAL), "{outcome:?}");
    }

    #[test]
    fn no_version_or_no_reason() {
        let place = Place::new();
        let (_, n1) = total(&place);
        for given in [format!("{TOTAL}=It follows."), n1] {
            place.refused(&args(&[&given]), "<name>@<version>=<reason>");
        }
    }

    #[test]
    fn one_claim_that_is_not_accepted() {
        let place = Place::new();
        let (ada, n1) = total(&place);
        let draft = place.of_shop("invariant", "a-draft", "A draft.", &[]);
        let third = place.of_shop("invariant", "a-third", "A third.", &[]);
        place.json(&["accept", &third, "--key", &ada]);
        let given = [&n1, &draft, &third].map(|claim| format!("{claim}=It follows."));
        let given: Vec<&str> = given.iter().map(String::as_str).collect();
        place.refused(&args(&given), "a-draft has no accepted version");
    }

    #[test]
    fn a_decision_that_follows_from_an_invariant() {
        let place = Place::new();
        let ada = place.made();
        let hand = place.of_shop(
            "decision",
            "refunds-are-checked-by-hand",
            "A person checks each refund.",
            &[],
        );
        place.json(&["accept", &hand, "--key", &ada]);
        let answer = place.json(&args(&[&format!("{hand}=It follows.")]));
        assert_eq!(answer["status"], "proposed");
    }

    #[test]
    fn supersedes_on_a_term() {
        let place = Place::new();
        let (_, n1) = total(&place);
        place.refused(
            &[
                "propose",
                "term",
                "refund",
                "Money given back.",
                "--repository",
                "shop",
                "--supersedes",
                &format!("{n1}=It follows."),
                "--provenance",
                "run-2",
            ],
            "only an invariant, a decision or an assumption is superseded",
        );
    }

    #[test]
    fn an_elaboration_as_the_origin() {
        let place = Place::new();
        let (_, n1) = total(&place);
        let one = format!("{n1}=It follows.");
        let mut args = args(&[&one]);
        args.extend(["--origin", "elaboration:shop/refunds"]);
        place.refused(
            &args,
            "a version that supersedes names no elaboration as its origin",
        );
    }
}

// The accept of a supersession takes each claim it names out of force.

mod accept {
    use super::super::support::{Place, RETIRING, RETIRING_WORDS};
    use super::{parts, queried, rules_of_shop, searched, status};

    #[test]
    fn one_accept_retires_three_claims() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let before = place.log();
        let signatures = place.keys.signatures();
        place.json(&["accept", &r1, "--key", &ada]);
        assert_eq!(place.keys.signatures(), signatures + 1);
        let log = place.log();
        assert_eq!(log.len(), before.len() + 1);
        assert_eq!(log.last().unwrap()["act"], "accepted");
        assert_eq!(status(&place, &r1), "accepted");
        for claim in &three {
            assert_eq!(status(&place, claim), "superseded", "{claim}");
            assert!(place.show(parts(claim).0)["accepted"].is_null(), "{claim}");
        }
        assert_eq!(queried(&place, "shop"), [RETIRING]);
        assert_eq!(searched(&place, &["refund"]), [RETIRING]);
        let rules = rules_of_shop(&place);
        assert!(rules.contains(RETIRING_WORDS), "{rules}");
        for claim in &three {
            assert!(!rules.contains(parts(claim).0), "{claim}: {rules}");
        }
        assert_eq!(place.json(&["verify"])["rebuilt"], serde_json::json!([]));
    }

    #[test]
    fn one_of_three_moved_on() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let (name, p1) = parts(&three[1]);
        let p2 = place.amended(name, "Each refund names one payment.", p1);
        place.accepted(name, &p2, &ada);
        let signatures = place.keys.signatures();
        place.refused(
            &["accept", &r1, "--key", &ada],
            &format!("{name}@{p2} is accepted"),
        );
        assert_eq!(place.keys.signatures(), signatures);
        assert_eq!(status(&place, &r1), "proposed");
        assert_eq!(status(&place, &three[0]), "accepted");
        assert_eq!(status(&place, &three[2]), "accepted");
    }

    #[test]
    fn two_versions_that_supersede_one_claim() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three[..2]);
        let o1 = place.of_shop(
            "invariant",
            "payments-own-refunds",
            "A payment owns its refunds.",
            &[
                "--supersedes",
                &format!("{}=It follows.", three[0]),
                "--supersedes",
                &format!("{}=It follows.", three[2]),
            ],
        );
        let signatures = place.keys.signatures();
        let outcome = place.refused(&["accept", &r1, &o1, "--key", &ada], &r1);
        for named in [o1.as_str(), parts(&three[0]).0] {
            assert!(outcome.stderr.contains(named), "{named}: {outcome:?}");
        }
        assert_eq!(place.keys.signatures(), signatures);
    }
}

// The person reads what a supersession takes out of force.

mod told {
    use super::super::support::{Place, RETIRED};
    use super::{
        at, billing_in_shop, parts, superseded_by_writers, BILLING, BILLING_WORDS, REASON, WRITERS,
    };
    use serde_json::{json, Value};

    #[test]
    fn the_accept_lists_the_claim_it_supersedes() {
        let place = Place::new();
        let (ada, b1) = billing_in_shop(&place);
        let w1 = superseded_by_writers(&place, &[])["version"]
            .as_str()
            .unwrap()
            .to_owned();
        let told = place.keys.told().len();
        let outcome = place.run(&["accept", &at(WRITERS, &w1), "--key", &ada, "--json"]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        let listed = place.keys.told()[told..].to_owned();
        assert!(
            listed.contains(&format!(
                "invariant {}, which supersedes 1 claim:\n    invariant {}: {REASON}\n",
                at(WRITERS, &w1),
                at(BILLING, &b1)
            )),
            "{listed}"
        );
        let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
        assert_eq!(answer["format"], "boom-accept/3");
        let superseded = json!([{"claim": BILLING, "version": b1, "reason": REASON}]);
        assert_eq!(answer["supersedes"], superseded);
        assert_eq!(answer["accepted"][0]["supersedes"], superseded);
        assert!(
            outcome
                .stderr
                .contains(&format!("and it superseded {}", at(BILLING, &b1))),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_superseded_claim_shown() {
        let place = Place::new();
        let (ada, b1) = billing_in_shop(&place);
        let w1 = superseded_by_writers(&place, &[])["version"]
            .as_str()
            .unwrap()
            .to_owned();
        place.accepted(WRITERS, &w1, &ada);
        let shown = place.show(BILLING);
        assert_eq!(shown["accepted"], Value::Null);
        assert_eq!(shown["versions"][0]["version"], b1.as_str());
        assert_eq!(shown["versions"][0]["status"], "superseded");
        assert_eq!(
            shown["superseded_by"],
            json!([{
                "claim": WRITERS,
                "version": w1,
                "status": "accepted",
                "meant": b1,
            }])
        );
        let words = place.run(&["show", BILLING]);
        assert!(
            words.stdout.contains(&format!(
                "superseded by:\n  {} accepted, on {}\n",
                at(WRITERS, &w1),
                at(BILLING, &b1)
            )),
            "{words:?}"
        );
    }

    #[test]
    fn a_version_that_supersedes_shown() {
        let place = Place::new();
        let (_, b1) = billing_in_shop(&place);
        let w1 = superseded_by_writers(&place, &[])["version"]
            .as_str()
            .unwrap()
            .to_owned();
        let shown = place.show(&at(WRITERS, &w1));
        assert_eq!(shown["supersedes"].as_array().unwrap().len(), 1);
        assert_eq!(shown["supersedes"][0]["claim"], BILLING);
        assert_eq!(shown["supersedes"][0]["version"], b1.as_str());
        assert_eq!(shown["supersedes"][0]["statement"], BILLING_WORDS);
        assert_eq!(shown["supersedes"][0]["reason"], REASON);
        let words = place.run(&["show", &at(WRITERS, &w1)]);
        assert!(
            words.stdout.contains(&format!(
                "supersedes: {}\n  {BILLING_WORDS}\n  reason: {REASON}\n",
                at(BILLING, &b1)
            )),
            "{words:?}"
        );
        assert_eq!(place.show(&at(BILLING, &b1))["supersedes"], json!([]));
    }

    #[test]
    fn three_claims_named_before_the_key_signs() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let told = place.keys.told().len();
        place.json(&["accept", &r1, "--key", &ada]);
        let told = place.keys.told()[told..].to_owned();
        let mut words = format!("invariant {r1}, which supersedes 3 claims:\n");
        for (claim, (kind, _, _, reason)) in three.iter().zip(RETIRED) {
            words.push_str(&format!("    {kind} {claim}: {reason}\n"));
        }
        assert!(told.contains(&words), "{words}\nin\n{told}");
    }

    #[test]
    fn the_batches_that_wait() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let words = place.run(&["accept", "--waiting"]).stdout;
        let mut expected = "  its accept takes 3 claims out of force:\n".to_owned();
        for (claim, (kind, _, _, reason)) in three.iter().zip(RETIRED) {
            expected.push_str(&format!(
                "    {kind} {claim}: {reason}\n      superseded by {r1}\n"
            ));
        }
        assert!(words.contains(&expected), "{expected}\nin\n{words}");
        let waiting = place.json(&["accept", "--waiting"]);
        assert_eq!(waiting["format"], "boom-waiting/1");
        let leaving: Vec<Value> = three
            .iter()
            .zip(RETIRED)
            .map(|(claim, (kind, name, statement, reason))| {
                json!({
                    "claim": name,
                    "version": parts(claim).1,
                    "kind": kind,
                    "statement": statement,
                    "reason": reason,
                    "by": r1,
                })
            })
            .collect();
        assert_eq!(
            waiting["batches"][0]["leaves_force"],
            Value::Array(leaving),
            "{waiting}"
        );
    }

    #[test]
    fn three_claims_shown() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let r1 = place.retiring(&three);
        let words = place.run(&["show", &r1]).stdout;
        let mut expected = String::new();
        for (claim, (_, _, statement, reason)) in three.iter().zip(RETIRED) {
            expected.push_str(&format!(
                "supersedes: {claim}\n  {statement}\n  reason: {reason}\n"
            ));
        }
        assert!(words.contains(&expected), "{expected}\nin\n{words}");
    }
}

// A name that left force comes back as a first version.

mod comes_back {
    use super::super::support::{Place, RETIRED, RETIRING};
    use super::{parts, queried, status};

    /// A store where `refund-within-payment@<r1>` took
    /// `no-refund-over-the-total@<n1>` out of force, with a draft that
    /// amended `<n1>` waiting where `draft`; gives ada's key, the two and
    /// the draft's version.
    fn left(place: &Place, draft: bool) -> (String, String, String, Option<String>) {
        let ada = place.made();
        let (kind, name, statement, _) = RETIRED[0];
        let n1 = place.of_shop(kind, name, statement, &[]);
        place.json(&["accept", &n1, "--key", &ada]);
        let n2 = draft.then(|| place.amended(name, "A refund has a limit.", parts(&n1).1));
        let r1 = place.retiring(std::slice::from_ref(&n1));
        place.json(&["accept", &r1, "--key", &ada]);
        assert_eq!(status(place, &n1), "superseded");
        (ada, n1, r1, n2)
    }

    const NAME: &str = RETIRED[0].1;
    const NEW_WORDS: &str = "The refunds of an order stop at its total.";

    #[test]
    fn a_first_version_of_a_name_that_left_force() {
        let place = Place::new();
        let (ada, n1, _, _) = left(&place, false);
        let m1 = place.of_shop("invariant", NAME, NEW_WORDS, &[]);
        place.json(&["accept", &m1, "--key", &ada]);
        assert_eq!(status(&place, &m1), "accepted");
        assert!(place.show(&m1)["base"].is_null());
        assert_eq!(status(&place, &n1), "superseded");
        let mut names = queried(&place, "shop");
        names.sort();
        assert_eq!(names, [NAME, RETIRING]);
    }

    /// The refusal of a version of `no-refund-over-the-total` that amends
    /// `base`, once `by` superseded it.
    fn refused(place: &Place, base: &str, by: &str) {
        let outcome = place.refused(
            &[
                "propose",
                "invariant",
                NAME,
                NEW_WORDS,
                "--amends",
                base,
                "--provenance",
                "run-2",
            ],
            "left force",
        );
        for words in [by, "with no --amends"] {
            assert!(outcome.stderr.contains(words), "{words}: {outcome:?}");
        }
    }

    #[test]
    fn an_amendment_of_a_claim_that_left_force() {
        let place = Place::new();
        let (_, n1, r1, _) = left(&place, false);
        refused(&place, parts(&n1).1, &r1);
    }

    #[test]
    fn a_draft_that_waited_when_its_claim_left_force() {
        let place = Place::new();
        let (_, _, r1, n2) = left(&place, true);
        refused(&place, &n2.unwrap(), &r1);
    }

    #[test]
    fn a_draft_of_the_first_version_that_comes_back() {
        let place = Place::new();
        let (ada, ..) = left(&place, false);
        let m1 = place.of_shop("invariant", NAME, NEW_WORDS, &[]);
        let m2 = place.amended(NAME, "An order's refunds stop at its total.", parts(&m1).1);
        place.accepted(NAME, &m2, &ada);
        assert_eq!(place.status(NAME, &m2), "accepted");
    }

    #[test]
    fn the_same_content_again() {
        let place = Place::new();
        let (_, n1, _, _) = left(&place, false);
        let outcome = place.refused(
            &[
                "propose",
                "invariant",
                NAME,
                RETIRED[0].2,
                "--repository",
                "shop",
                "--provenance",
                "run-2",
            ],
            &format!("{n1} left force"),
        );
        assert!(
            outcome.stderr.contains("a version of other content"),
            "{outcome:?}"
        );
    }
}

// What another program wrote, held to the rules of its rule set.

mod by_hand {
    use std::path::Path;

    use super::super::support::{self, Place, RETIRED, RETIRING, RETIRING_WORDS};
    use super::{parts, status};
    use boom::claim::{Kind, Proposal, Supersedes, Supersession};
    use boom::entry::{Act, Actor, Entry, Event, Named};
    use serde_json::Value;

    /// An agent's proposal of the invariant `name` of rule set `rules`,
    /// amending `base` where there is one, that supersedes `supersedes`.
    fn proposal(
        name: &str,
        statement: &str,
        base: Option<&str>,
        supersedes: Option<Supersedes>,
        rules: u32,
    ) -> Entry {
        let mut claim = Proposal::new(
            Kind::Invariant,
            name,
            statement,
            Vec::new(),
            None,
            base.map(str::to_owned),
            None,
        );
        claim.supersedes = supersedes;
        claim.version = claim.fingerprint(None);
        Entry {
            at: 1_763_424_600,
            rules,
            read: None,
            actor: Actor::Agent {
                provenance: "another-program".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(claim),
                imported: None,
                attach: None,
                correlation: None,
            },
        }
    }

    /// `<name>@<version>` of the version that `entry` proposes.
    fn version_of(entry: &Entry) -> String {
        let Act::Proposed { claim, .. } = &entry.act else {
            panic!("{entry:?} is no proposal")
        };
        format!("{}@{}", claim.name, claim.version)
    }

    /// Commits `entry` as the event `name`, giving it as `boom log` does.
    fn committed(place: &Place, name: &str, entry: &Entry) -> Value {
        let mut event = Event::of(&entry.signed_part(), None, &[]);
        event.name = name.to_owned();
        place.commit_by_hand(&[event]);
        place.log().pop().unwrap()
    }

    /// Commits ada's accept of `claims`, each `<name>@<version>`, of rule
    /// set `rules`, signed with `key`, giving it as `boom log` does.
    fn accepted(place: &Place, key: &str, claims: &[&str], rules: u32) -> Value {
        let versions: Vec<Named> = claims
            .iter()
            .map(|claim| {
                let (name, version) = parts(claim);
                Named {
                    name: name.to_owned(),
                    version: version.to_owned(),
                }
            })
            .collect();
        let entry = Entry {
            rules,
            act: Act::Accepted { versions },
            ..support::accept_entry("ada", RETIRING, "000000000000")
        };
        place.append_by_hand(&entry, Some(Path::new(key)));
        place.log().pop().unwrap()
    }

    fn follows(claim: &str) -> Supersession {
        Supersession {
            claim: claim.to_owned(),
            reason: Some("It follows.".to_owned()),
        }
    }

    fn counts_for_nothing(logged: &Value, words: &str) {
        assert_eq!(logged["counted"], false, "{logged}");
        let reason = logged["reason"].as_str().unwrap();
        assert!(reason.contains(words), "{words}: {reason}");
    }

    #[test]
    fn a_list_of_rule_set_15() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let list = Supersedes::List(vec![follows(&three[0]), follows(&three[1])]);
        let entry = proposal(RETIRING, RETIRING_WORDS, None, Some(list), 15);
        let logged = committed(&place, "v8.Proposed", &entry);
        counts_for_nothing(
            &logged,
            "a list of superseded claims comes with rule set 16",
        );
    }

    #[test]
    fn one_claim_outside_a_list_of_rule_set_16() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let one = Supersedes::One(follows(&three[0]));
        let entry = proposal(RETIRING, RETIRING_WORDS, None, Some(one), 16);
        let logged = committed(&place, "v1.Proposed", &entry);
        counts_for_nothing(&logged, "rule set 16 names superseded claims in a list");
    }

    /// The narrative `refunds-end-to-end`, which includes
    /// `no-refund-over-the-total@<n1>` and the version that supersedes it;
    /// gives ada's key and the three.
    fn a_narrative_of_both(place: &Place) -> (String, String, String, String) {
        let ada = place.made();
        let (kind, name, statement, _) = RETIRED[0];
        let n1 = place.of_shop(kind, name, statement, &[]);
        place.json(&["accept", &n1, "--key", &ada]);
        let r1 = place.retiring(std::slice::from_ref(&n1));
        let answer = place.narrative(
            "refunds-end-to-end",
            "Refunds, end to end",
            support::NARRATIVE,
            &["--includes", &n1, "--includes", &r1],
        );
        let e1 = format!("refunds-end-to-end@{}", answer["version"].as_str().unwrap());
        (ada, n1, r1, e1)
    }

    #[test]
    fn a_narrative_accepted_under_rule_set_15() {
        let place = Place::new();
        let (ada, n1, r1, e1) = a_narrative_of_both(&place);
        let logged = accepted(&place, &ada, &[&e1, &r1], 15);
        assert_eq!(logged["counted"], true, "{logged}");
        assert_eq!(status(&place, &n1), "superseded");
    }

    #[test]
    fn another_programs_accept() {
        let place = Place::new();
        let (ada, n1, r1, e1) = a_narrative_of_both(&place);
        let logged = accepted(&place, &ada, &[&e1, &r1], 16);
        counts_for_nothing(&logged, &n1);
        assert_eq!(status(&place, &n1), "accepted");
    }

    #[test]
    fn an_amendment_of_rule_set_15() {
        let place = Place::new();
        let (ada, n1, r1, _) = a_narrative_of_both(&place);
        place.json(&["accept", &r1, "--key", &ada]);
        let (name, version) = parts(&n1);
        let entry = proposal(name, "A refund has a limit.", Some(version), None, 15);
        let logged = committed(&place, "v1.Proposed", &entry);
        assert_eq!(logged["counted"], true, "{logged}");
        assert_eq!(status(&place, &version_of(&entry)), "proposed");
    }

    #[test]
    fn a_supersession_that_an_older_boom_wrote() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let one = Supersedes::One(Supersession {
            claim: three[0].clone(),
            reason: None,
        });
        let entry = proposal(RETIRING, RETIRING_WORDS, None, Some(one), 15);
        let r1 = version_of(&entry);
        let logged = committed(&place, "v1.Proposed", &entry);
        assert_eq!(logged["counted"], true, "{logged}");
        assert_eq!(status(&place, &r1), "proposed");
        place.json(&["accept", &r1, "--key", &ada]);
        assert_eq!(place.log().pop().unwrap()["counted"], true);
        assert_eq!(status(&place, &r1), "accepted");
        assert_eq!(status(&place, &three[0]), "superseded");
    }

    /// A supersession and its accept, both of rule set 15 and each with the
    /// form of that day, read as before: the claim is superseded, and `boom
    /// show` gives the one claim with its reason.
    #[test]
    fn a_claim_replaced_under_rule_set_15() {
        let place = Place::new();
        let ada = place.made();
        let three = place.three_of_shop(&ada);
        let entry = proposal(
            RETIRING,
            RETIRING_WORDS,
            None,
            Some(Supersedes::One(follows(&three[0]))),
            15,
        );
        let r1 = version_of(&entry);
        let logged = committed(&place, "v1.Proposed", &entry);
        assert_eq!(logged["counted"], true, "{logged}");
        let logged = accepted(&place, &ada, &[&r1], 15);
        assert_eq!(logged["counted"], true, "{logged}");
        assert_eq!(logged["rules"], 15, "{logged}");
        assert_eq!(status(&place, &r1), "accepted");
        assert_eq!(status(&place, &three[0]), "superseded");
        assert_eq!(status(&place, &three[1]), "accepted");
        let (name, version) = parts(&three[0]);
        let shown = place.show(&r1);
        let supersedes = shown["supersedes"].as_array().unwrap();
        assert_eq!(supersedes.len(), 1, "{shown}");
        assert_eq!(supersedes[0]["claim"], name);
        assert_eq!(supersedes[0]["version"], version);
        assert_eq!(supersedes[0]["reason"], "It follows.");
        assert_eq!(place.json(&["verify"])["rebuilt"], Value::Array(Vec::new()));
    }
}
