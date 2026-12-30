//! The acts that close the versions of one origin, of one correlation id,
//! or a version's line of drafts, computed from the store's tables. `boom
//! acts` gives each act on the versions of an origin or of a correlation id
//! after a reader's position, as soon as it is made
//! (boom-acts-gives-each-act-on-an-origins-versions-after-a-readers-position).
//! `boom wait` gives the end of a person's round, whether it waits, and
//! the acts that ended it, an accept, a send back or a drop
//! (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop,
//! a-round-of-an-origin-ends-when-none-of-its-versions-waits,
//! boom-wait-returns-when-the-persons-round-ends@c621cf291eae). Both
//! read the versions by [`closings`] and [`waiting`], and an act by one function.

use std::collections::BTreeMap;

use crate::binds;
use crate::claim::{Binding, Origin};
use crate::db::Db;
use crate::entry::{Act, Actor, Entry, Named, Round as Ending};
use crate::judge::{Claim, Note, State};
use crate::sends::SentNote;
use crate::tables::{self, Scope};
use crate::Failure;

/// What a round is on: one version, with the newer drafts of its line, or
/// each version whose origin is one origin, or each version that carries one
/// correlation id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A version, `<name>@<version>`.
    Version(Named),
    /// An origin, `elaboration:<repository>/<name>` or
    /// `git:<repository>@<commit>:<path>`.
    Origin(Origin),
    /// The correlation id of a run of work, an elaboration's or a place's.
    Correlation(String),
}

/// How a round stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Round {
    /// It waits on the person: each version that waits, none where no
    /// version names the origin yet.
    Waits {
        /// The versions that wait, in the order proposed.
        waiting: Vec<Named>,
    },
    /// It ended: the last round that ended, and its acts.
    Ended {
        /// What ended it.
        ended: End,
        /// Its acts, in the order of the log.
        acts: Vec<RoundAct>,
    },
}

/// What ended a round: `sent_back` where one of its acts sends back, else
/// `accepted` where one accepts, else `dropped`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// One of its acts accepted, and none sent back.
    Accepted,
    /// One of its acts sent back.
    SentBack,
    /// None accepted or sent back: each dropped, rejected, withdrew or
    /// superseded.
    Dropped,
}

impl End {
    /// The end as an answer names it.
    pub fn as_str(self) -> &'static str {
        match self {
            End::Accepted => "accepted",
            End::SentBack => "sent_back",
            End::Dropped => "dropped",
        }
    }
}

/// What one act of a round did to the versions it closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActWord {
    /// A person accepted them.
    Accepted,
    /// A person sent them back with their open notes.
    SentBack,
    /// A person dropped them.
    Dropped,
    /// A person rejected them, saying neither.
    Rejected,
    /// Their author withdrew them.
    Withdrawn,
    /// A newer draft of another origin took their place.
    Superseded,
}

impl ActWord {
    /// The act as an answer names it.
    pub fn as_str(self) -> &'static str {
        match self {
            ActWord::Accepted => "accepted",
            ActWord::SentBack => "sent_back",
            ActWord::Dropped => "dropped",
            ActWord::Rejected => "rejected",
            ActWord::Withdrawn => "withdrawn",
            ActWord::Superseded => "superseded",
        }
    }
}

/// One act on the versions of a round or of an origin: the entry that
/// closed some of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundAct {
    /// What it did.
    pub act: ActWord,
    /// Its entry's number.
    pub entry: u64,
    /// The person who made it; none for an agent's.
    pub person: Option<String>,
    /// When, in Unix seconds, as its maker's clock read.
    pub at: u64,
    /// Its reason, where it gives one.
    pub reason: Option<String>,
    /// The versions of the round or the origin that it closed, in the order
    /// proposed, and no other version that it names.
    pub versions: Vec<Named>,
    /// The notes that a send back names on the claims of `versions`, an
    /// older draft's among them, in the order written, each with the
    /// correlation id of its version.
    pub notes: Vec<SentNote>,
}

/// How a version of a round closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Close {
    /// The entry numbered here decided it: an accept, a reject or a
    /// withdrawal.
    Decided(u64),
    /// A newer draft of the same round, proposed by the entry numbered
    /// here, took its place, and the round goes on.
    Replaced(u64),
    /// A newer draft of another origin, proposed by the entry numbered
    /// here, superseded it.
    Superseded(u64),
}

impl Close {
    fn at(self) -> u64 {
        match self {
            Close::Decided(at) | Close::Replaced(at) | Close::Superseded(at) => at,
        }
    }
}

/// A version of a round: the entry that proposed it, and how it closed,
/// where it did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// The version.
    pub version: Named,
    /// The entry that proposed it.
    pub opens: u64,
    /// How it closed; none while it waits.
    pub closes: Option<Close>,
}

/// The versions that one entry closed in a round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closing {
    /// The entry.
    pub entry: u64,
    /// Whether it is a newer draft of another origin that superseded them.
    pub superseded: bool,
    /// The versions, in the order of the spans.
    pub versions: Vec<Named>,
}

/// What the walk over a round's versions gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Walked {
    /// Versions wait, or none names the target: the versions that wait.
    Waits(Vec<Named>),
    /// The last round that ended: the entries that closed its versions,
    /// in the order of the log.
    Ended(Vec<Closing>),
}

/// The acts on an origin's versions after a reader's position, all from one
/// read of the tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acts {
    /// Each act after the position, and not after `head`, that closed a
    /// version of the origin, the oldest first.
    pub acts: Vec<RoundAct>,
    /// The versions of the origin that wait, in the order proposed.
    pub waits: Vec<Named>,
    /// The number of the last settled entry that the tables hold, which the
    /// reader saves as its next position; 0 where none is.
    pub head: u64,
}

/// The versions that each entry closed among `spans`, in the order of the
/// log. A newer draft of the same round or origin closes nothing.
pub fn closings(spans: &[Span]) -> Vec<Closing> {
    let mut found: BTreeMap<u64, Closing> = BTreeMap::new();
    for span in spans {
        let (entry, superseded) = match span.closes {
            Some(Close::Decided(at)) => (at, false),
            Some(Close::Superseded(at)) => (at, true),
            Some(Close::Replaced(_)) | None => continue,
        };
        found
            .entry(entry)
            .or_insert_with(|| Closing {
                entry,
                superseded,
                versions: Vec::new(),
            })
            .versions
            .push(span.version.clone());
    }
    found.into_values().collect()
}

/// The versions among `spans` that wait, in their order.
pub fn waiting(spans: &[Span]) -> Vec<Named> {
    spans
        .iter()
        .filter(|span| span.closes.is_none())
        .map(|span| span.version.clone())
        .collect()
}

/// The walk over the opens and the closes of `spans`, by their numbers,
/// with the closes and the opens of one entry together: a round starts
/// where the number of open versions goes from none to some, and ends
/// where it goes back to none. With a version open, the versions that
/// wait; else the last round that ended; else nothing waits on nothing
/// (a-round-of-an-origin-ends-when-none-of-its-versions-waits).
pub fn walk(spans: &[Span]) -> Walked {
    let waiting = waiting(spans);
    if !waiting.is_empty() {
        return Walked::Waits(waiting);
    }
    // The opens and the closes of each entry.
    let mut at: BTreeMap<u64, (usize, usize)> = BTreeMap::new();
    for span in spans {
        at.entry(span.opens).or_default().0 += 1;
        if let Some(close) = span.closes {
            at.entry(close.at()).or_default().1 += 1;
        }
    }
    let mut open = 0;
    let mut began = 0;
    for (number, (opens, closes)) in at {
        if open == 0 {
            began = number;
        }
        open = open + opens - closes;
    }
    // Every round ended, so the last one began where the walk last found
    // none open.
    let last: Vec<Closing> = closings(spans)
        .into_iter()
        .filter(|closing| closing.entry >= began)
        .collect();
    if last.is_empty() {
        Walked::Waits(Vec::new())
    } else {
        Walked::Ended(last)
    }
}

/// What ended a round whose acts did `acts`.
pub fn end_of(acts: impl IntoIterator<Item = ActWord>) -> End {
    let acts: Vec<ActWord> = acts.into_iter().collect();
    if acts.contains(&ActWord::SentBack) {
        End::SentBack
    } else if acts.contains(&ActWord::Accepted) {
        End::Accepted
    } else {
        End::Dropped
    }
}

/// The round on `target`, computed from the store's tables on `db`.
/// Boom refuses a version that the store does not hold.
pub fn round(db: &dyn Db, target: &Target) -> Result<Round, Failure> {
    let spans = spans_of(db, target)?;
    match walk(&spans) {
        Walked::Waits(waiting) => Ok(Round::Waits { waiting }),
        Walked::Ended(closings) => {
            let acts = closings
                .into_iter()
                .map(|closing| act_of(db, closing))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Round::Ended {
                ended: end_of(acts.iter().map(|act| act.act)),
                acts,
            })
        }
    }
}

/// The spans of the versions of `target`.
fn spans_of(db: &dyn Db, target: &Target) -> Result<Vec<Span>, Failure> {
    match target {
        Target::Version(named) => version_spans(db, named),
        Target::Origin(origin) => {
            let stored = serde_json::to_string(origin).expect("an origin is JSON");
            work_spans(db, VERSIONS_OF_ORIGIN, &stored, |version| {
                version.proposal.origin.contains(origin)
            })
        }
        Target::Correlation(id) => work_spans(db, VERSIONS_OF_CORRELATION, id, |version| {
            version.correlation.as_ref() == Some(id)
        }),
    }
}

/// Each act after the entry `after` that closed a version of `target`, an
/// origin or a correlation id, the oldest first, the versions of it that
/// wait, and the last settled entry that the tables on `db` hold. `settled` is the store's last settled
/// entry, read before the tables: an act after it can still move to another
/// number, so no answer gives it yet. It reads the acts that it gives and no
/// other, and no event of the log
/// (boom-acts-gives-each-act-on-an-origins-versions-after-a-readers-position).
pub fn acts(db: &dyn Db, target: &Target, after: u64, settled: u64) -> Result<Acts, Failure> {
    let head = tables::head_entry(db)?.0.min(settled);
    let spans = spans_of(db, target)?;
    let acts = closings(&spans)
        .into_iter()
        .filter(|closing| closing.entry > after && closing.entry <= head)
        .map(|closing| act_of(db, closing))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Acts {
        acts,
        waits: waiting(&spans),
        head,
    })
}

/// The span of `version`, a version of `claim`: it closes where an act
/// decided it, or where a newer draft took its place, `Replaced` where
/// `same` holds of that draft and `Superseded` otherwise.
fn span_of(
    claim: &Claim,
    version: &crate::judge::Version,
    same: impl Fn(&crate::judge::Version) -> bool,
) -> Span {
    let closes = match version.decided_in {
        Some(decided) => Some(Close::Decided(decided)),
        None => claim.newer_draft(&version.proposal.version).map(|newer| {
            if same(newer) {
                Close::Replaced(newer.proposed_in)
            } else {
                Close::Superseded(newer.proposed_in)
            }
        }),
    };
    Span {
        version: Named {
            name: claim.name.clone(),
            version: version.proposal.version.clone(),
        },
        opens: version.proposed_in,
        closes,
    }
}

/// The spans of a round on one version: it and each newer draft of its
/// line, each draft replaced by the next.
fn version_spans(db: &dyn Db, named: &Named) -> Result<Vec<Span>, Failure> {
    let state = tables::load_state_for(db, &Scope::names([named.name.as_str()]))?;
    let Some(claim) = state.holding(&named.name, &named.version) else {
        return Err(Failure::refused(if state.named(&named.name).is_empty() {
            format!("no claim has the name {}", named.name)
        } else {
            format!("the claim {} has no version {}", named.name, named.version)
        }));
    };
    let mut spans = Vec::new();
    let mut at = claim.version(&named.version);
    while let Some(version) = at {
        spans.push(span_of(claim, version, |_| true));
        at = claim.newer_draft(&version.proposal.version);
    }
    Ok(spans)
}

/// The read of the versions that name one origin, through the index
/// `edges_origin`.
pub const VERSIONS_OF_ORIGIN: &str =
    "SELECT name, term, version FROM edges WHERE edge = 'origin' AND origin = ?";

/// The read of the versions that carry one correlation id, through the index
/// `versions_correlation`.
pub const VERSIONS_OF_CORRELATION: &str =
    "SELECT name, term, version FROM versions WHERE correlation = ?";

/// The spans of one piece of work, an origin or a correlation id, in the
/// order proposed: each version that `read` finds by `named_by`, a draft
/// replaced by a newer draft of the same work, which `same` tells, and
/// superseded by one of another.
fn work_spans(
    db: &dyn Db,
    read: &str,
    named_by: &str,
    same: impl Fn(&crate::judge::Version) -> bool,
) -> Result<Vec<Span>, Failure> {
    let rows = db.rows(read, &binds![named_by])?;
    let mut named: Vec<(String, String, String)> = Vec::new();
    for row in rows {
        let found = (row.get(0)?, row.get(1)?, row.get(2)?);
        if !named.contains(&found) {
            named.push(found);
        }
    }
    let state = tables::load_state_for(
        db,
        &Scope::names(named.iter().map(|(name, _, _)| name.clone())),
    )?;
    let mut spans = Vec::new();
    for (name, term, version) in &named {
        let Some(claim) = state.claims.get(&(name.clone(), Binding::read(term))) else {
            continue;
        };
        let Some(found) = claim.version(version) else {
            continue;
        };
        spans.push((found.proposed_in, span_of(claim, found, &same)));
    }
    spans.sort_by_key(|(proposed_in, _)| *proposed_in);
    Ok(spans.into_iter().map(|(_, span)| span).collect())
}

/// The act that `closing` gives, read from its entry in the
/// table `acts`.
fn act_of(db: &dyn Db, closing: Closing) -> Result<RoundAct, Failure> {
    let unread = |why: String| {
        Failure::not_run(format!(
            "a view could not be read: the act of entry {}: {why}",
            closing.entry
        ))
    };
    let signed: String = db
        .row(
            "SELECT signed FROM acts WHERE seq = ?",
            &binds![closing.entry],
        )?
        .ok_or_else(|| unread("the table acts holds no such entry".to_owned()))?
        .get(0)?;
    let entry = Entry::parse(&signed).map_err(unread)?;
    let person = match &entry.actor {
        Actor::Person(name) => Some(name.clone()),
        Actor::Agent { .. } => None,
    };
    let given = |reason: &str| Some(reason.to_owned()).filter(|reason| !reason.trim().is_empty());
    let (act, reason, notes) = match (&entry.act, closing.superseded) {
        (_, true) => (ActWord::Superseded, None, Vec::new()),
        (Act::Accepted { .. }, false) => (ActWord::Accepted, None, Vec::new()),
        (Act::Rejected { reason, round, .. }, false) => {
            let act = match round {
                Some(Ending::SendBack { .. }) => ActWord::SentBack,
                Some(Ending::Drop) => ActWord::Dropped,
                None => ActWord::Rejected,
            };
            let names = round.as_ref().map_or(&[][..], Ending::notes);
            (act, given(reason), notes_of(db, names, &closing.versions)?)
        }
        (Act::Withdrawn { reason, .. }, false) => (ActWord::Withdrawn, given(reason), Vec::new()),
        (other, false) => return Err(unread(format!("a {} decides no version", other.name()))),
    };
    Ok(RoundAct {
        act,
        entry: closing.entry,
        person,
        at: entry.at,
        reason,
        versions: closing.versions,
        notes,
    })
}

/// The notes named `names` that are on a version of a claim of `versions`,
/// in that order, as the table `notes` holds them. One act can answer the
/// batches of several origins, and each origin reads the notes on its own
/// claims alone.
fn notes_of(db: &dyn Db, names: &[String], versions: &[Named]) -> Result<Vec<SentNote>, Failure> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let scope = Scope {
        notes: names.iter().cloned().collect(),
        ..Scope::default()
    };
    // It holds the claim of each note, with every version of that claim.
    let state: State = tables::load_state_for(db, &scope)?;
    let ours = |note: &Note| {
        state
            .holding(&note.claim, &note.version)
            .is_some_and(|claim| {
                versions.iter().any(|named| {
                    named.name == claim.name && claim.version(&named.version).is_some()
                })
            })
    };
    Ok(names
        .iter()
        .filter_map(|name| state.notes.get(name))
        .filter(|note| ours(note))
        .map(|note| SentNote::of(&state, note))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Named {
        Named {
            name: name.to_owned(),
            version: "aaaaaaaaaaaa".to_owned(),
        }
    }

    fn span(name: &str, opens: u64, closes: Option<Close>) -> Span {
        Span {
            version: named(name),
            opens,
            closes,
        }
    }

    fn closing(entry: u64, superseded: bool, names: &[&str]) -> Closing {
        Closing {
            entry,
            superseded,
            versions: names.iter().map(|name| named(name)).collect(),
        }
    }

    #[test]
    fn two_batches_of_one_origin_with_one_closed_wait() {
        let spans = [
            span("a-ruling", 3, Some(Close::Decided(5))),
            span("a-narrative", 4, None),
        ];
        assert_eq!(walk(&spans), Walked::Waits(vec![named("a-narrative")]));
    }

    #[test]
    fn the_round_ends_on_its_last_version_with_its_acts_in_the_order_of_the_log() {
        let spans = [
            span("a-narrative", 4, Some(Close::Decided(6))),
            span("a-ruling", 3, Some(Close::Decided(5))),
        ];
        assert_eq!(
            walk(&spans),
            Walked::Ended(vec![
                closing(5, false, &["a-ruling"]),
                closing(6, false, &["a-narrative"]),
            ])
        );
    }

    #[test]
    fn the_next_round() {
        let spans = [
            span("a-ruling", 3, Some(Close::Decided(5))),
            span("a-narrative", 4, Some(Close::Decided(6))),
            span("the-next", 7, Some(Close::Decided(8))),
        ];
        assert_eq!(
            walk(&spans),
            Walked::Ended(vec![closing(8, false, &["the-next"])])
        );
    }

    #[test]
    fn a_newer_draft_of_the_same_origin_keeps_the_round() {
        let spans = [
            span("a-draft", 3, Some(Close::Replaced(5))),
            span("a-ruling", 4, Some(Close::Decided(6))),
            span("its-newer-draft", 5, Some(Close::Decided(7))),
        ];
        assert_eq!(
            walk(&spans),
            Walked::Ended(vec![
                closing(6, false, &["a-ruling"]),
                closing(7, false, &["its-newer-draft"]),
            ])
        );
        // The draft and its newer draft alone: the round goes on through
        // the entry that replaces it.
        let alone = [
            span("a-draft", 3, Some(Close::Replaced(5))),
            span("its-newer-draft", 5, None),
        ];
        assert_eq!(walk(&alone), Walked::Waits(vec![named("its-newer-draft")]));
    }

    #[test]
    fn a_newer_draft_of_another_origin_closes_its_draft_as_superseded() {
        let spans = [span("a-draft", 3, Some(Close::Superseded(5)))];
        assert_eq!(
            walk(&spans),
            Walked::Ended(vec![closing(5, true, &["a-draft"])])
        );
    }

    #[test]
    fn one_entry_closes_versions_together() {
        let spans = [
            span("a-narrative", 3, Some(Close::Decided(5))),
            span("a-claim-it-includes", 4, Some(Close::Decided(5))),
        ];
        assert_eq!(
            walk(&spans),
            Walked::Ended(vec![closing(
                5,
                false,
                &["a-narrative", "a-claim-it-includes"]
            )])
        );
    }

    #[test]
    fn an_act_closes_its_versions_while_others_wait() {
        let spans = [
            span("sent-back", 3, Some(Close::Decided(6))),
            span("a-draft", 4, Some(Close::Replaced(7))),
            span("taken-over", 5, Some(Close::Superseded(8))),
            span("its-newer-draft", 7, None),
        ];
        assert_eq!(
            closings(&spans),
            [
                closing(6, false, &["sent-back"]),
                closing(8, true, &["taken-over"]),
            ]
        );
        assert_eq!(waiting(&spans), [named("its-newer-draft")]);
    }

    #[test]
    fn no_version_waits_on_nothing() {
        assert_eq!(walk(&[]), Walked::Waits(Vec::new()));
    }

    #[test]
    fn an_end_of_each_word() {
        use ActWord::*;
        assert_eq!(end_of([Accepted, SentBack, Dropped]), End::SentBack);
        assert_eq!(end_of([Dropped, Accepted]), End::Accepted);
        assert_eq!(end_of([Accepted]), End::Accepted);
        assert_eq!(
            end_of([Dropped, Withdrawn, Rejected, Superseded]),
            End::Dropped
        );
        assert_eq!(end_of([Withdrawn]), End::Dropped);
        assert_eq!(End::SentBack.as_str(), "sent_back");
        assert_eq!(End::Accepted.as_str(), "accepted");
        assert_eq!(End::Dropped.as_str(), "dropped");
    }
}
