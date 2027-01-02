//! Whether the words of an invariant say a rule and nothing else, for
//! `boom propose`: a statement of one or two sentences, and details that
//! hold only examples, what breaks it and what does not
//! (a-rule-is-one-or-two-sentences-with-examples-alone).
//!
//! The check reads new words alone. The judge never calls it, so a rule
//! that a log holds already stays as it is. It lets words pass where it is
//! in doubt, and its refusal never quotes them.

use crate::decision::breaks;
use crate::narrative::paragraphs;

/// The short forms whose full stop ends no sentence.
const SHORT: [&str; 12] = [
    "e.g.", "i.e.", "etc.", "vs.", "cf.", "no.", "approx.", "dr.", "mr.", "mrs.", "ms.", "st.",
];

/// The most sentences of a rule.
const MOST: usize = 2;

/// How many sentences `statement` holds: its words that end with a full
/// stop, a question mark or an exclamation mark, outside code, but for a
/// short form, one letter and an ellipsis.
fn sentences(statement: &str) -> usize {
    let plain: String = statement
        .split('`')
        .enumerate()
        .map(|(at, text)| if at % 2 == 0 { text } else { "code" })
        .collect();
    plain
        .split_whitespace()
        .filter(|word| word.ends_with(['.', '?', '!']) && !word.ends_with(".."))
        .filter(|word| {
            let word = word.trim_start_matches(|c: char| !c.is_alphanumeric());
            let letter = word.chars().count() == 2 && word.starts_with(char::is_alphabetic);
            !letter && !SHORT.contains(&word.to_lowercase().as_str())
        })
        .count()
}

/// Whether a heading or a line opens what the details may hold: what breaks
/// the rule, what does not, or the claims that it comes from.
fn opens(words: &str) -> bool {
    let words = words.strip_prefix("this ").unwrap_or(words);
    breaks(words)
        || ["what does not", "what holds", "source:", "sources:"]
            .iter()
            .any(|start| words.starts_with(start))
        || ["source", "sources"].contains(&words)
}

/// The line of the first paragraph of `body` that is no example.
fn stray(body: &str) -> Option<usize> {
    // Whether a heading opened the part that is read, which then holds text
    // too; none before the first part.
    let mut under = None;
    for paragraph in paragraphs(body) {
        let words = paragraph.words().to_lowercase();
        let heading = paragraph.kind == "heading";
        let example = match paragraph.kind {
            "html" => true,
            "heading" | "text" if opens(&words) => {
                under = Some(heading);
                true
            }
            "heading" => false,
            "text" => under == Some(true),
            _ => under.is_some(),
        };
        if !example {
            return Some(body[..paragraph.range.start].matches('\n').count() + 1);
        }
    }
    None
}

/// The refusal of the rule `name` where its new words, a statement, a body
/// or both, hold more than a rule: every fault at once, one line each.
pub fn refusal(name: &str, statement: Option<&str>, body: Option<&str>) -> Option<String> {
    let mut faults = Vec::new();
    let count = statement.map_or(0, sentences);
    if count > MOST {
        faults.push(format!(
            "Its statement is {count} sentences, and a rule is one, or two at most: keep what must always be true, such as \"Each loaf on the shelf is baked that day.\""
        ));
    }
    if let Some(line) = body.and_then(stray) {
        faults.push(format!(
            "Its details hold more than examples, from line {line}: keep two lists alone, \"Breaks the rule:\" such as \"- a loaf of yesterday on the shelf\", and \"Does not break it:\" such as \"- a loaf of yesterday in the staff room\""
        ));
    }
    if faults.is_empty() {
        return None;
    }
    Some(format!(
        "the rule {name} holds more than a rule, and nothing is written. Move how it works into the spec of its part. What was chosen, over what and why belongs in a decision. Mend these {} and propose it again; the skill boom:writing-decisions says how:\n- {}",
        faults.len(),
        faults.join("\n- ")
    ))
}
