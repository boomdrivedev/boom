//! A narrative's page, from the store's tables alone
//! (booms-judge-crate-gives-a-narratives-page): each paragraph of a
//! version's body with its number, its kind, its fingerprint and its
//! HTML, and after each paragraph the claims that the version includes
//! and that it is the first to name, each at the version that the
//! narrative includes. `boom page` draws a narrative from it, and the
//! cloud's page from the WebAssembly module's.

use serde_json::{json, Value};

use crate::claim::Kind;
use crate::db::Db;
use crate::html;
use crate::judge::Status;
use crate::narrative;
use crate::tables::{self, Scope};
use crate::Failure;

/// A narrative's version as its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The narrative's name.
    pub claim: String,
    /// The version of the page.
    pub version: String,
    /// Each paragraph of its body, in order.
    pub paragraphs: Vec<Paragraph>,
    /// Each included claim that no paragraph names, in the order of the
    /// version's includes.
    pub unnamed: Vec<Included>,
}

/// One paragraph of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paragraph {
    /// Its number, from 1.
    pub number: u64,
    /// Its kind, by Boom's rule of paragraphs.
    pub kind: &'static str,
    /// The first 12 hexadecimal characters of the SHA-256 of its bytes.
    pub fingerprint: String,
    /// Its HTML, by [`html::paragraph`].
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
            "version": self.version,
            "paragraphs": self
                .paragraphs
                .iter()
                .map(|paragraph| json!({
                    "number": paragraph.number,
                    "kind": paragraph.kind,
                    "fingerprint": paragraph.fingerprint,
                    "html": paragraph.html,
                    "claims": paragraph.claims.iter().map(Included::json).collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>(),
            "unnamed": self.unnamed.iter().map(Included::json).collect::<Vec<_>>(),
        })
    }
}

/// The page of the version `version` of the narrative `claim`, read
/// through `db`, each image that the version names at `address` and its
/// fingerprint; none where `claim` is no narrative or has no version
/// `version`. Not run where the tables lack its body, or a version that
/// it includes.
pub fn narrative(
    db: &dyn Db,
    claim: &str,
    version: &str,
    address: &str,
) -> Result<Option<Page>, Failure> {
    let first = tables::load_state_for(db, &Scope::names([claim]))?;
    let Some(includes) = first
        .named(claim)
        .into_iter()
        .find(|found| found.kind == Kind::Narrative)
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
    let shown = state
        .holding(claim, version)
        .and_then(|found| found.version(version))
        .ok_or_else(|| Failure::not_run(format!("the tables no longer hold {claim}@{version}")))?;
    let body = match shown.proposal.body.as_deref() {
        Some(fingerprint) => String::from_utf8(tables::blob(db, fingerprint)?)
            .map_err(|_| Failure::not_run(format!("the blob {fingerprint} is not text")))?,
        None => String::new(),
    };
    let found = narrative::paragraphs(&body);
    let mut paragraphs: Vec<Paragraph> = found
        .iter()
        .map(|paragraph| Paragraph {
            number: paragraph.number,
            kind: paragraph.kind,
            fingerprint: paragraph.fingerprint.clone(),
            html: html::paragraph(&paragraph.events, &shown.proposal.images, address),
            claims: Vec::new(),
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
        match found
            .iter()
            .position(|paragraph| paragraph.names(&body, name))
        {
            Some(at) => paragraphs[at].claims.push(included),
            None => unnamed.push(included),
        }
    }
    Ok(Some(Page {
        claim: claim.to_owned(),
        version: version.to_owned(),
        paragraphs,
        unnamed,
    }))
}
