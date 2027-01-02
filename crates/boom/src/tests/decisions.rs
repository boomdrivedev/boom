//! The parts that `boom propose` asks of a decision's body, each refused
//! where it lacks. A decision that a log holds already never meets the
//! check.

use super::support;

use boom::claim::Kind;
use boom::decision::{advice_on_decision, refusal};
use boom::entry::{Act, Actor, Blob, Entry, Event};
use serde_json::json;
use support::Place;

/// The example of the skill `writing-decisions`, word for word: a change of
/// one is a change of the other, since no test reads a Markdown file
/// (no-task-reads-markdown).
const SKILLS_EXAMPLE: &str = "\
## Context and problem statement

The oven holds 40 loaves, and a baker fills it once, at dawn. The shop
sells 60 loaves on a weekday, and the shelf is empty by noon. The owner
said on 4 May: \"People come after work and find no bread.\"

How does the shop have bread until it closes?

## Considered options

1. Bake a second batch at noon.
   - Good: the bread of the afternoon is fresh.
   - Good: it needs no new oven.
   - Bad: one baker stays until two o'clock.
2. Buy a second oven.
   - Good: one shift bakes the bread of the whole day.
   - Bad: it costs 9,000, and the kitchen has no room for it.
3. Bake one batch, as today.
   - Good: nobody changes their hours.
   - Bad: 20 customers a day leave with nothing.

## Decision outcome

Chosen option: 1, because it gives bread until the shop closes and needs
nothing that the bakery lacks.

- Each batch is 30 loaves.
- The second batch is on the shelf by one o'clock.

### How we know that it is kept

The shelf list of each day gives the hour of each batch.

### When we look at it again

The shop sells more than 80 loaves a day, or it moves to a larger
kitchen.

## Consequences

- Good: a customer after work finds bread of the same day.
- Good: a batch that fails costs half a day's bread.
- Bad: the bakery pays two more hours of work a day.
- Bad: the oven is not free for cakes at noon.
";

/// The example of `kinds.md` in the skill `proposing-claims`, word for
/// word.
const GUIDES_EXAMPLE: &str = "\
## Context and problem statement

The baker counts the cash of the day for an hour each evening.

## Considered options

1. Take cards alone.
   - Good: the hour goes to the dough of the next day.
2. Take cash and cards.
   - Bad: the hour stays.

## Decision outcome

Chosen option: 1, because the hour is worth more than the sales in cash.

## Consequences

- Good: the baker goes home an hour sooner.
- Bad: a customer with cash alone buys nothing.
";

/// The example of the site's guide to first claims, word for word.
const SITES_EXAMPLE: &str = "\
## Context and problem statement
Prices are stored as floats, and three items at 0.10 total 0.30000000000000004.
## Considered options
1. Keep floats and round for display.
   - Good: no stored price changes.
   - Bad: the error stays inside every sum.
2. Store whole cents.
   - Good: every sum is exact.
   - Bad: each view formats the amount.
## Decision outcome
Chosen option: 2, because rounding for display hides the error inside every sum.
## Consequences
- Good: every amount is an integer.
- Bad: each stored price is converted once.
";

/// The statement of a decision of an older boom.
const AT_NOON: &str = "The shop bakes at noon.";

/// A body that holds no part of a decision.
const NO_PART: &str = "The shop bakes at noon.\n";

/// The refusal of the guide's example with `from` written as `to`, which
/// has one fault.
fn refused(from: &str, to: &str) -> String {
    assert!(GUIDES_EXAMPLE.contains(from), "{from}");
    let said = refusal("card-alone", Some(&GUIDES_EXAMPLE.replace(from, to))).unwrap();
    assert!(said.contains("Mend these 1 and"), "{said}");
    said
}

/// The answer to an agent that proposes `card-alone` of `kind` with `body`
/// and `extra`.
fn proposed(place: &Place, kind: &str, body: &str, extra: &[&str]) -> boom::cli::Outcome {
    let file = place.file("body.md", body);
    let mut args = vec!["propose", kind, "card-alone", "The shop takes cards alone."];
    args.extend(["--body", &file, "--provenance", "run-1"]);
    args.extend(extra);
    place.run(&args)
}

/// An agent's proposal of the decision `name` with the body `body`, in the
/// log as an older boom wrote it, which asked nothing of the body. Its
/// version.
pub(super) fn of_an_older_boom(
    place: &Place,
    kind: Kind,
    name: &str,
    statement: &str,
    body: &str,
) -> String {
    let (version, event) = event_of_an_older_boom(kind, name, statement, body);
    place.commit_by_hand(&[event]);
    version
}

/// The version and the event of [`of_an_older_boom`], in no log yet.
pub(super) fn event_of_an_older_boom(
    kind: Kind,
    name: &str,
    statement: &str,
    body: &str,
) -> (String, Event) {
    let fingerprint = boom::sha256_hex(body.as_bytes());
    let claim = boom::claim::Proposal::new(
        kind,
        name,
        statement,
        Vec::new(),
        Some(fingerprint.clone()),
        None,
        None,
    );
    let version = claim.version.clone();
    let entry = Entry {
        at: 1_763_424_600,
        rules: boom::judge::RULES,
        read: None,
        actor: Actor::Agent {
            provenance: "an-older-boom".to_owned(),
        },
        act: Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: None,
            correlation: None,
        },
    };
    let blob = Blob {
        fingerprint,
        bytes: body.as_bytes().to_vec(),
    };
    (version, Event::of(&entry.signed_part(), None, &[blob]))
}

#[test]
fn a_whole_decision() {
    for body in [
        SKILLS_EXAMPLE,
        GUIDES_EXAMPLE,
        SITES_EXAMPLE,
        support::DECISION,
    ] {
        assert_eq!(refusal("whole", Some(body)), None, "{body}");
        assert_eq!(advice_on_decision(body), None, "{body}");
    }
    let place = Place::new();
    place.made();
    let outcome = proposed(&place, "decision", GUIDES_EXAMPLE, &[]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stderr, "");
}

#[test]
fn no_context() {
    let said = refused("## Context and problem statement", "## Before");
    assert!(said.contains("- It has no context: add \"## Context and problem statement\" with the facts that forced the choice,"), "{said}");
    let said = refused(
        "The baker counts the cash of the day for an hour each evening.",
        "",
    );
    assert!(
        said.contains("- The context on line 1 is empty: write under it the facts"),
        "{said}"
    );
}

#[test]
fn fewer_than_two_options() {
    let said = refused("## Considered options", "### Ways");
    assert!(
        said.contains("- It has no options: add \"## Considered options\" with two or more,"),
        "{said}"
    );
    let said = refused("2. Take cash and cards.\n", "");
    assert!(
        said.contains("- The options on line 5 are fewer than two: write under it two or more,"),
        "{said}"
    );
}

#[test]
fn no_outcome() {
    let said = refused("## Decision outcome", "### So");
    assert!(said.contains("- It has no outcome: add \"## Decision outcome\" with the option that is chosen and why,"), "{said}");
    let said = refused(
        "Chosen option: 1, because the hour is worth more than the sales in cash.",
        "",
    );
    assert!(
        said.contains("- The outcome on line 12 is empty: write under it the option"),
        "{said}"
    );
}

/// An outcome that names its option and says nothing else gives no reason, in
/// each form of an option. One with anything more passes, `because` or not.
#[test]
fn an_outcome_that_names_its_option_alone() {
    let reasoned = "Chosen option: 1, because the hour is worth more than the sales in cash.";
    for named in [
        "Option 1.",
        "Chosen option: 2",
        "We choose option 1.",
        "**1**",
        "Chosen option:\n\n- Take cards alone.",
        "Chosen option: \"Take cards alone\"",
        "Option 1: take cards alone.\n\nTBD",
        "Take cash.",
    ] {
        let said = refused(reasoned, named);
        assert!(
            said.contains(
                "- The outcome on line 12 names an option and gives no reason: write under it the option that is chosen and why,"
            ),
            "{named}: {said}"
        );
    }
    for whole in [
        "Option 1. The hour is worth more than the sales in cash.",
        "Option 1: it gives the hour back.",
        "Option 1.\n\nIt gives the hour back.",
        "Option 1.\n\n- It gives the hour back.",
        "Take cards alone, since the hour is worth more.",
    ] {
        let body = GUIDES_EXAMPLE.replace(reasoned, whole);
        assert_eq!(refusal("card-alone", Some(&body)), None, "{whole}");
    }
    for (options, named) in [
        (
            "### Option A: cards\n\nNo cash.\n\n### Option B: cash\n\nNo cards.",
            "Option B",
        ),
        (
            "### Option A: cards\n\nNo cash.\n\n### Option B: cash\n\nNo cards.",
            "Cards.",
        ),
        (
            "| | Cards | Cash |\n|---|---|---|\n| Quick | yes | no |",
            "Cards.",
        ),
    ] {
        let body = format!(
            "## Context\n\nThe count takes an hour.\n\n## Options\n\n{options}\n\n## Recommendation\n\n{named}\n\n## Consequences\n\nThe hour is free.\n"
        );
        let said = refusal("card-alone", Some(&body)).unwrap();
        assert!(said.contains("Mend these 1 and"), "{said}");
        assert!(said.contains("gives no reason"), "{said}");
        let body = body.replace(
            "\n\n## Consequences",
            " The hour is worth more.\n\n## Consequences",
        );
        assert_eq!(refusal("card-alone", Some(&body)), None, "{body}");
    }
}

#[test]
fn no_consequences() {
    let said = refused("## Consequences", "### After");
    assert!(
        said.contains(
            "- It has no consequences: add \"## Consequences\" with what follows from the choice,"
        ),
        "{said}"
    );
}

#[test]
fn a_list_of_what_breaks_it() {
    for list in [
        "Breaks the rule:\n- a till",
        "## What does not break it\n\n- a till",
    ] {
        let said = refused("## Consequences", &format!("{list}\n\n## Consequences"));
        assert!(
            said.contains(
                "- Line 16 starts a list of what breaks it, and that list belongs to a rule:"
            ),
            "{said}"
        );
    }
}

/// Every fault comes in one refusal of the command and of the MCP tool, and
/// nothing is written.
#[test]
fn every_fault_at_once() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let outcome = proposed(&place, "decision", NO_PART, &[]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    let opening = "boom: refused: the decision card-alone lacks parts of a decision, and nothing is written. Mend these 4 and propose it again; the skill boom:writing-decisions says how:\n- It has no context: ";
    assert!(outcome.stderr.starts_with(opening), "{outcome:?}");
    assert_eq!(outcome.stderr.matches("\n- It has no ").count(), 4);
    let result = place.call(
        "propose",
        json!({
            "kind": "decision",
            "name": "card-alone",
            "statement": "The shop takes cards alone.",
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], true, "{result}");
    assert!(
        result.to_string().contains("a decision needs a body"),
        "{result}"
    );
    assert_eq!(place.log().len(), before);
}

/// A decision of an older boom is accepted, copied by a supersession and
/// replayed as it stands. An amendment of it is a new text.
#[test]
fn an_old_decision_stays() {
    let place = Place::new();
    let ada = place.made();
    let version = of_an_older_boom(&place, Kind::Decision, "card-alone", AT_NOON, NO_PART);
    place.accepted("card-alone", &version, &ada);
    let other = of_an_older_boom(&place, Kind::Decision, "noon", AT_NOON, NO_PART);
    place.accepted("noon", &other, &ada);
    let amended = proposed(&place, "decision", NO_PART, &["--amends", &version]);
    assert_eq!(amended.code, 2, "{amended:?}");
    place.json(&[
        "supersede",
        "noon",
        "card-alone",
        "--reason",
        "a duplicate",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(place.show("card-alone")["accepted"], version.as_str());
    let verified = place.run(&["verify"]);
    assert_eq!(verified.code, 0, "{verified:?}");
}

/// What reads the prose is advice: boom takes the version.
#[test]
fn advice_refuses_nothing() {
    let place = Place::new();
    place.made();
    let body = GUIDES_EXAMPLE.replace("because", "since");
    let outcome = proposed(&place, "decision", &body, &["--json"]);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    let answer: serde_json::Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(
        answer["advice"],
        json!([advice_on_decision(&body).unwrap()])
    );
}

/// Prints each Markdown file of the folder that `variable` names whose text
/// `refusal` refuses, with its faults, then how many for each reason.
pub(super) fn refused_in(variable: &str, refusal: impl Fn(&str) -> Option<String>) {
    let folder = std::env::var(variable).expect("the variable names a folder");
    let mut files: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|end| end == "md"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "{folder} holds no .md file");
    let mut refused = 0;
    let mut reasons = std::collections::BTreeMap::<String, usize>::new();
    for file in &files {
        let Some(said) = refusal(&std::fs::read_to_string(file).unwrap()) else {
            continue;
        };
        refused += 1;
        println!("{}", file.display());
        for fault in said.lines().skip(1) {
            println!("  {fault}");
            // The reason is the fault with no number and no example.
            let reason = fault.split([':', ',']).next().unwrap_or(fault);
            let reason: String = reason.chars().filter(|c| !c.is_ascii_digit()).collect();
            *reasons.entry(reason).or_default() += 1;
        }
    }
    println!("{refused} of {} refused", files.len());
    for (reason, count) in reasons {
        println!("{count:5} {reason}");
    }
}

/// The decisions of the folder `BOOM_DECISION_BODIES`, a file each.
#[test]
#[ignore = "reads the folder that BOOM_DECISION_BODIES names: run it by hand"]
fn the_bodies_of_a_folder() {
    let without_because = std::cell::Cell::new(0);
    refused_in("BOOM_DECISION_BODIES", |body| {
        without_because
            .set(without_because.get() + usize::from(advice_on_decision(body).is_some()));
        refusal("it", Some(body))
    });
    println!("{} have an outcome with no because", without_because.get());
}
