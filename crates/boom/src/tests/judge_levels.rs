//! The levels that Boom's judge gives: the whole system, each repository
//! and each context of a repository, each with the invariants, the
//! decisions, the assumptions and the terms that bind it
//! (booms-judge-crate-gives-each-level-with-the-claims-that-bind-it).

use super::support;

use boom_judge::view::{self, Level, LevelClaim};
use serde_json::json;
use support::Place;

const SHOP_REMOTE: &str = support::SHOP_REMOTE;
const TILL_REMOTE: &str = "git@github.com:example/till.git";
const ONE_LOG: &str = "a-store-keeps-one-log";
const ONE_LOG_WORDS: &str = "A store keeps one log.";
const MONEY: &str = "money-is-an-integer";
const MONEY_WORDS: &str = "Money is an integer of cents.";
const BILLING: &str = "billing";
const BILLING_WORDS: &str = "Billing issues the invoices.";
const BILLING_GLOB: &str = "shop:src/billing/**";
const INVOICES: &str = "invoices-never-change";
const INVOICES_WORDS: &str = "An invoice never changes once issued.";

/// An agent's proposal of a version of `kind` `name` with `extra`, a
/// decision with a body, giving its version.
fn proposed(place: &Place, kind: &str, name: &str, statement: &str, extra: &[&str]) -> String {
    let body = place.decision_body();
    let mut args = vec!["propose", kind, name, statement];
    if kind == "decision" {
        args.extend(["--body", &body]);
    }
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    place.json(&args)["version"].as_str().unwrap().to_owned()
}

/// An agent's proposal of `kind` `name` with `extra`, which ada accepts
/// with `ada`, giving its version.
fn accepted(
    place: &Place,
    ada: &str,
    kind: &str,
    name: &str,
    statement: &str,
    extra: &[&str],
) -> String {
    let version = proposed(place, kind, name, statement, extra);
    place.accepted(name, &version, ada);
    version
}

/// The context `name` with `globs`, which ada accepts, giving its version.
fn context(place: &Place, ada: &str, name: &str, statement: &str, globs: &[&str]) -> String {
    let mut extra = Vec::new();
    for glob in globs {
        extra.extend(["--path", *glob]);
    }
    accepted(place, ada, "context", name, statement, &extra)
}

/// The judge's levels of the place's store, read through
/// `view::levels_of`.
fn levels(place: &Place) -> Vec<Level> {
    place.opened().read(view::levels_of).unwrap()
}

/// The ids of `levels`, in order.
fn ids(levels: &[Level]) -> Vec<String> {
    levels.iter().map(|level| level.level.id()).collect()
}

/// The level `id` of `levels`.
fn level<'a>(levels: &'a [Level], id: &str) -> &'a Level {
    levels
        .iter()
        .find(|level| level.level.id() == id)
        .unwrap_or_else(|| panic!("no level {id} in {:?}", ids(levels)))
}

/// The names of the claims of `claims`, in order.
fn names(claims: &[LevelClaim]) -> Vec<&str> {
    claims.iter().map(|claim| claim.claim.as_str()).collect()
}

/// The ids of the levels of `levels` whose accepted versions give `name`.
fn giving(levels: &[Level], name: &str) -> Vec<String> {
    levels
        .iter()
        .filter(|level| level.accepted.iter().any(|claim| claim.claim == name))
        .map(|level| level.level.id())
        .collect()
}

/// The store of three levels: `shop` registered, the invariant
/// `a-store-keeps-one-log` of the whole system, the decision
/// `money-is-an-integer` of `shop`, the context `billing` of `shop`, and
/// the invariant `invoices-never-change` that binds it, each accepted. It
/// gives ada's key.
fn three_levels_store(place: &Place) -> String {
    let ada = place.made();
    place.repo_added(&ada, "shop", SHOP_REMOTE);
    accepted(place, &ada, "invariant", ONE_LOG, ONE_LOG_WORDS, &[]);
    accepted(
        place,
        &ada,
        "decision",
        MONEY,
        MONEY_WORDS,
        &["--repository", "shop"],
    );
    context(place, &ada, BILLING, BILLING_WORDS, &[BILLING_GLOB]);
    accepted(
        place,
        &ada,
        "invariant",
        INVOICES,
        INVOICES_WORDS,
        &["--context", BILLING],
    );
    ada
}

// The judge gives each level with the claims that bind it

#[test]
fn three_levels() {
    let place = Place::new();
    three_levels_store(&place);
    let levels = levels(&place);
    assert_eq!(ids(&levels), ["system", "shop", "shop/billing"]);
    assert_eq!(names(&level(&levels, "system").accepted), [ONE_LOG]);
    assert_eq!(names(&level(&levels, "shop").accepted), [MONEY]);
    assert_eq!(names(&level(&levels, "shop/billing").accepted), [INVOICES]);
    assert_eq!(giving(&levels, INVOICES), ["shop/billing"]);
}

#[test]
fn a_registered_repository_with_no_claim() {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "till", TILL_REMOTE);
    let levels = levels(&place);
    assert_eq!(ids(&levels), ["system", "till"]);
    let till = level(&levels, "till");
    assert!(till.accepted.is_empty(), "{till:?}");
    assert!(till.proposed.is_empty(), "{till:?}");
    assert_eq!(till.context, None);
}

#[test]
fn a_proposed_version_apart() {
    let place = Place::new();
    let ada = place.made();
    let first = accepted(
        &place,
        &ada,
        "invariant",
        "amounts-in-cents",
        "Every amount is in cents.",
        &["--repository", "shop"],
    );
    let next = proposed(
        &place,
        "invariant",
        "amounts-in-cents",
        "Every amount is a whole number of cents.",
        &["--repository", "shop", "--amends", &first],
    );
    let levels = levels(&place);
    let shop = level(&levels, "shop");
    let versions = |claims: &[LevelClaim]| -> Vec<(String, String)> {
        claims
            .iter()
            .map(|claim| (claim.claim.clone(), claim.version.clone()))
            .collect()
    };
    assert_eq!(
        versions(&shop.accepted),
        [("amounts-in-cents".to_owned(), first)]
    );
    assert_eq!(
        versions(&shop.proposed),
        [("amounts-in-cents".to_owned(), next)]
    );
}

#[test]
fn no_claim_of_another_kind() {
    let place = Place::new();
    let ada = place.made();
    context(&place, &ada, BILLING, BILLING_WORDS, &[BILLING_GLOB]);
    let file = place.file("story.md", support::NARRATIVE);
    let story = place.json(&[
        "propose",
        "narrative",
        "boom-end-to-end",
        "Boom, end to end",
        "--body",
        &file,
        "--system",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("boom-end-to-end", &story, &ada);
    let outline = place.json(&[
        "propose",
        "outline",
        "the-design-book",
        "The design book",
        "--view",
        "book",
        "--narrative",
        "boom-end-to-end",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("the-design-book", &outline, &ada);
    let levels = levels(&place);
    assert_eq!(ids(&levels), ["system", "shop", "shop/billing"]);
    for level in &levels {
        assert!(level.accepted.is_empty(), "{level:?}");
        assert!(level.proposed.is_empty(), "{level:?}");
    }
    assert_eq!(
        level(&levels, "shop/billing")
            .context
            .as_ref()
            .map(|context| context.name.as_str()),
        Some(BILLING)
    );
}

// The judge places a version at each level that it binds

#[test]
fn a_claim_that_binds_two_repositories() {
    let place = Place::new();
    let ada = place.made();
    accepted(
        &place,
        &ada,
        "decision",
        "prices-are-shown-with-tax",
        "Prices are shown with their tax.",
        &["--repository", "shop", "--repository", "till"],
    );
    let levels = levels(&place);
    assert_eq!(
        giving(&levels, "prices-are-shown-with-tax"),
        ["shop", "till"]
    );
}

#[test]
fn a_context_of_two_repositories() {
    let place = Place::new();
    let ada = place.made();
    context(
        &place,
        &ada,
        "ledger",
        "The ledger keeps the entries.",
        &["shop:src/ledger/**", "till:src/ledger/**"],
    );
    accepted(
        &place,
        &ada,
        "invariant",
        "entries-balance",
        "The entries of a ledger balance.",
        &["--context", "ledger"],
    );
    let levels = levels(&place);
    assert_eq!(
        ids(&levels),
        ["system", "shop", "shop/ledger", "till", "till/ledger"]
    );
    assert_eq!(
        giving(&levels, "entries-balance"),
        ["shop/ledger", "till/ledger"]
    );
}

#[test]
fn a_version_of_a_repository_and_a_context() {
    let place = Place::new();
    let ada = place.made();
    context(&place, &ada, BILLING, BILLING_WORDS, &[BILLING_GLOB]);
    accepted(
        &place,
        &ada,
        "invariant",
        "refunds-name-their-payment",
        "A refund names its payment.",
        &["--repository", "shop", "--context", BILLING],
    );
    let levels = levels(&place);
    assert_eq!(
        giving(&levels, "refunds-name-their-payment"),
        ["shop", "shop/billing"]
    );
}

// A level as JSON

/// The judge's levels of the place's store as JSON.
fn levels_json(place: &Place) -> Vec<serde_json::Value> {
    levels(place).iter().map(Level::json).collect()
}

#[test]
fn the_whole_system_as_json() {
    let place = Place::new();
    let ada = place.made();
    let version = accepted(&place, &ada, "invariant", ONE_LOG, ONE_LOG_WORDS, &[]);
    let levels = levels_json(&place);
    assert_eq!(
        levels[0],
        json!({
            "level": "system",
            "repository": null,
            "context": null,
            "accepted": [{
                "claim": ONE_LOG,
                "kind": "invariant",
                "version": version,
                "statement": ONE_LOG_WORDS,
                "narratives": [],
                "open_notes": 0,
            }],
            "proposed": [],
        })
    );
}

#[test]
fn a_contexts_level_as_json() {
    let place = Place::new();
    let ada = place.made();
    let version = context(&place, &ada, BILLING, BILLING_WORDS, &[BILLING_GLOB]);
    let levels = levels_json(&place);
    let billing = levels
        .iter()
        .find(|level| level["level"] == "shop/billing")
        .unwrap();
    assert_eq!(billing["repository"], "shop");
    assert_eq!(
        billing["context"],
        json!({
            "name": BILLING,
            "version": version,
            "status": "accepted",
            "statement": BILLING_WORDS,
            "globs": [BILLING_GLOB],
        })
    );
}

// A level's claim gives the narratives that include it and its open notes

/// The claim `name` among the accepted versions of `levels`.
fn claim_of<'a>(levels: &'a [Level], name: &str) -> &'a LevelClaim {
    levels
        .iter()
        .flat_map(|level| &level.accepted)
        .find(|claim| claim.claim == name)
        .unwrap_or_else(|| panic!("no level gives {name}"))
}

#[test]
fn a_claim_that_a_narrative_includes() {
    let place = Place::new();
    let ada = place.made();
    accepted(&place, &ada, "invariant", ONE_LOG, ONE_LOG_WORDS, &[]);
    accepted(
        &place,
        &ada,
        "invariant",
        "persons-sign-their-acts",
        "A person signs each of their acts.",
        &[],
    );
    let story = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &["--system", "--includes", ONE_LOG],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    place.accepted("boom-end-to-end", &story, &ada);
    let levels = levels(&place);
    assert_eq!(claim_of(&levels, ONE_LOG).narratives, ["boom-end-to-end"]);
    assert!(
        claim_of(&levels, "persons-sign-their-acts")
            .narratives
            .is_empty(),
        "{levels:?}"
    );
}

#[test]
fn a_claims_open_notes() {
    let place = Place::new();
    let ada = place.made();
    let first = accepted(
        &place,
        &ada,
        "decision",
        MONEY,
        MONEY_WORDS,
        &["--repository", "shop"],
    );
    let note = place.noted(&format!("{MONEY}@{first}"), 0, "Say which currency.")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(claim_of(&levels(&place), MONEY).open_notes, 1);
    let answers = format!("{note}=Named the currency.");
    accepted(
        &place,
        &ada,
        "decision",
        MONEY,
        "Money is an integer of the currency's cents.",
        &[
            "--repository",
            "shop",
            "--amends",
            &first,
            "--answers",
            &answers,
        ],
    );
    assert_eq!(claim_of(&levels(&place), MONEY).open_notes, 0);
}
