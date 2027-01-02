//! Whether the body of a decision holds the parts of one, for
//! `boom propose`: a context, two options or more, an outcome and
//! consequences, each a heading with something under it; and no list of what
//! breaks it, which belongs to a rule
//! (booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills).
//!
//! The check reads new words alone. The judge never calls it, so a decision
//! that a log holds already stays as it is. Its words name a part by its
//! line and never quote the body, which can hold a secret.

use crate::narrative::paragraphs;

/// A part of a decision: its name, the heading that it lacks, what is wrong
/// where too little stands under that heading, the least that stands there
/// and what to write.
struct Part {
    name: &'static str,
    heading: &'static str,
    short: &'static str,
    least: usize,
    write: &'static str,
}

const OPTIONS: usize = 1;
const OUTCOME: usize = 2;
const CONSEQUENCES: usize = 3;

const PARTS: [Part; 4] = [
    Part {
        name: "context",
        heading: "## Context and problem statement",
        short: "is empty",
        least: 1,
        write: "the facts that forced the choice, such as \"The oven holds 40 loaves, and the shop sells 60 by noon.\"",
    },
    Part {
        name: "options",
        heading: "## Considered options",
        short: "are fewer than two",
        least: 2,
        write: "two or more, each an item of one list, such as \"1. Bake a second batch at noon.\" and \"2. Buy a second oven.\"",
    },
    Part {
        name: "outcome",
        heading: "## Decision outcome",
        short: "is empty",
        least: 1,
        write: "the option that is chosen and why, such as \"Chosen option: 1, because it needs no new oven.\"",
    },
    Part {
        name: "consequences",
        heading: "## Consequences",
        short: "are empty",
        least: 1,
        write: "what follows from the choice, such as \"- Good: a customer after work finds bread.\" and \"- Bad: the bakery pays two more hours a day.\"",
    },
];

/// What a body holds of a decision.
#[derive(Default)]
struct Held {
    /// For each of [`PARTS`], the line of its first heading and how much
    /// stands under it: paragraphs, and for the options items and headings.
    parts: [Option<(usize, usize)>; PARTS.len()],
    /// The line of the first list of what breaks it, or does not.
    breaks: Option<usize>,
    /// Whether the outcome says `because`.
    because: bool,
}

fn held(body: &str) -> Held {
    let paragraphs = paragraphs(body);
    let mut held = Held::default();
    let mut under = None;
    for (at, paragraph) in paragraphs.iter().enumerate() {
        let line = body[..paragraph.range.start].matches('\n').count() + 1;
        let words = paragraph.words().to_lowercase();
        let heading = paragraph.kind == "heading";
        let list = paragraphs
            .get(at + 1)
            .is_some_and(|next| next.kind == "item");
        if list && (heading || words.ends_with(':')) && breaks(&words) {
            held.breaks.get_or_insert(line);
        }
        if let Some(part) = part(&words).filter(|_| heading) {
            held.parts[part].get_or_insert((line, 0));
            under = Some(part);
        } else if let Some(part) = under {
            let counts = match paragraph.kind {
                "html" => false,
                "heading" => part == OPTIONS,
                kind => part != OPTIONS || kind == "item",
            };
            if let Some((_, count)) = held.parts[part].as_mut() {
                *count += usize::from(counts);
            }
            held.because |= part == OUTCOME && words.contains("because");
        }
    }
    held
}

/// The place in [`PARTS`] of the part that a heading names.
fn part(heading: &str) -> Option<usize> {
    let name = heading.trim_matches(|c: char| !c.is_alphabetic());
    match name {
        "decision" | "the decision" | "outcome" | "decision outcome" => Some(OUTCOME),
        _ if name.starts_with("context") || name.starts_with("problem") => Some(0),
        _ if name.contains("options") || name.contains("alternatives") => Some(OPTIONS),
        _ if name.ends_with("consequences") => Some(CONSEQUENCES),
        _ => None,
    }
}

/// Whether the words before a list say that it gives what breaks the
/// decision, or what does not.
fn breaks(words: &str) -> bool {
    let words = words.strip_prefix("what ").unwrap_or(words);
    words.starts_with("breaks") || words.starts_with("does not break")
}

/// The refusal of the decision `name` where `body` lacks a part: every
/// fault at once, one line each. None where it holds every part.
pub fn refusal(name: &str, body: Option<&str>) -> Option<String> {
    let held = held(body.unwrap_or_default());
    let mut faults = Vec::new();
    for (part, found) in PARTS.iter().zip(held.parts) {
        match found {
            None => faults.push(format!(
                "It has no {}: add \"{}\" with {}",
                part.name, part.heading, part.write
            )),
            Some((line, count)) if count < part.least => faults.push(format!(
                "The {} on line {line} {}: write under it {}",
                part.name, part.short, part.write
            )),
            Some(_) => {}
        }
    }
    if let Some(line) = held.breaks {
        faults.push(format!(
            "Line {line} starts a list of what breaks it, and that list belongs to a rule: take it out, and where something must always be true propose that as an invariant, such as \"Each loaf on the shelf is baked that day.\""
        ));
    }
    if faults.is_empty() {
        return None;
    }
    let needs = match body {
        Some(_) => "",
        None => "a decision needs a body, with --body: ",
    };
    Some(format!(
        "{needs}the decision {name} lacks parts of a decision, and nothing is written. Mend these {} and propose it again; the skill boom:writing-decisions says how:\n- {}",
        faults.len(),
        faults.join("\n- ")
    ))
}

/// The advice on a decision whose outcome never says `because`. It refuses
/// nothing.
pub fn advice_on_decision(body: &str) -> Option<String> {
    (!held(body).because).then(|| {
        "the outcome of this decision does not say \"because\": give the reason after the option, such as \"Chosen option: 1, because it needs no new oven.\"".to_owned()
    })
}

/// The advice on an invariant that holds options or consequences, which a
/// decision has and a rule does not. It refuses nothing.
pub fn advice_on_invariant(body: &str) -> Option<String> {
    let parts = held(body).parts;
    let what = match (parts[OPTIONS], parts[CONSEQUENCES]) {
        (None, None) => return None,
        (Some(_), None) => "options",
        (None, Some(_)) => "consequences",
        (Some(_), Some(_)) => "options and consequences",
    };
    Some(format!(
        "the body of this invariant holds {what}, so it reads like a decision: a rule says what must always be true, and a choice with its reasons is a decision."
    ))
}
