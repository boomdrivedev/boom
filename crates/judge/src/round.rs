//! The end of a person's round on a version, or on each version of one
//! origin, computed from the store's tables: whether it waits, and the
//! acts that ended it, an accept, a send back or a drop
//! (a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop,
//! a-round-of-an-origin-ends-when-none-of-its-versions-waits). `boom
//! wait` gives it to the tool that runs the work
//! (boom-wait-returns-when-the-persons-round-ends).

use std::collections::{BTreeMap, BTreeSet};

use crate::binds;
use crate::claim::{Binding, Origin};
use crate::db::Db;
use crate::entry::{Act, Actor, Entry, Named, Round as Ending};
use crate::judge::{Claim, Note, State};
use crate::tables::{self, Scope};
use crate::Failure;

/// What a round is on: one version, with the newer drafts of its line, or
/// each version whose origin is one origin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A version, `<name>@<version>`.
    Version(Named),
    /// An origin, `elaboration:<repository>/<name>` or
    /// `git:<repository>@<commit>:<path>`.
    Origin(Origin),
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

/// One act of a round: the entry that closed some of its versions.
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
    /// The versions of the round that it closed, in the order proposed.
    pub versions: Vec<Named>,
    /// The notes that a send back names, in the order written.
    pub notes: Vec<Note>,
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

/// The walk over the opens and the closes of `spans`, by their numbers,
/// with the closes and the opens of one entry together: a round starts
/// where the set of open versions goes from empty to not empty, and ends
/// where it goes back to empty. With a version open, the versions that
/// wait; else the last round that ended; else nothing waits on nothing
/// (a-round-of-an-origin-ends-when-none-of-its-versions-waits).
pub fn walk(spans: &[Span]) -> Walked {
    let mut at: BTreeMap<u64, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    for (index, span) in spans.iter().enumerate() {
        at.entry(span.opens).or_default().1.push(index);
        if let Some(close) = span.closes {
            at.entry(close.at()).or_default().0.push(index);
        }
    }
    let mut open: BTreeSet<usize> = BTreeSet::new();
    let mut round: BTreeMap<u64, Closing> = BTreeMap::new();
    let mut last: Option<Vec<Closing>> = None;
    for (number, (closes, opens)) in at {
        let was_open = !open.is_empty();
        for index in closes {
            open.remove(&index);
            let superseded = match spans[index].closes {
                Some(Close::Replaced(_)) | None => continue,
                Some(Close::Superseded(_)) => true,
                Some(Close::Decided(_)) => false,
            };
            round
                .entry(number)
                .or_insert_with(|| Closing {
                    entry: number,
                    superseded,
                    versions: Vec::new(),
                })
                .versions
                .push(spans[index].version.clone());
        }
        open.extend(opens);
        if !was_open && !open.is_empty() {
            round.clear();
        }
        if was_open && open.is_empty() {
            last = Some(std::mem::take(&mut round).into_values().collect());
        }
    }
    if !open.is_empty() {
        return Walked::Waits(
            open.into_iter()
                .map(|index| spans[index].version.clone())
                .collect(),
        );
    }
    last.map_or_else(|| Walked::Waits(Vec::new()), Walked::Ended)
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
    let spans = match target {
        Target::Version(named) => version_spans(db, named)?,
        Target::Origin(origin) => origin_spans(db, origin)?,
    };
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

/// The spans of a round on an origin: each version whose `edges` rows
/// name it, a draft replaced by a newer draft of the same origin and
/// superseded by one of another.
fn origin_spans(db: &dyn Db, origin: &Origin) -> Result<Vec<Span>, Failure> {
    let stored = serde_json::to_string(origin).expect("an origin is JSON");
    let rows = db.rows(
        "SELECT name, term, version FROM edges WHERE edge = 'origin' AND origin = ?",
        &binds![stored],
    )?;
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
        spans.push((
            found.proposed_in,
            span_of(claim, found, |newer| newer.proposal.origin.contains(origin)),
        ));
    }
    spans.sort_by_key(|(proposed_in, _)| *proposed_in);
    Ok(spans.into_iter().map(|(_, span)| span).collect())
}

/// The act of a round that `closing` gives, read from its entry in the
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
            (act, given(reason), notes_of(db, names)?)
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

/// The notes named `names`, in that order, as the table `notes` holds
/// them.
fn notes_of(db: &dyn Db, names: &[String]) -> Result<Vec<Note>, Failure> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let scope = Scope {
        notes: names.iter().cloned().collect(),
        ..Scope::default()
    };
    let state: State = tables::load_state_for(db, &scope)?;
    Ok(names
        .iter()
        .filter_map(|name| state.notes.get(name).cloned())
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
