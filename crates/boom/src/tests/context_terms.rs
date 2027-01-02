//! Terms of contexts: a word that binds the one context that defines it,
//! its move there from a repository or the whole system, the narrowest
//! term of a word for a file, and a context's language wherever boom gives
//! it (a-term-binds-one-repository,
//! a-contexts-language-is-the-terms-that-bind-it,
//! a-context-states-what-it-is-responsible-for).

use super::support;

use serde_json::{json, Value};
use support::{path_arg, Place, SHOP_REMOTE};

const REFUND: &str = "Money given back for an order.";

/// The version of an answer.
fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// The arguments of an agent's proposal of the term `name`.
fn proposing<'a>(name: &'a str, meaning: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["propose", "term", name, meaning];
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    args
}

/// An agent's proposal of the term `name` with `extra`, giving its version.
fn term(place: &Place, name: &str, meaning: &str, extra: &[&str]) -> String {
    version(&place.json(&proposing(name, meaning, extra)))
}

/// The term of [`term`], which ada accepts.
fn accepted(place: &Place, ada: &str, name: &str, meaning: &str, extra: &[&str]) -> String {
    let version = term(place, name, meaning, extra);
    place.accepted(name, &version, ada);
    version
}

/// An agent's proposal of the context `name` of `shop`, `src/<name>/**`,
/// giving its version.
fn context(place: &Place, name: &str, extra: &[&str]) -> String {
    let glob = format!("shop:src/{name}/**");
    let words = format!("The {name} context is responsible for its part of the shop.");
    let mut args = vec!["propose", "context", name, &words, "--path", &glob];
    args.extend(extra);
    args.extend(["--provenance", "run-1"]);
    version(&place.json(&args))
}

/// A store of ada's with the contexts `names` of `shop` accepted, giving
/// ada's key.
fn with_contexts(place: &Place, names: &[&str]) -> String {
    let ada = place.made();
    for name in names {
        let version = context(place, name, &[]);
        place.accepted(name, &version, &ada);
    }
    ada
}

/// The accepted version of the context `name`, as an edge names it.
fn at(place: &Place, name: &str) -> String {
    format!("{name}@{}", place.show(name)["accepted"].as_str().unwrap())
}

/// Each term of the word `name`, as `boom show --json` gives them, one or
/// several.
fn terms_of(place: &Place, name: &str) -> Vec<Value> {
    let shown = place.show(name);
    shown["terms"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| vec![shown])
}

/// The context of each term `name` that `answer` gives in `claims`.
fn contexts_given(answer: &Value, name: &str) -> Vec<Value> {
    answer["claims"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|claim| claim["name"] == name)
        .map(|claim| claim["context"].clone())
        .collect()
}

/// The entry that another program commits of an agent's proposal of the
/// term `claim`, which binds `contexts`, under the rule set `rules`.
fn by_hand(place: &Place, name: &str, contexts: &[&str], rules: u32) -> Value {
    place.append_by_hand(&another_programs(place, name, contexts, rules), None);
    place.log().pop().unwrap()
}

/// Another program's entry of an agent's proposal of the term `name`, which
/// binds `contexts`, under the rule set `rules`.
fn another_programs(
    place: &Place,
    name: &str,
    contexts: &[&str],
    rules: u32,
) -> boom::entry::Entry {
    use boom::claim::{Binding, Proposal};
    use boom::entry::{Act, Actor, Attach, Entry};
    let claim = Proposal::term(
        name,
        "A word of another program.",
        None,
        None,
        &Binding::Context(contexts[0].to_owned()),
        &[],
    );
    Entry {
        at: 1_763_424_600,
        rules,
        read: None,
        actor: Actor::Agent {
            provenance: "run-2".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: Some(Attach {
                repositories: Vec::new(),
                contexts: contexts.iter().map(|name| at(place, name)).collect(),
            }),
            correlation: None,
        },
    }
}

mod tables {
    use super::*;

    /// Holds the tables of the store to the judge's replay of its log.
    fn held(place: &Place) {
        let logged = place.opened().events().unwrap();
        super::super::ledger::held_to_the_judges_replay(super::super::ledger::Held::of(
            &place.sqlite(),
            logged,
        ));
        let verified = place.json(&["verify"]);
        assert_eq!(verified["rebuilt"], json!([]), "{verified}");
    }

    /// Why Boom refuses the accept of the batch of `version`, as its row of
    /// `waiting_batches` gives it, with every row held to the batches that
    /// the judge computes.
    fn refusal(place: &Place, version: &str) -> Option<String> {
        let db = place.sqlite();
        support::held_to_the_judges_batches(&db, version);
        let (waiting, _) = support::batches_by_sql(&db);
        waiting
            .iter()
            .find(|batch| batch["version"] == version)
            .unwrap_or_else(|| panic!("no batch of {version} waits"))["refused"]
            .as_str()
            .map(str::to_owned)
    }

    /// A log with a word at each binding, a move with a second draft, its
    /// accept, a move that waits and a refused entry: its tables are what
    /// the judge replays, and the column `term` names each binding.
    #[test]
    fn a_log_of_terms_of_contexts() {
        let place = Place::new();
        let ada = with_contexts(&place, &["billing", "checkout"]);
        let of_shop = accepted(&place, &ada, "refund", REFUND, &["--repository", "shop"]);
        accepted(&place, &ada, "link", "One hop.", &["--system"]);
        accepted(&place, &ada, "refund", "Coins.", &["--context", "checkout"]);
        let first = term(
            &place,
            "refund",
            "Money given back.",
            &["--amends", &of_shop, "--context", "billing"],
        );
        held(&place);
        let second = term(
            &place,
            "refund",
            "Money that billing gives back.",
            &["--amends", &first],
        );
        place.accepted("refund", &second, &ada);
        held(&place);
        by_hand(
            &place,
            "price",
            &["billing", "checkout"],
            boom::judge::RULES,
        );
        let link = place.show("link")["accepted"].as_str().unwrap().to_owned();
        term(
            &place,
            "link",
            "One hop of a bill.",
            &["--amends", &link, "--context", "billing"],
        );
        held(&place);
        let mut columns: Vec<String> = place
            .sqlite()
            .prepare("SELECT term FROM claims WHERE kind = 'term'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        columns.sort();
        assert_eq!(
            columns,
            [
                "",
                "context:billing",
                "context:billing",
                "context:checkout",
                "shop"
            ]
        );
    }

    #[test]
    fn a_move_that_waits_on_its_context() {
        let place = Place::new();
        let ada = place.made();
        let from = accepted(&place, &ada, "refund", REFUND, &["--repository", "shop"]);
        let billing = context(&place, "billing", &[]);
        let moved = term(
            &place,
            "refund",
            "Money that billing gives back.",
            &["--amends", &from, "--context", "billing"],
        );
        let why = refusal(&place, &moved).unwrap();
        assert!(
            why.contains("the context billing has no accepted version"),
            "{why}"
        );
        place.accepted("billing", &billing, &ada);
        assert_eq!(refusal(&place, &moved), None);
        held(&place);
    }

    /// The batch of a move is judged again where its wider term changes.
    #[test]
    fn a_move_whose_wider_term_changes() {
        let place = Place::new();
        let ada = with_contexts(&place, &["billing"]);
        let from = accepted(&place, &ada, "refund", REFUND, &["--repository", "shop"]);
        let moved = term(
            &place,
            "refund",
            "Money that billing gives back.",
            &["--amends", &from, "--context", "billing"],
        );
        assert_eq!(refusal(&place, &moved), None);
        let next = accepted(&place, &ada, "refund", "Money.", &["--amends", &from]);
        let why = refusal(&place, &moved).unwrap();
        assert!(why.contains(&format!("refund@{next}")), "{why}");
        held(&place);
    }
}

mod propose {
    use super::*;

    const BINDS_ONE: &str = "a term binds one context, one repository or the whole system";

    #[test]
    fn a_term_of_a_context() {
        let place = Place::new();
        with_contexts(&place, &["billing"]);
        term(&place, "refund", REFUND, &["--context", "billing"]);
        let attach = place.last_signed()["attach"].clone();
        assert_eq!(attach["contexts"], json!([at(&place, "billing")]));
        assert!(
            attach["repositories"].is_null() || attach["repositories"] == json!([]),
            "{attach}"
        );
        let shown = place.show("refund");
        assert_eq!(shown["context"], "billing");
        assert_eq!(shown["repository"], Value::Null);
        assert_eq!(shown["versions"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn one_word_in_two_contexts() {
        let place = Place::new();
        let ada = with_contexts(&place, &["billing", "planning"]);
        accepted(
            &place,
            &ada,
            "plan",
            "The work ahead.",
            &["--context", "planning"],
        );
        term(
            &place,
            "plan",
            "What a customer pays for each month.",
            &["--context", "billing"],
        );
        let terms = terms_of(&place, "plan");
        let contexts: Vec<&Value> = terms.iter().map(|term| &term["context"]).collect();
        assert_eq!(contexts, ["billing", "planning"]);
        for term in &terms {
            assert_eq!(term["versions"].as_array().unwrap().len(), 1, "{term}");
        }
    }

    #[test]
    fn an_event_of_a_context() {
        let place = Place::new();
        with_contexts(&place, &["checkout"]);
        term(
            &place,
            "order-placed",
            "A customer has paid for a cart.",
            &["--context", "checkout"],
        );
        let claim = place.last_signed()["claim"].clone();
        assert_eq!(claim["kind"], "term");
        for field in claim.as_object().unwrap().keys() {
            assert!(
                [
                    "name",
                    "kind",
                    "statement",
                    "scenarios",
                    "body",
                    "base",
                    "version"
                ]
                .contains(&field.as_str()),
                "{field}: {claim}"
            );
        }
    }

    #[test]
    fn an_amendment_that_names_no_binding() {
        let place = Place::new();
        let ada = with_contexts(&place, &["billing"]);
        let first = accepted(&place, &ada, "refund", REFUND, &["--context", "billing"]);
        term(&place, "refund", "Money given back.", &["--amends", &first]);
        assert_eq!(
            place.last_signed()["attach"]["contexts"],
            json!([at(&place, "billing")])
        );
        assert_eq!(terms_of(&place, "refund").len(), 1);
    }

    /// The refusal of `price` for two contexts, whatever else it names.
    fn refused_for_two(place: &Place, extra: &[&str]) {
        let mut all = vec!["--context", "catalog", "--context", "checkout"];
        all.extend(extra);
        place.refused(
            &proposing("price", "What a thing costs.", &all),
            "price binds the contexts catalog and checkout. Draw a context for the words that catalog and checkout share, and bind price to that context",
        );
    }

    #[test]
    fn a_term_for_two_contexts() {
        let place = Place::new();
        with_contexts(&place, &["catalog", "checkout"]);
        refused_for_two(&place, &[]);
    }

    #[test]
    fn an_amendment_for_two_contexts() {
        let place = Place::new();
        let ada = with_contexts(&place, &["catalog", "checkout"]);
        let price = accepted(
            &place,
            &ada,
            "price",
            "What a thing costs.",
            &["--repository", "shop"],
        );
        refused_for_two(&place, &["--amends", &price]);
        assert_eq!(place.status("price", &price), "accepted");
    }

    #[test]
    fn a_term_for_a_context_and_a_repository() {
        let place = Place::new();
        with_contexts(&place, &["catalog"]);
        place.refused(
            &proposing(
                "price",
                "What a thing costs.",
                &["--context", "catalog", "--repository", "shop"],
            ),
            BINDS_ONE,
        );
    }

    #[test]
    fn a_shared_word_in_a_context_drawn_for_it() {
        let place = Place::new();
        with_contexts(&place, &["core-utils"]);
        term(
            &place,
            "price",
            "What a thing costs.",
            &["--context", "core-utils"],
        );
        assert_eq!(place.show("price")["context"], "core-utils");
    }

    #[test]
    fn two_contexts_in_another_programs_entry() {
        let place = Place::new();
        with_contexts(&place, &["catalog", "checkout"]);
        let logged = by_hand(&place, "price", &["catalog", "checkout"], 13);
        assert_eq!(logged["counted"], false, "{logged}");
        let why = logged["reason"].as_str().unwrap();
        assert!(why.contains("catalog and checkout"), "{why}");
        assert!(why.contains("Draw a context"), "{why}");
    }

    #[test]
    fn a_term_of_a_context_of_rule_set_12() {
        let place = Place::new();
        with_contexts(&place, &["catalog"]);
        let logged = by_hand(&place, "price", &["catalog"], 12);
        assert_eq!(logged["counted"], false, "{logged}");
        let why = logged["reason"].as_str().unwrap();
        assert!(
            why.contains("a term of a context comes with rule set 13"),
            "{why}"
        );
    }

    /// A term of a context with a field that boom does not know in its
    /// claim and in what it binds counts as the one without them
    /// (a-reader-ignores-properties-its-pinned-set-lacks).
    #[test]
    fn a_term_of_a_context_with_a_field_that_boom_does_not_know() {
        let place = Place::new();
        with_contexts(&place, &["catalog"]);
        let entry = another_programs(&place, "price", &["catalog"], boom::judge::RULES);
        let mut signed: Value = serde_json::from_str(&entry.signed_part()).unwrap();
        for at in ["/claim", "/attach"] {
            signed.pointer_mut(at).unwrap()["colour"] = json!("ultramarine");
        }
        let signed = signed.to_string();
        place.synced_by_hand(&[boom::entry::Event::of(&signed, None, &[])]);
        let logged = place.log().pop().unwrap();
        assert_eq!(logged["counted"], true, "{logged}");
        assert_eq!(logged["signed"], signed.as_str());
        assert_eq!(place.show("price")["context"], "catalog");
    }

    /// The tables stop before a term of a context of a rule set that boom
    /// does not know, and it is never recorded as not counted.
    #[test]
    fn a_term_of_a_context_of_a_later_rule_set() {
        let place = Place::new();
        with_contexts(&place, &["catalog"]);
        let before = place.log().len();
        let later = boom::judge::RULES + 1;
        let entry = another_programs(&place, "price", &["catalog"], later);
        let event = boom::entry::Event::of(&entry.signed_part(), None, &[]);
        place.brought(&[(event.name.as_str(), event.args())]);
        let answer = place.json(&["log"]);
        assert_eq!(answer["entries"].as_array().unwrap().len(), before);
        assert_eq!(
            answer["stopped"],
            json!({"number": before + 1, "event": "v1.Proposed", "rules": later})
        );
    }

    #[test]
    fn one_term_in_two_contexts() {
        let place = Place::new();
        with_contexts(&place, &["billing", "planning"]);
        let billing = term(&place, "plan", "The work ahead.", &["--context", "billing"]);
        let planning = term(
            &place,
            "plan",
            "The work ahead.",
            &["--context", "planning"],
        );
        assert_ne!(billing, planning);
    }

    #[test]
    fn a_term_bound_to_another_version_of_its_context() {
        let versions = [&[][..], &["--path", "shop:docs/billing/**"]].map(|extra| {
            let place = Place::new();
            let ada = place.made();
            let billing = context(&place, "billing", extra);
            place.accepted("billing", &billing, &ada);
            (
                billing,
                term(&place, "plan", "The work ahead.", &["--context", "billing"]),
            )
        });
        assert_ne!(versions[0].0, versions[1].0);
        assert_eq!(versions[0].1, versions[1].1);
    }

    #[test]
    fn a_word_of_a_repository_and_of_its_context() {
        let place = Place::new();
        let ada = with_contexts(&place, &["billing"]);
        accepted(
            &place,
            &ada,
            "plan",
            "The work ahead.",
            &["--repository", "shop"],
        );
        term(
            &place,
            "plan",
            "What a customer pays for each month.",
            &["--context", "billing"],
        );
        assert_eq!(terms_of(&place, "plan").len(), 2);
    }
}

mod moved {
    use super::*;

    const MOVED: &str = "Money that billing gives back for an order.";

    /// A store of ada's with `billing` and `checkout` accepted and the term
    /// `refund` of `shop`, giving ada's key and the term's version.
    fn of_shop(place: &Place) -> (String, String) {
        let ada = with_contexts(place, &["billing", "checkout"]);
        let refund = accepted(place, &ada, "refund", REFUND, &["--repository", "shop"]);
        (ada, refund)
    }

    /// An agent's move of `refund@<from>` to `context`, giving its version.
    fn moving(place: &Place, from: &str, context: &str) -> String {
        term(
            place,
            "refund",
            MOVED,
            &["--amends", from, "--context", context],
        )
    }

    #[test]
    fn a_term_moved_from_its_repository() {
        let place = Place::new();
        let (_, from) = of_shop(&place);
        let version = moving(&place, &from, "billing");
        let terms = terms_of(&place, "refund");
        assert_eq!(terms[1]["context"], "billing");
        assert_eq!(terms[1]["newest"]["version"], version);
        assert_eq!(terms[1]["newest"]["base"], from);
        let answer = place.json(&["query", "--repository", "shop"]);
        let given: Vec<&Value> = answer["claims"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|claim| claim["name"] == "refund")
            .map(|claim| &claim["version"])
            .collect();
        assert_eq!(given, [&json!(from)]);
    }

    #[test]
    fn a_term_moved_from_the_whole_system() {
        let place = Place::new();
        let ada = with_contexts(&place, &["lineage"]);
        let link = accepted(&place, &ada, "link", "One hop.", &["--system"]);
        term(
            &place,
            "link",
            "One hop of a lineage.",
            &["--amends", &link, "--context", "lineage"],
        );
        assert_eq!(
            place.last_signed()["attach"]["contexts"],
            json!([at(&place, "lineage")])
        );
    }

    #[test]
    fn a_move_of_a_draft() {
        let place = Place::new();
        with_contexts(&place, &["billing"]);
        let draft = term(&place, "refund", REFUND, &["--repository", "shop"]);
        let args = proposing(
            "refund",
            MOVED,
            &["--amends", &draft, "--context", "billing"],
        );
        place.refused(&args, "only an accepted term moves to a context");
        place.refused(&args, "A term of billing can be proposed with no --amends");
    }

    #[test]
    fn a_move_to_a_context_that_has_the_word() {
        let place = Place::new();
        let (ada, from) = of_shop(&place);
        let own = accepted(&place, &ada, "refund", "Coins.", &["--context", "billing"]);
        place.refused(
            &proposing(
                "refund",
                MOVED,
                &["--amends", &from, "--context", "billing"],
            ),
            &format!("refund@{own}"),
        );
    }

    #[test]
    fn a_move_from_one_context_to_another() {
        let place = Place::new();
        let ada = with_contexts(&place, &["billing", "checkout"]);
        let own = accepted(&place, &ada, "refund", REFUND, &["--context", "billing"]);
        place.refused(
            &proposing(
                "refund",
                MOVED,
                &["--amends", &own, "--context", "checkout"],
            ),
            "a term amends a version of its own binding or moves to one context from a repository or the whole system",
        );
    }

    #[test]
    fn a_move_that_leaves_a_note_open() {
        let place = Place::new();
        let (ada, from) = of_shop(&place);
        let noted = place.noted(&format!("refund@{from}"), 0, "Say who gives it back.");
        let note = noted["note"].as_str().unwrap().to_owned();
        let moving = ["--amends", &from, "--context", "billing"];
        place.refused(&proposing("refund", MOVED, &moving), &note);
        // The move that answers it closes it.
        let answer = format!("{note}=Billing does.");
        let mut answering = moving.to_vec();
        answering.extend(["--answers", &answer]);
        let version = term(&place, "refund", MOVED, &answering);
        place.accepted("refund", &version, &ada);
        assert_eq!(place.status("refund", &version), "accepted");
    }

    #[test]
    fn a_new_draft_of_a_move() {
        let place = Place::new();
        let (ada, from) = of_shop(&place);
        let first = moving(&place, &from, "billing");
        let second = term(
            &place,
            "refund",
            "Money that billing returns.",
            &["--amends", &first],
        );
        assert_eq!(place.status("refund", &first), "superseded");
        assert_eq!(
            place.last_signed()["attach"]["contexts"],
            json!([at(&place, "billing")])
        );
        place.accepted("refund", &second, &ada);
        assert_eq!(place.status("refund", &second), "accepted");
        assert_eq!(place.status("refund", &from), "superseded");
    }

    #[test]
    fn a_move_accepted() {
        let place = Place::new();
        let (ada, from) = of_shop(&place);
        let version = moving(&place, &from, "billing");
        place.accepted("refund", &version, &ada);
        // The person reads what leaves force before the key signs.
        assert!(
            place.keys.told().contains(&format!(
                "moves refund@{from} from shop to the context billing"
            )),
            "{}",
            place.keys.told()
        );
        assert_eq!(place.status("refund", &version), "accepted");
        assert_eq!(place.status("refund", &from), "superseded");
        let terms = terms_of(&place, "refund");
        assert_eq!(terms[0]["repository"], "shop");
        assert_eq!(terms[0]["accepted"], Value::Null);
        assert_eq!(terms[1]["accepted"], version);
    }

    /// The text of `boom rules` drops the wider term, and names the entry
    /// of the accept that moved it as the one that changed it last.
    #[test]
    fn the_rules_after_a_move() {
        let place = Place::new();
        let (ada, from) = of_shop(&place);
        let version = moving(&place, &from, "billing");
        let rules = || place.json(&["rules", "--repository", "shop"]);
        assert!(rules().to_string().contains(REFUND));
        place.accepted("refund", &version, &ada);
        let after = rules();
        assert!(!after.to_string().contains(REFUND), "{after}");
        assert_eq!(after["entry"], place.log().len(), "{after}");
    }

    /// Asserts that ada's accept of `targets` exits 2 with each of `words`,
    /// before a key signs, and appends nothing.
    fn accept_refused(place: &Place, ada: &str, targets: &[String], words: &[&str]) {
        let signatures = place.keys.signatures();
        let mut args = vec!["accept"];
        args.extend(targets.iter().map(String::as_str));
        args.extend(["--key", ada]);
        for word in words {
            place.refused(&args, word);
        }
        assert_eq!(place.keys.signatures(), signatures);
    }

    #[test]
    fn a_term_that_changed_while_its_move_waited() {
        let place = Place::new();
        let (ada, from) = of_shop(&place);
        let version = moving(&place, &from, "billing");
        let next = accepted(&place, &ada, "refund", "Money.", &["--amends", &from]);
        accept_refused(
            &place,
            &ada,
            &[format!("refund@{version}")],
            &[&format!("refund@{next} is accepted")],
        );
        assert_eq!(place.status("refund", &next), "accepted");
    }

    #[test]
    fn a_context_that_waits() {
        let place = Place::new();
        let ada = place.made();
        let from = accepted(&place, &ada, "refund", REFUND, &["--repository", "shop"]);
        let billing = context(&place, "billing", &[]);
        let version = moving(&place, &from, "billing");
        let moved = format!("refund@{version}");
        accept_refused(
            &place,
            &ada,
            std::slice::from_ref(&moved),
            &["the context billing has no accepted version"],
        );
        place.json(&[
            "accept",
            &moved,
            &format!("billing@{billing}"),
            "--key",
            &ada,
        ]);
        assert_eq!(place.status("refund", &version), "accepted");
        assert_eq!(place.status("refund", &from), "superseded");
    }

    #[test]
    fn two_moves_of_one_term() {
        let place = Place::new();
        let (ada, from) = of_shop(&place);
        let targets = ["billing", "checkout"]
            .map(|context| format!("refund@{}", moving(&place, &from, context)));
        accept_refused(
            &place,
            &ada,
            &targets,
            &[&targets[0], &targets[1], &format!("refund@{from}")],
        );
    }
}

mod kept {
    use super::*;

    /// Accepted terms of `shop` and of the whole system that a boom of rule
    /// set 12 wrote, each entry committed by hand.
    #[test]
    fn a_store_from_before_terms_of_contexts() {
        use boom::claim::{Binding, Proposal};
        use boom::entry::{Act, Actor, Entry};
        let place = Place::new();
        let ada = place.made();
        let mut terms = Vec::new();
        for (name, binding) in [
            ("refund", Binding::Repository("shop".to_owned())),
            ("link", Binding::System),
        ] {
            let claim = Proposal::term(name, REFUND, None, None, &binding, &[]);
            let version = claim.version.clone();
            place.append_by_hand(
                &Entry {
                    at: 1_763_424_100,
                    rules: 12,
                    read: None,
                    actor: Actor::Agent {
                        provenance: "run-1".to_owned(),
                    },
                    act: Act::Proposed {
                        claim: Box::new(claim),
                        imported: None,
                        attach: binding.repository().map(|name| boom::entry::Attach {
                            repositories: vec![name.to_owned()],
                            contexts: Vec::new(),
                        }),
                        correlation: None,
                    },
                },
                None,
            );
            place.append_by_hand(
                &Entry {
                    rules: 12,
                    ..support::accept_entry("ada", name, &version)
                },
                Some(std::path::Path::new(&ada)),
            );
            terms.push((name, version));
        }
        place.tables_deleted();
        assert_eq!(place.json(&["verify"])["tree"], "holds");
        let answer = place.json(&["query", "--repository", "shop"]);
        for (name, version) in &terms {
            assert_eq!(place.status(name, version), "accepted");
            assert!(
                answer["claims"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|claim| claim["name"] == *name && claim["version"] == *version),
                "{name}: {answer}"
            );
        }
    }

    #[test]
    fn a_new_version_for_the_same_repository() {
        let place = Place::new();
        let ada = with_contexts(&place, &["billing"]);
        let first = accepted(&place, &ada, "refund", REFUND, &["--repository", "shop"]);
        term(&place, "refund", "Money given back.", &["--amends", &first]);
        let attach = place.last_signed()["attach"].clone();
        assert_eq!(attach["repositories"], json!(["shop"]));
        assert_eq!(terms_of(&place, "refund").len(), 1);
    }

    /// Each term of the examples that came before terms of contexts has
    /// the fingerprint that its entry names.
    #[test]
    fn a_version_from_before_terms_of_contexts() {
        let mut terms = 0;
        for example in ["claims", "context-map", "relationships"] {
            for (counted, signed) in super::super::examples::judged(example) {
                if signed["claim"]["kind"] != "term" {
                    continue;
                }
                assert!(counted, "{signed}");
                let claim: boom::claim::Proposal =
                    serde_json::from_value(signed["claim"].clone()).unwrap();
                let binding = signed["attach"]["repositories"][0]
                    .as_str()
                    .map(|name| boom::claim::Binding::Repository(name.to_owned()));
                assert_eq!(claim.fingerprint(binding.as_ref()), claim.version);
                terms += 1;
            }
        }
        assert!(terms > 3, "{terms}");
    }

    /// The relationships that rule set 12 wrote are proposed and accepted as
    /// they were: three stand, and the one whose term crosses in another
    /// relationship of its pair counts for nothing.
    #[test]
    fn a_relationship_of_rule_set_12() {
        let (mut proposed, mut accepted, mut refused) = (Vec::new(), Vec::new(), Vec::new());
        for (counted, signed) in super::super::examples::judged("relationships") {
            if signed["rules"] != 12 {
                continue;
            }
            let claim = &signed["claim"];
            if claim["kind"] == "relationship" {
                let of = if counted { &mut proposed } else { &mut refused };
                of.push((claim["name"].clone(), claim["version"].clone()));
            }
            if signed["act"] == "accepted" && counted {
                accepted.push(signed);
            }
        }
        assert_eq!(refused.len(), 1, "{refused:?}");
        let standing = super::super::examples::read_of("relationships", |db| {
            db.rows(
                "SELECT name, standing FROM claims \
                 WHERE kind = 'relationship' AND standing IS NOT NULL",
                &[],
            )
            .unwrap()
            .iter()
            .map(|row| {
                let (name, version): (String, String) = (row.get(0).unwrap(), row.get(1).unwrap());
                (json!(name), json!(version))
            })
            .collect::<Vec<_>>()
        });
        assert_eq!(standing.len(), 3, "{standing:?}");
        for one in &standing {
            assert!(proposed.contains(one), "{one:?}: {proposed:?}");
        }
        assert!(!accepted.is_empty(), "a person accepted one by rule set 12");
    }
}

mod show {
    use super::*;

    #[test]
    fn a_word_of_a_repository_and_of_two_contexts_shown() {
        let place = Place::new();
        // A repository after `context:` in the order of text, and one before.
        with_contexts(&place, &["planning", "billing"]);
        term(
            &place,
            "plan",
            "The next month.",
            &["--context", "planning"],
        );
        term(&place, "plan", "What is paid.", &["--context", "billing"]);
        term(&place, "plan", "The work.", &["--repository", "shop"]);
        let found: Vec<(Value, Value)> = terms_of(&place, "plan")
            .iter()
            .map(|term| (term["repository"].clone(), term["context"].clone()))
            .collect();
        assert_eq!(
            found,
            [
                (json!("shop"), Value::Null),
                (Value::Null, json!("billing")),
                (Value::Null, json!("planning")),
            ]
        );
        let words = place.run(&["show", "plan"]).stdout;
        let places: Vec<usize> = [
            "binds: shop",
            "binds: the context billing@",
            "binds: the context planning@",
        ]
        .iter()
        .map(|binds| {
            words
                .find(binds)
                .unwrap_or_else(|| panic!("{binds}: {words}"))
        })
        .collect();
        assert!(places.is_sorted(), "{words}");
    }
}

mod narrowest {
    use super::*;

    const IN_BILLING: &str = "shop:src/billing/refund.rs";

    /// A store of ada's whose word `plan` is accepted for `shop` and for the
    /// context `billing`, giving ada's key.
    fn planned(place: &Place) -> String {
        let ada = with_contexts(place, &["billing"]);
        accepted(
            place,
            &ada,
            "plan",
            "The work ahead.",
            &["--repository", "shop"],
        );
        accepted(
            place,
            &ada,
            "plan",
            "What a customer pays for.",
            &["--context", "billing"],
        );
        ada
    }

    #[test]
    fn a_file_of_the_context() {
        let place = Place::new();
        planned(&place);
        let answer = place.json(&["query", "--path", IN_BILLING]);
        assert_eq!(contexts_given(&answer, "plan"), ["billing"]);
    }

    #[test]
    fn a_file_outside_the_context() {
        let place = Place::new();
        planned(&place);
        let answer = place.json(&["query", "--path", "shop:README.md"]);
        assert_eq!(contexts_given(&answer, "plan"), [Value::Null]);
    }

    #[test]
    fn two_files_one_in_the_context() {
        let place = Place::new();
        planned(&place);
        let answer = place.json(&["query", "--path", IN_BILLING, "--path", "shop:README.md"]);
        assert_eq!(
            contexts_given(&answer, "plan"),
            [Value::Null, json!("billing")]
        );
    }

    #[test]
    fn a_file_of_two_contexts() {
        let place = Place::new();
        let ada = planned(&place);
        let planning = context(&place, "planning", &["--path", "shop:src/billing/*.rs"]);
        place.accepted("planning", &planning, &ada);
        accepted(
            &place,
            &ada,
            "plan",
            "The next month.",
            &["--context", "planning"],
        );
        let answer = place.json(&["query", "--path", IN_BILLING]);
        assert_eq!(contexts_given(&answer, "plan"), ["billing", "planning"]);
    }

    #[test]
    fn the_repository_with_no_file() {
        let place = Place::new();
        planned(&place);
        let answer = place.json(&["query", "--repository", "shop"]);
        assert_eq!(contexts_given(&answer, "plan"), [Value::Null]);
        let rules = place.run(&["rules", "--repository", "shop"]);
        assert!(rules.stdout.contains("plan: The work ahead."), "{rules:?}");
        // A term of a context alone is no line and in no count.
        assert!(
            !rules.stdout.contains("What a customer pays for."),
            "{rules:?}"
        );
        let given = place.json(&["rules", "--repository", "shop"]);
        assert_eq!(given["system"], json!([]));
        assert_eq!(given["rules"].as_array().unwrap().len(), 1, "{given}");
        assert_eq!(given["contexts"], json!([{"name": "billing", "rules": []}]));
        let counted = boom::rules::KINDS.to_vec();
        let counts = place
            .opened()
            .read(|db| Ok(boom::rules::read(db, "shop", &counted)?.counts))
            .unwrap();
        assert_eq!(counts.all(), 1, "{counts:?}");
    }

    #[test]
    fn searched_in_the_repository() {
        let place = Place::new();
        planned(&place);
        let answer = place.json(&["search", "plan", "--repository", "shop"]);
        let mut given = contexts_given(&answer, "plan");
        given.sort_by_key(Value::is_string);
        assert_eq!(given, [Value::Null, json!("billing")]);
    }
}

mod check {
    use super::*;

    /// A store of ada's that registers `shop`, with `billing` accepted, and
    /// a worktree of `shop`; giving ada's key and the worktree.
    fn shop(place: &Place) -> (String, std::path::PathBuf) {
        let ada = with_contexts(place, &["billing"]);
        place.repo_added(&ada, "shop", SHOP_REMOTE);
        let folder = place.repository("shop", Some(SHOP_REMOTE));
        std::fs::create_dir_all(folder.join("src/billing")).unwrap();
        (ada, folder)
    }

    /// The file `path` of `folder`, holding `text`, as an argument.
    fn file(folder: &std::path::Path, path: &str, text: &str) -> String {
        let file = folder.join(path);
        std::fs::write(&file, text).unwrap();
        path_arg(&file)
    }

    fn checked(place: &Place, files: &[&str]) -> boom::cli::Outcome {
        let mut args = vec!["terms", "check"];
        args.extend(files);
        place.run(&args)
    }

    #[test]
    fn a_term_of_the_files_context() {
        let place = Place::new();
        let (ada, folder) = shop(&place);
        accepted(
            &place,
            &ada,
            "refund",
            REFUND,
            &["--context", "billing", "--replaces", "payback"],
        );
        let inside = file(&folder, "src/billing/a.md", "The payback is late.\n");
        let outside = file(&folder, "a.md", "The payback is late.\n");
        let outcome = checked(&place, &[&inside, &outside]);
        assert_eq!(outcome.code, 2, "{outcome:?}");
        assert!(
            outcome.stderr.contains(&format!("{inside}:1: \"payback\"")),
            "{outcome:?}"
        );
        assert!(
            outcome.stderr.contains("refund in the context billing"),
            "{outcome:?}"
        );
        assert!(!outcome.stderr.contains(&outside), "{outcome:?}");
    }

    #[test]
    fn a_term_of_a_context_as_json() {
        let place = Place::new();
        let (ada, folder) = shop(&place);
        accepted(
            &place,
            &ada,
            "refund",
            REFUND,
            &["--context", "billing", "--replaces", "payback"],
        );
        let inside = file(&folder, "src/billing/a.md", "The payback is late.\n");
        let outcome = checked(&place, &[&inside, "--json"]);
        let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
        let found = &answer["refused"]["found"][0];
        assert_eq!(found["word"], "payback");
        assert_eq!(found["term"], "refund");
        assert_eq!(found["context"], "billing");
        assert_eq!(found["repository"], Value::Null);
    }

    #[test]
    fn a_contexts_own_term_for_the_word() {
        let place = Place::new();
        let (ada, folder) = shop(&place);
        accepted(
            &place,
            &ada,
            "refund",
            REFUND,
            &["--repository", "shop", "--replaces", "payback"],
        );
        accepted(&place, &ada, "refund", "Coins.", &["--context", "billing"]);
        let inside = file(&folder, "src/billing/a.md", "The payback is late.\n");
        let outcome = checked(&place, &[&inside]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
    }

    /// The store of [`shop`] whose term `allowance` of `shop` replaces
    /// `plan`, which is itself a term of `billing`.
    fn replaced(place: &Place) -> std::path::PathBuf {
        let (ada, folder) = shop(place);
        accepted(
            place,
            &ada,
            "allowance",
            "What a person may spend.",
            &["--repository", "shop", "--replaces", "plan"],
        );
        accepted(
            place,
            &ada,
            "plan",
            "What a customer pays for.",
            &["--context", "billing"],
        );
        folder
    }

    #[test]
    fn a_term_of_the_context_that_another_term_replaces() {
        let place = Place::new();
        let folder = replaced(&place);
        let inside = file(&folder, "src/billing/a.md", "The plan is paid.\n");
        let outcome = checked(&place, &[&inside]);
        assert_eq!(outcome.code, 0, "{outcome:?}");
    }

    #[test]
    fn the_same_word_outside_the_context() {
        let place = Place::new();
        let folder = replaced(&place);
        let outside = file(&folder, "a.md", "The plan is paid.\n");
        let outcome = checked(&place, &[&outside]);
        assert_eq!(outcome.code, 2, "{outcome:?}");
        for word in ["plan", "allowance"] {
            assert!(outcome.stderr.contains(word), "{outcome:?}");
        }
    }

    #[test]
    fn the_same_word_at_a_hook() {
        let place = Place::new();
        let folder = replaced(&place);
        let event = json!({
            "tool_name": "Write",
            "tool_input": {
                "file_path": path_arg(&folder.join("src/billing/new.md")),
                "content": "The plan is paid.\n",
            },
        });
        let store = place.store_arg();
        let outcome = boom::cli::run_with_input(
            ["terms", "check", "--hook", "--store", &store],
            &place.keys,
            &place.env,
            &mut event.to_string().as_bytes(),
        );
        assert_eq!(outcome.code, 0, "{outcome:?}");
        assert_eq!(outcome.stderr, "", "{outcome:?}");
    }
}

/// The body of the context `checkout`.
const OFFERS: &str =
    "It offers its neighbours each placed order.\n\nIt leaves to them what a thing costs.\n";

const CART: &str = "What a person will buy.";
const PLACED: &str = "A customer has paid for a cart.";

/// A store of ada's with the context `checkout` accepted with [`OFFERS`] as
/// its body, giving ada's key.
fn checkout(place: &Place) -> String {
    let ada = place.made();
    let body = place.file("checkout.md", OFFERS);
    let version = context(place, "checkout", &["--body", &body]);
    place.accepted("checkout", &version, &ada);
    ada
}

/// The store of [`checkout`] with the terms `order-placed` and `cart`,
/// which replaces `basket`, accepted for it.
fn with_language(place: &Place) -> String {
    let ada = checkout(place);
    let on = ["--context", "checkout"];
    accepted(place, &ada, "order-placed", PLACED, &on);
    accepted(
        place,
        &ada,
        "cart",
        CART,
        &["--context", "checkout", "--replaces", "basket"],
    );
    ada
}

mod query {
    use super::*;

    /// The context `name` of the answer of `boom query <args>`.
    fn given(place: &Place, name: &str, args: &[&str]) -> (Value, Value) {
        let mut all = vec!["query"];
        all.extend(args);
        let answer = place.json(&all);
        let claim = answer["claims"]
            .as_array()
            .unwrap()
            .iter()
            .find(|claim| claim["name"] == name)
            .unwrap_or_else(|| panic!("{answer}"))
            .clone();
        (answer, claim)
    }

    const SHOP: &[&str] = &["--repository", "shop"];

    /// Asserts that `claim` is `checkout` with its body and its language.
    fn holds_its_language(place: &Place, claim: &Value) {
        assert_eq!(
            claim["statement"],
            "The checkout context is responsible for its part of the shop."
        );
        assert_eq!(claim["body_text"], OFFERS);
        let version = |name: &str| place.show(name)["accepted"].clone();
        assert_eq!(
            claim["language"],
            json!([
                {"name": "cart", "version": version("cart"), "statement": CART},
                {"name": "order-placed", "version": version("order-placed"), "statement": PLACED},
            ])
        );
    }

    #[test]
    fn a_context_and_its_language() {
        let place = Place::new();
        with_language(&place);
        let (answer, claim) = given(&place, "checkout", SHOP);
        holds_its_language(&place, &claim);
        assert_eq!(answer["claims"].as_array().unwrap().len(), 1, "{answer}");
    }

    #[test]
    fn a_context_and_its_language_in_words() {
        let place = Place::new();
        with_language(&place);
        let words = place.run(&["query", "--repository", "shop"]).stdout;
        let (_, under) = words.split_once("context checkout@").unwrap();
        let lines: Vec<&str> = under.lines().skip(1).collect();
        assert_eq!(
            lines,
            [
                "  testing tier the policy file's, planning tier the policy file's",
                "  It offers its neighbours each placed order.",
                "",
                "  It leaves to them what a thing costs.",
                "  language:",
                &format!("    cart: {CART}"),
                &format!("    order-placed: {PLACED}"),
            ]
        );
    }

    #[test]
    fn a_context_with_no_body_and_no_term() {
        let place = Place::new();
        with_contexts(&place, &["checkout"]);
        let (_, claim) = given(&place, "checkout", SHOP);
        assert!(claim.as_object().unwrap().contains_key("body_text"));
        assert_eq!(claim["body_text"], Value::Null);
        assert_eq!(claim["language"], json!([]));
        let words = place.run(&["query", "--repository", "shop"]).stdout;
        assert!(words.contains("  language: no accepted term\n"), "{words}");
    }

    #[test]
    fn a_terms_old_words() {
        let place = Place::new();
        with_language(&place);
        for extra in [&[][..], &["--json"]] {
            let mut args = vec!["query", "--repository", "shop"];
            args.extend(extra);
            let answer = place.run(&args).stdout;
            assert!(answer.contains("cart"), "{answer}");
            assert!(!answer.contains("basket"), "{answer}");
        }
    }

    #[test]
    fn a_term_that_waits_for_a_context() {
        let place = Place::new();
        checkout(&place);
        term(&place, "cart", CART, &["--context", "checkout"]);
        let (_, claim) = given(&place, "checkout", SHOP);
        assert_eq!(claim["language"], json!([]));
    }

    #[test]
    fn the_contexts_with_a_path() {
        let place = Place::new();
        with_language(&place);
        let (answer, claim) = given(&place, "checkout", &["--path", "shop:src/checkout/cart.rs"]);
        holds_its_language(&place, &claim);
        for name in ["cart", "order-placed"] {
            assert_eq!(contexts_given(&answer, name), ["checkout"], "{answer}");
        }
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

    /// The part of `html` from `heading` to the next heading of its level.
    fn under<'a>(html: &'a str, heading: &str) -> &'a str {
        let (_, rest) = html
            .split_once(&format!("{heading}</h2>"))
            .unwrap_or_else(|| panic!("{heading}: {html}"));
        rest.split_once("<h2").map_or(rest, |(part, _)| part)
    }

    #[test]
    fn a_context_with_a_language() {
        let place = Place::new();
        with_language(&place);
        let html = page(&place, "claims/checkout");
        assert!(
            under(&html, "What it is responsible for")
                .contains("The checkout context is responsible for its part of the shop."),
            "{html}"
        );
        let offers = under(&html, "What it offers and leaves");
        for words in [
            "It offers its neighbours each placed order.",
            "It leaves to them what a thing costs.",
        ] {
            assert!(offers.contains(words), "{words}: {offers}");
        }
        let language = under(&html, "Its language");
        for (name, meaning) in [("cart", CART), ("order-placed", PLACED)] {
            assert!(
                language.contains(&format!("/claims/{}\">", at(&place, name))),
                "{language}"
            );
            assert!(language.contains(meaning), "{language}");
        }
        assert!(
            language.find(CART).unwrap() < language.find(PLACED).unwrap(),
            "{language}"
        );
        assert!(!html.contains("basket"), "{html}");
    }

    #[test]
    fn a_term_given_one_time() {
        let place = Place::new();
        let ada = with_language(&place);
        let rule = version(&place.json(&[
            "propose",
            "invariant",
            "an-order-has-a-total",
            "Each order has one total.",
            "--context",
            "checkout",
            "--provenance",
            "run-1",
        ]));
        place.accepted("an-order-has-a-total", &rule, &ada);
        let html = page(&place, "claims/checkout");
        let bound = under(&html, "The accepted claims that bind it");
        assert!(
            bound.contains("data-claim=\"an-order-has-a-total\""),
            "{bound}"
        );
        assert!(!bound.contains("data-claim=\"cart\""), "{bound}");
        assert!(under(&html, "Its language").contains("data-claim=\"cart\""));
    }

    #[test]
    fn a_context_with_no_body_and_no_term() {
        let place = Place::new();
        with_contexts(&place, &["checkout"]);
        let html = page(&place, "claims/checkout");
        assert!(
            under(&html, "What it offers and leaves")
                .contains("It does not say what it offers its neighbours and leaves to them."),
            "{html}"
        );
        assert!(
            under(&html, "Its language").contains("No accepted term binds it."),
            "{html}"
        );
    }

    #[test]
    fn a_term_that_waits() {
        let place = Place::new();
        checkout(&place);
        term(&place, "cart", CART, &["--context", "checkout"]);
        let html = page(&place, "claims/checkout");
        assert!(
            under(&html, "Its language").contains("No accepted term binds it."),
            "{html}"
        );
    }

    #[test]
    fn a_note_on_a_contexts_paragraph() {
        let place = Place::new();
        let ada = checkout(&place);
        place.settings_key(&ada);
        let html = page(&place, "claims/checkout");
        for n in 0..=2 {
            let (_, rest) = html
                .split_once(&format!("id=\"p{n}\""))
                .unwrap_or_else(|| panic!("no paragraph {n}: {html}"));
            let section = rest.split_once("</section>").unwrap().0;
            assert!(section.contains("<form"), "{n}: {section}");
        }
        assert!(!html.contains("id=\"p3\""), "{html}");
    }

    /// An edge to a context's term is not out of date where the term of the
    /// repository with the same word stands at another version, and only
    /// the page of the term that it names gives it.
    #[test]
    fn an_edge_to_one_of_two_terms() {
        let place = Place::new();
        let ada = with_language(&place);
        let wider = accepted(
            &place,
            &ada,
            "cart",
            "A trolley.",
            &["--repository", "shop"],
        );
        let own = terms_of(&place, "cart")[1]["accepted"]
            .as_str()
            .unwrap()
            .to_owned();
        place.json(&[
            "propose",
            "invariant",
            "a-cart-has-one-owner",
            "Each cart has one owner.",
            "--context",
            "checkout",
            "--source",
            &format!("cart@{own}"),
            "--provenance",
            "run-1",
        ]);
        let html = page(&place, "claims/a-cart-has-one-owner");
        assert!(html.contains(&format!("cart@{own}")), "{html}");
        assert!(!html.contains("out of date"), "{html}");
        let named = "data-claim=\"a-cart-has-one-owner\"";
        let of_context = page(&place, &format!("claims/cart@{own}"));
        assert!(of_context.contains(named), "{of_context}");
        let of_shop = page(&place, &format!("claims/cart@{wider}"));
        assert!(!of_shop.contains(named), "{of_shop}");
    }

    #[test]
    fn the_terms_view_by_context() {
        let place = Place::new();
        with_language(&place);
        let html = page(&place, "terms");
        let (_, rest) = html
            .split_once("id=\"shop/checkout\"")
            .unwrap_or_else(|| panic!("{html}"));
        assert!(rest.contains("data-claim=\"cart\""), "{rest}");
        assert!(rest.contains(CART), "{rest}");
    }
}
