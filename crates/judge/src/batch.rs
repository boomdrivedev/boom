//! The batches that wait on a person, computed from the tables: an
//! elaboration, two proposed versions or more of one correlation id, a
//! narrative with each proposed version that it includes, a revision with
//! its cause, and each other proposed version alone, a
//! ruling. Each batch is one command that a person's key signs one time
//! (`proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`;
//! `views-computed-from-the-ledger`). The judge's own check of an accept
//! judges each batch, and one command of several batches, before a view
//! gives it: a view gives only a command that the accept takes. The
//! command that accepts a batch names the machine's key, so boom writes
//! it (`booms-judge-crate-computes-the-batches-that-wait-on-a-person`).
//! The batches that each accept or reject closed are grouped the same
//! way from the versions that the act decided
//! (`booms-judge-crate-gives-the-batches-that-each-accept-or-reject-closed`).
//! Each batch that waits gives the notes that a send back of it names
//! (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch),
//! and the claims that its accept takes out of force
//! (boom-supersede-retires-an-accepted-claim).
//! boom's commands and `boom page` compute the batches here at each read.
//! For a reader that runs no judge, the materializer writes the same
//! batches as rows, judged for no person (`batch_rows`), which no command
//! of boom reads.

use std::collections::{BTreeMap, BTreeSet};

use crate::act::{Ending, Head};
use crate::claim::Kind;
use crate::db::Db;
use crate::entry::{self, Act, Actor, Entry};
use crate::judge::{self, State, Status, Version};
use crate::notes::Shown;
use crate::tables::{self, Scope};
use crate::Failure;

/// The shape of a batch, in the order that the batches of one head take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shape {
    /// The proposed versions of one correlation id, two or more, each
    /// narrative with each proposed version it includes.
    Elaboration,
    /// A proposed narrative, with each proposed version it includes.
    Narrative,
    /// A cause, with each proposed version that names it.
    Revision,
    /// One proposed version alone.
    Ruling,
}

impl Shape {
    /// The shape that a row names `name`, where there is one.
    pub(crate) fn from_name(name: &str) -> Option<Shape> {
        [
            Shape::Elaboration,
            Shape::Narrative,
            Shape::Revision,
            Shape::Ruling,
        ]
        .into_iter()
        .find(|shape| shape.as_str() == name)
    }

    /// The shape in one word.
    pub fn as_str(self) -> &'static str {
        match self {
            Shape::Elaboration => "elaboration",
            Shape::Narrative => "narrative",
            Shape::Revision => "revision",
            Shape::Ruling => "ruling",
        }
    }
}

/// A version that a batch names: its claim, its version, its kind and its
/// status now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The claim's name.
    pub name: String,
    /// The version.
    pub version: String,
    /// The claim's kind.
    pub kind: Kind,
    /// Its status now.
    pub status: Status,
    /// Its statement.
    pub statement: String,
    /// The version it amends, where it amends one.
    pub base: Option<String>,
}

impl Named {
    fn of(name: &str, version: &Version) -> Named {
        Named {
            name: name.to_owned(),
            version: version.proposal.version.clone(),
            kind: version.proposal.kind,
            status: version.status,
            statement: version.proposal.statement.clone(),
            base: version.proposal.base.clone(),
        }
    }

    /// The version as an act names it.
    pub fn entry(&self) -> entry::Named {
        entry::Named {
            name: self.name.clone(),
            version: self.version.clone(),
        }
    }

    /// `<name>@<version>`.
    pub fn target(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }
}

/// A version beside an act, with why: one that the act takes though its
/// person did not name it, or one that the act leaves waiting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside {
    /// The version.
    pub named: Named,
    /// Why, in words that follow the version.
    pub why: String,
}

impl Beside {
    /// Its one JSON form: `claim`, `version`, `kind` and `why`.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "claim": self.named.name,
            "version": self.named.version,
            "kind": self.named.kind.as_str(),
            "why": self.why,
        })
    }

    /// The version that the act leaves waiting, as a person reads it before
    /// their key signs: `<kind> <name>@<version> goes on waiting: <why>`.
    pub fn waits_words(&self) -> String {
        format!(
            "{} {} goes on waiting: {}",
            self.named.kind.as_str(),
            self.named.target(),
            self.why
        )
    }
}

/// A claim that an accept takes out of force: the version that stands
/// until then, and the version of the accept that supersedes it, with its
/// reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leaving {
    /// The claim's name.
    pub name: String,
    /// The version that leaves force.
    pub version: String,
    /// The claim's kind.
    pub kind: Kind,
    /// The statement of that version.
    pub statement: String,
    /// Why, as the version that supersedes it says; none where an older
    /// entry gave none.
    pub reason: Option<String>,
    /// The version that supersedes it, `<name>@<version>`.
    pub by: String,
}

impl Leaving {
    /// `<name>@<version>`.
    pub fn target(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }

    /// The claim in the JSON form that a batch's `leaves_force` lists.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "claim": self.name,
            "version": self.version,
            "kind": self.kind.as_str(),
            "statement": self.statement,
            "reason": self.reason,
            "by": self.by,
        })
    }
}

/// Each claim that a version of `versions` supersedes, in the order of
/// the versions and then of each version's own list, as `state` holds
/// them. A claim that an amendment moves to a new version stays in force
/// and is not among them.
pub fn leaving<'a>(
    state: &State,
    versions: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Vec<Leaving> {
    let mut all = Vec::new();
    for (name, version) in versions {
        let Some(by) = found(state, name, version) else {
            continue;
        };
        for supersession in by.proposal.supersessions() {
            let Some((target, meant)) = supersession.claim.split_once('@') else {
                continue;
            };
            let Some(leaves) = found(state, target, meant) else {
                continue;
            };
            all.push(Leaving {
                name: target.to_owned(),
                version: meant.to_owned(),
                kind: leaves.proposal.kind,
                statement: leaves.proposal.statement.clone(),
                reason: supersession.reason.clone(),
                by: format!("{name}@{version}"),
            });
        }
    }
    all
}

/// What one accept takes, as a batch or a command computes it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Takes {
    /// Each proposed version that the accept signs, in its order.
    pub versions: Vec<Named>,
    /// Each version it names that is accepted already, which the accept
    /// leaves as it is.
    pub accepted: Vec<Named>,
    /// Each rejected, superseded, deprecated or withdrawn version that refuses the
    /// accept.
    pub closed: Vec<Named>,
    /// Of `versions`, each narrative that the accept of an elaboration
    /// leaves waiting, since it includes a closed version, which its `why`
    /// names, and each version of another origin that only such narratives
    /// brought into the batch; a send back and a drop take them
    /// (the-book-and-the-drawer-take-notes-and-send-them).
    pub remains: Vec<Beside>,
}

impl Takes {
    fn add(&mut self, named: Named) {
        let seen = |list: &[Named]| list.contains(&named);
        if seen(&self.versions) || seen(&self.accepted) || seen(&self.closed) {
            return;
        }
        match named.status {
            Status::Proposed => self.versions.push(named),
            Status::Accepted => self.accepted.push(named),
            Status::Rejected | Status::Superseded | Status::Deprecated | Status::Withdrawn => {
                self.closed.push(named);
            }
        }
    }

    /// Each version that the accept signs, in its order: the proposed ones
    /// less those that it leaves waiting.
    pub fn accepts(&self) -> Vec<&Named> {
        self.versions
            .iter()
            .filter(|named| !self.remains.iter().any(|left| left.named == **named))
            .collect()
    }

    /// Whether a closed version refuses the accept: one that the accept
    /// takes, with no narrative left waiting for it.
    fn refused_by_closed(&self) -> bool {
        !self.closed.is_empty() && self.remains.is_empty()
    }

    /// Each version of `other`, after its own.
    pub fn join(&mut self, other: Takes) {
        for left in other.remains {
            if !self.remains.iter().any(|seen| seen.named == left.named) {
                self.remains.push(left);
            }
        }
        for named in other
            .versions
            .into_iter()
            .chain(other.accepted)
            .chain(other.closed)
        {
            self.add(named);
        }
    }
}

/// A closed version as a refusal names it: `<name>@<version> is <status>`.
pub fn closed_words(closed: &[Named]) -> String {
    words_of(closed.iter().map(|named| (named.target(), named.status)))
}

/// [`closed_words`] of closed versions, each `<name>@<version>` with its
/// status.
fn words_of(closed: impl IntoIterator<Item = (String, Status)>) -> String {
    closed
        .into_iter()
        .map(|(target, status)| format!("{target} is {}", status.as_str()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Why Boom refuses an accept that takes the closed versions `closed`,
/// as `boom accept` says it.
pub fn closed_refusal(closed: &[Named]) -> String {
    refusal_of_closed(closed.iter().map(|named| (named.target(), named.status)))
}

/// [`closed_refusal`] of closed versions, each `<name>@<version>` with its
/// status.
pub(crate) fn refusal_of_closed(closed: impl IntoIterator<Item = (String, Status)>) -> String {
    format!(
        "{}; its author proposes a new version that names the current one",
        words_of(closed)
    )
}

/// Why Boom refuses one accept of `versions` by the person `accepter`, in
/// the judge's own words; none where the judge takes it.
fn judged(state: &State, accepter: &str, versions: &[&Named]) -> Option<String> {
    if versions.is_empty() {
        return None;
    }
    let named: Vec<entry::Named> = versions
        .iter()
        .map(|named| entry::Named {
            name: named.name.clone(),
            version: named.version.clone(),
        })
        .collect();
    judge::check_accepted(state, accepter, &named).err()
}

/// Why Boom refuses the accept of `takes` by the person `accepter`: a
/// closed version that it takes, as `boom accept` names it, or the
/// judge's own words on the versions that its entry takes; none where
/// Boom takes it. `state` holds each claim of `takes` and each claim that
/// one of its versions supersedes.
pub fn refusal(state: &State, accepter: &str, takes: &Takes) -> Option<String> {
    if takes.refused_by_closed() {
        return Some(closed_refusal(&takes.closed));
    }
    judged(state, accepter, &takes.accepts())
}

/// Why Boom refuses the accept of `takes` by the person `accepter`, read
/// from the views on `conn`: [`refusal`], with each claim the judge
/// reads.
pub fn refusal_on(conn: &dyn Db, accepter: &str, takes: &Takes) -> Result<Option<String>, Failure> {
    let names: BTreeSet<String> = takes
        .versions
        .iter()
        .chain(&takes.accepted)
        .chain(&takes.closed)
        .map(|named| named.name.clone())
        .collect();
    let first = tables::load_state_for(conn, &Scope::names(names.iter().cloned()))?;
    let state = tables::load_state_for(
        conn,
        &Scope::names(names.into_iter().chain(superseded(&first))),
    )?;
    Ok(refusal(&state, accepter, takes))
}

/// The name of each claim that a proposed version of `state` supersedes,
/// which the judge reads to judge its accept.
fn superseded(state: &State) -> Vec<String> {
    state
        .claims
        .values()
        .flat_map(|claim| &claim.versions)
        .filter(|version| version.status == Status::Proposed)
        .flat_map(|version| version.proposal.supersessions())
        .filter_map(|supersession| supersession.claim.split_once('@'))
        .map(|(name, _)| name.to_owned())
        .collect()
}

/// The version `name@version` of `state`, where it holds it.
fn found<'a>(state: &'a State, name: &str, version: &str) -> Option<&'a Version> {
    state
        .holding(name, version)
        .and_then(|claim| claim.version(version))
}

/// What the accept of the narrative `name@version` takes: the narrative,
/// then each version it includes, in its order
/// (`the-accept-of-a-narrative-accepts-the-claims-it-includes`).
pub fn of_narrative(state: &State, name: &str, version: &Version) -> Takes {
    let mut takes = Takes::default();
    takes.add(Named::of(name, version));
    for stored in &version.proposal.includes {
        let Some((included, meant)) = stored.split_once('@') else {
            continue;
        };
        if let Some(found) = found(state, included, meant) {
            takes.add(Named::of(included, found));
        }
    }
    takes
}

/// What the accept of the correlation id `id` takes: each proposed version
/// of `state` that carries it, in the order proposed, and after a narrative
/// each version that it includes, since the judge accepts the two together.
/// A narrative that includes a closed version is left waiting and named, with
/// each version that only such narratives bring, since the person's accept of
/// the narrative is what would take it, and the others go; where no version of
/// the id would go, the closed versions refuse the accept
/// (the-book-and-the-drawer-take-notes-and-send-them).
pub fn of_correlation(state: &State, id: &str) -> Takes {
    let mut carrying: Vec<(&str, &Version)> = state
        .claims
        .values()
        .flat_map(|claim| {
            claim
                .versions
                .iter()
                .map(move |version| (claim.name.as_str(), version))
        })
        .filter(|(_, version)| version.status == Status::Proposed)
        .filter(|(_, version)| version.correlation.as_deref() == Some(id))
        .collect();
    carrying.sort_by_key(|(_, version)| version.proposed_in);
    let mut takes = Takes::default();
    let mut going: Vec<Named> = Vec::new();
    for (name, version) in carrying {
        let mut each = of_version(state, name, version);
        if each.closed.is_empty() {
            going.extend(each.versions.iter().cloned());
        } else {
            let narrative = Named::of(name, version);
            let why = format!("{} includes it, and goes on waiting", narrative.target());
            let brought = each.versions.iter().filter(|named| **named != narrative);
            let brought: Vec<Beside> = brought
                .map(|named| Beside {
                    named: named.clone(),
                    why: why.clone(),
                })
                .collect();
            each.remains.push(Beside {
                named: narrative,
                why: closed_words(&each.closed),
            });
            each.remains.extend(brought);
        }
        takes.join(each);
    }
    if going.is_empty() {
        takes.remains.clear();
    }
    takes.remains.retain(|left| !going.contains(&left.named));
    takes
}

/// Of `remains`, what the batches of one accept leave waiting, each version
/// that goes on waiting after an accept that takes `taken`, one time: a
/// version that one batch leaves can be taken by another.
pub fn still_waiting<'a>(
    remains: impl IntoIterator<Item = &'a Beside>,
    taken: &[entry::Named],
) -> Vec<Beside> {
    let mut waiting: Vec<Beside> = Vec::new();
    for left in remains {
        if !taken.contains(&left.named.entry())
            && !waiting.iter().any(|seen| seen.named == left.named)
        {
            waiting.push(left.clone());
        }
    }
    waiting
}

/// What the accept of `name@version` takes: a narrative's, or the version
/// alone.
fn of_version(state: &State, name: &str, version: &Version) -> Takes {
    if version.proposal.kind == Kind::Narrative {
        return of_narrative(state, name, version);
    }
    let mut takes = Takes::default();
    takes.add(Named::of(name, version));
    takes
}

/// What the accept of the cause `name@version` takes: the cause, then
/// each version of `state` whose edge `cause` names it, proposed or
/// accepted, in the order proposed. A superseded or rejected version that
/// names it is left out: only the newest draft of a claim is taken.
pub fn of_cause(state: &State, name: &str, version: &Version) -> Takes {
    let target = format!("{name}@{}", version.proposal.version);
    let mut takes = Takes::default();
    takes.add(Named::of(name, version));
    let mut naming: Vec<(&str, &Version)> = state
        .claims
        .values()
        .flat_map(|claim| {
            claim
                .versions
                .iter()
                .map(move |version| (claim.name.as_str(), version))
        })
        .filter(|(_, version)| version.proposal.cause.as_deref() == Some(target.as_str()))
        .filter(|(_, version)| matches!(version.status, Status::Proposed | Status::Accepted))
        .collect();
    naming.sort_by_key(|(_, version)| version.proposed_in);
    for (claim, version) in naming {
        takes.add(Named::of(claim, version));
    }
    takes
}

/// A batch that waits on a person.
#[derive(Debug, Clone)]
pub struct Batch {
    /// Its shape.
    pub shape: Shape,
    /// What it is named for: the narrative, the cause or the one claim; of
    /// an elaboration, its oldest narrative, else its oldest version. An
    /// elaboration's head can change while it waits, so its correlation id
    /// names it.
    pub head: Named,
    /// The correlation id of its head's version, where it has one.
    pub correlation: Option<String>,
    /// The statement of its head: its title.
    pub title: String,
    /// Who proposed its head.
    pub proposer: Actor,
    /// The repositories its head binds; none for the whole system.
    pub repositories: Vec<String>,
    /// What its accept takes.
    pub takes: Takes,
    /// The entry that proposed the oldest version it takes: its order.
    pub since: u64,
    /// Why Boom refuses its accept, where it does: a closed version that
    /// it takes, or the judge's own words on its entry.
    pub refusal: Option<String>,
    /// The notes on its claims that no version answers once each version
    /// that it takes counts as rejected, in the order written: the notes
    /// that a send back of it names
    /// (a-send-back-names-each-note-that-its-reject-leaves-open), less those
    /// on a narrative of another batch that the send back takes too
    /// ([`Waiting::sent_back_with`]).
    pub notes: Vec<Shown>,
    /// Each claim that its accept takes out of force, in the order of the
    /// versions that it takes, less those that it leaves waiting, and then
    /// of each version's list.
    pub leaves_force: Vec<Leaving>,
}

impl Batch {
    /// Whether Boom refuses its accept.
    pub fn refused(&self) -> bool {
        self.refusal.is_some()
    }

    /// The correlation id that names it, where it is an elaboration's.
    pub fn elaboration(&self) -> Option<&str> {
        self.correlation
            .as_deref()
            .filter(|_| self.shape == Shape::Elaboration)
    }

    /// Its name in a refusal: its head's `<claim>@<version>`, or the
    /// correlation id of an elaboration.
    pub fn name(&self) -> String {
        self.elaboration()
            .map_or_else(|| self.head.target(), str::to_owned)
    }

    /// The versions that its accept leaves waiting, where Boom takes the
    /// accept ([`Takes::remains`]).
    pub fn remains(&self) -> &[Beside] {
        if self.refused() {
            &[]
        } else {
            &self.takes.remains
        }
    }

    /// The proposed versions that it takes, as an act names them.
    pub fn proposed(&self) -> Vec<entry::Named> {
        self.takes.versions.iter().map(Named::entry).collect()
    }

    /// The batch in the one JSON form that `boom accept --waiting --json`
    /// gives, less its `command`, which names a machine's key: the command
    /// adds it, and an example ledger gives the batch without it. Where the
    /// accept leaves a version waiting, `remains` gives each, with why.
    pub fn json(&self) -> serde_json::Value {
        let named = |list: &[Named]| {
            list.iter()
                .map(|named| {
                    serde_json::json!({
                        "claim": named.name,
                        "version": named.version,
                        "kind": named.kind.as_str(),
                        "status": named.status.as_str(),
                    })
                })
                .collect::<Vec<_>>()
        };
        let mut json = serde_json::json!({
            "shape": self.shape.as_str(),
            "claim": self.head.name,
            "version": self.head.version,
            "kind": self.head.kind.as_str(),
            "correlation": self.correlation,
            "title": self.title,
            "counts": self.counts(),
            "proposer": self.proposer,
            "repositories": self.repositories,
            "refused": self.refusal,
            "versions": named(&self.takes.versions),
            "accepted": named(&self.takes.accepted),
            "closed": named(&self.takes.closed),
            "notes": self.notes.iter().map(Shown::json).collect::<Vec<_>>(),
            "leaves_force": self.leaves_force.iter().map(Leaving::json).collect::<Vec<_>>(),
        });
        if !self.remains().is_empty() {
            json["remains"] = self.remains().iter().map(Beside::json).collect();
        }
        json
    }

    /// Its counts in words: what it takes, and what of it is accepted
    /// already.
    pub fn counts(&self) -> String {
        let mut kinds: Vec<(Kind, usize)> = Vec::new();
        for named in &self.takes.versions {
            match kinds.iter_mut().find(|(kind, _)| *kind == named.kind) {
                Some((_, count)) => *count += 1,
                None => kinds.push((named.kind, 1)),
            }
        }
        Counts {
            shape: self.shape,
            kind: self.head.kind,
            kinds,
            head_waits: self.head.status == Status::Proposed,
            proposed: self.takes.versions.len(),
            accepted: self
                .takes
                .accepted
                .iter()
                .filter(|named| *named != &self.head)
                .count(),
        }
        .words()
    }
}

/// The kinds in the order in which an elaboration's counts say them.
const IN_COUNTS: [Kind; 8] = [
    Kind::Narrative,
    Kind::Invariant,
    Kind::Decision,
    Kind::Assumption,
    Kind::Term,
    Kind::Context,
    Kind::Relationship,
    Kind::Outline,
];

/// The numbers that a batch's counts say.
pub(crate) struct Counts {
    /// The batch's shape.
    pub shape: Shape,
    /// Its head's kind.
    pub kind: Kind,
    /// Of an elaboration, how many proposed versions it takes of each kind.
    pub kinds: Vec<(Kind, usize)>,
    /// Whether its head is proposed.
    pub head_waits: bool,
    /// The proposed versions that it takes, its head among them.
    pub proposed: usize,
    /// The versions that it takes that are accepted already, its head
    /// aside.
    pub accepted: usize,
}

impl Counts {
    /// The counts in words.
    pub(crate) fn words(&self) -> String {
        let mut words = match self.shape {
            Shape::Elaboration => IN_COUNTS
                .iter()
                .filter_map(|kind| self.kinds.iter().find(|(found, _)| found == kind))
                .map(|(kind, n)| count(*n, kind.as_str(), &format!("{}s", kind.as_str())))
                .collect::<Vec<_>>()
                .join(" · "),
            Shape::Narrative => {
                let included = self.proposed.saturating_sub(1);
                format!(
                    "1 narrative · {}",
                    count(
                        included,
                        "claim it includes is proposed",
                        "claims it includes are proposed"
                    )
                )
            }
            Shape::Revision => {
                let mut words = count(
                    self.proposed - usize::from(self.head_waits),
                    "new version names its cause",
                    "new versions name their cause",
                );
                if self.head_waits {
                    words.push_str(" · and the cause, proposed");
                }
                words
            }
            Shape::Ruling => format!("1 {}", self.kind.as_str()),
        };
        if self.accepted > 0 {
            words.push_str(&format!(" · {} already accepted", self.accepted));
        }
        words
    }
}

/// `n` and the noun of one or of many.
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// What waits on a person: each batch, the oldest first, with the part of
/// the views that the judge reads to judge one accept of several of them.
#[derive(Debug, Clone)]
pub struct Waiting {
    /// Each batch, the oldest first.
    pub batches: Vec<Batch>,
    /// The part of the views the batches read.
    state: State,
    /// The person whose accept the judge judges; none where boom knows
    /// none.
    accepter: String,
}

/// Of the batches that one command names, those its accept takes and
/// those it leaves out.
#[derive(Debug, Clone, Default)]
pub struct Together<'a> {
    /// Each batch the accept takes, in the order given.
    pub taken: Vec<&'a Batch>,
    /// Each batch it leaves out, with why Boom refuses it: alone, or with
    /// the batches taken before it.
    pub left_out: Vec<(&'a Batch, String)>,
}

impl Together<'_> {
    /// Each version that the accept of the batches taken signs, each one
    /// time, in their order.
    pub fn versions(&self) -> Vec<&Named> {
        let mut versions: Vec<&Named> = Vec::new();
        for named in self.taken.iter().flat_map(|batch| batch.takes.accepts()) {
            if !versions.contains(&named) {
                versions.push(named);
            }
        }
        versions
    }
}

impl Waiting {
    /// Of `picked`, in their order, the batches that one accept takes
    /// together: each that Boom does not refuse alone, judged with those
    /// taken before it, as the judge judges the one entry that the accept
    /// signs. A batch whose versions the judge refuses with those before
    /// it is left out with the judge's words, such as a second version of
    /// a claim that a batch before it takes.
    pub fn together<'a>(&self, picked: impl IntoIterator<Item = &'a Batch>) -> Together<'a> {
        let mut together = Together::default();
        for batch in picked {
            if let Some(why) = &batch.refusal {
                together.left_out.push((batch, why.clone()));
                continue;
            }
            match self.refused_with(&together, batch) {
                Some(why) => together.left_out.push((batch, why)),
                None => together.taken.push(batch),
            }
        }
        together
    }

    /// Why Boom refuses the accept of `batch` in one entry with the batches
    /// that `together` takes; none where it takes it.
    fn refused_with(&self, together: &Together<'_>, batch: &Batch) -> Option<String> {
        let mut versions = together.versions();
        for named in batch.takes.accepts() {
            if !versions.contains(&named) {
                versions.push(named);
            }
        }
        judged(&self.state, &self.accepter, &versions)
    }

    /// The batch of `picked` for which Boom refuses one accept of all of
    /// them, with why; none where it takes them. The accept is judged
    /// whole, so a batch that Boom refuses alone passes beside the batch
    /// that it needs, as a relationship does beside its two contexts, and
    /// the batch named is one that no order of the others makes pass.
    pub fn refused_of<'a>(&self, picked: &[&'a Batch]) -> Option<(&'a Batch, String)> {
        if let Some(batch) = picked.iter().find(|batch| batch.takes.refused_by_closed()) {
            return Some((batch, closed_refusal(&batch.takes.closed)));
        }
        let every = Together {
            taken: picked.to_vec(),
            left_out: Vec::new(),
        };
        judged(&self.state, &self.accepter, &every.versions())?;
        let mut together = Together::default();
        let mut left = picked.to_vec();
        loop {
            let before = left.len();
            let mut refused = None;
            left.retain(|batch| match self.refused_with(&together, batch) {
                Some(why) => {
                    refused.get_or_insert((*batch, why));
                    true
                }
                None => {
                    together.taken.push(batch);
                    false
                }
            });
            if left.len() == before {
                return refused;
            }
        }
    }
}

/// What an act answers of the versions that wait together, where it names
/// them one at a time
/// (the-book-and-the-drawer-take-notes-and-send-them).
impl Waiting {
    /// The proposed version `name@version` answered alone, whatever batch it
    /// waits in: an accept of a narrative takes each proposed version that it
    /// includes. None where it does not wait.
    pub fn alone(&self, name: &str, version: &str, ending: Ending) -> Option<Batch> {
        let state = &self.state;
        let head = self.proposed(name, version)?;
        let mut takes = Takes::default();
        match ending {
            Ending::Accept => takes = of_version(state, name, head),
            Ending::SendBack | Ending::Drop => takes.add(Named::of(name, head)),
        }
        let shape = if head.proposal.kind == Kind::Narrative && takes.versions.len() > 1 {
            Shape::Narrative
        } else {
            Shape::Ruling
        };
        let group = Group {
            shape,
            name,
            head,
            since: head.proposed_in,
        };
        Some(headed(state, &self.accepter, &group, takes))
    }

    /// The one version that carries the correlation id `id` and waits,
    /// answered as [`Waiting::alone`] answers it: what is left of an
    /// elaboration whose other versions were answered. None where no version
    /// of the id waits, or where two or more wait as a batch.
    pub fn left_of(&self, id: &str, ending: Ending) -> Option<Batch> {
        let mut carrying = self.carrying(id).into_iter();
        match (carrying.next(), carrying.next()) {
            (Some((name, version)), None) => self.alone(name, &version.proposal.version, ending),
            _ => None,
        }
    }

    /// Each waiting version that carries the correlation id `id`.
    fn carrying(&self, id: &str) -> Vec<(&str, &Version)> {
        self.state
            .claims
            .values()
            .flat_map(|claim| {
                claim
                    .versions
                    .iter()
                    .map(move |version| (claim.name.as_str(), version))
            })
            .filter(|(_, version)| version.status == Status::Proposed)
            .filter(|(_, version)| version.correlation.as_deref() == Some(id))
            .collect()
    }

    /// The versions that `head` names itself, each `<name>@<version>`: the
    /// version alone, or the head of its batch, and each waiting version of
    /// an elaboration's correlation id.
    fn named_by(&self, head: &Head) -> Vec<String> {
        let of_id = |id: &str| -> Vec<String> {
            self.carrying(id)
                .into_iter()
                .map(|(name, version)| format!("{name}@{}", version.proposal.version))
                .collect()
        };
        match head {
            Head::Alone { claim, version } => vec![format!("{claim}@{version}")],
            Head::Correlation(id) => of_id(id),
            Head::Version { claim, version, .. } => {
                let mut named = self
                    .batches
                    .iter()
                    .find(|batch| head.names(batch))
                    .and_then(Batch::elaboration)
                    .map(of_id)
                    .unwrap_or_default();
                named.push(format!("{claim}@{version}"));
                named
            }
        }
    }

    /// Of `takes`, the versions of an act that ends as `ending`, each that
    /// none of `heads` names itself, with why the act takes it.
    pub fn goes_with(&self, heads: &[Head], ending: Ending, takes: &[Named]) -> Vec<Beside> {
        let named: BTreeSet<String> = heads.iter().flat_map(|head| self.named_by(head)).collect();
        let includes = |narrative: &Named, held: &str| {
            self.proposed(&narrative.name, &narrative.version)
                .is_some_and(|found| found.proposal.includes.iter().any(|one| one == held))
        };
        takes
            .iter()
            .filter(|taken| !named.contains(&taken.target()))
            .map(|taken| {
                let target = taken.target();
                let sent_back = takes
                    .iter()
                    .filter(|_| ending == Ending::SendBack)
                    .find(|other| includes(taken, &other.target()));
                let narrative = takes.iter().find(|other| includes(other, &target));
                let cause = self
                    .proposed(&taken.name, &taken.version)
                    .and_then(|found| found.proposal.cause.clone());
                let why = match (sent_back, narrative, cause) {
                    (Some(rule), _, _) => {
                        format!("it includes {}, which is sent back", rule.target())
                    }
                    (_, Some(narrative), _) => format!("{} includes it", narrative.target()),
                    (_, _, Some(cause)) => format!("its cause is {cause}"),
                    _ => "it waits in the same batch".to_owned(),
                };
                Beside {
                    named: taken.clone(),
                    why,
                }
            })
            .collect()
    }

    /// What a send back of `batch` takes that the batch does not hold, each
    /// waiting narrative that includes one of its versions, and each note that
    /// it names, theirs among them, in the order written: what a page shows
    /// before the key signs (the-book-and-the-drawer-take-notes-and-send-them).
    pub fn sent_back_with(&self, batch: &Batch) -> (Vec<Beside>, Vec<Shown>) {
        let mut versions = batch.proposed();
        let narratives = self.left_by_reject(&versions);
        versions.extend(narratives.iter().map(|one| one.named.entry()));
        let notes = self.state.left_open(&versions);
        let notes = notes
            .into_iter()
            .map(|note| Shown::of(&self.state, note))
            .collect();
        (narratives, notes)
    }

    /// Each waiting narrative that includes one of `versions` and that is not
    /// one of them, in the order proposed, with why: a send back of `versions`
    /// takes it too, and any other reject leaves it waiting for an answer of
    /// its own.
    pub fn left_by_reject(&self, versions: &[entry::Named]) -> Vec<Beside> {
        self.telling(versions)
            .into_iter()
            .filter(|(name, narrative)| !versions.contains(&named(name, narrative)))
            .map(|(name, narrative)| {
                let held = versions
                    .iter()
                    .map(target_of)
                    .filter(|target| narrative.proposal.includes.contains(target))
                    .collect::<Vec<_>>();
                Beside {
                    named: Named::of(name, narrative),
                    why: format!("it includes {}", held.join(" and ")),
                }
            })
            .collect()
    }

    /// Of `versions`, those of an accept, each one that waits in an
    /// elaboration's batch of which the accept takes only a part. A version
    /// that another batch holds, which the accept takes whole, is none of
    /// them.
    pub fn in_part(&self, versions: &[entry::Named]) -> Vec<entry::Named> {
        versions
            .iter()
            .filter(|named| {
                let mut holding = self
                    .batches
                    .iter()
                    .map(|batch| {
                        let accepts = batch.takes.accepts().into_iter().map(Named::entry);
                        (batch.shape, accepts.collect::<Vec<_>>())
                    })
                    .filter(|(_, proposed)| proposed.contains(named))
                    .peekable();
                let mut elaborated = false;
                holding.peek().is_some()
                    && holding.all(|(shape, proposed)| {
                        elaborated |= shape == Shape::Elaboration;
                        !proposed.iter().all(|held| versions.contains(held))
                    })
                    && elaborated
            })
            .cloned()
            .collect()
    }

    /// Each waiting narrative that includes one of `versions` and that is
    /// not one of them, in the order proposed: a send back of `versions`
    /// takes them too.
    pub fn narratives_of(&self, versions: &[entry::Named]) -> Vec<entry::Named> {
        self.telling(versions)
            .into_iter()
            .map(|(name, version)| named(name, version))
            .filter(|narrative| !versions.contains(narrative))
            .collect()
    }

    /// The waiting narratives that include one of `versions`, in the order
    /// proposed.
    fn telling(&self, versions: &[entry::Named]) -> Vec<(&str, &Version)> {
        let mut telling: Vec<(&str, &Version)> = self
            .state
            .claims
            .values()
            .flat_map(|claim| {
                claim
                    .versions
                    .iter()
                    .map(move |version| (claim.name.as_str(), version))
            })
            .filter(|(_, version)| {
                version.status == Status::Proposed && version.proposal.kind == Kind::Narrative
            })
            .filter(|(_, version)| {
                versions
                    .iter()
                    .any(|named| version.proposal.includes.contains(&target_of(named)))
            })
            .collect();
        telling.sort_by_key(|(_, version)| version.proposed_in);
        telling
    }

    /// Why an accept that takes `taken` leaves out what one of `resting`,
    /// versions of it, rests on: each version, a source or a cause, that
    /// still waits and that `taken` lacks, with those that it rests on in
    /// turn, so that the accept with all of them passes this check. Where
    /// Boom refuses one of them too, such as the person's own proposal or a
    /// version on an old base, it says why, and what the accept waits for in
    /// its place. None where it lacks none, or where Boom refuses `taken`
    /// with them and without them, for which the judge has its own words.
    pub fn rests_on(&self, resting: &[entry::Named], taken: &[entry::Named]) -> Option<String> {
        let mut together = taken.to_vec();
        let mut resting = resting.to_vec();
        let (mut rests, mut lacking) = (Vec::new(), Vec::new());
        let mut at = 0;
        while let Some(rester) = resting.get(at).cloned() {
            at += 1;
            let Some(version) = self.proposed(&rester.name, &rester.version) else {
                continue;
            };
            let edges = version
                .proposal
                .source
                .iter()
                .chain(&version.proposal.cause);
            for (name, meant) in edges.filter_map(|edge| edge.split_once('@')) {
                let Some(other) = self.proposed(name, meant) else {
                    continue;
                };
                let needed = named(name, other);
                if together.contains(&needed) {
                    continue;
                }
                rests.push(format!(
                    "{} rests on {}",
                    target_of(&rester),
                    target_of(&needed)
                ));
                lacking.push(needed);
                for with in of_version(&self.state, name, other).versions {
                    let with = entry::Named {
                        name: with.name,
                        version: with.version,
                    };
                    if !together.contains(&with) {
                        together.push(with.clone());
                        resting.push(with);
                    }
                }
            }
        }
        if lacking.is_empty() {
            return None;
        }
        let targets = |list: &[&entry::Named]| {
            list.iter()
                .map(|named| target_of(named))
                .collect::<Vec<_>>()
                .join(" and ")
        };
        let said = format!(
            "{}, which still {}",
            rests.join(", "),
            if lacking.len() == 1 { "waits" } else { "wait" }
        );
        // Why Boom refuses each version to take with it, on its own.
        let alone: Vec<(&entry::Named, Option<String>)> = lacking
            .iter()
            .map(|named| {
                let why = self
                    .proposed(&named.name, &named.version)
                    .map(|found| of_version(&self.state, &named.name, found))
                    .and_then(|takes| refusal(&self.state, &self.accepter, &takes));
                (named, why)
            })
            .collect();
        let closed = alone.iter().any(|(named, _)| {
            self.proposed(&named.name, &named.version)
                .is_some_and(|found| {
                    of_version(&self.state, &named.name, found).refused_by_closed()
                })
        });
        let whole = self.refused_together(&together);
        if whole.is_none() && !closed {
            let lacking: Vec<&entry::Named> = lacking.iter().collect();
            return Some(format!("{said}: accept {} with it", targets(&lacking)));
        }
        if self.refused_together(taken).is_some() {
            return None;
        }
        let mut refused: Vec<&entry::Named> = Vec::new();
        let mut whys: Vec<String> = Vec::new();
        for (named, why) in &alone {
            if let Some(why) = why {
                refused.push(named);
                whys.push(why.clone());
            }
        }
        if refused.is_empty() {
            refused = lacking.iter().collect();
            whys.extend(whole);
        }
        let others: Vec<&entry::Named> = lacking
            .iter()
            .filter(|named| !refused.contains(named))
            .collect();
        let with = if others.is_empty() {
            String::new()
        } else {
            format!(", with {} in it", targets(&others))
        };
        Some(format!(
            "{said}, and Boom refuses to accept {} with it: {}; this accept goes through once {} {} accepted, sent back or dropped{with}",
            targets(&refused),
            whys.join(", "),
            targets(&refused),
            if refused.len() == 1 { "is" } else { "are" },
        ))
    }

    /// Why Boom refuses one accept of those of `versions` that wait; none
    /// where it takes them, or where none waits.
    fn refused_together(&self, versions: &[entry::Named]) -> Option<String> {
        let waiting: Vec<entry::Named> = versions
            .iter()
            .filter(|named| self.proposed(&named.name, &named.version).is_some())
            .cloned()
            .collect();
        if waiting.is_empty() {
            return None;
        }
        judge::check_accepted(&self.state, &self.accepter, &waiting).err()
    }

    /// The version `name@version`, where it waits.
    fn proposed(&self, name: &str, version: &str) -> Option<&Version> {
        found(&self.state, name, version).filter(|found| found.status == Status::Proposed)
    }
}

/// A source or a cause of a version that an accept takes, at a version that
/// was sent back, dropped, withdrawn or replaced by a newer draft. The
/// accept goes through, and its person reads this before their key signs
/// (the-book-and-the-drawer-take-notes-and-send-them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestsOnClosed {
    /// The version that the accept takes.
    pub named: entry::Named,
    /// The version that it rests on.
    pub on: entry::Named,
    /// That version's status.
    pub status: Status,
    /// The version of the same claim that counts now: its newest that waits,
    /// else its accepted one, with its status.
    pub now: Option<(String, Status)>,
}

impl RestsOnClosed {
    /// Its one JSON form.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "claim": self.named.name,
            "version": self.named.version,
            "on": {
                "claim": self.on.name,
                "version": self.on.version,
                "status": self.status.as_str(),
            },
            "now": self.now.as_ref().map(|(version, status)| serde_json::json!({
                "version": version,
                "status": status.as_str(),
            })),
            "words": self.words(),
        })
    }

    /// It in words, as a person reads it before their key signs.
    pub fn words(&self) -> String {
        let mut words = format!(
            "{} rests on {}, which is {}",
            target_of(&self.named),
            target_of(&self.on),
            self.status.as_str()
        );
        match &self.now {
            Some((version, Status::Proposed)) => {
                words.push_str(&format!("; {}@{version} waits", self.on.name));
            }
            Some((version, status)) => words.push_str(&format!(
                "; {}@{version} is {}",
                self.on.name,
                status.as_str()
            )),
            None => {}
        }
        words
    }
}

/// Each source and cause of `taken`, the versions of an accept, that is at
/// a rejected or withdrawn version, or at a draft that a newer one replaced,
/// read from the views on `conn`. A version that was accepted and that a
/// later one took the place of is none of them.
pub fn rests_on_closed(
    conn: &dyn Db,
    taken: &[entry::Named],
) -> Result<Vec<RestsOnClosed>, Failure> {
    let state = tables::load_state_for(
        conn,
        &Scope::names(taken.iter().map(|named| named.name.clone())),
    )?;
    let mut edges: Vec<(&entry::Named, entry::Named)> = Vec::new();
    for named in taken {
        let Some(version) = found(&state, &named.name, &named.version) else {
            continue;
        };
        for edge in version
            .proposal
            .source
            .iter()
            .chain(&version.proposal.cause)
        {
            let Some((name, meant)) = edge.split_once('@') else {
                continue;
            };
            let edge = (
                named,
                entry::Named {
                    name: name.to_owned(),
                    version: meant.to_owned(),
                },
            );
            if !edges.contains(&edge) {
                edges.push(edge);
            }
        }
    }
    if edges.is_empty() {
        return Ok(Vec::new());
    }
    let held = tables::load_state_for(
        conn,
        &Scope::names(edges.iter().map(|(_, on)| on.name.clone())),
    )?;
    Ok(edges
        .into_iter()
        .filter_map(|(named, on)| {
            let claim = held.holding(&on.name, &on.version)?;
            let version = claim.version(&on.version)?;
            let closed = match version.status {
                Status::Rejected | Status::Withdrawn => true,
                Status::Superseded => version.decided_in.is_none(),
                Status::Proposed | Status::Accepted | Status::Deprecated => false,
            };
            if !closed {
                return None;
            }
            let now = claim
                .versions
                .iter()
                .rev()
                .find(|version| version.status == Status::Proposed)
                .map(|version| (version.proposal.version.clone(), Status::Proposed))
                .or_else(|| Some((claim.standing.clone()?, Status::Accepted)));
            Some(RestsOnClosed {
                named: named.clone(),
                on,
                status: version.status,
                now,
            })
        })
        .collect())
}

/// `version` of the claim `name`, as an act names it.
fn named(name: &str, version: &Version) -> entry::Named {
    entry::Named {
        name: name.to_owned(),
        version: version.proposal.version.clone(),
    }
}

/// `<name>@<version>`.
fn target_of(named: &entry::Named) -> String {
    format!("{}@{}", named.name, named.version)
}

/// Each batch that waits on a person, computed from the views on `conn`,
/// the oldest first, each judged as the accept of `accepter` would be,
/// where boom knows the person. Only the proposed versions, and the
/// claims they include, name as their cause or supersede, are read.
pub fn waiting(conn: &dyn Db, accepter: Option<&str>) -> Result<Waiting, Failure> {
    let state = waiting_state(conn)?;
    let accepter = accepter.unwrap_or_default().to_owned();
    Ok(Waiting {
        batches: batches(&state, &accepter),
        state,
        accepter,
    })
}

/// The part of the views the batches read: each claim with a proposed
/// version, each claim that one of them includes, names as its cause or
/// supersedes, and each claim with an accepted version that names the
/// cause of one of them, which its revision's batch names as accepted.
fn waiting_state(conn: &dyn Db) -> Result<State, Failure> {
    let names = tables::proposed_names(conn)?;
    let first = tables::load_state_for(conn, &Scope::names(names.iter().cloned()))?;
    let mut more: BTreeSet<String> = names;
    for claim in first.claims.values() {
        for version in claim
            .versions
            .iter()
            .filter(|version| version.status == Status::Proposed)
        {
            more.extend(
                version
                    .proposal
                    .includes
                    .iter()
                    .chain(&version.proposal.cause)
                    .filter_map(|edge| edge.split_once('@'))
                    .map(|(name, _)| name.to_owned()),
            );
        }
    }
    more.extend(superseded(&first));
    let causes: BTreeSet<&str> = first
        .claims
        .values()
        .flat_map(|claim| &claim.versions)
        .filter(|version| version.status == Status::Proposed)
        .filter_map(|version| version.proposal.cause.as_deref())
        .collect();
    for cause in causes {
        more.extend(tables::accepted_by_cause(conn, cause)?);
    }
    tables::load_state_for(conn, &Scope::names(more))
}

/// The batches of `state`, the oldest first, each judged as the accept of
/// the person `accepter` would be.
pub fn batches(state: &State, accepter: &str) -> Vec<Batch> {
    let proposed: Vec<(&str, &Version)> = state
        .claims
        .values()
        .flat_map(|claim| {
            claim
                .versions
                .iter()
                .map(move |version| (claim.name.as_str(), version))
        })
        .filter(|(_, version)| version.status == Status::Proposed)
        .collect();
    grouped(state, &proposed)
        .into_iter()
        .map(|group| {
            let (name, version) = (group.name, group.head);
            let takes = match (group.shape, version.correlation.as_deref()) {
                (Shape::Elaboration, Some(id)) => of_correlation(state, id),
                (Shape::Revision, _) => of_cause(state, name, version),
                // A narrative alone with a correlation id is a ruling, and
                // its accept is a narrative's.
                _ => of_version(state, name, version),
            };
            headed(state, accepter, &group, takes)
        })
        .collect()
}

/// The batch of `group`, whose accept takes `takes`, judged as the accept
/// of the person `accepter` would be.
fn headed(state: &State, accepter: &str, group: &Group<'_>, takes: Takes) -> Batch {
    let version = group.head;
    let mut batch = Batch {
        shape: group.shape,
        head: Named::of(group.name, version),
        correlation: version.correlation.clone(),
        title: version.proposal.statement.clone(),
        proposer: version.proposer.clone(),
        repositories: version.repositories.clone(),
        refusal: refusal(state, accepter, &takes),
        leaves_force: Vec::new(),
        takes,
        since: group.since,
        notes: Vec::new(),
    };
    batch.leaves_force = leaving(
        state,
        batch
            .takes
            .versions
            .iter()
            .filter(|named| !batch.remains().iter().any(|left| left.named == **named))
            .map(|named| (named.name.as_str(), named.version.as_str())),
    );
    batch.notes = state
        .left_open(&batch.proposed())
        .into_iter()
        .map(|note| Shown::of(state, note))
        .collect();
    batch
}

/// A batch that a person's counted accept or reject closed: the shape in
/// which it waited, its head, and the act that closed it, its number, its
/// person, its time and the reason of a reject
/// (`booms-judge-crate-gives-the-batches-that-each-accept-or-reject-closed`).
/// It keeps its words after each later entry, and the judge judges
/// nothing of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closed {
    /// The shape in which it waited.
    pub shape: Shape,
    /// What it is named for: the narrative, the cause or the one claim.
    pub head: Named,
    /// The correlation id of its head's version, where it has one.
    pub correlation: Option<String>,
    /// The statement of its head: its title.
    pub title: String,
    /// The act that closed it: `accepted` or `rejected`.
    pub act: String,
    /// The number of the act's entry.
    pub number: u64,
    /// The person whose key signed the act.
    pub person: Option<String>,
    /// When the act was made, in Unix seconds, as its signed part holds it.
    pub at: u64,
    /// Why a reject rejected it; none for an accept.
    pub reason: Option<String>,
}

impl Closed {
    /// The batch in the one JSON form of a closed batch, the form of an
    /// example's `closed`.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "shape": self.shape.as_str(),
            "claim": self.head.name,
            "version": self.head.version,
            "kind": self.head.kind.as_str(),
            "correlation": self.correlation,
            "title": self.title,
            "act": self.act,
            "number": self.number,
            "person": self.person,
            "at": self.at,
            "reason": self.reason,
        })
    }
}

/// Each batch that a person's counted accept or reject closed, computed
/// from the views on `conn`, by the act's number, the oldest first, and
/// the batches of one act in the order of the batches that wait. The
/// versions that one act decided are grouped as the versions that wait
/// are, so a batch closes in the shape in which it waited. An author's
/// withdrawal, a newer draft and an entry that counts for nothing close
/// none. Only the claims that the acts decided, and the claims that
/// their versions include or name as their cause, are read.
pub fn closed(conn: &dyn Db) -> Result<Vec<Closed>, Failure> {
    let acts = tables::deciding_acts(conn)?;
    let names = tables::decided_names(conn)?;
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let numbers: BTreeSet<u64> = acts.iter().map(|act| act.seq).collect();
    let decided = |version: &Version| version.decided_in.filter(|number| numbers.contains(number));
    let first = tables::load_state_for(conn, &Scope::names(names.iter().cloned()))?;
    let mut more = names.clone();
    for version in first
        .claims
        .values()
        .flat_map(|claim| &claim.versions)
        .filter(|version| decided(version).is_some())
    {
        more.extend(
            version
                .proposal
                .includes
                .iter()
                .chain(&version.proposal.cause)
                .filter_map(|edge| edge.split_once('@'))
                .map(|(name, _)| name.to_owned()),
        );
    }
    let state = if more == names {
        first
    } else {
        tables::load_state_for(conn, &Scope::names(more))?
    };
    let mut by_act: BTreeMap<u64, Vec<(&str, &Version)>> = BTreeMap::new();
    for claim in state.claims.values() {
        for version in &claim.versions {
            if let Some(number) = decided(version) {
                by_act
                    .entry(number)
                    .or_default()
                    .push((claim.name.as_str(), version));
            }
        }
    }
    let mut all = Vec::new();
    for act in &acts {
        let Some(set) = by_act.get(&act.seq) else {
            continue;
        };
        let entry = Entry::parse(&act.signed).map_err(|why| {
            Failure::not_run(format!(
                "a view could not be read: the act of entry {}: {why}",
                act.seq
            ))
        })?;
        all.extend(closed_of_act(
            &state,
            set,
            &entry,
            act.seq,
            act.signer.as_deref(),
        ));
    }
    Ok(all)
}

/// The batches that `entry`, a person's counted accept or reject numbered
/// `number`, which the key of `signer` signed, closed: the versions of
/// `state` that it decided, `set`, grouped as the versions that wait are.
/// `state` holds each cause that one of them names, whole or short.
pub(crate) fn closed_of_act(
    state: &State,
    set: &[(&str, &Version)],
    entry: &Entry,
    number: u64,
    signer: Option<&str>,
) -> Vec<Closed> {
    let reason = match &entry.act {
        Act::Rejected { reason, .. } => Some(reason).filter(|reason| !reason.is_empty()),
        _ => None,
    };
    grouped(state, set)
        .into_iter()
        .map(|group| Closed {
            shape: group.shape,
            head: Named::of(group.name, group.head),
            correlation: group.head.correlation.clone(),
            title: group.head.proposal.statement.clone(),
            act: entry.act.name().to_owned(),
            number,
            person: signer.map(str::to_owned),
            at: entry.at,
            reason: reason.cloned(),
        })
        .collect()
}

/// A batch of a set of versions, before the judge judges it or an act
/// closes it: its shape, its head, and the entry that proposed the oldest
/// of its head and of the versions of the set that it holds, its order.
struct Group<'a> {
    shape: Shape,
    name: &'a str,
    head: &'a Version,
    since: u64,
}

/// The batches of `set`, versions of `state`, the oldest first: each
/// correlation id that two versions of the set or more carry, with each
/// version of the set that a narrative among them includes, whose versions
/// head no other batch and make no revision; each other narrative of the
/// set with the versions of the set that it includes,
/// each cause that `state` holds and that a version of the set names
/// with the versions of the set that name it, and each other version of
/// the set alone, a ruling. The batches that wait and the batches that an
/// act closed are both grouped here, so that a batch closes in the shape
/// in which it waited
/// (`proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`).
/// A narrative with a correlation id that includes no other version of the
/// set is a ruling.
fn grouped<'a>(state: &'a State, set: &[(&'a str, &'a Version)]) -> Vec<Group<'a>> {
    let target = |name: &str, version: &Version| format!("{name}@{}", version.proposal.version);
    let group = |shape: Shape, name: &'a str, head: &'a Version, held: &[&(&str, &Version)]| {
        let since = held
            .iter()
            .map(|(_, version)| version.proposed_in)
            .chain(std::iter::once(head.proposed_in))
            .min()
            .unwrap_or(head.proposed_in);
        Group {
            shape,
            name,
            head,
            since,
        }
    };
    let mut all = Vec::new();
    let mut held: BTreeSet<String> = BTreeSet::new();
    let mut carrying: BTreeMap<&str, Vec<&(&'a str, &'a Version)>> = BTreeMap::new();
    for member in set {
        if let Some(id) = member.1.correlation.as_deref() {
            carrying.entry(id).or_default().push(member);
        }
    }
    for mut members in carrying.into_values().filter(|members| members.len() > 1) {
        members.sort_by_key(|(_, version)| version.proposed_in);
        let (name, head) = members
            .iter()
            .find(|(_, version)| version.proposal.kind == Kind::Narrative)
            .map_or(*members[0], |found| **found);
        let taken: Vec<&(&str, &Version)> = set
            .iter()
            .filter(|(member, found)| {
                let named = target(member, found);
                found.correlation == head.correlation
                    || members
                        .iter()
                        .any(|(_, version)| version.proposal.includes.contains(&named))
            })
            .collect();
        held.extend(taken.iter().map(|(member, found)| target(member, found)));
        all.push(group(Shape::Elaboration, name, head, &taken));
    }
    // What an elaboration's batch holds heads no other batch and makes no
    // revision, and a narrative or a cause outside it takes it as before,
    // since its accept does.
    let of_elaborations = held.clone();
    for (name, version) in set {
        if version.proposal.kind == Kind::Narrative
            && !of_elaborations.contains(&target(name, version))
        {
            let included: Vec<&(&str, &Version)> = set
                .iter()
                .filter(|(member, found)| {
                    version.proposal.includes.contains(&target(member, found))
                })
                .collect();
            if version.correlation.is_some() && included.is_empty() {
                continue;
            }
            held.insert(target(name, version));
            held.extend(included.iter().map(|(member, found)| target(member, found)));
            all.push(group(Shape::Narrative, name, version, &included));
        }
    }
    let causes: BTreeSet<&str> = set
        .iter()
        .filter(|(name, version)| !of_elaborations.contains(&target(name, version)))
        .filter_map(|(_, version)| version.proposal.cause.as_deref())
        .collect();
    for cause in causes {
        if of_elaborations.contains(cause) {
            continue;
        }
        let Some((name, meant)) = cause.split_once('@') else {
            continue;
        };
        let Some((name, version)) = state
            .holding(name, meant)
            .and_then(|claim| Some((claim.name.as_str(), claim.version(meant)?)))
        else {
            continue;
        };
        let naming: Vec<&(&str, &Version)> = set
            .iter()
            .filter(|(_, found)| found.proposal.cause.as_deref() == Some(cause))
            .collect();
        held.insert(cause.to_owned());
        held.extend(naming.iter().map(|(member, found)| target(member, found)));
        all.push(group(Shape::Revision, name, version, &naming));
    }
    for (name, version) in set {
        if !held.contains(&target(name, version)) {
            all.push(group(Shape::Ruling, name, version, &[]));
        }
    }
    all.sort_by_key(|group| (group.since, target(group.name, group.head)));
    all
}
