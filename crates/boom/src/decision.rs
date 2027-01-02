//! Whether the body of a decision holds the parts of one, for
//! `boom propose`: its context, two options or more with what speaks for
//! or against each, an outcome that says which option and why, and its
//! consequences; and no list of what breaks it, which belongs to a rule.
//!
//! The check reads new words alone. The judge never calls it, so a
//! decision that a log holds already is read and replayed as it stands.
//! It reads a body as [`paragraphs`] does, by what stands between its
//! headings, and takes each common shape of a heading, of an option and of
//! a side. Its words name a part by its line and never quote the body,
//! which can hold a secret.

use pulldown_cmark::{Event, Tag, TagEnd};

use crate::narrative::{paragraphs, Paragraph};

/// A part of a decision that a heading names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Context,
    Options,
    /// MADR's section of the good and the bad sides of each option.
    Sides,
    Outcome,
    Consequences,
    /// What breaks the decision, or does not.
    Breaks,
}

/// A heading, or a line that ends in a colon as one, with what stands
/// under it.
struct Section {
    part: Option<Part>,
    /// The level of its heading; none for a line of text.
    level: Option<u8>,
    line: usize,
    under: Vec<Under>,
}

/// One paragraph under a heading.
struct Under {
    kind: &'static str,
    line: usize,
    words: String,
}

/// An option of the body, or the sides of one.
struct Choice {
    line: usize,
    words: String,
}

/// The labels that open a side of an option.
const SIDES: [&str; 11] = [
    "good",
    "bad",
    "pro",
    "pros",
    "con",
    "cons",
    "advantage",
    "advantages",
    "disadvantage",
    "disadvantages",
    "not taken",
];

/// What stands for words that nobody wrote yet.
const NOTHING: [&str; 4] = ["tbd", "todo", "tba", "fixme"];

const CONTEXT: &str = "the facts that forced the choice, such as \"The oven holds 40 loaves, and the shop sells 60 by noon.\"";
const CHOSEN: &str = "such as \"Chosen option: 1, because it needs no new oven.\"";
const FOLLOWS: &str = "what follows from the choice, such as \"- Good: a customer after work finds bread.\" and \"- Bad: the bakery pays two more hours a day.\"";

/// The refusal of the decision `name` where `body` lacks a part: every
/// fault at once, one line each, so that its author mends them in one go.
/// None where it holds every part.
pub fn refusal(name: &str, body: Option<&str>) -> Option<String> {
    let faults = faults(body.unwrap_or_default());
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

/// Each part that the body of a decision lacks or holds wrong, one sentence
/// each, in the order of a decision: what is missing, and how it would
/// look.
pub fn faults(body: &str) -> Vec<String> {
    let sections = sections(body);
    let of = |part: Part| {
        sections
            .iter()
            .filter(move |section| section.part == Some(part))
    };
    // The line of the first section of `part`, and whether one holds words.
    let held = |part: Part| {
        of(part)
            .next()
            .map(|first| (first.line, of(part).any(Section::holds_words)))
    };
    let mut faults = Vec::new();

    match held(Part::Context) {
        None => faults.push(format!(
            "It has no context: add \"## Context and problem statement\" with {CONTEXT}"
        )),
        Some((line, false)) => faults.push(format!(
            "The context on line {line} is empty: write under it {CONTEXT}"
        )),
        Some(_) => {}
    }

    let options: Vec<Choice> = of(Part::Options).flat_map(Section::choices).collect();
    match (of(Part::Options).next(), options.len()) {
        (None, _) => faults.push(
            "It has no options: add \"## Considered options\" with two or more, each an item of one list, such as \"1. Bake a second batch at noon.\" and \"2. Buy a second oven.\""
                .to_owned(),
        ),
        (Some(section), 0) => faults.push(format!(
            "The options on line {} hold no option, and a decision weighs two or more: write each as an item of one list, such as \"1. Bake a second batch at noon.\" and \"2. Buy a second oven.\"",
            section.line
        )),
        (Some(section), 1) => faults.push(format!(
            "The options on line {} hold 1 option, and a decision weighs two or more: add each other one as an item of the list, such as \"2. Buy a second oven.\"",
            section.line
        )),
        _ => {}
    }

    let sides: Vec<Choice> = of(Part::Sides).flat_map(Section::choices).collect();
    let bare: Vec<String> = options
        .iter()
        .enumerate()
        .filter(|(at, option)| {
            !has_side(&option.words) && !has_side_apart(option, *at, &options, &sides)
        })
        .map(|(at, option)| format!("{} (line {})", at + 1, option.line))
        .collect();
    let for_or_against = "what speaks for it or against it, such as \"   - Good: it needs no new oven.\" or \"   - Bad: one baker stays until two o'clock.\"";
    match bare.as_slice() {
        [] => {}
        [one] => faults.push(format!(
            "Option {one} has neither a good nor a bad side: write under it {for_or_against}"
        )),
        [more @ .., last] => faults.push(format!(
            "Options {} and {last} have neither a good nor a bad side: write under each {for_or_against}",
            more.join(", ")
        )),
    }

    match held(Part::Outcome) {
        None => faults.push(format!(
            "It has no outcome: add \"## Decision outcome\" that says which option is chosen and why, {CHOSEN}"
        )),
        Some((line, _)) => {
            let outcome: Vec<&str> = of(Part::Outcome)
                .flat_map(|section| &section.under)
                .map(|under| under.words.as_str())
                .collect();
            let why = outcome.iter().any(|words| plain(words).split(' ').any(|word| word == "because"));
            match (names_an_option(&outcome, &options), why) {
                (true, true) => {}
                (false, true) => faults.push(format!(
                    "The outcome on line {line} does not say which option is chosen: open it with the option, by its number or in its own words, {CHOSEN}"
                )),
                (true, false) => faults.push(format!(
                    "The outcome on line {line} does not say why: give the reason after the option with \"because\", {CHOSEN}"
                )),
                (false, false) => faults.push(format!(
                    "The outcome on line {line} does not say which option is chosen, nor why: open it with both, {CHOSEN}"
                )),
            }
        }
    }

    match held(Part::Consequences) {
        None => faults.push(format!(
            "It has no consequences: add \"## Consequences\" with {FOLLOWS}"
        )),
        Some((line, false)) => faults.push(format!(
            "The consequences on line {line} are empty: write under it {FOLLOWS}"
        )),
        Some(_) => {}
    }

    if let Some(list) = of(Part::Breaks).next() {
        faults.push(format!(
            "Line {} starts a list of what breaks it, and that list belongs to a rule: take it out, and where something must always be true propose that as an invariant, such as \"Each loaf on the shelf is baked that day.\"",
            list.line
        ));
    }
    faults
}

/// One line for the body of an invariant that holds options or
/// consequences, which a decision has and a rule does not.
pub fn advice(body: &str) -> Option<String> {
    let sections = sections(body);
    let holds = |part: Part| sections.iter().any(|section| section.part == Some(part));
    let what = match (
        holds(Part::Options) || holds(Part::Sides),
        holds(Part::Consequences),
    ) {
        (false, false) => return None,
        (true, false) => "options",
        (false, true) => "consequences",
        (true, true) => "options and consequences",
    };
    Some(format!(
        "the body of this invariant holds {what}, so it reads like a decision: a rule says what must always be true, and a choice with its reasons is a decision."
    ))
}

/// The sections of `body`. A heading that names no part stays in the
/// section above it where it is deeper, and starts one of no part where it
/// is not.
fn sections(body: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for paragraph in paragraphs(body) {
        let words = words(&paragraph);
        let line = body[..paragraph.range.start].matches('\n').count() + 1;
        let under_a_heading = sections
            .last()
            .is_some_and(|section| section.level.is_some());
        let level = level(&paragraph);
        let part = match level {
            Some(_) => part(&words),
            None => labelled(paragraph.kind, &words)
                .filter(|part| *part == Part::Breaks || !under_a_heading),
        };
        let starts = part.is_some()
            || level.is_some_and(|level| {
                sections
                    .last()
                    .is_none_or(|above| above.level.is_none_or(|above| level <= above))
            });
        if starts {
            sections.push(Section {
                part,
                level,
                line,
                under: Vec::new(),
            });
        } else if let Some(section) = sections.last_mut() {
            section.under.push(Under {
                kind: paragraph.kind,
                line,
                words,
            });
        }
    }
    sections
}

/// The words of `paragraph`, its text and its code, with a full stop
/// before each list and each item that it holds: an option that ends in no
/// stop is parted from the side under it, which
/// [`Paragraph::words`] runs together. HTML is no word.
fn words(paragraph: &Paragraph) -> String {
    let mut words = String::new();
    for event in &paragraph.events {
        match event {
            Event::Text(text) | Event::Code(text) => words.push_str(text),
            Event::Start(Tag::List(_) | Tag::Item) if !words.is_empty() => words.push_str(" . "),
            Event::End(
                TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Superscript
                | TagEnd::Subscript
                | TagEnd::Link
                | TagEnd::Image,
            ) => {}
            Event::SoftBreak | Event::HardBreak | Event::End(_) => words.push(' '),
            _ => {}
        }
    }
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The level of `paragraph` where it is a heading.
fn level(paragraph: &Paragraph) -> Option<u8> {
    match paragraph.events.first() {
        Some(Event::Start(Tag::Heading { level, .. })) => Some(*level as u8),
        _ => None,
    }
}

/// The part that a heading of the words `words` names.
fn part(words: &str) -> Option<Part> {
    let plain = plain(words);
    let named = plain.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ');
    match named {
        "context"
        | "context and problem"
        | "context and problem statement"
        | "problem"
        | "problem statement"
        | "the problem" => Some(Part::Context),
        "options"
        | "considered options"
        | "options considered"
        | "the options"
        | "alternatives"
        | "considered alternatives"
        | "alternatives considered" => Some(Part::Options),
        "pros and cons" | "pros and cons of the options" => Some(Part::Sides),
        "decision" | "decision outcome" | "outcome" | "the decision" => Some(Part::Outcome),
        "what does not" => Some(Part::Breaks),
        _ if named == "consequences" || named.ends_with(" consequences") => {
            Some(Part::Consequences)
        }
        _ => {
            let verb = named.strip_prefix("what ").unwrap_or(named);
            let what = ["breaks", "does not break"]
                .iter()
                .find_map(|breaks| verb.strip_prefix(breaks))?;
            matches!(
                what,
                "" | " it"
                    | " this"
                    | " the rule"
                    | " this rule"
                    | " the decision"
                    | " this decision"
            )
            .then_some(Part::Breaks)
        }
    }
}

/// The part that a paragraph with no heading names before its colon, as
/// `Breaks the rule:` does.
fn labelled(kind: &str, words: &str) -> Option<Part> {
    if !matches!(kind, "text" | "item") {
        return None;
    }
    let (label, after) = words.split_once(':')?;
    part(label).filter(|part| *part == Part::Breaks || after.trim().is_empty())
}

impl Section {
    /// Whether something stands under it that somebody wrote.
    fn holds_words(&self) -> bool {
        self.under.iter().any(|under| {
            under.kind != "html"
                && under.kind != "heading"
                && plain(&under.words)
                    .split(' ')
                    .any(|word| !word.is_empty() && !NOTHING.contains(&word))
        })
    }

    /// The options that it holds, or the sides of each: each heading under
    /// it where it has two or more, else each item that opens with no
    /// side. What follows an option belongs to it.
    fn choices(&self) -> Vec<Choice> {
        let headings = self
            .under
            .iter()
            .filter(|under| under.kind == "heading")
            .count();
        let starts = |under: &Under| {
            if headings >= 2 {
                under.kind == "heading"
            } else {
                under.kind == "item" && side_at_start(&under.words).is_none()
            }
        };
        let mut choices: Vec<Choice> = Vec::new();
        for under in &self.under {
            if starts(under) {
                choices.push(Choice {
                    line: under.line,
                    words: under.words.clone(),
                });
            } else if let Some(choice) = choices.last_mut() {
                // A full stop parts the words of one paragraph from the
                // next one's.
                choice.words.push_str(" . ");
                choice.words.push_str(&under.words);
            }
        }
        choices
    }
}

impl Choice {
    /// Its name: its words before the first stop, mark or side, in plain
    /// words with no article before them.
    fn name(&self) -> String {
        let words = self.words.to_lowercase();
        let end = [". ", ": ", " (", "; "]
            .iter()
            .filter_map(|stop| words.find(stop))
            .min()
            .unwrap_or(words.len());
        let name = plain(&words[..end]);
        ["a ", "an ", "the "]
            .iter()
            .find_map(|article| name.strip_prefix(article))
            .unwrap_or(&name)
            .to_owned()
    }
}

/// Whether `sides` gives a side of `option`, the option at `at`, by its
/// name, or by its place where it gives as many as there are options.
fn has_side_apart(option: &Choice, at: usize, options: &[Choice], sides: &[Choice]) -> bool {
    let name = option.name();
    let named = sides
        .iter()
        .find(|side| holds(&side.name(), &name) || holds(&name, &side.name()));
    let placed = (sides.len() == options.len())
        .then(|| sides.get(at))
        .flatten();
    named.or(placed).is_some_and(|side| has_side(&side.words))
}

/// Whether `words` give a good or a bad side: a label of [`SIDES`] with
/// words after it.
fn has_side(words: &str) -> bool {
    let lower = words.to_lowercase();
    let mut rest = lower.as_str();
    let mut apart = true;
    while let Some(next) = rest.chars().next() {
        if apart {
            if let Some(after) = side_at_start(rest) {
                let opens = |c: char| c.is_alphanumeric() || c == '`' || c == '"';
                let said = after.trim_start_matches(|c: char| !opens(c));
                if !said.is_empty() && side_at_start(said).is_none() {
                    return true;
                }
            }
        }
        apart = !next.is_alphanumeric();
        rest = &rest[next.len_utf8()..];
    }
    false
}

/// What follows the label of a side that opens `words`, `Good:` or
/// `Good, because`.
fn side_at_start(words: &str) -> Option<&str> {
    SIDES.iter().find_map(|label| {
        let opening = words.get(..label.len())?;
        if !opening.eq_ignore_ascii_case(label) {
            return None;
        }
        let after = &words[label.len()..];
        after.strip_prefix(':').or_else(|| {
            after
                .trim_start_matches([',', ' '])
                .strip_prefix("because ")
        })
    })
}

/// Whether the outcome names one of `options` as the one that is chosen:
/// by its number after `option` or `chosen`, by its name, or by words of
/// its own after `chosen option`. What follows `Not taken` names another.
/// Where the body has no options, any number or words do.
fn names_an_option(outcome: &[&str], options: &[Choice]) -> bool {
    let names: Vec<String> = options.iter().map(Choice::name).collect();
    outcome.iter().any(|words| {
        let words = plain(words);
        let words = words.split("not taken").next().unwrap_or_default().trim();
        let each: Vec<&str> = words.split(' ').collect();
        let by_number = each.windows(2).any(|pair| {
            matches!(pair[0], "option" | "options" | "chosen")
                && pair[1]
                    .parse::<usize>()
                    .is_ok_and(|number| options.is_empty() || (1..=options.len()).contains(&number))
        });
        let by_name = names
            .iter()
            .any(|name| !name.is_empty() && holds(words, name));
        let by_its_words = words
            .split_once("chosen option ")
            .is_some_and(|(_, after)| {
                let said = after.split("because").next().unwrap_or_default().trim();
                !said.is_empty()
                    && (options.is_empty() || names.iter().any(|name| holds(name, said)))
            });
        by_number || by_name || by_its_words
    })
}

/// Whether the plain words `words` hold the plain words `part`, whole.
fn holds(words: &str, part: &str) -> bool {
    !part.is_empty() && format!(" {words} ").contains(&format!(" {part} "))
}

/// `words` in lowercase, each run of other characters than letters and
/// digits one space, and none at the ends.
fn plain(words: &str) -> String {
    words
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
