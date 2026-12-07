//! The batches that wait on a person, computed from the views and kept
//! nowhere: a narrative with each proposed version that it includes, a
//! revision with its cause, and each other proposed version alone, a
//! ruling. Each batch is one command that a person's key signs one time
//! (narrative-page, "The batches that wait on a person";
//! `views-computed-from-the-ledger`). The judge's own check of an accept
//! judges each batch, and one command of several batches, before a view
//! gives it: a view gives only a command that the accept takes.

use crate::db::Db;
use std::collections::BTreeSet;

use crate::claim::Kind;
use crate::entry::{self, Actor};
use crate::judge::{self, State, Status, Version};
use crate::settings::Signing;
use crate::store::{self, Scope};
use crate::Failure;

/// The shape of a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A proposed narrative, with each proposed version it includes.
    Narrative,
    /// A cause, with each proposed version that names it.
    Revision,
    /// One proposed version alone.
    Ruling,
}

impl Shape {
    /// The shape in one word.
    pub fn as_str(self) -> &'static str {
        match self {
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

    /// `<name>@<version>`.
    pub fn target(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }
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

    /// Each version of `other`, after its own.
    pub fn join(&mut self, other: Takes) {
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
    closed
        .iter()
        .map(|named| format!("{} is {}", named.target(), named.status.as_str()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Why Boom refuses an accept that takes the closed versions `closed`,
/// as `boom accept` says it.
pub fn closed_refusal(closed: &[Named]) -> String {
    format!(
        "{}; its author proposes a new version that names the current one",
        closed_words(closed)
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
    if !takes.closed.is_empty() {
        return Some(closed_refusal(&takes.closed));
    }
    judged(state, accepter, &takes.versions.iter().collect::<Vec<_>>())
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
    let first = store::load_state_for(conn, &Scope::names(names.iter().cloned()))?;
    let state = store::load_state_for(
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
        .filter_map(|version| version.proposal.supersedes.as_ref())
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
    /// What it is named for: the narrative, the cause or the one claim.
    pub head: Named,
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
}

impl Batch {
    /// Whether Boom refuses its accept.
    pub fn refused(&self) -> bool {
        self.refusal.is_some()
    }

    /// The batch in the one JSON form that `boom accept --waiting --json`
    /// gives, less its `command`, which names a machine's key: the command
    /// adds it, and an example ledger gives the batch without it
    /// (ledger-examples, "An example's batches are the batches that wait
    /// after its events").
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
        serde_json::json!({
            "shape": self.shape.as_str(),
            "claim": self.head.name,
            "version": self.head.version,
            "kind": self.head.kind.as_str(),
            "title": self.title,
            "counts": self.counts(),
            "proposer": self.proposer,
            "repositories": self.repositories,
            "refused": self.refusal,
            "versions": named(&self.takes.versions),
            "accepted": named(&self.takes.accepted),
            "closed": named(&self.takes.closed),
        })
    }

    /// The command that accepts it, where Boom does not refuse it, naming
    /// the key as `signing` says.
    pub fn command(&self, signing: &Signing) -> Option<String> {
        accept_command([self], signing)
    }

    /// Its counts in words: what it takes, and what of it is accepted
    /// already.
    pub fn counts(&self) -> String {
        let proposed = self.takes.versions.len();
        let mut words = match self.shape {
            Shape::Narrative => {
                let included = proposed.saturating_sub(1);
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
                let cause = usize::from(self.head.status == Status::Proposed);
                let mut words = count(
                    proposed - cause,
                    "new version names its cause",
                    "new versions name their cause",
                );
                if cause == 1 {
                    words.push_str(" · and the cause, proposed");
                }
                words
            }
            Shape::Ruling => format!("1 {}", self.head.kind.as_str()),
        };
        let accepted = self
            .takes
            .accepted
            .iter()
            .filter(|named| *named != &self.head)
            .count();
        if accepted > 0 {
            words.push_str(&format!(" · {accepted} already accepted"));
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
        for named in self.taken.iter().flat_map(|batch| &batch.takes.versions) {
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
    /// a claim that a batch before it takes (persons-acts, "One accept
    /// takes several batches").
    pub fn together<'a>(&self, picked: impl IntoIterator<Item = &'a Batch>) -> Together<'a> {
        let mut together = Together::default();
        for batch in picked {
            if let Some(why) = &batch.refusal {
                together.left_out.push((batch, why.clone()));
                continue;
            }
            let mut versions = together.versions();
            for named in &batch.takes.versions {
                if !versions.contains(&named) {
                    versions.push(named);
                }
            }
            match judged(&self.state, &self.accepter, &versions) {
                Some(why) => together.left_out.push((batch, why)),
                None => together.taken.push(batch),
            }
        }
        together
    }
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
/// version, and each claim that one of them includes, names as its cause
/// or supersedes.
fn waiting_state(conn: &dyn Db) -> Result<State, Failure> {
    let names = store::proposed_names(conn)?;
    let first = store::load_state_for(conn, &Scope::names(names.iter().cloned()))?;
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
    store::load_state_for(conn, &Scope::names(more))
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
    let batch = |shape: Shape, name: &str, version: &Version, takes: Takes| {
        let since = takes
            .versions
            .iter()
            .chain(std::iter::once(&Named::of(name, version)))
            .filter_map(|named| found(state, &named.name, &named.version))
            .map(|version| version.proposed_in)
            .min()
            .unwrap_or(version.proposed_in);
        Batch {
            shape,
            head: Named::of(name, version),
            title: version.proposal.statement.clone(),
            proposer: version.proposer.clone(),
            repositories: version.repositories.clone(),
            refusal: refusal(state, accepter, &takes),
            takes,
            since,
        }
    };
    let mut all = Vec::new();
    for (name, version) in &proposed {
        if version.proposal.kind == Kind::Narrative {
            all.push(batch(
                Shape::Narrative,
                name,
                version,
                of_narrative(state, name, version),
            ));
        }
    }
    let causes: BTreeSet<&str> = proposed
        .iter()
        .filter_map(|(_, version)| version.proposal.cause.as_deref())
        .collect();
    for cause in causes {
        let Some((name, meant)) = cause.split_once('@') else {
            continue;
        };
        if let Some(version) = found(state, name, meant) {
            all.push(batch(
                Shape::Revision,
                name,
                version,
                of_cause(state, name, version),
            ));
        }
    }
    let taken: BTreeSet<(String, String)> = all
        .iter()
        .flat_map(|batch| batch.takes.versions.iter().chain(&batch.takes.closed))
        .map(|named| (named.name.clone(), named.version.clone()))
        .collect();
    for (name, version) in &proposed {
        let key = ((*name).to_owned(), version.proposal.version.clone());
        if !taken.contains(&key) {
            let mut takes = Takes::default();
            takes.add(Named::of(name, version));
            all.push(batch(Shape::Ruling, name, version, takes));
        }
    }
    all.sort_by_key(|batch| (batch.since, batch.head.target()));
    all
}

/// The one command that accepts each of `batches` that Boom does not
/// refuse, in one entry that the key signs one time: the head of each
/// narrative and ruling, then `--cause` with the head of each revision,
/// each in the order given, and the key as `signing` says; none where
/// Boom refuses each of them (persons-acts, "One accept takes several
/// batches").
pub fn accept_command<'a>(
    batches: impl IntoIterator<Item = &'a Batch>,
    signing: &Signing,
) -> Option<String> {
    let mut targets = Vec::new();
    let mut causes = Vec::new();
    for batch in batches.into_iter().filter(|batch| !batch.refused()) {
        let (list, argument) = match batch.shape {
            Shape::Revision => (&mut causes, format!("--cause {}", batch.head.target())),
            Shape::Narrative | Shape::Ruling => (&mut targets, batch.head.target()),
        };
        if !list.contains(&argument) {
            list.push(argument);
        }
    }
    if targets.is_empty() && causes.is_empty() {
        return None;
    }
    let mut command = String::from("boom accept");
    for argument in targets.iter().chain(&causes) {
        command.push(' ');
        command.push_str(argument);
    }
    command.push_str(signing.key_words());
    Some(command)
}
