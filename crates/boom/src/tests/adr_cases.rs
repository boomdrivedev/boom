//! The cases of mdbook-lint's rules ADR004, ADR005, ADR006, ADR014 and
//! ADR016, Copyright (c) 2024 Josh Rotenberg, under the MIT license in
//! `assets/mdbook-lint/LICENSE`, as `boom propose` answers them. Boom asks
//! each part of each record, so a record in Nygard's form lacks its options,
//! and one in MADR's form may not leave out its options or consequences.

use boom::decision::refusal;

/// A record in Nygard's form.
const NYGARD: &str = "# 1. Use Rust for implementation

Date: 2024-01-15

## Status

Accepted

## Context

We need to choose a programming language.

## Decision

We will use Rust.

## Consequences

Team needs Rust training.
";

/// A record in MADR's form, with its front matter.
const MADR: &str = "---
status: accepted
date: 2024-01-15
---

# Use PostgreSQL for persistence

## Context and Problem Statement

We need to select a database.

## Considered Options

* PostgreSQL
* MySQL

## Decision Outcome

Chosen option: PostgreSQL, because it provides ACID compliance.

### Consequences

The team learns PostgreSQL.
";

/// The parts that the refusal of `body` names, a part that stands but holds
/// too little with a `-` before it.
fn lacking(body: &str) -> Vec<String> {
    let said = refusal("it", Some(body)).unwrap_or_default();
    let faults = said.lines().filter_map(|line| line.strip_prefix("- "));
    faults
        .map(|fault| match fault.strip_prefix("It has no ") {
            Some(part) => part.split(':').next().unwrap().to_owned(),
            None => format!("-{}", fault.split(' ').nth(1).unwrap()),
        })
        .collect()
}

/// `body` with `from`, which it holds, written as `to`.
fn with(body: &str, from: &str, to: &str) -> String {
    assert!(body.contains(from), "{from}");
    body.replace(from, to)
}

/// ADR004, ADR005 and ADR006: each heading, in each form and any case.
#[test]
fn the_headings() {
    assert_eq!(lacking(NYGARD), ["options"]);
    assert!(lacking(MADR).is_empty());
    for (heading, part) in [
        ("## Context", "context"),
        ("## Decision", "outcome"),
        ("## Consequences", "consequences"),
    ] {
        let upper = with(NYGARD, heading, &heading.to_uppercase());
        assert_eq!(lacking(&upper), ["options"], "{heading}");
        let without = lacking(&with(NYGARD, heading, "## Notes"));
        assert!(without.contains(&part.to_owned()), "{without:?}");
        assert_eq!(without.len(), 2, "{without:?}");
    }
    for (heading, part) in [
        ("## Context and Problem Statement", "context"),
        ("## Considered Options", "options"),
        ("## Decision Outcome", "outcome"),
        ("### Consequences", "consequences"),
    ] {
        assert_eq!(lacking(&with(MADR, heading, "## Notes")), [part]);
    }
}

/// ADR014: a part that holds nothing, or only what a template leaves.
#[test]
fn a_part_that_nobody_wrote() {
    let context = "We need to select a database.";
    for unwritten in [
        "",
        "   ",
        "TODO",
        "TBD",
        "To be determined",
        "TODO: Fill in the context",
        "...",
        ". . .",
        "---",
        "?!",
        "[Insert context here]",
        "Lorem ipsum dolor sit amet",
        "{Describe the context and problem statement, e.g., in free form using two to three sentences...}",
        "{Fill in the decision drivers here}",
        "{Add content describing the alternative}",
        "Describe the context and problem statement in two to three sentences.",
    ] {
        let body = with(MADR, context, unwritten);
        assert_eq!(lacking(&body), ["-context"], "{unwritten}");
    }
    let outcome = "Chosen option: PostgreSQL, because it provides ACID compliance.";
    for (from, to, part) in [
        (outcome, "TODO: record the decision.", "-outcome"),
        (outcome, "### Broker\n\nTODO", "-outcome"),
        ("The team learns PostgreSQL.", "TBD", "-consequences"),
    ] {
        assert_eq!(lacking(&with(MADR, from, to)), [part], "{to}");
    }
}

/// ADR014: words that a template uses too, in a sentence. The last three are
/// Boom's: a mark inside a sentence refuses nothing.
#[test]
fn a_part_that_somebody_wrote() {
    for written in [
        "We need to choose a database.",
        "The team decided to use Rust.",
        "We will use Architecture Decision Records, as described by Michael Nygard in his article \"Documenting Architecture Decisions\".",
        "These three skills describe org-wide procedure, so a copy in each repository would drift.",
        "The adapters describe their capabilities at startup.",
        "We fill in the remaining fields from the environment.",
        "Editors add content to the page without a rebuild.",
        "The alternative, a copy per repository, drifts... and drift is the whole problem.",
        "### Broker\n\nWe need a queue.",
        "We picked Postgres. TODO: write up the alternatives we rejected.",
        "The retention window is to be determined.",
        "A form shows a placeholder in each field.",
    ] {
        let body = with(MADR, "We need to select a database.", written);
        assert!(lacking(&body).is_empty(), "{written}");
    }
    let confirmation = "\n<!-- This is an optional element. Feel free to remove. -->\n### Confirmation\n\n{Describe how the compliance of the ADR can be confirmed.}\n";
    assert!(lacking(&format!("{MADR}{confirmation}")).is_empty());
}

/// ADR016: two options or more. The numbered list, the table and the sides
/// under one option are Boom's.
#[test]
fn the_options() {
    let two = "* PostgreSQL\n* MySQL\n";
    for options in [
        "* PostgreSQL\n* MySQL\n* MongoDB\n",
        "- PostgreSQL\n- MySQL\n",
        "### PostgreSQL\n\nA relational database.\n\n### MongoDB\n\nA document database.\n",
        "1. PostgreSQL\n2. MySQL\n",
        "| | PostgreSQL | MySQL |\n|---|---|---|\n| Free | yes | yes |\n",
    ] {
        assert!(lacking(&with(MADR, two, options)).is_empty(), "{options}");
    }
    for options in [
        "* PostgreSQL\n",
        "",
        "1. PostgreSQL\n   - Good: it is known.\n   - Bad: it is large.\n",
        "### PostgreSQL\n\n- Good, because it is known.\n- Bad, because it is large.\n",
    ] {
        assert_eq!(
            lacking(&with(MADR, two, options)),
            ["-options"],
            "{options}"
        );
    }
}
