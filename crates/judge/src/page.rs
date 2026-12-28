//! The page of a version of any claim, from the store's tables alone
//! (booms-judge-crate-gives-the-page-of-a-version-of-any-claim): its
//! statement as paragraph 0, then each paragraph of its body, each with
//! its number, its kind, its fingerprint, its words and its HTML, and,
//! for a narrative, after each paragraph of the body the claims that the
//! version includes and that it is the first to name, each at the
//! version that the narrative includes. Each paragraph gives each note
//! on the version at that paragraph, and the page gives each note on
//! another version of its claim with the words of its paragraph there,
//! each in the judge's one form of a note
//! (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).
//! `boom page` draws a narrative and a claim from it, and the cloud's page
//! from the WebAssembly module's, which finds a note's selected words in a
//! paragraph's words.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::claim::Kind;
use crate::db::Db;
use crate::html;
use crate::judge::Status;
use crate::narrative;
use crate::notes::Shown;
use crate::relationship::Relationship;
use crate::tables::{self, Scope};
use crate::Failure;

/// A claim's version as its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The claim's name.
    pub claim: String,
    /// The claim's kind.
    pub kind: Kind,
    /// The version of the page.
    pub version: String,
    /// Its statement as paragraph 0, then each paragraph of its body, in
    /// order.
    pub paragraphs: Vec<Paragraph>,
    /// Each included claim that no paragraph names, in the order of the
    /// version's includes; none for a claim that is no narrative.
    pub unnamed: Vec<Included>,
    /// Each note on another version of the claim, in the order written.
    pub others: Vec<Other>,
    /// How the two contexts of a relationship relate; none for a claim of
    /// another kind.
    pub relationship: Option<Relationship>,
}

/// A note on another version of the page's claim, with the words of its
/// paragraph in the version that it is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Other {
    /// The note as shown.
    pub shown: Shown,
    /// The words of its paragraph in the version that it is on.
    pub paragraph_words: String,
}

impl Other {
    /// The note's JSON, with `paragraph_words`.
    pub fn json(&self) -> Value {
        let mut json = self.shown.json();
        json["paragraph_words"] = Value::String(self.paragraph_words.clone());
        json
    }
}

/// One paragraph of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paragraph {
    /// Its number: 0 for the statement, then from 1.
    pub number: u64,
    /// Its kind: `statement`, or by Boom's rule of paragraphs.
    pub kind: &'static str,
    /// The first 12 hexadecimal characters of the SHA-256 of its bytes.
    pub fingerprint: String,
    /// Its words as a person reads them, each run of white space one
    /// space, in which a note's selected words are found.
    pub words: String,
    /// Its HTML: by [`html::paragraph`], or the statement as text in one
    /// `<p>`.
    pub html: String,
    /// Each included claim that this paragraph is the first to name, in
    /// the order of the version's includes.
    pub claims: Vec<Included>,
    /// Each note on the page's version at this paragraph, in the order
    /// written.
    pub notes: Vec<Shown>,
}

/// A claim that a narrative's version includes, at the version that it
/// includes, not at its claim's accepted version: a reader sees what a
/// person accepts with the narrative
/// (the-accept-of-a-narrative-accepts-the-claims-it-includes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Included {
    /// The claim's name.
    pub claim: String,
    /// The version that the narrative includes.
    pub version: String,
    /// The claim's kind.
    pub kind: Kind,
    /// That version's statement.
    pub statement: String,
    /// That version's status.
    pub status: Status,
}

impl Included {
    fn json(&self) -> Value {
        json!({
            "claim": self.claim,
            "version": self.version,
            "kind": self.kind.as_str(),
            "statement": self.statement,
            "status": self.status.as_str(),
        })
    }
}

impl Page {
    /// The page in its one JSON form, which the WebAssembly module gives
    /// and each example's `pages` holds: a relationship's gives
    /// `relationship`, as its entry holds it, and its `line` too.
    pub fn json(&self) -> Value {
        let mut json = json!({
            "claim": self.claim,
            "kind": self.kind.as_str(),
            "version": self.version,
            "paragraphs": self
                .paragraphs
                .iter()
                .map(|paragraph| json!({
                    "number": paragraph.number,
                    "kind": paragraph.kind,
                    "fingerprint": paragraph.fingerprint,
                    "words": paragraph.words,
                    "html": paragraph.html,
                    "claims": paragraph.claims.iter().map(Included::json).collect::<Vec<_>>(),
                    "notes": paragraph.notes.iter().map(Shown::json).collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>(),
            "unnamed": self.unnamed.iter().map(Included::json).collect::<Vec<_>>(),
            "others": self.others.iter().map(Other::json).collect::<Vec<_>>(),
        });
        if let Some(relationship) = &self.relationship {
            json["relationship"] = json!(relationship);
            json["line"] = json!(relationship.line());
        }
        json
    }
}

/// The page of the version `version` of the claim `claim`, of any kind,
/// read through `db`, each image that the version names at `address` and
/// its fingerprint; none where no claim `claim` has the version
/// `version`. Not run where the tables lack its body, a version that it
/// includes, or the body of another version that a note is on, or where a
/// note is on a paragraph that its version does not hold.
pub fn page(
    db: &dyn Db,
    claim: &str,
    version: &str,
    address: &str,
) -> Result<Option<Page>, Failure> {
    let first = tables::load_state_for(db, &Scope::names([claim]))?;
    let Some(includes) = first
        .holding(claim, version)
        .and_then(|found| found.version(version))
        .map(|shown| shown.proposal.includes.clone())
    else {
        return Ok(None);
    };
    // The claims it includes are read with it.
    let includes: Vec<(&str, &str)> = includes
        .iter()
        .filter_map(|edge| edge.split_once('@'))
        .collect();
    let names = std::iter::once(claim).chain(includes.iter().map(|(name, _)| *name));
    let state = tables::load_state_for(db, &Scope::names(names))?;
    let held = state
        .holding(claim, version)
        .ok_or_else(|| Failure::not_run(format!("the tables no longer hold {claim}@{version}")))?;
    let (kind, shown) = held
        .version(version)
        .map(|shown| (held.kind, shown))
        .ok_or_else(|| Failure::not_run(format!("the tables no longer hold {claim}@{version}")))?;
    let body = body_of(db, shown.proposal.body.as_deref())?;
    let statement = &shown.proposal.statement;
    let numbered = narrative::numbered(statement, &body);
    let mut paragraphs: Vec<Paragraph> = numbered
        .iter()
        .map(|paragraph| Paragraph {
            number: paragraph.number,
            kind: paragraph.kind,
            fingerprint: paragraph.fingerprint.clone(),
            words: paragraph.words.clone(),
            html: match &paragraph.paragraph {
                Some(found) => html::paragraph(&found.events, &shown.proposal.images, address),
                None => format!("<p>{}</p>", html::escape(statement)),
            },
            claims: Vec::new(),
            notes: Vec::new(),
        })
        .collect();
    // The paragraphs of the body, which name the claims it includes: the
    // statement names none.
    let found: Vec<&narrative::Paragraph> = numbered
        .iter()
        .filter_map(|paragraph| paragraph.paragraph.as_ref())
        .collect();
    let mut unnamed = Vec::new();
    for (name, meant) in includes {
        let (kind, included) = state
            .holding(name, meant)
            .and_then(|found| Some((found.kind, found.version(meant)?)))
            .ok_or_else(|| {
                Failure::not_run(format!(
                    "the narrative {claim}@{version} includes {name}@{meant}, which the tables do not hold"
                ))
            })?;
        let included = Included {
            claim: name.to_owned(),
            version: meant.to_owned(),
            kind,
            statement: included.proposal.statement.clone(),
            status: included.status,
        };
        match found
            .iter()
            .position(|paragraph| paragraph.names(&body, name))
        {
            Some(at) => paragraphs[at + 1].claims.push(included),
            None => unnamed.push(included),
        }
    }
    // The notes of the claim, each at its paragraph of this version, or
    // with the words of its paragraph in the other version that it is on,
    // whose body is read one time.
    let mut others = Vec::new();
    let mut read: BTreeMap<&str, Vec<narrative::Numbered>> = BTreeMap::new();
    for note in state.notes_of(claim) {
        let Some(noted) = held.version(&note.version) else {
            // A note on a term of the same word in another repository.
            continue;
        };
        let lacking = || {
            Failure::not_run(format!(
                "the note {} is on paragraph {} of {claim}@{}, which that version does not hold",
                note.name, note.paragraph, note.version
            ))
        };
        let shown = Shown::of(&state, note);
        if note.version == version {
            paragraphs
                .iter_mut()
                .find(|paragraph| paragraph.number == note.paragraph)
                .ok_or_else(lacking)?
                .notes
                .push(shown);
            continue;
        }
        if !read.contains_key(note.version.as_str()) {
            let body = body_of(db, noted.proposal.body.as_deref())?;
            read.insert(
                &note.version,
                narrative::numbered(&noted.proposal.statement, &body),
            );
        }
        let paragraph_words = read[note.version.as_str()]
            .iter()
            .find(|paragraph| paragraph.number == note.paragraph)
            .map(|paragraph| paragraph.words.clone())
            .ok_or_else(lacking)?;
        others.push(Other {
            shown,
            paragraph_words,
        });
    }
    Ok(Some(Page {
        claim: claim.to_owned(),
        kind,
        version: version.to_owned(),
        paragraphs,
        unnamed,
        others,
        relationship: shown.proposal.relationship.clone(),
    }))
}

/// The body that `fingerprint` names, read from the tables; empty for a
/// version with no body.
fn body_of(db: &dyn Db, fingerprint: Option<&str>) -> Result<String, Failure> {
    match fingerprint {
        Some(fingerprint) => String::from_utf8(tables::blob(db, fingerprint)?)
            .map_err(|_| Failure::not_run(format!("the blob {fingerprint} is not text"))),
        None => Ok(String::new()),
    }
}
