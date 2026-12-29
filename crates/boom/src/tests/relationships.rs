//! Relationships: a claim that says how two contexts relate, its pattern,
//! its two equals or its sides with their roles, and the terms that cross
//! it, from its proposal to each view that gives it
//! (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind).

use super::support;

use serde_json::{json, Value};
use support::{Place, SHOP_REMOTE};

const CONFORMS: &str = "checkout-conforms-to-catalog";
const ORDERS: &str = "catalog-reads-the-orders";
const WHY: &str = "The team of one takes the words of the other as they are.";
const CONFORMIST: &[&str] = &[
    "--pattern",
    "conformist",
    "--upstream",
    "catalog",
    "--downstream",
    "checkout",
];
/// The same two contexts in the other direction.
const TURNED: &[&str] = &[
    "--pattern",
    "conformist",
    "--upstream",
    "checkout",
    "--downstream",
    "catalog",
];
const KERNEL: &[&str] = &[
    "--pattern",
    "shared_kernel",
    "--between",
    "catalog",
    "--between",
    "checkout",
];

/// The version of an answer.
fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The proposal of `kind` `name` with `extra`, giving its version.
fn claim(place: &Place, kind: &str, name: &str, words: &str, extra: &[&str]) -> String {
    let mut args = vec!["propose", kind, name, words];
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    version(&place.json(&args))
}

/// The proposal of the context `name` of `shop`, `src/<name>/**`.
fn context(place: &Place, name: &str) -> String {
    let glob = format!("shop:src/{name}/**");
    claim(
        place,
        "context",
        name,
        "It owns its part.",
        &["--path", &glob],
    )
}

/// The term `name` of `repository`, which `ada` accepts.
fn term(place: &Place, ada: &str, name: &str, repository: &str) -> String {
    let version = claim(
        place,
        "term",
        name,
        "A word of the shop.",
        &["--repository", repository],
    );
    place.accepted(name, &version, ada);
    version
}

/// A store of ada's with the contexts `catalog` and `checkout` of `shop`
/// accepted, giving ada's key.
pub(super) fn two_contexts(place: &Place) -> String {
    let ada = place.made();
    for name in ["catalog", "checkout"] {
        let version = context(place, name);
        place.accepted(name, &version, &ada);
    }
    ada
}

/// The store of [`two_contexts`] with the terms `price`, `money` and
/// `order-placed` of `shop` accepted.
fn with_terms(place: &Place) -> String {
    let ada = two_contexts(place);
    for name in ["price", "money", "order-placed"] {
        term(place, &ada, name, "shop");
    }
    ada
}

/// The arguments of the proposal of the relationship `name` with `extra`.
fn proposing<'a>(name: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["propose", "relationship", name, WHY];
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    args
}

/// An agent's proposal of the relationship `name`, `checkout` conforming to
/// `catalog` where `extra` names no pattern, giving its answer.
pub(super) fn proposed(place: &Place, name: &str, extra: &[&str]) -> Value {
    let mut all = Vec::new();
    if !extra.contains(&"--pattern") {
        all.extend(CONFORMIST);
    }
    all.extend(extra);
    place.json(&proposing(name, &all))
}

/// Asserts that boom refuses the relationship `name` with `extra`, saying
/// `words`, and appends nothing.
fn refused(place: &Place, name: &str, extra: &[&str], words: &str) {
    place.refused(&proposing(name, extra), words);
}

/// The relationship of [`proposed`], accepted by ada, giving its version.
fn accepted(place: &Place, ada: &str, name: &str, extra: &[&str]) -> String {
    let version = version(&proposed(place, name, extra));
    place.accepted(name, &version, ada);
    version
}

/// `<flags> --term <term>=<context>`.
fn crossed<'a>(flags: &[&'a str], term: &'a str) -> Vec<&'a str> {
    let mut all = flags.to_vec();
    all.extend(["--term", term]);
    all
}

/// The version of `name` that is accepted.
fn standing(place: &Place, name: &str) -> String {
    place.show(name)["accepted"].as_str().unwrap().to_owned()
}

/// `<name>@<version>` of the accepted version of `name`.
fn at(place: &Place, name: &str) -> String {
    format!("{name}@{}", standing(place, name))
}

/// What the last entry's claim holds.
fn last_claim(place: &Place) -> Value {
    place.last_signed()["claim"].clone()
}

/// A second version of the context `name`, accepted by ada.
fn context_amended(place: &Place, ada: &str, name: &str) -> String {
    let base = standing(place, name);
    let glob = format!("shop:src/{name}/**");
    let version = claim(
        place,
        "context",
        name,
        "It owns its part, and no more.",
        &["--path", &glob, "--amends", &base],
    );
    place.accepted(name, &version, ada);
    version
}

/// The context `name` of `repository`, accepted by ada.
fn context_of(place: &Place, ada: &str, name: &str, repository: &str) -> String {
    let glob = format!("{repository}:src/{name}/**");
    let version = claim(
        place,
        "context",
        name,
        "It owns its part.",
        &["--path", &glob],
    );
    place.accepted(name, &version, ada);
    version
}

mod propose {
    use super::*;

    const PATTERNS: [&str; 7] = [
        "partnership",
        "shared_kernel",
        "customer_supplier",
        "conformist",
        "anticorruption_layer",
        "open_host_service",
        "published_language",
    ];

    #[test]
    fn a_relationship_with_no_pattern() {
        let place = Place::new();
        two_contexts(&place);
        let sides = ["--upstream", "catalog", "--downstream", "checkout"];
        for pattern in PATTERNS {
            refused(&place, CONFORMS, &sides, pattern);
        }
    }

    #[test]
    fn separate_ways() {
        let place = Place::new();
        two_contexts(&place);
        let extra = [
            "--pattern",
            "separate_ways",
            "--upstream",
            "catalog",
            "--downstream",
            "checkout",
        ];
        for pattern in PATTERNS {
            refused(&place, CONFORMS, &extra, pattern);
        }
    }

    #[test]
    fn a_pattern_on_an_invariant() {
        let place = Place::new();
        two_contexts(&place);
        place.refused(
            &[
                "propose",
                "invariant",
                "money-has-currency",
                "Every amount names its currency.",
                "--pattern",
                "conformist",
                "--provenance",
                "run-1",
            ],
            "only a relationship names a pattern",
        );
    }

    #[test]
    fn a_shared_kernel_proposed() {
        let place = Place::new();
        let ada = two_contexts(&place);
        context_of(&place, &ada, "core-utils", "shop");
        proposed(
            &place,
            "checkout-and-core-utils-share-money",
            &[
                "--pattern",
                "shared_kernel",
                "--between",
                "core-utils",
                "--between",
                "checkout",
            ],
        );
        assert_eq!(
            last_claim(&place)["relationship"],
            json!({
                "pattern": "shared_kernel",
                "contexts": [at(&place, "checkout"), at(&place, "core-utils")],
            })
        );
    }

    #[test]
    fn two_equals_in_the_other_order() {
        let place = Place::new();
        two_contexts(&place);
        let first = proposed(&place, "they-share-money", KERNEL);
        let before = place.log();
        let second = proposed(
            &place,
            "they-share-money",
            &[
                "--pattern",
                "shared_kernel",
                "--between",
                "checkout",
                "--between",
                "catalog",
            ],
        );
        assert_eq!(first["version"], second["version"]);
        assert_eq!(place.log(), before);
    }

    /// The context and the relationship that the plugin's guide to context
    /// maps gives whole, with the values of its two commands.
    #[test]
    fn the_guides_context_and_relationship() {
        const OFFERS: &str = "**It offers its neighbours:**\n- each claim at its version\n- the rules for a file\n- what does not hold\n- the words of each context\n\n**It leaves to them:**\n- the plan to Rollway\n- the work to Flume\n- the requirements of a gate to the policy\n";
        let place = Place::new();
        place.made();
        let body = place.file("boom.md", OFFERS);
        claim(
            &place,
            "context",
            "boom",
            "Boom keeps the claims that people accept, with their versions and their words. It says which of them hold in each repository.",
            &["--body", &body, "--path", "boom:**"],
        );
        assert_eq!(last_claim(&place)["paths"], json!(["boom:**"]));
        claim(
            &place,
            "context",
            "rollway",
            "Rollway plans the work. It turns claims that do not hold into proposals of bolts and units, keeps their order, and records a person's yes to each.",
            &["--path", "rollway:**"],
        );
        claim(
            &place,
            "context",
            "flume",
            "Flume runs agents. Each works in a place of its own, stage by stage, on the accounts and streams of its host.",
            &["--path", "flume:**"],
        );
        claim(
            &place,
            "term",
            "kind",
            "A named simple kind or statechart kind, at a version, that says how flume works a place.",
            &["--context", "flume"],
        );
        let name = "rollway-translates-what-flume-runs";
        let relating = claim(
            &place,
            "relationship",
            name,
            "Flume runs work for any caller and learns no word of planning, and Rollway keeps its own model of the work.",
            &[
                "--pattern",
                "open_host_service",
                "--upstream",
                "flume",
                "--upstream-role",
                "published_language",
                "--downstream",
                "rollway",
                "--downstream-role",
                "anticorruption_layer",
                "--term",
                "kind=flume",
            ],
        );
        assert_eq!(
            place.show(&format!("{name}@{relating}"))["line"],
            "flume -> rollway: open host service; flume offers a published language; rollway keeps an anticorruption layer; kind crosses, flume defines it"
        );
    }

    #[test]
    fn equals_with_a_side() {
        let place = Place::new();
        two_contexts(&place);
        refused(
            &place,
            CONFORMS,
            &[
                "--pattern",
                "partnership",
                "--upstream",
                "catalog",
                "--downstream",
                "checkout",
            ],
            "a partnership joins two equals, each named with --between",
        );
    }

    #[test]
    fn an_upstream_and_a_downstream_context() {
        let place = Place::new();
        two_contexts(&place);
        proposed(&place, CONFORMS, &[]);
        let relationship = &last_claim(&place)["relationship"];
        assert_eq!(relationship["pattern"], "conformist");
        assert_eq!(relationship["upstream"]["context"], at(&place, "catalog"));
        assert_eq!(
            relationship["downstream"]["context"],
            at(&place, "checkout")
        );
        assert_eq!(relationship.get("contexts"), None);
    }

    #[test]
    fn no_downstream_context() {
        let place = Place::new();
        two_contexts(&place);
        refused(
            &place,
            CONFORMS,
            &["--pattern", "conformist", "--upstream", "catalog"],
            "names no downstream context",
        );
    }

    /// The roles of each side that the last entry holds.
    fn roles(place: &Place) -> (Value, Value) {
        let relationship = &last_claim(place)["relationship"];
        (
            relationship["upstream"]["roles"].clone(),
            relationship["downstream"]["roles"].clone(),
        )
    }

    #[test]
    fn the_role_of_the_pattern() {
        let place = Place::new();
        two_contexts(&place);
        proposed(
            &place,
            CONFORMS,
            &[
                "--pattern",
                "open_host_service",
                "--upstream",
                "catalog",
                "--upstream-role",
                "published_language",
                "--downstream",
                "checkout",
                "--downstream-role",
                "conformist",
            ],
        );
        assert_eq!(
            roles(&place),
            (
                json!(["open_host_service", "published_language"]),
                json!(["conformist"])
            )
        );
    }

    #[test]
    fn a_customer_and_a_supplier() {
        let place = Place::new();
        let ada = two_contexts(&place);
        context_of(&place, &ada, "shipping", "shop");
        proposed(
            &place,
            "shipping-is-a-customer-of-checkout",
            &[
                "--pattern",
                "customer_supplier",
                "--upstream",
                "checkout",
                "--downstream",
                "shipping",
            ],
        );
        assert_eq!(roles(&place), (json!(["supplier"]), json!(["customer"])));
    }

    #[test]
    fn a_downstream_side_with_no_role() {
        let place = Place::new();
        two_contexts(&place);
        refused(
            &place,
            CONFORMS,
            &[
                "--pattern",
                "published_language",
                "--upstream",
                "catalog",
                "--downstream",
                "checkout",
            ],
            "customer, conformist or anticorruption_layer",
        );
    }

    #[test]
    fn equal_content_in_another_order_of_roles() {
        let place = Place::new();
        two_contexts(&place);
        let with = |one: &str, other: &str| {
            let mut extra = CONFORMIST.to_vec();
            extra.extend(["--upstream-role", one, "--upstream-role", other]);
            version(&proposed(&place, CONFORMS, &extra))
        };
        assert_eq!(
            with("supplier", "published_language"),
            with("published_language", "supplier")
        );
    }

    /// The flags of `checkout` conforming to `upstream`.
    fn of(upstream: &str) -> Vec<&str> {
        vec![
            "--pattern",
            "conformist",
            "--upstream",
            upstream,
            "--downstream",
            "checkout",
        ]
    }

    #[test]
    fn a_context_that_the_store_does_not_hold() {
        let place = Place::new();
        two_contexts(&place);
        refused(
            &place,
            CONFORMS,
            &of("catalogue"),
            "no claim has the name catalogue",
        );
    }

    #[test]
    fn a_name_of_another_kind() {
        let place = Place::new();
        two_contexts(&place);
        place.proposed("money-has-currency", "Every amount names its currency.");
        refused(
            &place,
            CONFORMS,
            &of("money-has-currency"),
            "money-has-currency is not a context",
        );
    }

    #[test]
    fn a_rejected_context() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let returns = context(&place, "returns");
        let named = format!("returns@{returns}");
        place.json(&["reject", &named, "--reason", "Not yet.", "--key", &ada]);
        refused(
            &place,
            CONFORMS,
            &of("returns"),
            &format!("{named} is rejected"),
        );
    }

    #[test]
    fn one_context_two_times() {
        let place = Place::new();
        two_contexts(&place);
        refused(
            &place,
            CONFORMS,
            &of("checkout"),
            "a relationship joins two contexts",
        );
    }

    #[test]
    fn two_contexts_that_wait() {
        let place = Place::new();
        place.made();
        context(&place, "catalog");
        context(&place, "checkout");
        let version = version(&proposed(&place, CONFORMS, &[]));
        assert_eq!(place.status(CONFORMS, &version), "proposed");
    }

    #[test]
    fn contexts_of_two_repositories() {
        let place = Place::new();
        let ada = two_contexts(&place);
        context_of(&place, &ada, "ledger", "books");
        proposed(
            &place,
            "ledger-conforms-to-catalog",
            &[
                "--pattern",
                "conformist",
                "--upstream",
                "catalog",
                "--downstream",
                "ledger",
            ],
        );
        let attach = &place.last_signed()["attach"];
        assert_eq!(attach["repositories"], json!(["books", "shop"]));
        assert!(
            attach["contexts"].as_array().is_none_or(Vec::is_empty),
            "{attach}"
        );
    }

    #[test]
    fn a_relationship_with_a_repository_named() {
        let place = Place::new();
        two_contexts(&place);
        for binding in [
            &["--repository", "shop"][..],
            &["--system"],
            &["--context", "catalog"],
        ] {
            let mut extra = CONFORMIST.to_vec();
            extra.extend(binding);
            refused(
                &place,
                CONFORMS,
                &extra,
                "a relationship binds the repositories of its two contexts",
            );
        }
    }

    #[test]
    fn a_term_that_crosses() {
        let place = Place::new();
        with_terms(&place);
        proposed(&place, CONFORMS, &["--term", "price=catalog"]);
        assert_eq!(
            last_claim(&place)["relationship"]["terms"],
            json!([{"term": at(&place, "price"), "context": at(&place, "catalog")}])
        );
    }

    #[test]
    fn a_term_defined_by_a_third_context() {
        let place = Place::new();
        let ada = with_terms(&place);
        context_of(&place, &ada, "shipping", "shop");
        refused(
            &place,
            CONFORMS,
            &crossed(CONFORMIST, "price=shipping"),
            "shipping is neither of the relationship's contexts",
        );
    }

    #[test]
    fn a_word_that_is_no_term() {
        let place = Place::new();
        two_contexts(&place);
        place.proposed("money-has-currency", "Every amount names its currency.");
        refused(
            &place,
            CONFORMS,
            &crossed(CONFORMIST, "money-has-currency=catalog"),
            "money-has-currency is not a term",
        );
    }

    #[test]
    fn one_term_two_times() {
        let place = Place::new();
        with_terms(&place);
        let mut extra = crossed(CONFORMIST, "price=catalog");
        extra.extend(["--term", "price=checkout"]);
        refused(&place, CONFORMS, &extra, "it names price two times");
    }

    #[test]
    fn a_word_of_two_repositories() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let own = term(&place, &ada, "price", "shop");
        let other = claim(
            &place,
            "term",
            "price",
            "A word of the books.",
            &["--repository", "books"],
        );
        place.accepted("price", &other, &ada);
        proposed(&place, CONFORMS, &["--term", "price=catalog"]);
        assert_eq!(
            last_claim(&place)["relationship"]["terms"][0]["term"],
            format!("price@{own}")
        );
    }

    #[test]
    fn a_term_of_the_context_that_defines_it() {
        let place = Place::new();
        let ada = two_contexts(&place);
        term(&place, &ada, "price", "shop");
        let own = claim(
            &place,
            "term",
            "price",
            "What the catalog asks for a thing.",
            &["--context", "catalog"],
        );
        place.accepted("price", &own, &ada);
        proposed(&place, CONFORMS, &["--term", "price=catalog"]);
        assert_eq!(
            last_claim(&place)["relationship"]["terms"],
            json!([{"term": format!("price@{own}"), "context": at(&place, "catalog")}])
        );
    }

    #[test]
    fn one_more_role() {
        let place = Place::new();
        two_contexts(&place);
        let first = proposed(&place, CONFORMS, &[]);
        let base = version(&first);
        let mut extra = CONFORMIST.to_vec();
        extra.extend(["--upstream-role", "supplier", "--amends", &base]);
        let second = proposed(&place, CONFORMS, &extra);
        assert_ne!(first["version"], second["version"]);
    }

    /// Each version of the example `claims`, whose entries came before
    /// relationships, has the fingerprint that its entry names once this
    /// boom makes the tables from its events.
    #[test]
    fn a_version_from_before_relationships() {
        let (_, example) = super::super::examples::examples()
            .into_iter()
            .find(|(name, _)| name == "claims")
            .unwrap();
        let events: Vec<(&str, Value)> = example["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|event| (event["name"].as_str().unwrap(), event["args"].clone()))
            .collect();
        let place = Place::new();
        place.brought(&events);
        let mut versions = 0;
        for entry in place.log() {
            if entry["act"] != "proposed" {
                continue;
            }
            assert_eq!(entry["counted"], true, "{entry}");
            let signed: Value = serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
            let claim: boom::claim::Proposal =
                serde_json::from_value(signed["claim"].clone()).unwrap();
            let term_of = (claim.kind == boom::claim::Kind::Term)
                .then(|| signed["attach"]["repositories"][0].as_str())
                .flatten()
                .map(|name| boom::claim::Binding::Repository(name.to_owned()));
            assert_eq!(
                claim.fingerprint(term_of.as_ref()),
                claim.version,
                "{}",
                claim.name
            );
            versions += 1;
        }
        assert!(versions > 5, "{versions}");
    }

    #[test]
    fn an_elaboration_as_the_origin() {
        let place = Place::new();
        two_contexts(&place);
        let mut extra = CONFORMIST.to_vec();
        extra.extend(["--origin", "elaboration:shop/checkout"]);
        refused(
            &place,
            CONFORMS,
            &extra,
            "a relationship names no elaboration as its origin",
        );
    }

    #[test]
    fn a_relationship_that_names_its_intent() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let intent = place.json(&[
            "intent",
            "propose",
            "orders-ship-in-a-day",
            "Each order ships within a day.",
            "--key",
            &ada,
        ]);
        let before = place.event_names().len();
        proposed(&place, CONFORMS, &["--intent", "orders-ship-in-a-day"]);
        let names = place.event_names();
        assert_eq!(names.len(), before + 1);
        assert_eq!(names.last().unwrap(), "v8.Proposed");
        assert_eq!(
            last_claim(&place)["intents"],
            json!([format!("orders-ship-in-a-day@{}", version(&intent))])
        );
    }
}

mod pair {
    use super::*;

    /// The store of [`with_terms`] with `checkout-conforms-to-catalog`
    /// accepted, which `price` crosses, giving ada's key and its version.
    fn priced(place: &Place) -> (String, String) {
        let ada = with_terms(place);
        let first = accepted(place, &ada, CONFORMS, &["--term", "price=catalog"]);
        (ada, first)
    }

    #[test]
    fn each_upstream_of_the_other() {
        let place = Place::new();
        let (ada, first) = priced(&place);
        let second = accepted(
            &place,
            &ada,
            ORDERS,
            &crossed(TURNED, "order-placed=checkout"),
        );
        assert_eq!(place.status(CONFORMS, &first), "accepted");
        assert_eq!(place.status(ORDERS, &second), "accepted");
    }

    #[test]
    fn a_shared_kernel_beside_an_upstream_and_a_downstream_side() {
        let place = Place::new();
        priced(&place);
        proposed(
            &place,
            "they-share-money",
            &crossed(KERNEL, "money=catalog"),
        );
    }

    #[test]
    fn a_term_that_crosses_already() {
        let place = Place::new();
        with_terms(&place);
        let first = version(&proposed(&place, CONFORMS, &["--term", "price=catalog"]));
        refused(
            &place,
            ORDERS,
            &crossed(TURNED, "price=catalog"),
            &format!("price crosses {CONFORMS}@{first} already, which is proposed"),
        );
    }

    #[test]
    fn another_version_of_the_term() {
        let place = Place::new();
        let (ada, first) = priced(&place);
        let base = standing(&place, "price");
        let price = claim(
            &place,
            "term",
            "price",
            "What a thing costs, with tax.",
            &["--repository", "shop", "--amends", &base],
        );
        place.accepted("price", &price, &ada);
        refused(
            &place,
            ORDERS,
            &crossed(TURNED, &format!("price@{price}=catalog")),
            &format!("price crosses {CONFORMS}@{first} already"),
        );
    }

    #[test]
    fn the_term_between_other_contexts() {
        let place = Place::new();
        let (ada, _) = priced(&place);
        context_of(&place, &ada, "shipping", "shop");
        proposed(
            &place,
            "shipping-conforms-to-catalog",
            &[
                "--pattern",
                "conformist",
                "--upstream",
                "catalog",
                "--downstream",
                "shipping",
                "--term",
                "price=catalog",
            ],
        );
    }

    #[test]
    fn an_amendment_that_turns_the_sides() {
        let place = Place::new();
        let (_, first) = priced(&place);
        let mut extra = crossed(TURNED, "price=catalog");
        extra.extend(["--amends", &first]);
        let second = version(&proposed(&place, CONFORMS, &extra));
        assert_eq!(place.status(CONFORMS, &first), "accepted");
        assert_eq!(place.status(CONFORMS, &second), "proposed");
    }

    #[test]
    fn an_amendment_that_takes_the_others_term() {
        let place = Place::new();
        let (ada, first) = priced(&place);
        let second = accepted(&place, &ada, ORDERS, &crossed(TURNED, "money=catalog"));
        let mut extra = crossed(TURNED, "price=catalog");
        extra.extend(["--amends", &second]);
        refused(
            &place,
            ORDERS,
            &extra,
            &format!("price crosses {CONFORMS}@{first} already"),
        );
    }

    #[test]
    fn after_a_rejection() {
        let place = Place::new();
        let ada = with_terms(&place);
        let first = version(&proposed(&place, CONFORMS, &["--term", "price=catalog"]));
        let named = format!("{CONFORMS}@{first}");
        place.json(&["reject", &named, "--reason", "Not so.", "--key", &ada]);
        proposed(&place, ORDERS, &crossed(TURNED, "price=catalog"));
    }

    /// Asserts that boom refuses ada's accept of `targets`, saying that
    /// `unnamed` names no term, and appends nothing.
    fn accept_refused(place: &Place, ada: &str, targets: &[&str], unnamed: &str) {
        let mut args = vec!["accept"];
        args.extend(targets);
        args.extend(["--key", ada]);
        place.refused(
            &args,
            &format!(
                "catalog and checkout would have 2 accepted relationships, and each of several names its terms: {unnamed} names none"
            ),
        );
    }

    #[test]
    fn a_second_relationship_with_no_term() {
        let place = Place::new();
        let (ada, _) = priced(&place);
        let second = format!("{ORDERS}@{}", version(&proposed(&place, ORDERS, TURNED)));
        accept_refused(&place, &ada, &[&second], &second);
    }

    #[test]
    fn a_first_relationship_with_no_term() {
        let place = Place::new();
        let ada = with_terms(&place);
        let first = accepted(&place, &ada, CONFORMS, &[]);
        let second = version(&proposed(&place, ORDERS, &crossed(TURNED, "price=catalog")));
        accept_refused(
            &place,
            &ada,
            &[&format!("{ORDERS}@{second}")],
            &format!("{CONFORMS}@{first}"),
        );
    }

    #[test]
    fn an_amendment_and_a_second_relationship_in_one_accept() {
        let place = Place::new();
        let ada = with_terms(&place);
        let first = accepted(&place, &ada, CONFORMS, &[]);
        let amended = version(&proposed(
            &place,
            CONFORMS,
            &["--term", "money=catalog", "--amends", &first],
        ));
        let second = version(&proposed(&place, ORDERS, &crossed(TURNED, "price=catalog")));
        place.json(&[
            "accept",
            &format!("{CONFORMS}@{amended}"),
            &format!("{ORDERS}@{second}"),
            "--key",
            &ada,
        ]);
        assert_eq!(place.status(CONFORMS, &amended), "accepted");
        assert_eq!(place.status(ORDERS, &second), "accepted");
    }

    #[test]
    fn an_amendment_that_drops_its_terms() {
        let place = Place::new();
        let (ada, _) = priced(&place);
        let second = accepted(&place, &ada, ORDERS, &crossed(TURNED, "money=catalog"));
        let mut extra = TURNED.to_vec();
        extra.extend(["--amends", &second]);
        let bare = format!("{ORDERS}@{}", version(&proposed(&place, ORDERS, &extra)));
        accept_refused(&place, &ada, &[&bare], &bare);
    }

    #[test]
    fn the_only_relationship_with_no_term() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let version = accepted(&place, &ada, CONFORMS, &[]);
        assert_eq!(place.status(CONFORMS, &version), "accepted");
    }
}

mod accept {
    use super::*;

    #[test]
    fn a_context_not_accepted() {
        let place = Place::new();
        let ada = place.made();
        context(&place, "catalog");
        let checkout = context(&place, "checkout");
        place.accepted("checkout", &checkout, &ada);
        let version = version(&proposed(&place, CONFORMS, &[]));
        place.refused(
            &["accept", &format!("{CONFORMS}@{version}"), "--key", &ada],
            "the context catalog has no accepted version",
        );
    }

    #[test]
    fn contexts_and_their_relationship_in_one_accept() {
        let place = Place::new();
        let ada = place.made();
        let catalog = context(&place, "catalog");
        let checkout = context(&place, "checkout");
        let relating = version(&proposed(&place, CONFORMS, &[]));
        place.json(&[
            "accept",
            &format!("{CONFORMS}@{relating}"),
            &format!("catalog@{catalog}"),
            &format!("checkout@{checkout}"),
            "--key",
            &ada,
        ]);
        for (name, version) in [
            (CONFORMS, &relating),
            ("catalog", &catalog),
            ("checkout", &checkout),
        ] {
            assert_eq!(place.status(name, version), "accepted", "{name}");
        }
    }

    #[test]
    fn another_version_of_a_context_accepted() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let relating = version(&proposed(&place, CONFORMS, &[]));
        context_amended(&place, &ada, "catalog");
        place.accepted(CONFORMS, &relating, &ada);
        assert_eq!(place.status(CONFORMS, &relating), "accepted");
    }
}

/// The rows of the batches that wait, as the acts before leave them.
mod waiting {
    use super::*;

    /// Why Boom refuses the accept of the batch that `name` heads, as its
    /// row of `waiting_batches` gives it, with every row held to the
    /// batches that the judge computes.
    fn refusal(place: &Place, name: &str) -> Option<String> {
        let db = place.sqlite();
        support::held_to_the_judges_batches(&db, name);
        let (waiting, _) = support::batches_by_sql(&db);
        waiting
            .iter()
            .find(|batch| batch["claim"] == name)
            .unwrap_or_else(|| panic!("no batch of {name} waits"))["refused"]
            .as_str()
            .map(str::to_owned)
    }

    #[test]
    fn a_context_accepted_before_its_relationship() {
        let place = Place::new();
        let ada = place.made();
        let catalog = context(&place, "catalog");
        let checkout = context(&place, "checkout");
        proposed(&place, CONFORMS, &[]);
        let both = refusal(&place, CONFORMS).unwrap();
        assert!(
            both.contains("the contexts catalog and checkout have no accepted version"),
            "{both}"
        );
        place.accepted("catalog", &catalog, &ada);
        let one = refusal(&place, CONFORMS).unwrap();
        assert!(
            one.contains("the context checkout has no accepted version"),
            "{one}"
        );
        place.accepted("checkout", &checkout, &ada);
        assert_eq!(refusal(&place, CONFORMS), None);
    }

    #[test]
    fn a_narrative_that_includes_a_relationship_and_its_contexts() {
        let place = Place::new();
        let ada = place.made();
        let versions = [
            ("catalog", context(&place, "catalog")),
            ("checkout", context(&place, "checkout")),
            (CONFORMS, version(&proposed(&place, CONFORMS, &[]))),
        ];
        let narrative = version(&place.narrative(
            "the-shop-in-two-parts",
            "The shop in two parts",
            support::NARRATIVE,
            &[
                "--includes",
                "catalog",
                "--includes",
                "checkout",
                "--includes",
                CONFORMS,
            ],
        ));
        assert_eq!(refusal(&place, "the-shop-in-two-parts"), None);
        // The narrative takes each proposed version that it includes.
        place.accepted("the-shop-in-two-parts", &narrative, &ada);
        for (name, version) in &versions {
            assert_eq!(place.status(name, version), "accepted", "{name}");
        }
    }

    #[test]
    fn another_relationship_accepted() {
        let place = Place::new();
        let ada = with_terms(&place);
        let bare = version(&proposed(&place, ORDERS, TURNED));
        let named = version(&proposed(&place, CONFORMS, &["--term", "price=catalog"]));
        assert_eq!(refusal(&place, ORDERS), None);
        place.accepted(CONFORMS, &named, &ada);
        let refused = refusal(&place, ORDERS).unwrap();
        assert!(
            refused.contains(&format!("{ORDERS}@{bare} names none")),
            "{refused}"
        );
    }
}

mod by_hand {
    use super::*;

    use boom::claim::{Kind, Origin, Proposal};
    use boom::entry::{Act, Actor, Attach, Entry, Event};
    use boom::judge::{RELATIONSHIPS, RULES};
    use boom::relationship::{
        Crossing, DownstreamRole, Parties, Pattern, Relationship, Side, UpstreamRole,
    };

    /// `checkout` conforming to `catalog`, each at its accepted version,
    /// which `terms` cross, defined by `catalog`.
    fn conformist(place: &Place, terms: &[String]) -> Relationship {
        let catalog = at(place, "catalog");
        Relationship {
            pattern: Pattern::Conformist,
            parties: Parties::Sides {
                upstream: Side {
                    context: catalog.clone(),
                    roles: Vec::new(),
                },
                downstream: Side {
                    context: at(place, "checkout"),
                    roles: vec![DownstreamRole::Conformist],
                },
            },
            terms: terms
                .iter()
                .map(|term| Crossing {
                    term: term.clone(),
                    context: catalog.clone(),
                })
                .collect(),
        }
    }

    /// Two equals, `contexts` as given.
    fn kernel(contexts: Vec<String>) -> Relationship {
        Relationship {
            pattern: Pattern::SharedKernel,
            parties: Parties::Equals(contexts),
            terms: Vec::new(),
        }
    }

    /// The proposal of a claim of `kind` `name` that holds `relationship`.
    fn proposal(kind: Kind, name: &str, relationship: Option<Relationship>) -> Proposal {
        let mut proposal = Proposal::new(kind, name, WHY, Vec::new(), None, None, None);
        proposal.relationship = relationship;
        proposal
    }

    /// The `v8.Proposed` of an agent's entry of rule set `rules` that
    /// proposes `claim`, its version its fingerprint, attached to
    /// `repositories`.
    fn event(mut claim: Proposal, repositories: &[&str], rules: u32) -> Event {
        claim.version = claim.fingerprint(None);
        let entry = Entry {
            at: 1_763_424_600,
            rules,
            read: None,
            actor: Actor::Agent {
                provenance: "run-2".to_owned(),
            },
            act: Act::Proposed {
                claim: Box::new(claim),
                imported: None,
                attach: (!repositories.is_empty()).then(|| Attach {
                    repositories: repositories.iter().map(|&name| name.to_owned()).collect(),
                    contexts: Vec::new(),
                }),
            },
        };
        let mut event = Event::of(&entry.signed_part(), None, &[]);
        event.name = "v8.Proposed".to_owned();
        event
    }

    /// The entry that `event` makes, brought by the sync from another
    /// program, since boom's own commit refuses a field that version 8 of an
    /// entry does not name.
    fn committed(place: &Place, event: Event) -> Value {
        place.synced_by_hand(&[event]);
        place.log().pop().unwrap()
    }

    #[test]
    fn a_relationship_of_rule_set_10() {
        let place = Place::new();
        two_contexts(&place);
        let claim = proposal(Kind::Relationship, CONFORMS, Some(conformist(&place, &[])));
        let logged = committed(&place, event(claim.clone(), &["shop"], 10));
        assert_eq!(logged["counted"], false, "{logged}");
        assert_eq!(
            logged["reason"],
            "a relationship comes with rule set 12: this one is of rule set 10"
        );
        // The same relationship of the rule set that brings it counts.
        let logged = committed(&place, event(claim, &["shop"], RELATIONSHIPS));
        assert_eq!(logged["counted"], true, "{logged}");
    }

    /// A relationship with a field that boom does not know in itself, in a
    /// side and in a crossing counts as the one without them, and `boom log`
    /// gives its signed part as written; boom's own commit refuses it,
    /// naming each place
    /// (a-reader-ignores-properties-its-pinned-set-lacks).
    #[test]
    fn a_relationship_with_a_field_that_boom_does_not_know() {
        let place = Place::new();
        with_terms(&place);
        let known = conformist(&place, &[at(&place, "price")]);
        let mut event = event(
            proposal(Kind::Relationship, CONFORMS, Some(known.clone())),
            &["shop"],
            RULES,
        );
        let mut signed: Value = serde_json::from_str(&event.signed).unwrap();
        let places = [
            "/claim/relationship",
            "/claim/relationship/terms/0",
            "/claim/relationship/upstream",
        ];
        for at in places {
            signed.pointer_mut(at).unwrap()["colour"] = Value::from("ultramarine");
        }
        event.signed = signed.to_string();
        let refused = place
            .opened()
            .commit_events(std::slice::from_ref(&event))
            .unwrap_err();
        let boom::Failure::Refused(why) = refused else {
            panic!("{refused:?}");
        };
        for at in places {
            assert!(why.contains(&format!("{at}/colour")), "{why}");
        }
        assert!(!why.contains("ultramarine"), "{why}");
        let logged = committed(&place, event.clone());
        assert_eq!(logged["counted"], true, "{logged}");
        assert_eq!(logged["signed"], event.signed.as_str());
        let shown = place.show(CONFORMS);
        assert_eq!(shown["versions"][0]["status"], "proposed", "{shown}");
        let Act::Proposed { claim, .. } = Entry::parse(&event.signed).unwrap().act else {
            panic!("a proposal");
        };
        assert_eq!(claim.relationship, Some(known));
    }

    /// The tables stop before a relationship of a rule set that boom does
    /// not know, and it is never recorded as not counted.
    #[test]
    fn a_relationship_of_a_later_rule_set() {
        let place = Place::new();
        two_contexts(&place);
        let before = place.log().len();
        let event = event(
            proposal(Kind::Relationship, CONFORMS, Some(conformist(&place, &[]))),
            &["shop"],
            RULES + 1,
        );
        place.brought(&[("v8.Proposed", event.args())]);
        let answer = place.json(&["log"]);
        assert_eq!(answer["entries"].as_array().unwrap().len(), before);
        assert_eq!(
            answer["stopped"],
            serde_json::json!({"number": before + 1, "event": "v8.Proposed", "rules": RULES + 1})
        );
    }

    #[test]
    fn two_relationships_from_two_machines() {
        let place = Place::new();
        with_terms(&place);
        let price = [at(&place, "price")];
        let events = [CONFORMS, "checkout-takes-the-prices"].map(|name| {
            event(
                proposal(Kind::Relationship, name, Some(conformist(&place, &price))),
                &["shop"],
                RULES,
            )
        });
        place.synced_by_hand(&events);
        let log = place.log();
        let [first, second] = &log[log.len() - 2..] else {
            unreachable!("two entries")
        };
        assert_eq!(first["counted"], true, "{first}");
        assert_eq!(second["counted"], false, "{second}");
        let reason = second["reason"].as_str().unwrap();
        assert!(
            reason.contains(&format!("price crosses {CONFORMS}@")),
            "{reason}"
        );
        assert_eq!(place.show(CONFORMS)["versions"][0]["status"], "proposed");
    }

    /// Each rule that an entry breaks, with the reason that the log gives:
    /// `<v>` stands for each version in it.
    #[test]
    fn each_refusal_of_an_entry_by_hand() {
        let place = Place::new();
        let ada = with_terms(&place);
        context_of(&place, &ada, "shipping", "shop");
        place.proposed("money-has-currency", "Every amount names its currency.");
        let returns = format!("returns@{}", context(&place, "returns"));
        place.json(&["reject", &returns, "--reason", "Not yet.", "--key", &ada]);
        let held = accepted(&place, &ada, CONFORMS, &["--term", "price=catalog"]);

        let catalog = at(&place, "catalog");
        let checkout = at(&place, "checkout");
        let shipping = at(&place, "shipping");
        let money = at(&place, "money");
        let invariant = format!(
            "money-has-currency@{}",
            place.show("money-has-currency")["newest"]["version"]
                .as_str()
                .unwrap()
        );
        let base = || conformist(&place, std::slice::from_ref(&money));
        let sides =
            |upstream: &str, up: Vec<UpstreamRole>, down: Vec<DownstreamRole>| Parties::Sides {
                upstream: Side {
                    context: upstream.to_owned(),
                    roles: up,
                },
                downstream: Side {
                    context: checkout.clone(),
                    roles: down,
                },
            };
        let with_parties = |pattern: Pattern, parties: Parties| Relationship {
            pattern,
            parties,
            terms: Vec::new(),
        };
        let conforms = vec![DownstreamRole::Conformist];
        let crossing = |term: &str, context: &str| Crossing {
            term: term.to_owned(),
            context: context.to_owned(),
        };
        let with_terms = |terms: Vec<Crossing>| Relationship { terms, ..base() };

        let relationships: Vec<(Relationship, &str)> = vec![
            (
                kernel(vec![checkout.clone(), catalog.clone()]),
                "a relationship keeps its two equals by name: catalog@<v> comes before checkout@<v>",
            ),
            (
                kernel(vec![catalog.clone()]),
                "a relationship joins two contexts: this one names 1",
            ),
            (
                kernel(vec![catalog.clone(), checkout.clone(), shipping.clone()]),
                "a relationship joins two contexts: this one names 3",
            ),
            (
                with_parties(
                    Pattern::Partnership,
                    sides(&catalog, Vec::new(), conforms.clone()),
                ),
                "a partnership joins two equals, and names no side",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    Parties::Equals(vec![catalog.clone(), checkout.clone()]),
                ),
                "a relationship of the pattern conformist names an upstream and a downstream side",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    sides(
                        &catalog,
                        vec![UpstreamRole::Supplier, UpstreamRole::Supplier],
                        conforms.clone(),
                    ),
                ),
                "a side names each role one time: the upstream side names supplier two times",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    sides(
                        &catalog,
                        vec![UpstreamRole::PublishedLanguage, UpstreamRole::Supplier],
                        conforms.clone(),
                    ),
                ),
                "a side keeps its roles in their order: supplier comes before published_language",
            ),
            (
                with_parties(
                    Pattern::OpenHostService,
                    sides(&catalog, Vec::new(), conforms.clone()),
                ),
                "a relationship of the pattern open_host_service has the upstream role open_host_service: this one lacks it",
            ),
            (
                with_parties(
                    Pattern::PublishedLanguage,
                    sides(&catalog, vec![UpstreamRole::PublishedLanguage], Vec::new()),
                ),
                "a downstream side has one role at least, customer, conformist or anticorruption_layer: checkout has none",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    sides(&checkout, Vec::new(), conforms.clone()),
                ),
                "a relationship joins two contexts: this one names checkout two times",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    sides("catalogue@0123456789ab", Vec::new(), conforms.clone()),
                ),
                "no claim has the name catalogue",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    sides("catalog@0123456789ab", Vec::new(), conforms.clone()),
                ),
                "the claim catalog has no version <v>",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    sides(&invariant, Vec::new(), conforms.clone()),
                ),
                "money-has-currency is not a context: it is an invariant",
            ),
            (
                with_parties(
                    Pattern::Conformist,
                    sides(&returns, Vec::new(), conforms.clone()),
                ),
                "a relationship joins two contexts of the store: returns@<v> is rejected",
            ),
            (
                with_terms(vec![crossing(&money, &shipping)]),
                "a term that crosses is defined by one of the relationship's contexts: shipping@<v> is neither of them",
            ),
            (
                with_terms(vec![
                    crossing(&money, &catalog),
                    crossing(&money, &checkout),
                ]),
                "a relationship names each term one time: it names money two times",
            ),
            (
                with_terms(vec![crossing("cost@0123456789ab", &catalog)]),
                "the term cost@<v>: no claim has the name cost",
            ),
            (
                with_terms(vec![crossing(&invariant, &catalog)]),
                "money-has-currency is not a term: it is an invariant",
            ),
            (
                conformist(&place, &[at(&place, "price")]),
                "price crosses checkout-conforms-to-catalog@<v> already, which is accepted: between two contexts, a term crosses in one relationship alone",
            ),
        ];
        let mut cases: Vec<(Event, String)> = relationships
            .into_iter()
            .map(|(relationship, words)| {
                (
                    event(
                        proposal(Kind::Relationship, "one", Some(relationship)),
                        &["shop"],
                        RULES,
                    ),
                    words.to_owned(),
                )
            })
            .collect();
        cases.push((
            event(proposal(Kind::Relationship, "one", None), &["shop"], RULES),
            "a relationship is a v8.Proposed, whose claim holds `relationship`: this one holds none"
                .to_owned(),
        ));
        cases.push((
            event(
                proposal(Kind::Invariant, "one", Some(base())),
                &["shop"],
                RULES,
            ),
            "only a relationship says how two contexts relate: one is an invariant".to_owned(),
        ));
        let mut elaborated = proposal(Kind::Relationship, "one", Some(base()));
        elaborated.origin = vec![Origin::Elaboration {
            repository: "shop".to_owned(),
            name: "checkout".to_owned(),
        }];
        cases.push((
            event(elaborated, &["shop"], RULES),
            boom::claim::NO_ELABORATION.to_owned(),
        ));
        for (bound, words) in [(&[][..], "the whole system"), (&["books"], "books")] {
            cases.push((
                event(
                    proposal(Kind::Relationship, "one", Some(base())),
                    bound,
                    RULES,
                ),
                format!(
                    "a relationship binds the repositories of its two contexts: one binds {words}, and its contexts bind shop"
                ),
            ));
        }

        let mut wrong = Vec::new();
        for (event, words) in cases {
            let logged = committed(&place, event);
            let reason = without_versions(logged["reason"].as_str().unwrap_or("it counts"));
            if logged["counted"] != false || !reason.contains(&words) {
                wrong.push(format!("wanted: {words}\n   got: {reason}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        // None of them took the store's own relationship with it.
        assert_eq!(place.status(CONFORMS, &held), "accepted");
    }

    /// `text` with each version, twelve hexadecimal digits, as `<v>`.
    fn without_versions(text: &str) -> String {
        let mut kept = String::new();
        let mut run = String::new();
        for c in text.chars().chain(['\n']) {
            if c.is_ascii_hexdigit() {
                run.push(c);
                continue;
            }
            kept.push_str(if run.len() == 12 { "<v>" } else { &run });
            run.clear();
            if c != '\n' {
                kept.push(c);
            }
        }
        kept
    }
}

mod show {
    use super::*;

    /// What `boom show <target>` prints.
    fn shown(place: &Place, target: &str) -> String {
        let outcome = place.run(&["show", target]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        outcome.stdout
    }

    #[test]
    fn a_line_with_two_sides() {
        let place = Place::new();
        with_terms(&place);
        let version = version(&proposed(
            &place,
            CONFORMS,
            &[
                "--pattern",
                "open_host_service",
                "--upstream",
                "catalog",
                "--upstream-role",
                "published_language",
                "--downstream",
                "checkout",
                "--downstream-role",
                "conformist",
                "--term",
                "price=catalog",
            ],
        ));
        let text = shown(&place, &format!("{CONFORMS}@{version}"));
        assert!(
            text.lines().any(|line| line == "catalog -> checkout: open host service; catalog offers a published language; checkout conforms; price crosses, catalog defines it"),
            "{text}"
        );
    }

    #[test]
    fn a_line_of_two_equals() {
        let place = Place::new();
        let ada = two_contexts(&place);
        context_of(&place, &ada, "core-utils", "shop");
        let version = version(&proposed(
            &place,
            "they-share-money",
            &[
                "--pattern",
                "shared_kernel",
                "--between",
                "core-utils",
                "--between",
                "checkout",
            ],
        ));
        let text = shown(&place, &format!("they-share-money@{version}"));
        assert!(
            text.lines()
                .any(|line| line == "checkout -- core-utils: shared kernel"),
            "{text}"
        );
    }

    #[test]
    fn a_relationship_shown() {
        let place = Place::new();
        with_terms(&place);
        let answer = proposed(&place, CONFORMS, &["--term", "price=catalog"]);
        let held = last_claim(&place)["relationship"].clone();
        let shown = place.show(&format!("{CONFORMS}@{}", version(&answer)));
        assert_eq!(shown["kind"], "relationship");
        assert_eq!(shown["relationship"], held);
        assert_eq!(
            shown["line"],
            "catalog -> checkout: conformist; price crosses, catalog defines it"
        );
        assert_eq!(shown["out_of_date"], json!([]));
        assert_eq!(answer["line"], shown["line"]);
    }

    #[test]
    fn a_context_of_it_out_of_date() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let first = at(&place, "catalog");
        let target = format!("{CONFORMS}@{}", version(&proposed(&place, CONFORMS, &[])));
        let second = context_amended(&place, &ada, "catalog");
        let text = shown(&place, &target);
        assert!(
            text.contains(&format!(
                "context: {first}, out of date: catalog@{second} is accepted\n"
            )),
            "{text}"
        );
        assert_eq!(place.show(&target)["out_of_date"], json!([first]));
    }

    #[test]
    fn the_relationships_of_a_context() {
        let place = Place::new();
        let ada = two_contexts(&place);
        context_of(&place, &ada, "shipping", "shop");
        let held = accepted(&place, &ada, CONFORMS, &[]);
        proposed(
            &place,
            "shipping-conforms-to-checkout",
            &[
                "--pattern",
                "conformist",
                "--upstream",
                "checkout",
                "--downstream",
                "shipping",
            ],
        );
        assert_eq!(
            place.show("checkout")["relationships"],
            json!([{
                "claim": CONFORMS,
                "version": held,
                "line": "catalog -> checkout: conformist",
            }])
        );
    }

    #[test]
    fn two_relationships_of_the_same_two_contexts() {
        let place = Place::new();
        let ada = with_terms(&place);
        let first = accepted(&place, &ada, CONFORMS, &["--term", "price=catalog"]);
        let second = accepted(&place, &ada, ORDERS, &crossed(TURNED, "money=catalog"));
        let text = shown(&place, "checkout");
        assert!(
            text.contains(&format!(
                "relationships:\n  {ORDERS}@{second}: checkout -> catalog: conformist; money crosses, catalog defines it\n  {CONFORMS}@{first}: catalog -> checkout: conformist; price crosses, catalog defines it\n"
            )),
            "{text}"
        );
    }

    #[test]
    fn a_relationship_with_no_body() {
        let place = Place::new();
        two_contexts(&place);
        proposed(&place, CONFORMS, &[]);
        assert_eq!(last_claim(&place)["body"], Value::Null);
        assert_eq!(place.show(CONFORMS)["kind"], "relationship");
    }
}

mod find {
    use super::*;

    /// The claim `name` of an answer's claims.
    fn found<'a>(answer: &'a Value, name: &str) -> Option<&'a Value> {
        answer["claims"]
            .as_array()
            .unwrap()
            .iter()
            .find(|claim| claim["name"] == name || claim["claim"] == name)
    }

    /// Asserts that `claim` gives its relationship and `line`.
    fn gives(claim: Option<&Value>, line: &str) {
        let claim = claim.expect("the answer gives the relationship");
        assert_eq!(claim["relationship"]["pattern"], "conformist", "{claim}");
        assert_eq!(claim["line"], line, "{claim}");
    }

    /// The store of [`two_contexts`] with the context `ledger` of `books`
    /// and an accepted relationship that puts `catalog` upstream of it.
    fn of_two_repositories(place: &Place) {
        let ada = two_contexts(place);
        context_of(place, &ada, "ledger", "books");
        accepted(
            place,
            &ada,
            "ledger-conforms-to-catalog",
            &[
                "--pattern",
                "conformist",
                "--upstream",
                "catalog",
                "--downstream",
                "ledger",
            ],
        );
    }

    #[test]
    fn the_relationships_of_a_repository() {
        let place = Place::new();
        of_two_repositories(&place);
        for repository in ["shop", "books"] {
            let answer = place.json(&["query", "--repository", repository]);
            gives(
                found(&answer, "ledger-conforms-to-catalog"),
                "catalog -> ledger: conformist",
            );
        }
    }

    #[test]
    fn the_relationships_for_a_file() {
        let place = Place::new();
        of_two_repositories(&place);
        let outcome = place.run(&["query", "--path", "shop:src/catalog/price.rs"]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        let mut lines = outcome.stdout.lines();
        lines
            .find(|line| line.contains("ledger-conforms-to-catalog@"))
            .unwrap_or_else(|| panic!("{outcome:?}"));
        assert!(
            lines
                .take(2)
                .any(|line| line == "  catalog -> ledger: conformist"),
            "{outcome:?}"
        );
    }

    #[test]
    fn found_by_a_contexts_name() {
        let place = Place::new();
        let ada = with_terms(&place);
        accepted(
            &place,
            &ada,
            "one-takes-from-the-other",
            &["--term", "price=catalog"],
        );
        for word in ["catalog", "price"] {
            let answer = place.json(&["search", word, "--repository", "shop"]);
            assert!(
                found(&answer, "one-takes-from-the-other").is_some(),
                "{word}: {answer}"
            );
        }
    }

    #[test]
    fn a_relationship_that_waits() {
        let place = Place::new();
        two_contexts(&place);
        proposed(&place, CONFORMS, &[]);
        let answer = place.json(&["search", "--proposed", "--all"]);
        gives(found(&answer, CONFORMS), "catalog -> checkout: conformist");
    }

    #[test]
    fn the_rules_after_a_relationship() {
        let place = Place::new();
        let ada = two_contexts(&place);
        place.repo_added(&ada, "shop", SHOP_REMOTE);
        let money = claim(
            &place,
            "invariant",
            "money-has-currency",
            "Every amount names its currency.",
            &["--repository", "shop"],
        );
        place.accepted("money-has-currency", &money, &ada);
        let rules = || {
            let outcome = place.run(&["rules", "--repository", "shop"]);
            assert_eq!(outcome.code, 0, "{outcome:?}");
            outcome.stdout
        };
        let before = rules();
        accepted(&place, &ada, CONFORMS, &[]);
        assert_eq!(rules(), before);
    }

    #[test]
    fn relationships_after_the_contexts() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let held = accepted(&place, &ada, CONFORMS, &[]);
        let outcome = place.run(&["query", "--repository", "shop"]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
        let text = &outcome.stdout;
        let at = |words: &str| {
            text.find(words)
                .unwrap_or_else(|| panic!("{words}: {text}"))
        };
        let relating = at(&format!("{CONFORMS}@{held}"));
        for name in ["catalog", "checkout"] {
            assert!(
                at(&format!("{name}@{}", standing(&place, name))) < relating,
                "{text}"
            );
        }
        let line = text
            .lines()
            .find(|line| line.contains(&format!("{CONFORMS}@{held}")))
            .unwrap();
        assert!(line.starts_with("relationship "), "{line}");
        assert!(text.contains(WHY), "{text}");
    }
}

mod page {
    use super::super::page::served;
    use super::*;

    /// The body of the page at `path` of `boom page` on the store.
    fn page(place: &Place, path: &str) -> String {
        let response = served(place, &[]).at(path);
        assert_eq!(response.status, 200, "{}", response.body);
        response.body
    }

    /// The link to the page of `stored`, `<name>@<version>`, by its name.
    fn link(stored: &str) -> String {
        format!(
            "/claims/{stored}\">{}</a>",
            stored.split_once('@').unwrap().0
        )
    }

    #[test]
    fn a_relationship_read_before_its_accept() {
        let place = Place::new();
        with_terms(&place);
        let version = version(&proposed(&place, CONFORMS, &["--term", "price=catalog"]));
        assert!(page(&place, "waiting").contains(CONFORMS));
        let html = page(&place, &format!("claims/{CONFORMS}@{version}"));
        let line = html
            .split_once("<p class=\"line\">")
            .and_then(|(_, rest)| rest.split_once("</p>"))
            .unwrap_or_else(|| panic!("{html}"))
            .0;
        for name in ["catalog", "checkout", "price"] {
            assert!(line.contains(&link(&at(&place, name))), "{name}: {line}");
        }
        assert!(line.contains(": conformist; "), "{line}");
    }

    /// The list of the relationships of the page of `catalog`.
    fn listed(place: &Place) -> String {
        let html = page(place, &format!("claims/{}", at(place, "catalog")));
        html.split_once("id=\"relationships\">")
            .and_then(|(_, rest)| rest.split_once("</ul>"))
            .unwrap_or_else(|| panic!("{html}"))
            .0
            .to_owned()
    }

    #[test]
    fn the_relationships_on_a_contexts_page() {
        let place = Place::new();
        let ada = two_contexts(&place);
        let held = accepted(&place, &ada, CONFORMS, &[]);
        let list = listed(&place);
        assert_eq!(list.matches("<li ").count(), 1, "{list}");
        assert!(
            list.contains(&format!("/claims/{CONFORMS}@{held}\">")),
            "{list}"
        );
        assert!(list.contains(": conformist"), "{list}");
    }

    #[test]
    fn two_relationships_on_a_contexts_page() {
        let place = Place::new();
        let ada = with_terms(&place);
        let first = accepted(&place, &ada, CONFORMS, &["--term", "price=catalog"]);
        let second = accepted(&place, &ada, ORDERS, &crossed(TURNED, "money=catalog"));
        let list = listed(&place);
        assert_eq!(list.matches("<li ").count(), 2, "{list}");
        for (name, version) in [(CONFORMS, first), (ORDERS, second)] {
            assert!(
                list.contains(&format!("/claims/{name}@{version}\">")),
                "{list}"
            );
        }
    }

    #[test]
    fn the_claims_filtered_to_relationships() {
        let place = Place::new();
        let ada = two_contexts(&place);
        accepted(&place, &ada, CONFORMS, &[]);
        let html = page(&place, "claims/?kind=relationship");
        assert!(
            html.contains(&format!("data-claim=\"{CONFORMS}\"")),
            "{html}"
        );
        for other in ["catalog", "checkout"] {
            assert!(!html.contains(&format!("data-claim=\"{other}\"")), "{html}");
        }
    }
}

mod judged {
    use super::*;

    #[test]
    fn the_page_of_a_relationship() {
        let place = Place::new();
        two_contexts(&place);
        let relating = version(&proposed(&place, CONFORMS, &[]));
        let money = place.proposed("money-has-currency", "Every amount names its currency.");
        let page = |name: &str, version: &str| {
            place
                .opened()
                .read(|db| boom_judge::host::narrative(name, version, "blob:sha256-", db))
                .map(|page| serde_json::from_str::<Value>(&page).unwrap())
                .unwrap()
        };
        let one = page(CONFORMS, &relating);
        assert_eq!(one["relationship"], last_relationship(&place));
        assert_eq!(one["line"], "catalog -> checkout: conformist");
        let other = page("money-has-currency", &money);
        assert_eq!(other.get("relationship"), None);
        assert_eq!(other.get("line"), None);
    }

    /// The `relationship` of the store's one relationship, as its entry
    /// holds it.
    fn last_relationship(place: &Place) -> Value {
        place
            .log()
            .iter()
            .filter_map(|entry| {
                let signed: Value =
                    serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
                signed["claim"].get("relationship").cloned()
            })
            .next_back()
            .unwrap()
    }

    #[test]
    fn the_levels_after_a_relationship() {
        let place = Place::new();
        let ada = two_contexts(&place);
        place.repo_added(&ada, "shop", SHOP_REMOTE);
        accepted(&place, &ada, CONFORMS, &[]);
        let levels = place.opened().read(boom_judge::view::levels_of).unwrap();
        assert!(levels.len() > 1);
        for level in &levels {
            for claim in level.accepted.iter().chain(&level.proposed) {
                assert_ne!(claim.claim, CONFORMS, "{}", level.level.id());
            }
        }
    }
}
