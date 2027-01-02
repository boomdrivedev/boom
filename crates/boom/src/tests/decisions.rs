//! The parts that `boom propose` asks of a decision's body, each refused
//! where it lacks, and the line that says where an invariant reads like a
//! decision. A decision that a log holds already never meets the check.

use super::support;

use boom::decision::{advice, faults};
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

/// A body that holds no part of a decision.
const NO_PART: &str = "The shop bakes at noon.\n";

/// The one fault of `body`.
fn one_fault(body: &str) -> String {
    let found = faults(body);
    assert_eq!(found.len(), 1, "{found:#?}");
    found.into_iter().next().unwrap()
}

/// `GUIDES_EXAMPLE` with `from` written as `to`.
fn with(from: &str, to: &str) -> String {
    assert!(GUIDES_EXAMPLE.contains(from), "{from}");
    GUIDES_EXAMPLE.replace(from, to)
}

/// `GUIDES_EXAMPLE` without the section `heading`.
fn without(heading: &str) -> String {
    let start = GUIDES_EXAMPLE.find(heading).unwrap();
    let after = start + heading.len();
    let end = GUIDES_EXAMPLE[after..]
        .find("\n## ")
        .map_or(GUIDES_EXAMPLE.len(), |at| after + at + 1);
    format!("{}{}", &GUIDES_EXAMPLE[..start], &GUIDES_EXAMPLE[end..])
}

/// What a command that proposes the decision `card-alone` with the body in
/// the file `body` is given.
fn proposal(body: &str) -> Vec<&str> {
    vec![
        "propose",
        "decision",
        "card-alone",
        "The shop takes cards alone.",
        "--body",
        body,
        "--provenance",
        "run-1",
    ]
}

/// An agent's proposal of the decision `name` with the body `body`, in the
/// log as an older boom wrote it, which asked nothing of the body. Its
/// version.
pub(super) fn of_an_older_boom(place: &Place, name: &str, body: &str) -> String {
    let fingerprint = boom::sha256_hex(body.as_bytes());
    let claim = boom::claim::Proposal::new(
        boom::claim::Kind::Decision,
        name,
        "The shop bakes at noon.",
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
    place.commit_by_hand(&[Event::of(&entry.signed_part(), None, &[blob])]);
    version
}

#[test]
fn each_example_of_ours_holds_every_part() {
    for body in [
        SKILLS_EXAMPLE,
        GUIDES_EXAMPLE,
        SITES_EXAMPLE,
        support::DECISION,
    ] {
        assert_eq!(faults(body), Vec::<String>::new(), "{body}");
    }
}

// Each fault by itself.

#[test]
fn no_context() {
    assert_eq!(
        one_fault(&without("## Context and problem statement")),
        "It has no context: add \"## Context and problem statement\" with the facts that forced the choice, such as \"The oven holds 40 loaves, and the shop sells 60 by noon.\""
    );
}

#[test]
fn an_empty_context() {
    for nothing in ["", "TBD", "...", "<!-- the context -->"] {
        assert_eq!(
            one_fault(&with(
                "The baker counts the cash of the day for an hour each evening.",
                nothing
            )),
            "The context on line 1 is empty: write under it the facts that forced the choice, such as \"The oven holds 40 loaves, and the shop sells 60 by noon.\"",
            "{nothing}"
        );
    }
}

#[test]
fn no_options() {
    assert_eq!(
        one_fault(&without("## Considered options")),
        "It has no options: add \"## Considered options\" with two or more, each an item of one list, such as \"1. Bake a second batch at noon.\" and \"2. Buy a second oven.\""
    );
}

#[test]
fn one_option() {
    assert_eq!(
        one_fault(&with("2. Take cash and cards.\n   - Bad: the hour stays.\n", "")),
        "The options on line 5 hold 1 option, and a decision weighs two or more: add each other one as an item of the list, such as \"2. Buy a second oven.\""
    );
}

/// The bullets under an option are its sides, and no option.
#[test]
fn the_sides_of_one_option_are_no_options() {
    let body = with(
        "2. Take cash and cards.\n   - Bad: the hour stays.\n",
        "   - Bad: a customer with cash leaves.\n",
    );
    assert!(one_fault(&body).contains("hold 1 option,"), "{body}");
    let flat = with(
        "1. Take cards alone.\n   - Good: the hour goes to the dough of the next day.\n2. Take cash and cards.\n   - Bad: the hour stays.\n",
        "- Take cards alone.\n- Good: the hour is free.\n- Bad: a customer with cash leaves.\n",
    );
    assert!(one_fault(&flat).contains("hold 1 option,"), "{flat}");
}

#[test]
fn an_option_with_no_side() {
    let second = with("   - Bad: the hour stays.\n", "");
    assert_eq!(
        one_fault(&second),
        "Option 2 (line 9) has neither a good nor a bad side: write under it what speaks for it or against it, such as \"   - Good: it needs no new oven.\" or \"   - Bad: one baker stays until two o'clock.\""
    );
    let both = second.replace(
        "   - Good: the hour goes to the dough of the next day.\n",
        "   - Good:\n",
    );
    assert_eq!(
        one_fault(&both),
        "Options 1 (line 7) and 2 (line 9) have neither a good nor a bad side: write under each what speaks for it or against it, such as \"   - Good: it needs no new oven.\" or \"   - Bad: one baker stays until two o'clock.\""
    );
}

#[test]
fn no_outcome() {
    assert_eq!(
        one_fault(&without("## Decision outcome")),
        "It has no outcome: add \"## Decision outcome\" that says which option is chosen and why, such as \"Chosen option: 1, because it needs no new oven.\""
    );
}

const CHOSEN: &str = "Chosen option: 1, because the hour is worth more than the sales in cash.";

#[test]
fn an_outcome_that_names_no_option() {
    for outcome in [
        "We do it because the hour is worth more.",
        // No option has this number, and none these words.
        "Chosen option: 3, because the hour is worth more.",
        "Chosen option: \"Take cheques\", because the hour is worth more.",
        // The option that is not taken is not the one that is.
        "The hour is free, because nobody counts.\n\n- Not taken: cash and cards (option 2), because the hour stays.",
    ] {
        assert_eq!(
            one_fault(&with(CHOSEN, outcome)),
            "The outcome on line 12 does not say which option is chosen: open it with the option, by its number or in its own words, such as \"Chosen option: 1, because it needs no new oven.\"",
            "{outcome}"
        );
    }
}

#[test]
fn an_outcome_that_gives_no_reason() {
    assert_eq!(
        one_fault(&with(CHOSEN, "Chosen option: 1.")),
        "The outcome on line 12 does not say why: give the reason after the option with \"because\", such as \"Chosen option: 1, because it needs no new oven.\""
    );
}

#[test]
fn an_outcome_that_says_neither() {
    assert_eq!(
        one_fault(&with(CHOSEN, "The shop has a card reader.")),
        "The outcome on line 12 does not say which option is chosen, nor why: open it with both, such as \"Chosen option: 1, because it needs no new oven.\""
    );
}

#[test]
fn no_consequences() {
    let missing = "It has no consequences: add \"## Consequences\" with what follows from the choice, such as \"- Good: a customer after work finds bread.\" and \"- Bad: the bakery pays two more hours a day.\"";
    assert_eq!(one_fault(&without("## Consequences")), missing);
    let empty = with(
        "- Good: the baker goes home an hour sooner.\n- Bad: a customer with cash alone buys nothing.\n",
        "TODO\n",
    );
    assert_eq!(
        one_fault(&empty),
        "The consequences on line 16 are empty: write under it what follows from the choice, such as \"- Good: a customer after work finds bread.\" and \"- Bad: the bakery pays two more hours a day.\""
    );
}

#[test]
fn a_list_of_what_breaks_it() {
    for list in [
        "Breaks the rule:\n- a till that takes cash\n",
        "**Breaks it:**\n\n- a till that takes cash\n",
        "Breaks the decision:\n\n- a till that takes cash\n",
        "Does not break it:\n- a gift card\n",
        "## What breaks it\n\n- a till that takes cash\n",
        "## What breaks the rule\n\n- a till that takes cash\n\n## What does not\n\n- a gift card\n",
        "Breaks the rule:\n- a till that takes cash\n\nDoes not break it:\n- a gift card\n",
    ] {
        assert_eq!(
            one_fault(&format!("{GUIDES_EXAMPLE}\n{list}")),
            "Line 21 starts a list of what breaks it, and that list belongs to a rule: take it out, and where something must always be true propose that as an invariant, such as \"Each loaf on the shelf is baked that day.\"",
            "{list}"
        );
    }
}

/// A sentence that says that something breaks the decision is no list.
#[test]
fn a_consequence_that_says_what_breaks_the_decision() {
    let body = format!("{GUIDES_EXAMPLE}- A till that takes cash breaks this decision.\n");
    assert_eq!(faults(&body), Vec::<String>::new());
}

// Each shape that holds every part.

#[test]
fn each_shape_of_a_heading() {
    for (from, to) in [
        ("## Context and problem statement", "## Context"),
        (
            "## Context and problem statement",
            "# CONTEXT AND PROBLEM STATEMENT",
        ),
        ("## Context and problem statement", "## 1. Context:"),
        ("## Considered options", "## Options"),
        ("## Considered options", "## Considered Options"),
        ("## Decision outcome", "## Decision"),
        ("## Decision outcome", "## Outcome"),
        ("## Consequences", "### Consequences"),
        ("## Consequences", "Consequences\n---"),
        (
            "## Context and problem statement",
            "## Before and now\n\nBefore: cash.\n\n## Context",
        ),
        (
            "## Consequences",
            "### How we know that it is kept\n\nThe till.\n\n## Consequences",
        ),
    ] {
        let body = with(from, to);
        assert_eq!(faults(&body), Vec::<String>::new(), "{body}");
    }
}

#[test]
fn each_shape_of_the_options() {
    let options = "1. Take cards alone.\n   - Good: the hour goes to the dough of the next day.\n2. Take cash and cards.\n   - Bad: the hour stays.\n";
    for written in [
        "- Take cards alone.\n  - Good: the hour is free.\n- Take cash and cards.\n  - Bad: the hour stays.\n",
        "* **Take cards alone.** Good: the hour is free.\n* **Take cash and cards.** Bad: the hour stays.\n",
        "1. Take cards alone.\n\n   **Good**, because the hour is free.\n\n2. Take cash and cards.\n\n   Bad, because the hour stays.\n",
        "1. Take cards alone. Pros: the hour is free.\n2. Take cash and cards. Cons: the hour stays.\n",
        "1. Take cards alone. Good: the hour is free.\n2. Take cash and cards. Not taken: the hour stays.\n",
        "### Take cards alone\n\n- Good: the hour is free.\n\n### Take cash and cards\n\n- Bad: the hour stays.\n",
        // MADR's own: the options, then the sides of each.
        "- Take cards alone\n- Take cash and cards\n\n## Pros and Cons of the Options\n\n### Take cards alone\n\n- Good, because the hour is free\n\n### Take cash and cards\n\n- Bad, because the hour stays\n",
    ] {
        let body = with(options, written);
        assert_eq!(faults(&body), Vec::<String>::new(), "{body}");
    }
}

#[test]
fn each_shape_of_the_outcome() {
    for outcome in [
        "Option 1, because the hour is worth more.",
        "Option 1.\n\nThe hour is worth more, because the dough needs it.",
        "Chosen option: \"Take cards alone\", because the hour is worth more.",
        "Chosen option: \"cards alone\", because the hour is worth more.",
        "We take cards alone, because the hour is worth more.",
        "1. **Take cards alone.** It is chosen because the hour is worth more.\n   - Not taken: cash and cards (option 2). The hour stays.",
    ] {
        let body = with(CHOSEN, outcome);
        assert_eq!(faults(&body), Vec::<String>::new(), "{body}");
    }
}

/// An option that ends in no full stop is parted from the side under it.
#[test]
fn an_option_with_no_full_stop() {
    let body = with(
        "1. Take cards alone.\n   - Good: the hour goes to the dough of the next day.\n2. Take cash and cards.\n",
        "1. Take cards alone\n   - Good: the hour is free\n2. Take cash and cards\n",
    );
    for outcome in [CHOSEN, "We take cards alone, because the hour is free."] {
        let body = body.replace(CHOSEN, outcome);
        assert_eq!(faults(&body), Vec::<String>::new(), "{body}");
    }
}

/// A short decision passes: the check asks for each part, and for no
/// length.
#[test]
fn a_short_decision() {
    let body = "## Context\n\nThe till breaks.\n\n## Options\n\n- Mend it. Good: cheap.\n- Buy one. Bad: dear.\n\n## Outcome\n\nMend it, because it is cheap.\n\n## Consequences\n\nIt breaks again.\n";
    assert_eq!(faults(body), Vec::<String>::new());
}

/// A heading or a list inside a block of code is no part of the body.
#[test]
fn a_block_of_code_is_no_part() {
    let code = "```text\n## Options\nBreaks the rule:\n- a till\n```\n";
    let body = format!("{GUIDES_EXAMPLE}\n{code}");
    assert_eq!(faults(&body), Vec::<String>::new());
    let fenced = format!("```text\n{GUIDES_EXAMPLE}```\n");
    assert_eq!(faults(&fenced).len(), 4);
}

// `boom propose`.

#[test]
fn a_whole_decision_proposed() {
    let place = Place::new();
    place.made();
    for (name, body) in [
        ("a", SKILLS_EXAMPLE),
        ("b", GUIDES_EXAMPLE),
        ("c", SITES_EXAMPLE),
    ] {
        let file = place.file("body.md", body);
        let mut args = proposal(&file);
        args[2] = name;
        let answer = place.json(&args);
        assert_eq!(answer["status"], "proposed", "{answer}");
        assert_eq!(answer["advice"], json!([]), "{answer}");
    }
}

/// Every fault comes in one refusal, and nothing is written.
#[test]
fn every_fault_at_once() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let body = place.file(
        "body.md",
        "## Options\n\n1. Take cards alone.\n\n## Outcome\n\nThe shop has a reader.\n\nBreaks it:\n- a till\n",
    );
    let outcome = place.run(&proposal(&body));
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert_eq!(
        outcome.stderr,
        "boom: refused: the decision card-alone lacks parts of a decision, and nothing is written. Mend these 6 and propose it again; the skill boom:writing-decisions says how:\n\
         - It has no context: add \"## Context and problem statement\" with the facts that forced the choice, such as \"The oven holds 40 loaves, and the shop sells 60 by noon.\"\n\
         - The options on line 1 hold 1 option, and a decision weighs two or more: add each other one as an item of the list, such as \"2. Buy a second oven.\"\n\
         - Option 1 (line 3) has neither a good nor a bad side: write under it what speaks for it or against it, such as \"   - Good: it needs no new oven.\" or \"   - Bad: one baker stays until two o'clock.\"\n\
         - The outcome on line 5 does not say which option is chosen, nor why: open it with both, such as \"Chosen option: 1, because it needs no new oven.\"\n\
         - It has no consequences: add \"## Consequences\" with what follows from the choice, such as \"- Good: a customer after work finds bread.\" and \"- Bad: the bakery pays two more hours a day.\"\n\
         - Line 9 starts a list of what breaks it, and that list belongs to a rule: take it out, and where something must always be true propose that as an invariant, such as \"Each loaf on the shelf is baked that day.\"\n"
    );
    assert_eq!(place.log().len(), before);
}

#[test]
fn a_decision_with_no_body_names_each_part() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let outcome = place.run(&[
        "propose",
        "decision",
        "card-alone",
        "The shop takes cards alone.",
        "--provenance",
        "run-1",
    ]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome.stderr.contains("a decision needs a body"),
        "{outcome:?}"
    );
    for part in ["no context", "no options", "no outcome", "no consequences"] {
        assert!(outcome.stderr.contains(part), "{part}: {outcome:?}");
    }
    assert_eq!(place.log().len(), before);
}

/// A person's own proposal is held to the same, before their key signs.
#[test]
fn a_persons_decision_is_held_to_it_before_the_key_signs() {
    let place = Place::new();
    let ada = place.made();
    let signed = place.keys.signatures();
    let body = place.file("body.md", NO_PART);
    let mut args = proposal(&body);
    args.truncate(6);
    args.extend(["--key", &ada]);
    place.refused(&args, "lacks parts of a decision");
    assert_eq!(place.keys.signatures(), signed);
}

/// A refusal gives no word of the body, which can hold a secret.
#[test]
fn a_refusal_gives_no_word_of_the_body() {
    let body = "## Options\n\n1. Xyzzy.\n2. Xyzzy.\n\n## Outcome\n\nXyzzy.\n\n## Xyzzy\n\nBreaks it: xyzzy\n";
    let said = faults(body).join("\n").to_lowercase();
    assert!(!said.contains("xyzzy"), "{said}");
}

#[test]
fn the_mcp_tool_refuses_it_too() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let body = place.file("body.md", NO_PART);
    let asked = |body: &str| {
        place.call(
            "propose",
            json!({
                "kind": "decision",
                "name": "card-alone",
                "statement": "The shop takes cards alone.",
                "body": body,
                "provenance": "run-1",
            }),
        )
    };
    let result = asked(&body);
    assert_eq!(result["isError"], true, "{result}");
    let said = result.to_string();
    for part in ["no context", "no options", "no outcome", "no consequences"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert_eq!(place.log().len(), before);
    let whole = place.file("whole.md", GUIDES_EXAMPLE);
    assert_eq!(asked(&whole)["isError"], false);
}

// What a log holds already.

/// A decision that an older boom wrote counts, waits, is accepted and is
/// replayed as it stands.
#[test]
fn a_decision_of_an_older_boom_stays() {
    let place = Place::new();
    let ada = place.made();
    let version = of_an_older_boom(&place, "noon", NO_PART);
    assert_eq!(place.show("noon")["newest"]["status"], "proposed");
    place.accepted("noon", &version, &ada);
    let shown = place.show("noon");
    assert_eq!(shown["accepted"], version.as_str(), "{shown}");
    assert_eq!(shown["newest"]["body"], NO_PART, "{shown}");
    let verified = place.run(&["verify"]);
    assert_eq!(verified.code, 0, "{verified:?}");
}

/// An amendment of it is a new text, and is held to the check.
#[test]
fn an_amendment_of_an_old_decision_is_checked() {
    let place = Place::new();
    let ada = place.made();
    let version = of_an_older_boom(&place, "noon", NO_PART);
    place.accepted("noon", &version, &ada);
    let amended = |body: &str| {
        let file = place.file("body.md", body);
        place.run(&[
            "propose",
            "decision",
            "noon",
            "The shop bakes at one.",
            "--amends",
            &version,
            "--body",
            &file,
            "--provenance",
            "run-1",
        ])
    };
    let refused = amended("The shop bakes at one.\n");
    assert_eq!(refused.code, 2, "{refused:?}");
    assert!(refused.stderr.contains("It has no context"), "{refused:?}");
    let taken = amended(GUIDES_EXAMPLE);
    assert_eq!(taken.code, 0, "{taken:?}");
}

/// `boom supersede` copies the words of an accepted decision as they
/// stand, and holds a body that it is given to the check.
#[test]
fn a_supersession_copies_an_old_decision_and_checks_new_words() {
    let place = Place::new();
    let ada = place.made();
    for (name, body) in [("noon", NO_PART), ("one", "The shop bakes at one.\n")] {
        let version = of_an_older_boom(&place, name, body);
        place.accepted(name, &version, &ada);
    }
    let file = place.file("body.md", "The shop bakes at two.\n");
    place.refused(
        &[
            "supersede",
            "noon",
            "one",
            "--body",
            &file,
            "--provenance",
            "run-1",
        ],
        "It has no context",
    );
    let answer = place.json(&["supersede", "noon", "one", "--provenance", "run-1"]);
    assert_eq!(answer["status"], "proposed", "{answer}");
}

// An invariant that reads like a decision.

const ADVICE: &str = "the body of this invariant holds options, so it reads like a decision: a rule says what must always be true, and a choice with its reasons is a decision.";

#[test]
fn an_invariant_that_reads_like_a_decision() {
    assert_eq!(
        advice("Each loaf is fresh.\n\nBreaks the rule:\n- an old loaf\n"),
        None
    );
    assert_eq!(advice("## Options\n\n1. Old.\n").as_deref(), Some(ADVICE));
    assert_eq!(
        advice("Considered options:\n- Old.\n").as_deref(),
        Some(ADVICE)
    );
    assert_eq!(
        advice("## Consequences\n\n- Good.\n"),
        Some(ADVICE.replace("options", "consequences"))
    );
    assert_eq!(
        advice(GUIDES_EXAMPLE),
        Some(ADVICE.replace("options", "options and consequences"))
    );
}

/// The advice is one line, and boom takes the invariant.
#[test]
fn an_invariant_with_options_is_taken() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let body = place.file("body.md", "Each loaf is fresh.\n\n## Options\n\n1. Old.\n");
    let mut args = proposal(&body);
    args[1] = "invariant";
    let outcome = place.run(&args);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert_eq!(outcome.stderr, format!("advice: {ADVICE}\n"));
    assert_eq!(place.log().len(), before + 1);
    args[2] = "card-alone-too";
    assert_eq!(place.json(&args)["advice"], json!([ADVICE]));
}
