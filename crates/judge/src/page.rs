//! The page of a version of any claim, from the store's tables alone
//! (booms-judge-crate-gives-the-page-of-a-version-of-any-claim): its
//! statement as paragraph 0, then each paragraph of its body, each with
//! its number, its kind, its fingerprint, its words and its HTML, and,
//! for a narrative, after each paragraph of the body the claims that the
//! version includes and that it is the first to name, each at the
//! version that the narrative includes. `boom page` draws a narrative and
//! a claim from it, and the cloud's page from the WebAssembly module's,
//! which finds a note's selected words in a paragraph's words.

use serde_json::{json, Value};

use crate::claim::Kind;
use crate::db::Db;
use crate::html;
use crate::judge::Status;
use crate::narrative;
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
    /// and each example's `pages` holds.
    pub fn json(&self) -> Value {
        json!({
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
                }))
                .collect::<Vec<_>>(),
            "unnamed": self.unnamed.iter().map(Included::json).collect::<Vec<_>>(),
        })
    }
}

/// The page of the version `version` of the claim `claim`, of any kind,
/// read through `db`, each image that the version names at `address` and
/// its fingerprint; none where no claim `claim` has the version
/// `version`. Not run where the tables lack its body, or a version that
/// it includes.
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
    let (kind, shown) = state
        .holding(claim, version)
        .and_then(|found| Some((found.kind, found.version(version)?)))
        .ok_or_else(|| Failure::not_run(format!("the tables no longer hold {claim}@{version}")))?;
    let body = match shown.proposal.body.as_deref() {
        Some(fingerprint) => String::from_utf8(tables::blob(db, fingerprint)?)
            .map_err(|_| Failure::not_run(format!("the blob {fingerprint} is not text")))?,
        None => String::new(),
    };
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
    Ok(Some(Page {
        claim: claim.to_owned(),
        kind,
        version: version.to_owned(),
        paragraphs,
        unnamed,
    }))
}
