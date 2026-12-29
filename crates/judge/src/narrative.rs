//! A version's paragraphs, its statement and the paragraphs of its body,
//! each with its number, kind, fingerprint and words; the address of an
//! image that the store keeps; the name of a note on a paragraph, and
//! the words selected in it.
//!
//! A version's statement is its paragraph 0. Boom reads a body as
//! CommonMark with tables. A paragraph of a body is one block at the top
//! of the body, a heading, a paragraph of text, a code block, a block
//! quote, a table or a block of HTML, or one item of a list at the top of
//! the body, with its nested lists, numbered from 1. A thematic break is
//! no paragraph. A version never changes, so its numbers never change
//! (a-note-is-on-a-paragraph-of-any-claims-version).

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::entry::Selected;

/// One paragraph of a body.
#[derive(Debug, Clone)]
pub struct Paragraph {
    /// Its number, from 1, in the order of the body.
    pub number: u64,
    /// Its kind: `heading`, `text`, `image`, `code`, `quote`, `table`,
    /// `html` or `item`. A paragraph of text whose events are one image
    /// and white space alone is of the kind `image`.
    pub kind: &'static str,
    /// Its bytes in the body, with no line break at their end.
    pub range: Range<usize>,
    /// The first 12 hexadecimal characters of the SHA-256 of its bytes.
    pub fingerprint: String,
    /// Its events, for the page to write: an item's are inside a list of
    /// one item, numbered as it is numbered in the body.
    pub events: Vec<Event<'static>>,
}

impl Paragraph {
    /// Its bytes in `body`.
    pub fn source<'a>(&self, body: &'a str) -> &'a str {
        &body[self.range.clone()]
    }

    /// Its words as a person reads them: its text and its code, each run
    /// of white space one space. The end of a block parts its words, and
    /// the end of emphasis, a link or an image does not, so `*never*.`
    /// reads `never.`.
    pub fn words(&self) -> String {
        let mut text = String::new();
        for event in &self.events {
            match event {
                Event::Text(words)
                | Event::Code(words)
                | Event::Html(words)
                | Event::InlineHtml(words) => text.push_str(words),
                Event::End(
                    TagEnd::Emphasis
                    | TagEnd::Strong
                    | TagEnd::Strikethrough
                    | TagEnd::Superscript
                    | TagEnd::Subscript
                    | TagEnd::Link
                    | TagEnd::Image,
                ) => {}
                Event::SoftBreak | Event::HardBreak | Event::End(_) => text.push(' '),
                _ => {}
            }
        }
        one_space(&text)
    }

    /// Whether its bytes in `body` name `name` as a whole word: no letter,
    /// digit or hyphen before it or after it, as the terms check matches a
    /// hyphenated word.
    pub fn names(&self, body: &str, name: &str) -> bool {
        let source = self.source(body);
        let part = |c: char| c.is_alphanumeric() || c == '-';
        source.match_indices(name).any(|(at, _)| {
            let before = source[..at].chars().next_back();
            let after = source[at + name.len()..].chars().next();
            !before.is_some_and(part) && !after.is_some_and(part)
        })
    }
}

/// The scheme of the address of an image that the store keeps, before
/// the SHA-256 of its bytes: `blob:sha256-<hex>`.
pub const BLOB: &str = "blob:sha256-";

/// The fingerprint that `address` names where it is `blob:sha256-<hex>`,
/// with `<hex>` 64 lowercase hexadecimal characters.
pub fn blob_of(address: &str) -> Option<&str> {
    let hex = address.strip_prefix(BLOB)?;
    let fingerprint = hex.len() == 64
        && hex
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
    fingerprint.then_some(hex)
}

/// The paragraphs of `body`, numbered from 1.
pub fn paragraphs(body: &str) -> Vec<Paragraph> {
    let mut found = Vec::new();
    let mut depth = 0usize;
    // The start of the list at the top that is open, and its next number.
    let mut list: Option<Option<u64>> = None;
    // The paragraph that is open: its kind, its start and its events.
    let mut open: Option<(&'static str, usize, Vec<Event<'static>>)> = None;
    for (event, range) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        match &event {
            Event::Start(tag) => {
                let at_top = depth == 0;
                let in_list = depth == 1 && list.is_some();
                depth += 1;
                if open.is_some() {
                    push(&mut open, event);
                    continue;
                }
                if at_top {
                    if let Tag::List(start) = tag {
                        list = Some(*start);
                        continue;
                    }
                    open = Some((kind(tag), range.start, vec![event.into_static()]));
                } else if in_list && matches!(tag, Tag::Item) {
                    let start = list.flatten();
                    let wrap = Event::Start(Tag::List(start));
                    open = Some(("item", range.start, vec![wrap, event.into_static()]));
                }
            }
            Event::End(end) => {
                depth = depth.saturating_sub(1);
                let closes = depth == 0 || (depth == 1 && list.is_some() && *end == TagEnd::Item);
                if let (true, Some(_)) = (closes, &open) {
                    if matches!(end, TagEnd::List(_)) && depth == 0 {
                        list = None;
                        continue;
                    }
                    let (kind, start, mut events) = open.take().expect("a paragraph is open");
                    events.push(event.into_static());
                    if kind == "item" {
                        let ordered = list.flatten().is_some();
                        events.push(Event::End(TagEnd::List(ordered)));
                        if let Some(Some(next)) = list.as_mut() {
                            *next += 1;
                        }
                    }
                    let mut end = range.end;
                    while end > start && matches!(body.as_bytes()[end - 1], b'\n' | b'\r') {
                        end -= 1;
                    }
                    let bytes = &body.as_bytes()[start..end];
                    let kind = if kind == "text" && one_image(&events) {
                        "image"
                    } else {
                        kind
                    };
                    found.push(Paragraph {
                        number: found.len() as u64 + 1,
                        kind,
                        range: start..end,
                        fingerprint: crate::sha256_hex(bytes)[..12].to_owned(),
                        events,
                    });
                } else if open.is_some() {
                    push(&mut open, event);
                } else if depth == 0 && matches!(end, TagEnd::List(_)) {
                    list = None;
                }
            }
            // A thematic break at the top is no paragraph.
            Event::Rule if open.is_none() => {}
            _ => push(&mut open, event),
        }
    }
    found
}

fn push(open: &mut Option<(&'static str, usize, Vec<Event<'static>>)>, event: Event<'_>) {
    if let Some((_, _, events)) = open {
        events.push(event.into_static());
    }
}

/// Whether the events of a paragraph of text are one image and white
/// space alone: such a paragraph is of the kind image.
fn one_image(events: &[Event<'_>]) -> bool {
    let mut images = 0;
    let mut depth = 0usize;
    for event in events {
        match event {
            Event::Start(Tag::Image { .. }) if depth == 0 => {
                images += 1;
                depth = 1;
            }
            Event::Start(Tag::Paragraph) | Event::End(TagEnd::Paragraph) if depth == 0 => {}
            Event::Start(_) if depth > 0 => depth += 1,
            Event::End(_) if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            Event::Text(text) if text.trim().is_empty() => {}
            Event::SoftBreak | Event::HardBreak => {}
            _ => return false,
        }
    }
    images == 1
}

/// The kind of a paragraph that starts with `tag` at the top of a body.
fn kind(tag: &Tag<'_>) -> &'static str {
    match tag {
        Tag::Heading { .. } => "heading",
        Tag::CodeBlock(_) => "code",
        Tag::BlockQuote(_) => "quote",
        Tag::Table(_) => "table",
        Tag::HtmlBlock => "html",
        Tag::Item | Tag::List(_) => "item",
        _ => "text",
    }
}

/// The kind of a version's paragraph 0, its statement.
pub const STATEMENT: &str = "statement";

/// One paragraph of a version, as `boom show`, the judge's page,
/// `boom note` and the judge read it: the statement as paragraph 0, then
/// each paragraph of the body.
#[derive(Debug, Clone)]
pub struct Numbered {
    /// Its number: 0 for the statement, then from 1 in the order of the
    /// body.
    pub number: u64,
    /// Its kind: `statement`, or the kind of a paragraph of the body.
    pub kind: &'static str,
    /// The first 12 hexadecimal characters of the SHA-256 of its bytes.
    pub fingerprint: String,
    /// Its words as a person reads them, each run of white space one
    /// space, in which a note's selected words are found.
    pub words: String,
    /// The paragraph of the body; none for the statement.
    pub paragraph: Option<Paragraph>,
}

/// The paragraphs of a version: its statement as paragraph 0, then the
/// paragraphs of its body from 1.
pub fn numbered(statement: &str, body: &str) -> Vec<Numbered> {
    let first = Numbered {
        number: 0,
        kind: STATEMENT,
        fingerprint: statement_fingerprint(statement),
        words: one_space(statement),
        paragraph: None,
    };
    std::iter::once(first)
        .chain(paragraphs(body).into_iter().map(|paragraph| Numbered {
            number: paragraph.number,
            kind: paragraph.kind,
            fingerprint: paragraph.fingerprint.clone(),
            words: paragraph.words(),
            paragraph: Some(paragraph),
        }))
        .collect()
}

/// The fingerprint of a version's paragraph 0: the first 12 hexadecimal
/// characters of the SHA-256 of the statement's bytes.
pub fn statement_fingerprint(statement: &str) -> String {
    crate::sha256_hex(statement.as_bytes())[..12].to_owned()
}

/// `text` with each run of white space one space, and none at its ends.
pub fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` with each run of white space one space, a space at its ends
/// kept, as the words before and after selected words keep theirs.
fn runs_as_one(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            space = true;
        } else {
            if space {
                out.push(' ');
                space = false;
            }
            out.push(c);
        }
    }
    if space {
        out.push(' ');
    }
    out
}

/// The most characters that the words before selected words, or after
/// them, hold.
pub const AROUND: usize = 32;

/// The words that `given` selects in a paragraph's words: `given` with
/// each run of white space one space, the whole words of the paragraph
/// before it that fit in 32 characters, with the space after them, and
/// the whole words after it that fit in 32 characters, with the space
/// before them. A word is a run of characters with no white space.
///
/// It refuses words that are empty, that the paragraph does not hold, or
/// that it holds more than one time. Its words of refusal say what the
/// paragraph holds, and its caller names the paragraph before them:
/// `paragraph 2 of <name>@<version> does not hold "..."`.
pub fn select(paragraph_words: &str, given: &str) -> Result<Selected, String> {
    let words = one_space(given);
    if words.is_empty() {
        return Err("holds no empty words: select one word or more".to_owned());
    }
    let found = places(paragraph_words, &words);
    let at = match found.as_slice() {
        [] => return Err(format!("does not hold {words:?}")),
        [at] => *at,
        more => {
            return Err(format!(
                "holds {words:?} {} times: select more words, so that the paragraph holds them one time",
                more.len()
            ))
        }
    };
    let before = &paragraph_words[..at];
    let after = &paragraph_words[at + words.len()..];
    Ok(Selected {
        before: whole_words_before(before).to_owned(),
        after: whole_words_after(after).to_owned(),
        words,
    })
}

/// Whether a paragraph's words hold `selected`: its words before, its
/// words and its words after, each with each run of white space one
/// space, joined.
pub fn holds(paragraph_words: &str, selected: &Selected) -> bool {
    let joined = format!(
        "{}{}{}",
        runs_as_one(&selected.before),
        runs_as_one(&selected.words),
        runs_as_one(&selected.after)
    );
    paragraph_words.contains(&joined)
}

/// Each byte at which `text` holds `words`, overlapping places among
/// them.
fn places(text: &str, words: &str) -> Vec<usize> {
    text.char_indices()
        .map(|(at, _)| at)
        .filter(|at| text[*at..].starts_with(words))
        .collect()
}

/// The longest end of `text` that starts a word, or is all of `text`,
/// and holds 32 characters or fewer.
fn whole_words_before(text: &str) -> &str {
    let mut cut = text.len();
    for (at, c) in text.char_indices().rev() {
        let starts_word = at == 0 || text[..at].ends_with(char::is_whitespace);
        if text[at..].chars().count() > AROUND {
            break;
        }
        if starts_word && !c.is_whitespace() || at == 0 {
            cut = at;
        }
    }
    &text[cut..]
}

/// The longest start of `text` that ends a word, or is all of `text`,
/// and holds 32 characters or fewer.
fn whole_words_after(text: &str) -> &str {
    let mut cut = 0;
    let mut count = 0;
    for (at, c) in text.char_indices() {
        count += 1;
        if count > AROUND {
            break;
        }
        let end = at + c.len_utf8();
        let ends_word = end == text.len() || text[end..].starts_with(char::is_whitespace);
        if ends_word && !c.is_whitespace() || end == text.len() {
            cut = end;
        }
    }
    &text[..cut]
}

/// The name of a note: the first 12 hexadecimal characters of the SHA-256
/// of the claim's name, the version, the paragraph's number, the words
/// and the person, then, for a note that holds selected words, those
/// words and the words before and after them, as one JSON array. A note
/// with no selected words keeps the name that it had before notes held
/// them.
pub fn note_name(
    name: &str,
    version: &str,
    paragraph: u64,
    words: &str,
    person: &str,
    selected: Option<&Selected>,
) -> String {
    let content = match selected {
        None => serde_json::json!([name, version, paragraph, words, person]),
        Some(selected) => serde_json::json!([
            name,
            version,
            paragraph,
            words,
            person,
            selected.words,
            selected.before,
            selected.after
        ]),
    }
    .to_string();
    crate::sha256_hex(content.as_bytes())[..12].to_owned()
}

/// What the judge holds of a paragraph of a body, to check a note on it:
/// its fingerprint and its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The first 12 hexadecimal characters of the SHA-256 of its bytes.
    pub fingerprint: String,
    /// Its words, as [`Paragraph::words`] gives them.
    pub words: String,
}

/// The fingerprint and the words of each paragraph of the body among
/// `paragraphs`, a version's, in order.
pub fn held_of(paragraphs: &[Numbered]) -> Vec<Held> {
    paragraphs
        .iter()
        .filter(|paragraph| paragraph.paragraph.is_some())
        .map(|paragraph| Held {
            fingerprint: paragraph.fingerprint.clone(),
            words: paragraph.words.clone(),
        })
        .collect()
}

/// The fingerprint and the words of each paragraph of `body`, in order.
pub fn held(body: &str) -> Vec<Held> {
    paragraphs(body)
        .into_iter()
        .map(|paragraph| Held {
            words: paragraph.words(),
            fingerprint: paragraph.fingerprint,
        })
        .collect()
}

/// The fingerprints of the paragraphs of `body`, in order.
pub fn fingerprints(body: &str) -> Vec<String> {
    paragraphs(body)
        .into_iter()
        .map(|paragraph| paragraph.fingerprint)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(body: &str) -> Vec<&'static str> {
        paragraphs(body).iter().map(|p| p.kind).collect()
    }

    #[test]
    fn each_block_at_the_top_is_a_paragraph() {
        let body = "# Title\n\nSome text\non two lines.\n\n```\ncode\n```\n\n> quoted\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n<div>raw</div>\n";
        assert_eq!(
            kinds(body),
            ["heading", "text", "code", "quote", "table", "html"]
        );
        let found = paragraphs(body);
        assert_eq!(found[1].source(body), "Some text\non two lines.");
        assert_eq!(found[1].words(), "Some text on two lines.");
        assert_eq!(found[0].source(body), "# Title");
        assert_eq!(
            found[1].fingerprint,
            crate::sha256_hex(b"Some text\non two lines.")[..12]
        );
    }

    #[test]
    fn each_item_of_a_list_at_the_top_is_a_paragraph() {
        let body =
            "Intro.\n\n1. one\n2. two\n   - nested a\n   - nested b\n3. three\n\n---\n\nEnd.\n";
        let found = paragraphs(body);
        assert_eq!(
            found.iter().map(|p| p.kind).collect::<Vec<_>>(),
            ["text", "item", "item", "item", "text"]
        );
        assert_eq!(
            found[2].source(body),
            "2. two\n   - nested a\n   - nested b"
        );
        let mut html = String::new();
        pulldown_cmark::html::push_html(&mut html, found[3].events.clone().into_iter());
        assert!(html.starts_with("<ol start=\"3\">"), "{html}");
        assert_eq!(
            found.iter().map(|p| p.number).collect::<Vec<_>>(),
            [1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn a_paragraph_names_a_claim_as_a_whole_word() {
        let body = "It rests on `status-read-from-events`.\n\nNot status-read-from-events-too.\n";
        let found = paragraphs(body);
        assert!(found[0].names(body, "status-read-from-events"));
        assert!(!found[1].names(body, "status-read-from-events"));
    }

    #[test]
    fn a_notes_name_is_the_fingerprint_of_what_it_names() {
        let one = note_name(
            "boom-end-to-end",
            "aaaaaaaaaaaa",
            3,
            "Say it.",
            "chuck",
            None,
        );
        let content = serde_json::json!(["boom-end-to-end", "aaaaaaaaaaaa", 3, "Say it.", "chuck"]);
        assert_eq!(
            one,
            crate::sha256_hex(content.to_string().as_bytes())[..12],
            "a note with no selected words keeps the name it had"
        );
        assert_ne!(
            one,
            note_name(
                "boom-end-to-end",
                "aaaaaaaaaaaa",
                4,
                "Say it.",
                "chuck",
                None
            )
        );
        assert_ne!(
            one,
            note_name("boom-end-to-end", "aaaaaaaaaaaa", 3, "Say it.", "ada", None)
        );
    }

    #[test]
    fn the_same_words_on_other_selected_words_are_two_notes() {
        let line = "Boom keeps every claim in the log, and the log is never changed.";
        let never = select(line, "never changed").unwrap();
        let every = select(line, "every claim").unwrap();
        let name = |selected| note_name("k", "aaaaaaaaaaaa", 2, "Say who.", "chuck", selected);
        assert_ne!(name(Some(&never)), name(Some(&every)));
        assert_ne!(name(Some(&never)), name(None));
    }

    #[test]
    fn the_statement_is_paragraph_0() {
        let statement = "A record  never\nholds its status.";
        let found = numbered(statement, "# Title\n\nText.\n");
        let first = &found[0];
        assert_eq!(first.number, 0);
        assert_eq!(first.kind, "statement");
        assert_eq!(
            first.fingerprint,
            crate::sha256_hex(statement.as_bytes())[..12]
        );
        assert_eq!(first.words, "A record never holds its status.");
        assert!(first.paragraph.is_none());
        assert_eq!(
            found.iter().map(|p| (p.number, p.kind)).collect::<Vec<_>>(),
            [(0, "statement"), (1, "heading"), (2, "text")]
        );
        assert_eq!(numbered(statement, "").len(), 1);
    }

    #[test]
    fn a_paragraphs_words_are_what_a_person_reads() {
        let body = "Boom keeps *every*  claim in \n`the log`, and it is **never**.\n";
        assert_eq!(
            paragraphs(body)[0].words(),
            "Boom keeps every claim in the log, and it is never."
        );
    }

    #[test]
    fn selected_words_take_whole_words_around_them() {
        let line = "Boom keeps every claim in the log, and the log is never changed.";
        let selected = select(line, "never  changed").unwrap();
        assert_eq!(
            selected,
            Selected {
                words: "never changed".to_owned(),
                before: "in the log, and the log is ".to_owned(),
                after: ".".to_owned(),
            }
        );
        assert!(holds(line, &selected));
    }

    #[test]
    fn selected_words_the_paragraph_does_not_hold_once() {
        let line = "Boom keeps every claim in the log, and the log is never changed.";
        assert_eq!(
            select(line, "always changed").unwrap_err(),
            "does not hold \"always changed\""
        );
        let twice = select(line, "the log").unwrap_err();
        assert!(twice.contains("\"the log\" 2 times"), "{twice}");
        assert!(twice.contains("select more words"), "{twice}");
        assert!(select(line, "  ").is_err());
    }

    /// A generator of values from a seed, SplitMix64, so the property
    /// test reads the same inputs at each run.
    struct Seeded(u64);

    impl Seeded {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
    }

    /// For any words, and any run of them that they hold one time,
    /// `select` gives words that `holds` finds, with 32 characters or
    /// fewer before and after them
    /// (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn selected_words_are_found_where_they_were_selected() {
        let pool = [
            "Boom",
            "keeps",
            "every",
            "claim",
            "in",
            "the",
            "log,",
            "and",
            "is",
            "never",
            "changed.",
            "é",
            "\u{1f4b0}",
            "a",
            "\"quoted\"",
            "status-read-from-events",
            "a-very-long-word-of-more-than-thirty-two-characters",
        ];
        let mut seeded = Seeded(5);
        let mut tried = 0;
        while tried < 2000 {
            let count = 1 + seeded.below(24);
            let words: Vec<&str> = (0..count).map(|_| pool[seeded.below(pool.len())]).collect();
            let line = words.join(" ");
            let start = seeded.below(count);
            let end = start + 1 + seeded.below(count - start);
            let run = words[start..end].join(" ");
            if places(&line, &run).len() != 1 {
                continue;
            }
            tried += 1;
            let selected =
                select(&line, &run).unwrap_or_else(|why| panic!("{line:?} {run:?}: {why}"));
            assert_eq!(selected.words, run);
            assert!(holds(&line, &selected), "{line:?}: {selected:?}");
            assert!(selected.before.chars().count() <= AROUND, "{selected:?}");
            assert!(selected.after.chars().count() <= AROUND, "{selected:?}");
        }
    }
}
