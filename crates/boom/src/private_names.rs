//! The check of a version against the drive's private list of names, of
//! clients, their machines and private people, at its write
//! (boom-refuses-a-version-that-names-a-private-name,
//! public-design-names-no-client).
//!
//! `boom propose`, `boom supersede` and the imports read each text of a
//! version for a name of the list before any key signs, and refuse the
//! version where one holds a name, naming each place and never the name.
//! A name matches as `boom search` matches words, with the tokenizer of
//! `boom terms check`, in a table filled in memory for one check: one row
//! for each whole text, so a name of several words matches across a line
//! break. No marker allows a name, as `boom: allow` allows an old word: a
//! line that held one would publish the name.

use crate::terms::{split_names, CLOSE, OPEN, TABLE};
use crate::Failure;

/// Where a text of a version is, in the order that the check reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// The claim's name.
    Name,
    /// Its statement.
    Statement,
    /// Its body.
    Body,
    /// An SVG image that its body names, by its address as the body
    /// writes it.
    Image(String),
    /// The provenance of an agent's proposal.
    Provenance,
    /// A term's old words.
    OldWords,
    /// A context's paths.
    Paths,
    /// An origin as written, by its number from 1.
    Origin(usize),
    /// The words of the answer to a note, by the note's name.
    Answer(String),
    /// The reason of a supersession.
    Reason,
    /// The decision-makers of an imported record.
    Deciders,
    /// The section of an imported rule.
    Section,
    /// An intent's name.
    IntentName,
    /// An intent's subject.
    Subject,
    /// The name of an intent that a split makes, by its number from 1.
    SplitName(usize),
    /// The subject of an intent that a split makes, by its name.
    SplitSubject(String),
}

impl Place {
    /// Whether the refusal names the line of the place: a body's and an
    /// image's.
    fn has_lines(&self) -> bool {
        matches!(self, Place::Body | Place::Image(_))
    }

    /// The place as a refusal names it, on `line`.
    fn words(&self, line: usize) -> String {
        match self {
            Place::Name => "the claim's name".to_owned(),
            Place::Statement => "the statement".to_owned(),
            Place::Body => format!("line {line} of the body"),
            Place::Image(address) => format!("line {line} of the image {address}"),
            Place::Provenance => "the provenance".to_owned(),
            Place::OldWords => "the old words".to_owned(),
            Place::Paths => "the paths".to_owned(),
            Place::Origin(number) => format!("origin {number}"),
            Place::Answer(note) => format!("the answer to note {note}"),
            Place::Reason => "the reason".to_owned(),
            Place::Deciders => "the deciders".to_owned(),
            Place::Section => "the section".to_owned(),
            Place::IntentName => "the intent's name".to_owned(),
            Place::Subject => "the subject".to_owned(),
            Place::SplitName(number) => format!("the name of intent {number} of the split"),
            Place::SplitSubject(name) => format!("the subject of {name}"),
        }
    }
}

/// A text of a version, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    /// Where it is.
    pub place: Place,
    /// The text, as the version holds it.
    pub text: String,
}

/// A place that holds a name of the list, on its line: the line of the
/// name's first word, from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Where.
    pub place: Place,
    /// The line, from 1.
    pub line: usize,
}

/// What a version holds as text, as the check reads it.
#[derive(Debug, Default, Clone)]
pub struct Version<'a> {
    /// The claim's name.
    pub name: &'a str,
    /// Its statement.
    pub statement: &'a str,
    /// Its body, as its file writes it, or as the store keeps it.
    pub body: Option<&'a str>,
    /// Each image that its body names, by its address as the body
    /// writes it, with its bytes.
    pub images: &'a [(String, Vec<u8>)],
    /// The provenance of an agent's proposal.
    pub provenance: Option<&'a str>,
    /// A term's old words.
    pub old_words: &'a [String],
    /// A context's paths.
    pub paths: &'a [String],
    /// Each origin, as written.
    pub origins: &'a [String],
    /// Each answer to a note: the note's name and the answer's words.
    pub answers: &'a [(String, String)],
    /// The reason of a supersession.
    pub reason: Option<&'a str>,
}

/// The texts of `version`, in the order that the check reads them: the
/// claim's name, its statement, its body, the text of each SVG image that
/// it names, its provenance, a term's old words, a context's paths, each
/// origin as written, the words of each answer, and the reason of a
/// supersession. A PNG, a JPEG and a WebP image hold no text that boom
/// reads.
pub fn texts_of(version: &Version<'_>) -> Vec<Text> {
    let mut texts = vec![
        Text {
            place: Place::Name,
            text: version.name.to_owned(),
        },
        Text {
            place: Place::Statement,
            text: version.statement.to_owned(),
        },
    ];
    if let Some(body) = version.body {
        texts.push(Text {
            place: Place::Body,
            text: body.to_owned(),
        });
    }
    for (address, bytes) in version.images {
        texts.extend(image_texts(address, bytes));
    }
    if let Some(provenance) = version.provenance {
        texts.push(Text {
            place: Place::Provenance,
            text: provenance.to_owned(),
        });
    }
    if !version.old_words.is_empty() {
        texts.push(Text {
            place: Place::OldWords,
            text: version.old_words.join("\n"),
        });
    }
    if !version.paths.is_empty() {
        texts.push(Text {
            place: Place::Paths,
            text: version.paths.join("\n"),
        });
    }
    for (at, origin) in version.origins.iter().enumerate() {
        texts.push(Text {
            place: Place::Origin(at + 1),
            text: origin.clone(),
        });
    }
    for (note, words) in version.answers {
        texts.push(Text {
            place: Place::Answer(note.clone()),
            text: words.clone(),
        });
    }
    if let Some(reason) = version.reason {
        texts.push(Text {
            place: Place::Reason,
            text: reason.to_owned(),
        });
    }
    texts
}

/// The texts of a version of an intent, in the order that the check
/// reads them: its name, its subject, its body, and the provenance of an
/// agent's proposal (boom-refuses-a-version-that-names-a-private-name).
pub fn intent_texts(
    name: &str,
    subject: &str,
    body: Option<&str>,
    provenance: Option<&str>,
) -> Vec<Text> {
    let mut texts = vec![
        Text {
            place: Place::IntentName,
            text: name.to_owned(),
        },
        Text {
            place: Place::Subject,
            text: subject.to_owned(),
        },
    ];
    if let Some(body) = body {
        texts.push(Text {
            place: Place::Body,
            text: body.to_owned(),
        });
    }
    if let Some(provenance) = provenance {
        texts.push(Text {
            place: Place::Provenance,
            text: provenance.to_owned(),
        });
    }
    texts
}

/// The texts of an imported record's origin that its version holds
/// beside the texts of [`texts_of`]: its decision-makers, and a rule's
/// section.
pub fn imported_texts(imported: &crate::entry::Imported) -> Vec<Text> {
    let mut texts = Vec::new();
    if !imported.deciders.is_empty() {
        texts.push(Text {
            place: Place::Deciders,
            text: imported.deciders.join("\n"),
        });
    }
    if let Some(section) = &imported.section {
        texts.push(Text {
            place: Place::Section,
            text: section.clone(),
        });
    }
    texts
}

/// Whether `text` holds a name of `list`.
pub fn holds_a_name(list: &[&str], text: &str) -> Result<bool, Failure> {
    let texts = [Text {
        place: Place::Name,
        text: text.to_owned(),
    }];
    Ok(!find(list, &texts)?.is_empty())
}

/// The texts of the image at `address`, whose bytes are `bytes`: an SVG
/// image read as written, so a name in an attribute, a comment, `<title>`
/// or `<desc>` matches, and read again with each tag replaced by spaces
/// that keep its line breaks, so words that the image's elements split
/// read as the figure shows them; none for an image of another kind.
pub fn image_texts(address: &str, bytes: &[u8]) -> Vec<Text> {
    if crate::image::kind(bytes) != Some(crate::image::Kind::Svg) {
        return Vec::new();
    }
    let written = String::from_utf8_lossy(bytes).into_owned();
    let shown = without_tags(&written);
    [written, shown]
        .into_iter()
        .map(|text| Text {
            place: Place::Image(address.to_owned()),
            text,
        })
        .collect()
}

/// `svg` with each tag, from `<` to its `>`, replaced by spaces that keep
/// each line break of the tag, so each line keeps its number.
fn without_tags(svg: &str) -> String {
    let mut shown = String::with_capacity(svg.len());
    let mut in_tag = false;
    for c in svg.chars() {
        match c {
            '<' => {
                in_tag = true;
                shown.push(' ');
            }
            '>' if in_tag => {
                in_tag = false;
                shown.push(' ');
            }
            '\n' => shown.push('\n'),
            _ if in_tag => shown.push(' '),
            _ => shown.push(c),
        }
    }
    shown
}

/// Each place of `texts` that holds a name of `list`, each name in the
/// form in which boom compares names: one row in memory for each whole
/// text, with each name of code split into its words, and each name
/// asked as a phrase; the line of a match is the line of its first word.
/// Each place is found one time on each line, in the order of the texts
/// and then by line. An image whose address holds a name is left out:
/// the line of the body that names it holds the name, and the refusal
/// names the image by its address.
pub fn find(list: &[&str], texts: &[Text]) -> Result<Vec<Found>, Failure> {
    if list.is_empty() || texts.is_empty() {
        return Ok(Vec::new());
    }
    let failed =
        |error: rusqlite::Error| Failure::not_run(format!("the check could not run: {error}"));
    let conn = rusqlite::Connection::open_in_memory().map_err(failed)?;
    conn.execute(TABLE, []).map_err(failed)?;
    {
        let mut insert = conn
            .prepare("INSERT INTO lines (rowid, text) VALUES (?1, ?2)")
            .map_err(failed)?;
        for (at, text) in texts.iter().enumerate() {
            let rowid = i64::try_from(at + 1).expect("a text's number fits a rowid");
            insert
                .execute(rusqlite::params![rowid, split_names(&text.text)])
                .map_err(failed)?;
        }
    }
    let mut matches = conn
        .prepare(
            "SELECT rowid, highlight(lines, 0, char(1), char(2)) FROM lines
             WHERE lines MATCH ?1 ORDER BY rowid",
        )
        .map_err(failed)?;
    let mut found: Vec<(usize, usize)> = Vec::new();
    for name in list {
        let query = format!("\"{}\"", name.replace('"', "\"\""));
        let rows = matches
            .query_map([query], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(failed)?;
        for row in rows {
            let (rowid, marked) = row.map_err(failed)?;
            let at = usize::try_from(rowid).expect("a rowid is a text's number") - 1;
            for line in first_lines(&marked) {
                found.push((at, line));
            }
        }
    }
    // A place that two texts hold, an image read two times, is found at
    // the first of them.
    let first_of = |place: &Place| {
        texts
            .iter()
            .position(|text| &text.place == place)
            .expect("a place found is a text's")
    };
    let mut placed: Vec<(usize, usize)> = found
        .into_iter()
        .map(|(at, line)| {
            let line = if texts[at].place.has_lines() { line } else { 1 };
            (first_of(&texts[at].place), line)
        })
        .collect();
    placed.sort_unstable();
    placed.dedup();
    let named = named_addresses(list, texts)?;
    Ok(placed
        .into_iter()
        .map(|(at, line)| Found {
            place: texts[at].place.clone(),
            line,
        })
        .filter(|found| !matches!(&found.place, Place::Image(address) if named.contains(address)))
        .collect())
}

/// The addresses of the images of `texts` that hold a name of `list`.
fn named_addresses(list: &[&str], texts: &[Text]) -> Result<Vec<String>, Failure> {
    let mut addresses: Vec<String> = texts
        .iter()
        .filter_map(|text| match &text.place {
            Place::Image(address) => Some(address.clone()),
            _ => None,
        })
        .collect();
    addresses.dedup();
    if addresses.is_empty() {
        return Ok(Vec::new());
    }
    let mut named = Vec::new();
    for address in &addresses {
        if holds_a_name(list, address)? {
            named.push(address.clone());
        }
    }
    Ok(named)
}

/// The line, from 1, of the first word of each match that `marked`
/// marks: the line breaks before the match's first mark.
fn first_lines(marked: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    let mut line = 1;
    let mut open = false;
    for c in marked.chars() {
        match c {
            '\n' => line += 1,
            OPEN if !open => {
                open = true;
                lines.push(line);
            }
            CLOSE => open = false,
            _ => {}
        }
    }
    lines
}

/// The refusal of a version whose texts hold a name of the list, each
/// place of `found` named one time, in the order found, each place of an
/// import after its record's file, `<file>: `; it never gives the name.
/// boom exits 2 and appends nothing.
pub fn refusal(found: &[(Option<&str>, Found)]) -> Failure {
    let mut places: Vec<String> = Vec::new();
    for (file, found) in found {
        let place = found.place.words(found.line);
        let place = match file {
            Some(file) => format!("{file}: {place}"),
            None => place,
        };
        let words = format!("{place} holds a name from the drive's private list");
        if !places.contains(&words) {
            places.push(words);
        }
    }
    Failure::Refused(format!(
        "{}: a public design names no client, machine or private person (public-design-names-no-client)",
        places.join("; ")
    ))
}

/// Refuses the version whose texts are `texts` where one holds a name of
/// `list`: [`refusal`] of each place found.
pub fn check(list: &[&str], texts: &[Text]) -> Result<(), Failure> {
    let found = find(list, texts)?;
    if found.is_empty() {
        return Ok(());
    }
    let found: Vec<(Option<&str>, Found)> = found.into_iter().map(|found| (None, found)).collect();
    Err(refusal(&found))
}
