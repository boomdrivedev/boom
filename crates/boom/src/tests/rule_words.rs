//! What `boom propose` asks of the words of a rule: one or two sentences,
//! and details that hold examples alone. A rule that a log holds already
//! never meets the check.

use super::decisions::{of_an_older_boom, refused_in};
use super::support;

use boom::claim::Kind;
use boom::rule::refusal;
use serde_json::json;
use support::Place;

/// The examples of the rule of the skill `writing-decisions`.
const EXAMPLES: &str = "Breaks the rule:\n- a loaf of yesterday on the shelf\n\nDoes not break it:\n- a loaf of yesterday in the staff room\n";

const FRESH: &str = "Each loaf on the shelf is baked that day.";

const LONG: &str = "Each loaf is fresh. The oven starts at dawn. A baker looks at it.";

#[test]
fn one_or_two_sentences() {
    for statement in [
        FRESH,
        "Each loaf on the shelf is baked that day. An older loaf leaves the shelf",
        "A loaf, e.g. a roll, is baked that day, i.e. today. No. 4 is no loaf of ours.",
        "The file `a. b. c.` names each loaf. Plan B. is for cakes... and for rolls.",
    ] {
        assert_eq!(refusal("fresh", Some(statement), None), None, "{statement}");
    }
    for statement in [LONG, "Is it fresh? It is! Sell it."] {
        let said = refusal("fresh", Some(statement), None).unwrap();
        assert!(said.contains("- Its statement is 3 sentences,"), "{said}");
    }
}

#[test]
fn examples_alone() {
    for body in [
        EXAMPLES,
        "## What breaks it\n\n- an old loaf\n\n## What does not break it\n\n- a cake\n",
        "This breaks the invariant:\n\n1. an old loaf\n",
        "Breaks the rule: an old loaf.\n\nSource: the-bakery-bakes-at-noon.\n",
    ] {
        assert_eq!(refusal("fresh", None, Some(body)), None, "{body}");
    }
    for (more, line) in [
        ("The oven starts at dawn.\n\n", 1),
        ("- an old loaf\n\n", 1),
        (
            "Breaks the rule:\n- an old loaf\n\nThe baker looks at each loaf.\n\n",
            4,
        ),
        (
            "Breaks the rule:\n- an old loaf\n\n## Options\n\n1. Bake twice.\n\n",
            4,
        ),
    ] {
        let said = refusal("fresh", None, Some(&format!("{more}{EXAMPLES}"))).unwrap();
        let words = format!("- Its details hold more than examples, from line {line}:");
        assert!(said.contains(&words), "{said}");
    }
}

/// Both faults come in one refusal of the command and of the MCP tool, and
/// nothing is written.
#[test]
fn every_fault_at_once() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let body = "The oven starts at dawn.\n";
    let file = place.file("fresh.md", body);
    let outcome = place.run(&[
        "propose",
        "invariant",
        "fresh",
        LONG,
        "--body",
        &file,
        "--provenance",
        "run-1",
    ]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    let opening = "boom: refused: the rule fresh holds more than a rule, and nothing is written. Move how it works into the spec of its part. What was chosen, over what and why belongs in a decision. Mend these 2 and propose it again; the skill boom:writing-decisions says how:\n- Its statement is 3 sentences,";
    assert!(outcome.stderr.starts_with(opening), "{outcome:?}");
    let result = place.call(
        "propose",
        json!({"kind": "invariant", "name": "fresh", "statement": LONG, "provenance": "run-1"}),
    );
    assert_eq!(result["isError"], true, "{result}");
    assert!(result.to_string().contains("Mend these 1 and"), "{result}");
    assert_eq!(place.log().len(), before);
}

/// A rule of an older boom is accepted, copied by a supersession and
/// replayed as it stands. New words beside the copied ones are read.
#[test]
fn an_old_rule_stays() {
    let place = Place::new();
    let ada = place.made();
    let old = of_an_older_boom(
        &place,
        Kind::Invariant,
        "fresh",
        LONG,
        "The oven starts at dawn.\n",
    );
    place.accepted("fresh", &old, &ada);
    let other = place.proposed("baked-today", FRESH);
    place.accepted("baked-today", &other, &ada);
    place.refused(
        &[
            "supersede",
            "baked-today",
            "fresh",
            LONG,
            "--reason",
            "a duplicate",
            "--provenance",
            "run-1",
        ],
        "Mend these 1 and",
    );
    place.json(&[
        "supersede",
        "baked-today",
        "fresh",
        "--reason",
        "a duplicate",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(place.show("fresh")["accepted"], old.as_str());
    let verified = place.run(&["verify"]);
    assert_eq!(verified.code, 0, "{verified:?}");
}

/// The rules of the folder `BOOM_INVARIANT_BODIES`, each a Markdown file
/// with its statement in the first line and its details after it.
#[test]
#[ignore = "reads the folder that BOOM_INVARIANT_BODIES names: run it by hand"]
fn the_rules_of_a_folder() {
    refused_in("BOOM_INVARIANT_BODIES", |text| {
        let (statement, body) = text.split_once('\n').unwrap_or((text, ""));
        // The body begins after one empty line.
        let body = body.strip_prefix('\n').unwrap_or(body);
        refusal("it", Some(statement), Some(body))
    });
}
