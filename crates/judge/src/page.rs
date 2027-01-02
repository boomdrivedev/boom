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
//! The page of a context gives its two tiers and, for a version that
//! waits, each glob whose paths can get a lighter one by its accept.
//! `boom page` draws a narrative and a claim from it, and the cloud's page
//! from the WebAssembly module's, which finds a note's selected words in a
//! paragraph's words. The materializer writes the same page of each version
//! as rows, but for each paragraph's words, for a reader that runs no judge
//! (a-stores-materializers-write-what-a-view-reads); [`page`] reads none
//! of those rows.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::claim::Kind;
use crate::db::Db;
use crate::html;
use crate::judge::{Claim, Status, Version};
use crate::narrative;
use crate::notes::Shown;
use crate::relationship::Relationship;
use crate::tables::{self, Scope};
use crate::tier::{self, Lighter, PlanningTier, TestingTier, Tier as _};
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
    /// The correlation id of the version, where it has one: the run of work
    /// that made it.
    pub correlation: Option<String>,
    /// What a version of a context gives of its tiers; none for a claim of
    /// another kind.
    pub tiers: Option<Tiers>,
}

/// The tiers of a version of a context, and what a person's accept of it
/// can make lighter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tiers {
    /// Its testing tier, or none for the policy file's.
    pub testing: Option<TestingTier>,
    /// Its planning tier, or none for the policy file's.
    pub planning: Option<PlanningTier>,
    /// Each glob whose paths can get a lighter tier by the accept of a
    /// version that waits; empty for a version that does not wait.
    pub lighter: Vec<Lighter>,
}

impl Tiers {
    /// The tiers of `version` of `claim`; none where it is no context.
    pub fn of(claim: &Claim, version: &Version) -> Option<Tiers> {
        Tiers::at(claim, version, claim.standing.as_deref(), version.status)
    }

    /// The tiers of `version` of `claim` at a place of the log where the
    /// claim's accepted version is `standing` and the version's status is
    /// `status`; none where it is no context.
    pub(crate) fn at(
        claim: &Claim,
        version: &Version,
        standing: Option<&str>,
        status: Status,
    ) -> Option<Tiers> {
        (claim.kind == Kind::Context).then(|| Tiers {
            testing: version.proposal.testing_tier,
            planning: version.proposal.planning_tier,
            lighter: if status == Status::Proposed {
                let accepted = standing
                    .and_then(|standing| claim.version(standing))
                    .map(|standing| &standing.proposal);
                tier::lighter(accepted, &version.proposal)
            } else {
                Vec::new()
            },
        })
    }

    /// The globs of `lighter` in their one JSON form.
    pub(crate) fn lighter_json(&self) -> Value {
        self.lighter.iter().map(Lighter::json).collect()
    }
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
    /// `relationship`, as its entry holds it, and its `line` too, and only
    /// a context's gives `testing_tier`, `planning_tier` and `lighter`.
    pub fn json(&self) -> Value {
        let mut json = json!({
            "claim": self.claim,
            "kind": self.kind.as_str(),
            "version": self.version,
            "correlation": self.correlation,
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
        if let Some(tiers) = &self.tiers {
            json[TestingTier::FIELD] = tier::json_of(tiers.testing);
            json[PlanningTier::FIELD] = tier::json_of(tiers.planning);
            json["lighter"] = tiers.lighter_json();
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
            html: html_of(paragraph, statement, &shown.proposal.images, address),
            claims: Vec::new(),
            notes: Vec::new(),
        })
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
        let first = first_naming(&numbered, &body, name);
        match paragraphs
            .iter_mut()
            .find(|paragraph| Some(paragraph.number) == first)
        {
            Some(paragraph) => paragraph.claims.push(included),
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
        correlation: shown.correlation.clone(),
        tiers: Tiers::of(held, shown),
    }))
}

/// The HTML of `paragraph`, one of a version whose statement is
/// `statement` and which names `images`, each image at `address` and its
/// fingerprint: the statement as text in one `<p>`, or a paragraph of the
/// body by [`html::paragraph`]. The page and the rows of `page_paragraphs`
/// both take it.
pub(crate) fn html_of(
    paragraph: &narrative::Numbered,
    statement: &str,
    images: &[String],
    address: &str,
) -> String {
    match &paragraph.paragraph {
        Some(found) => html::paragraph(&found.events, images, address),
        None => format!("<p>{}</p>", html::escape(statement)),
    }
}

/// The number of the first paragraph of `body` among `paragraphs`, a
/// version's, that names the claim `name`; none where none does. The
/// statement names none. The page and the rows of `page_claims` both take
/// it.
pub(crate) fn first_naming(
    paragraphs: &[narrative::Numbered],
    body: &str,
    name: &str,
) -> Option<u64> {
    paragraphs
        .iter()
        .find(|numbered| {
            numbered
                .paragraph
                .as_ref()
                .is_some_and(|paragraph| paragraph.names(body, name))
        })
        .map(|numbered| numbered.number)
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
