//! Whether the body of a decision holds the parts of one, for
//! `boom propose`: a context, two options or more, an outcome and
//! consequences, each a heading with something under it; an outcome that holds
//! more than the name of its option; and no list of what breaks it, which
//! belongs to a rule
//! (booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills).
//!
//! The check reads new words alone. The judge never calls it, so a decision
//! that a log holds already stays as it is. Its words name a part by its
//! line and never quote the body, which can hold a secret.
//!
//! What a heading, an empty part and two options ask, and the words that a
//! template leaves behind, are taken from the rules ADR004, ADR005, ADR006,
//! ADR014 and ADR016 of mdbook-lint, Copyright (c) 2024 Josh Rotenberg,
//! under the MIT license in `assets/mdbook-lint/LICENSE`. Their cases are in
//! `tests/adr_cases.rs`.

use pulldown_cmark::{Event, Tag, TagEnd};

use crate::narrative::{paragraphs, Paragraph};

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

/// What stands in a part that nobody has written yet, alone or before a colon.
const UNWRITTEN: [&str; 7] = [
    "todo",
    "tbd",
    "to be determined",
    "to be decided",
    "placeholder",
    "write here",
    "xxx",
];

/// How the text that a template leaves for its writer starts.
const TEMPLATE: [&str; 3] = [
    "[insert",
    "lorem ipsum",
    "describe the context and problem statement",
];

/// Whether `words`, a whole paragraph in lower case, say nothing yet: a mark
/// such as `TBD`, a template's own text or punctuation alone. Such a word
/// inside a sentence is a word like any other.
fn unwritten(words: &str) -> bool {
    let words = words.trim();
    let first = words.split(':').next().unwrap_or(words);
    let first = first.trim_matches(|c: char| !c.is_alphanumeric());
    first.is_empty() && !words.contains(char::is_alphanumeric)
        || UNWRITTEN.contains(&first)
        || TEMPLATE.iter().any(|start| words.starts_with(start))
        || words.starts_with('{') && words.ends_with('}')
}

/// Whether an item gives a side of an option, and is no option.
fn side(words: &str) -> bool {
    let first = words.split([':', ',']).next().unwrap_or(words);
    first.len() < words.len() && ["good", "neutral", "bad"].contains(&first)
}

/// The words that only lead to the name of an option, as in "Chosen option: 2".
const LEADING: [&str; 9] = [
    "chosen", "choose", "chose", "option", "we", "is", "the", "decision", "outcome",
];

/// The words of `text` that name an option: in lower case, with no mark, none
/// of [`LEADING`], and no number or letter before a name.
fn name_of(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty() && !LEADING.contains(word))
        .map(str::to_owned)
        .collect();
    if words.len() > 1 && label(&words[0]) {
        words.remove(0);
    }
    words
}

/// Whether `word` is the number or the letter of an option.
fn label(word: &str) -> bool {
    word.chars().count() == 1 || word.chars().all(|c| c.is_ascii_digit())
}

/// The names of the options that `paragraph` gives: the first text of an item
/// or a heading, with nothing of the list inside it, or each cell of a table.
fn options_of(paragraph: &Paragraph) -> Vec<Vec<String>> {
    let mut names = Vec::new();
    let mut text = String::new();
    let mut lists = 0;
    for event in &paragraph.events {
        match event {
            Event::Text(words) | Event::Code(words) => text.push_str(words),
            Event::SoftBreak | Event::HardBreak => text.push(' '),
            Event::End(TagEnd::TableCell) => names.push(name_of(&std::mem::take(&mut text))),
            Event::End(TagEnd::Paragraph) => break,
            // The first list is the one that holds the item.
            Event::Start(Tag::List(_)) => {
                lists += 1;
                if lists > 1 {
                    break;
                }
            }
            _ => {}
        }
    }
    names.push(name_of(&text));
    names
}

/// Whether `words` of an outcome name an option and say nothing else: its
/// number or letter, or the start of the name of one of `options`.
fn names_alone(words: &[String], options: &[Vec<String>]) -> bool {
    match words {
        [] => true,
        [one] if label(one) => true,
        _ => options.iter().any(|option| option.starts_with(words)),
    }
}

/// What a body holds of a decision.
#[derive(Default)]
struct Held {
    /// For each of [`PARTS`], the line of its first heading and how much
    /// stands under it: paragraphs, and for the options items, headings and
    /// two for a table, which compares them.
    parts: [Option<(usize, usize)>; PARTS.len()],
    /// The line of the first list of what breaks it, or does not.
    breaks: Option<usize>,
    /// Whether the outcome names its option and says nothing else.
    named_alone: bool,
    /// Whether the outcome says `because`.
    because: bool,
}

fn held(body: &str) -> Held {
    let paragraphs = paragraphs(body);
    let mut held = Held::default();
    let mut under = None;
    let mut options = Vec::new();
    // The words of each paragraph of the outcome; none where it also holds a
    // picture, code or a table.
    let mut outcome = Some(Vec::new());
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
            let counts = match (paragraph.kind, part) {
                ("html", _) => 0,
                ("table", OPTIONS) => 2,
                ("image" | "code" | "table", _) => usize::from(part != OPTIONS),
                _ if unwritten(&words) => 0,
                ("heading", _) => usize::from(part == OPTIONS),
                ("item", OPTIONS) => usize::from(!side(&words)),
                _ => usize::from(part != OPTIONS),
            };
            if let Some((_, count)) = held.parts[part].as_mut() {
                *count += counts;
            }
            if part == OPTIONS && counts > 0 {
                options.extend(options_of(paragraph));
            }
            if part == OUTCOME && counts > 0 {
                if matches!(paragraph.kind, "image" | "code" | "table") {
                    outcome = None;
                } else if let Some(said) = outcome.as_mut() {
                    said.push(name_of(&words));
                }
            }
            held.because |= part == OUTCOME && words.contains("because");
        }
    }
    held.named_alone = outcome.is_some_and(|said| {
        !said.is_empty() && said.iter().all(|words| names_alone(words, &options))
    });
    held
}

/// The place in [`PARTS`] of the part that a heading names.
fn part(heading: &str) -> Option<usize> {
    let name = heading.trim_matches(|c: char| !c.is_alphabetic());
    match name {
        // An open question is a proposed decision, and recommends its answer.
        "decision" | "the decision" | "outcome" | "decision outcome" | "recommendation" => {
            Some(OUTCOME)
        }
        _ if name.starts_with("context") || name.starts_with("problem") => Some(0),
        _ if name.contains("options") || name.contains("alternatives") => Some(OPTIONS),
        _ if name.ends_with("consequences") => Some(CONSEQUENCES),
        _ => None,
    }
}

/// Whether the words before a list say that it gives what breaks the
/// decision, or what does not.
pub fn breaks(words: &str) -> bool {
    let words = words.strip_prefix("what ").unwrap_or(words);
    words.starts_with("breaks") || words.starts_with("does not break")
}

/// The refusal of the decision `name` where `body` lacks a part: every
/// fault at once, one line each. None where it holds every part.
pub fn refusal(name: &str, body: Option<&str>) -> Option<String> {
    let held = held(body.unwrap_or_default());
    let mut faults = Vec::new();
    for (at, (part, found)) in PARTS.iter().zip(held.parts).enumerate() {
        match found {
            None => faults.push(format!(
                "It has no {}: add \"{}\" with {}",
                part.name, part.heading, part.write
            )),
            Some((line, count)) if count < part.least => faults.push(format!(
                "The {} on line {line} {}: write under it {}",
                part.name, part.short, part.write
            )),
            Some((line, _)) if at == OUTCOME && held.named_alone => faults.push(format!(
                "The {} on line {line} names an option and gives no reason: write under it {}",
                part.name, part.write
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
