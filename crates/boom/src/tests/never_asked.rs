//! What a decision and a rule need, `boom propose` and the MCP tool
//! `propose` ask of new words alone. A claim of an older boom that would be
//! refused today is read, answered, synced and copied as it stands, and an
//! import proposes each record in the words of its file.

use super::decisions::{event_of_an_older_boom, of_an_older_boom};
use super::support;

use boom::claim::Kind;
use serde_json::json;
use support::Place;

/// The words of a claim that `boom propose` refuses today.
struct Old {
    kind: Kind,
    name: &'static str,
    statement: &'static str,
    body: &'static str,
}

/// A decision with none of its parts, and a rule of three sentences whose
/// details say how it works.
const OLD: [Old; 2] = [
    Old {
        kind: Kind::Decision,
        name: "noon",
        statement: "The shop bakes at noon.",
        body: "The second batch is ready by one o'clock.\n",
    },
    Old {
        kind: Kind::Invariant,
        name: "fresh",
        statement: "Each loaf is fresh. The oven starts at dawn. A baker looks at it.",
        body: "The baker reads the shelf list and takes the old loaves away.\n",
    },
];

impl Old {
    /// Its version, in the log as an older boom proposed it, which waits.
    fn waits(&self, place: &Place) -> String {
        of_an_older_boom(place, self.kind, self.name, self.statement, self.body)
    }

    /// Asserts that `boom show` gives `version` with its words and `status`,
    /// and that the log replays to the tables.
    fn stands(&self, place: &Place, version: &str, status: &str) {
        let shown = place.show(&format!("{}@{version}", self.name));
        assert_eq!(shown["statement"], self.statement, "{shown}");
        assert_eq!(shown["body"], self.body, "{shown}");
        assert_eq!(shown["status"], status, "{shown}");
        let verified = place.run(&["verify"]);
        assert_eq!(verified.code, 0, "{verified:?}");
    }
}

/// The words of each claim here are refused when they are new, so the tests
/// after this one show that nothing else asks.
#[test]
fn new_words_are_asked() {
    for old in &OLD {
        let place = Place::new();
        place.made();
        let body = place.file("body.md", old.body);
        let kind = old.kind.as_str();
        let args = ["propose", kind, old.name, old.statement, "--body", &body];
        place.refused(
            &[&args[..], &["--provenance", "run-1"]].concat(),
            "and nothing is written",
        );
    }
}

#[test]
fn a_claim_that_waited_before_the_check_and_show() {
    for old in &OLD {
        let place = Place::new();
        place.made();
        let version = old.waits(&place);
        old.stands(&place, &version, "proposed");
    }
}

#[test]
fn accept() {
    for old in &OLD {
        let place = Place::new();
        let ada = place.made();
        let version = old.waits(&place);
        place.accepted(old.name, &version, &ada);
        old.stands(&place, &version, "accepted");
    }
}

#[test]
fn reject() {
    for old in &OLD {
        let place = Place::new();
        let ada = place.made();
        let version = old.waits(&place);
        let target = format!("{}@{version}", old.name);
        place.json(&["reject", &target, "--reason", "We close.", "--key", &ada]);
        old.stands(&place, &version, "rejected");
    }
}

#[test]
fn note() {
    for old in &OLD {
        let place = Place::new();
        place.made();
        let version = old.waits(&place);
        place.noted(&format!("{}@{version}", old.name), 1, "Who does it?");
        old.stands(&place, &version, "proposed");
    }
}

#[test]
fn rules_and_search() {
    let place = Place::new();
    let ada = place.made();
    place.repo_added(&ada, "shop", support::SHOP_REMOTE);
    for old in &OLD {
        let version = old.waits(&place);
        place.accepted(old.name, &version, &ada);
    }
    let rules = place.run(&["rules", "--repository", "shop"]);
    assert_eq!(rules.code, 0, "{rules:?}");
    let [decision, rule] = &OLD;
    assert!(
        rules.stdout.lines().any(|line| line == decision.name),
        "a decision is given by its name: {rules:?}"
    );
    assert!(
        rules.stdout.contains(rule.statement),
        "a rule is given with its statement: {rules:?}"
    );
    for old in &OLD {
        let found = place.json(&["search", old.statement, "--repository", "shop"]);
        assert_eq!(found["claims"][0]["name"], old.name, "{found}");
    }
}

/// The sync brings the event of another copy, and the store's materializers
/// alone judge it.
#[test]
fn sync() {
    for old in &OLD {
        let place = Place::new();
        place.made();
        let (version, event) = event_of_an_older_boom(old.kind, old.name, old.statement, old.body);
        place.synced_by_hand(&[event]);
        old.stands(&place, &version, "proposed");
    }
}

#[test]
fn import() {
    let place = Place::new();
    place.made();
    let [decision, rule] = &OLD;
    let records = place.folder(
        "adr",
        &[(
            "0001-noon.md",
            format!("# {}\n\n{}", decision.statement, decision.body).as_str(),
        )],
    );
    let pages = place.folder(
        "rules",
        &[
            (
                "core.md",
                format!("# Rules\n\n## Rules\n\n- **[core.1]** {}\n", rule.statement).as_str(),
            ),
            (
                "core-details.md",
                format!("# Details\n\n- **core.1** {}", rule.body).as_str(),
            ),
        ],
    );
    let page = format!("{pages}/core.md");
    for (form, from, source, name, old) in [
        ("adr", &records, "0001-noon.md", "noon", decision),
        ("rules", &page, "core.1", "fresh", rule),
    ] {
        let mut drafts = json!({"format": "boom-import-drafts/2", "records": {}});
        drafts["records"][source] = json!({"name": name});
        let drafts = place.file("drafts.json", &drafts.to_string());
        let args = ["import", form, from, "--repository", "shop"];
        place.json(&[&args[..], &["--drafts", &drafts, "--provenance", "run-1"]].concat());
        let proposed = place.last_proposal(name);
        assert_eq!(proposed.kind, old.kind);
        assert_eq!(proposed.statement, old.statement);
        assert!(proposed.body.is_some(), "{form} imports the body");
        assert_eq!(place.status(name, &proposed.version), "proposed");
    }
}

/// `boom supersede` with no new words copies those of the accepted claim.
#[test]
fn a_supersession_that_copies_an_accepted_claim() {
    for old in &OLD {
        let place = Place::new();
        let ada = place.made();
        let version = old.waits(&place);
        place.accepted(old.name, &version, &ada);
        let other = of_an_older_boom(&place, old.kind, "other", old.statement, old.body);
        place.accepted("other", &other, &ada);
        place.json(&[
            "supersede",
            "other",
            old.name,
            "--reason",
            "a duplicate",
            "--provenance",
            "run-1",
        ]);
        let copied = place.last_proposal(old.name);
        assert_ne!(copied.version, version);
        old.stands(&place, &copied.version, "proposed");
    }
}
