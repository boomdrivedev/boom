//! The batches as rows, for a reader that runs no judge: the statements
//! that one counted entry gives for the tables of the batches, so that a
//! page reads the batches that wait on a person and the batches that each
//! act closed with SQL alone (a-stores-materializers-write-what-a-view-reads).
//! The rows are what `batch::waiting`, judged for no person, and
//! `batch::closed` compute from the tables, which boom's commands do.

//!
//! A record writes only the batches that hold a claim that it changed,
//! and of each only what it changed. The tables are read as they were
//! before the record, and `state` holds each claim that it changed as it
//! is after, so every read of a batch leaves those claims out.

use std::collections::{BTreeMap, BTreeSet};

use crate::batch::{self, Counts, Shape};
use crate::binds;
use crate::claim::Kind;
use crate::db::{Bind, Db, Row, SqlValue, Writes};
use crate::entry::{Act, Entry, Named};
use crate::judge::{self, State, Status, Version};
use crate::notes::Shown;
use crate::tables::{self, marks, texts, Before};
use crate::Failure;

/// A counted entry as its rows are written: its number, and the person
/// whose key signed it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Counted<'a> {
    pub entry: &'a Entry,
    pub number: u64,
    pub signer: Option<&'a str>,
}

/// Writes a row for each batch that a person's accept or reject closed.
/// `state`, after the act, holds whole each claim that it names; only the
/// causes that it lacks are read.
pub(crate) fn write_closed(
    db: &dyn Db,
    writes: &mut Writes,
    state: &mut State,
    act: Counted<'_>,
) -> Result<(), Failure> {
    if !matches!(act.entry.act, Act::Accepted { .. } | Act::Rejected { .. }) {
        return Ok(());
    }
    let causes: tables::Cited = decided(state, act.number)
        .into_iter()
        .filter_map(|(_, version)| tables::cited(version.proposal.cause.as_deref()?))
        .collect();
    tables::load_cited(db, state, &causes)?;
    let set = decided(state, act.number);
    let closed = batch::closed_of_act(state, &set, act.entry, act.number, act.signer);
    for (position, closed) in closed.into_iter().enumerate() {
        writes.exec(
            "INSERT INTO closed_batches (number, position, shape, claim, version, kind, title, \
             act, person, at, reason) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            binds![
                closed.number,
                position,
                closed.shape.as_str(),
                closed.head.name,
                closed.head.version,
                closed.head.kind.as_str(),
                closed.title,
                closed.act,
                closed.person,
                closed.at,
                closed.reason
            ],
        );
    }
    Ok(())
}

/// Each version of `state` that the entry `number` decided, with its
/// claim's name.
fn decided(state: &State, number: u64) -> Vec<(&str, &Version)> {
    state
        .claims
        .values()
        .flat_map(|claim| {
            claim
                .versions
                .iter()
                .map(move |version| (claim.name.as_str(), version))
        })
        .filter(|(_, version)| version.decided_in == Some(number))
        .collect()
}

/// A batch as its rows name it: its head, `<claim>@<version>`, and its
/// shape.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    batch: String,
    shape: Shape,
}

impl Key {
    fn new(shape: Shape, claim: &str, version: &str) -> Key {
        Key {
            batch: format!("{claim}@{version}"),
            shape,
        }
    }

    /// The key that the columns `at` and `at + 1` of `row` give.
    fn read(row: &Row, at: usize) -> Result<Key, Failure> {
        let shape: String = row.get(at + 1)?;
        Ok(Key {
            batch: row.get(at)?,
            shape: Shape::from_name(&shape).ok_or_else(|| {
                Failure::not_run(format!("a view could not be read: no shape {shape}"))
            })?,
        })
    }

    /// The claim and the version of its head.
    fn head(&self) -> (&str, &str) {
        self.batch.split_once('@').unwrap_or((&self.batch, ""))
    }
}

/// A version that a batch takes, as its row holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Member {
    claim: String,
    version: String,
    position: u64,
    kind: Kind,
    status: Status,
    proposed_in: u64,
    /// Why no person's accept of the version alone would count.
    refused: Option<String>,
    /// The claim that the version supersedes, while it waits.
    supersedes: Option<String>,
}

/// The columns of a row of `waiting_batch_versions` that [`Member::read`]
/// reads.
const MEMBER: &str =
    "claim, version, position, kind, status, proposed_in, refused, supersedes, batch, shape";

impl Member {
    fn read(row: &Row) -> Result<Member, Failure> {
        let status: String = row.get(4)?;
        Ok(Member {
            claim: row.get(0)?,
            version: row.get(1)?,
            position: row.get(2)?,
            kind: tables::kind_of(row.get(3)?)?,
            status: tables::status_of(&status)?,
            proposed_in: row.get(5)?,
            refused: row.get(6)?,
            supersedes: row.get(7)?,
        })
    }

    fn waits(&self) -> bool {
        self.status == Status::Proposed
    }

    /// Whether an accept with other versions of its batch may take it where
    /// one of it alone does not, or the reverse: a waiting relationship,
    /// with its contexts and the others of its pair, and a waiting term that
    /// is refused alone, such as a move with its context.
    fn joined(&self) -> bool {
        self.waits()
            && (self.kind == Kind::Relationship
                || self.kind == Kind::Term && self.refused.is_some())
    }

    fn is(&self, claim: &str, version: &str) -> bool {
        self.claim == claim && self.version == version
    }
}

/// What the record makes of a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// It held a claim that the record changed, and still waits.
    GoesOn,
    /// It waits from this record on.
    Starts,
    /// It waits no longer.
    Ends,
}

/// A batch that the record touches.
#[derive(Debug)]
struct Touched {
    fate: Fate,
    /// The rows of the changed claims before the record.
    was: Vec<Member>,
    /// The same after it; every version of a batch that starts.
    now: Vec<Member>,
}

impl Touched {
    fn starts() -> Touched {
        Touched {
            fate: Fate::Starts,
            was: Vec::new(),
            now: Vec::new(),
        }
    }

    fn holds(&self, claim: &str, version: &str) -> bool {
        self.now.iter().any(|member| member.is(claim, version))
    }

    /// Adds `member`, where the batch does not take it already.
    fn take(&mut self, member: Member) {
        if !self.holds(&member.claim, &member.version) {
            self.now.push(member);
        }
    }
}

/// What a batch's row says of its head.
#[derive(Debug, Clone)]
struct Head {
    kind: Kind,
    title: String,
    /// Its proposer and its repositories, each as the JSON that
    /// `versions` holds.
    proposer: String,
    repositories: String,
}

/// The numbers of a batch's versions from which its own row comes.
#[derive(Debug, Default)]
struct Sums {
    /// Its head's kind, its status and the entry that proposed it.
    head: Option<(Kind, Status, u64)>,
    /// Its proposed versions, and how many claims they are of.
    proposed: usize,
    claims: usize,
    accepted: usize,
    closed: usize,
    /// The proposed versions that no person's accept takes alone, and
    /// those that supersede a claim.
    refused: usize,
    superseding: usize,
    /// The proposed versions that the accept takes otherwise with the rest
    /// of the batch than alone ([`Member::joined`]).
    relating: usize,
    /// The entry that proposed the oldest proposed version.
    since: Option<u64>,
}

impl Sums {
    /// Adds `members`, of claims that the sums hold no version of.
    fn add(&mut self, members: &[Member]) {
        for member in members {
            if member.position == 0 {
                self.head = Some((member.kind, member.status, member.proposed_in));
            }
            match member.status {
                Status::Proposed => {
                    self.proposed += 1;
                    self.refused += usize::from(member.refused.is_some());
                    self.superseding += usize::from(member.supersedes.is_some());
                    self.relating += usize::from(member.joined());
                    self.since = Some(
                        self.since
                            .map_or(member.proposed_in, |since| since.min(member.proposed_in)),
                    );
                }
                Status::Accepted => self.accepted += 1,
                _ => self.closed += 1,
            }
        }
        let waiting = members.iter().filter(|member| member.waits());
        self.claims += waiting
            .map(|member| member.claim.as_str())
            .collect::<BTreeSet<_>>()
            .len();
    }

    fn head(&self, key: &Key) -> Result<(Kind, Status, u64), Failure> {
        self.head.ok_or_else(|| {
            Failure::not_run(format!(
                "a view could not be read: the batch {} has no row of its head",
                key.batch
            ))
        })
    }

    /// Its proposed versions, its head aside.
    fn beside_the_head(&self, key: &Key) -> Result<usize, Failure> {
        let (_, status, _) = self.head(key)?;
        Ok(self.proposed - usize::from(status == Status::Proposed))
    }
}

/// Writes the rows of each batch that waits as `entry`, a counted entry,
/// leaves it, judged as the accept of no person. `before` holds each claim
/// that the entry named as it was, and `state` as it is.
pub(crate) fn write_waiting(
    db: &dyn Db,
    writes: &mut Writes,
    before: &Before,
    state: &mut State,
    entry: &Entry,
) -> Result<(), Failure> {
    let named: BTreeSet<String> = match &entry.act {
        Act::Proposed { claim, .. } => [claim.name.clone()].into(),
        Act::Accepted { versions }
        | Act::Rejected { versions, .. }
        | Act::Withdrawn { versions, .. } => {
            versions.iter().map(|named| named.name.clone()).collect()
        }
        Act::Noted { name, .. } => [name.clone()].into(),
        _ => return Ok(()),
    };
    let mut changed = named.clone();
    if let Act::Accepted { versions } = &entry.act {
        changed.extend(
            versions
                .iter()
                .filter_map(|named| judge::superseded_by(state, &named.name, &named.version))
                .map(|claim| claim.name.clone()),
        );
    }
    let mut rows = Rows {
        db,
        before,
        state,
        named,
        changed,
        touched: BTreeMap::new(),
        noted: BTreeSet::new(),
        heads: BTreeMap::new(),
        sums: BTreeMap::new(),
    };
    if matches!(entry.act, Act::Noted { .. }) {
        rows.read_held()?;
        return rows.write_notes_alone(writes);
    }
    rows.read_superseding()?;
    rows.read_related()?;
    rows.read_held()?;
    rows.follow_the_changed()?;
    rows.end_the_revisions()?;
    rows.free_the_versions()?;
    rows.write(writes)
}

/// The batches that one entry touches, as they are worked out.
struct Rows<'a> {
    db: &'a dyn Db,
    before: &'a Before,
    state: &'a mut State,
    /// The claims that the entry names, whose notes `state` holds.
    named: BTreeSet<String>,
    /// Those and each claim whose versions the entry has judged again: the
    /// claims that it puts out of force, those with a version that
    /// supersedes one whose accepted version it changed, and the waiting
    /// relationships and terms that stand on one. `state` holds
    /// each whole, and every read of a batch leaves them out.
    changed: BTreeSet<String>,
    touched: BTreeMap<Key, Touched>,
    /// The claims, not among `changed`, that a note is on, of the batches
    /// that start.
    noted: BTreeSet<String>,
    /// The heads read with the versions that a batch set free.
    heads: BTreeMap<Key, Head>,
    /// The sums of the batches that go on.
    sums: BTreeMap<Key, Sums>,
}

impl Rows<'_> {
    /// Adds to the changed claims each claim with a waiting version that
    /// supersedes one whose accepted version the entry changed, since the
    /// judge takes its accept only while that version is accepted.
    fn read_superseding(&mut self) -> Result<(), Failure> {
        let superseded: Vec<String> = self.stand_otherwise().into_iter().collect();
        let mut superseding = BTreeSet::new();
        for names in superseded.chunks(tables::NAMES) {
            for row in self.db.rows(
                &format!(
                    "SELECT DISTINCT claim FROM waiting_batch_versions WHERE supersedes IN ({})",
                    marks(names.len())
                ),
                &texts(names),
            )? {
                superseding.insert(row.get(0)?);
            }
        }
        self.judge_again(superseding)
    }

    /// Adds `names` to the changed claims, each read whole.
    fn judge_again(&mut self, mut names: BTreeSet<String>) -> Result<(), Failure> {
        names.retain(|name| !self.changed.contains(name));
        let read: Vec<&String> = names.iter().collect();
        tables::load_whole(self.db, self.state, &read)?;
        self.changed.extend(names);
        Ok(())
    }

    /// The changed claims whose accepted version the entry changed.
    fn stand_otherwise(&self) -> BTreeSet<String> {
        self.before
            .iter()
            .filter(|(key, was)| {
                self.changed.contains(&key.0)
                    && self
                        .state
                        .claims
                        .get(*key)
                        .is_some_and(|claim| was.stands_otherwise(claim))
            })
            .map(|((name, _), _)| name.clone())
            .collect()
    }

    /// Adds to the changed claims each waiting relationship that names a
    /// context whose accepted version the entry changed, or that joins the
    /// two contexts of a relationship whose accepted version it changed,
    /// since the judge takes its accept only between accepted contexts and
    /// beside relationships that name their terms
    /// (a-relationship-between-two-contexts-is-a-claim-of-its-own-kind);
    /// and each waiting term of such a context, since the judge takes the
    /// accept of a move only to an accepted context.
    fn read_related(&mut self) -> Result<(), Failure> {
        let mut related: BTreeSet<String> = BTreeSet::new();
        for name in self.stand_otherwise() {
            let mut pairs: BTreeSet<Vec<String>> = BTreeSet::new();
            for claim in self.state.named(&name) {
                if claim.kind == Kind::Context {
                    related.extend(tables::relationships_with(self.db, &name)?);
                    related.extend(tables::waiting_terms_of(self.db, &name)?);
                }
                pairs.extend(
                    claim
                        .versions
                        .iter()
                        .filter_map(|version| version.proposal.relationship.as_ref())
                        .map(|found| found.pair().into_iter().map(str::to_owned).collect()),
                );
            }
            for pair in pairs {
                related.extend(tables::relationships_of(self.db, &pair)?);
            }
        }
        let related: Vec<String> = related.difference(&self.changed).cloned().collect();
        let mut waiting = BTreeSet::new();
        for names in related.chunks(tables::NAMES) {
            for row in self.db.rows(
                &format!(
                    "SELECT DISTINCT claim FROM waiting_batch_versions \
                     WHERE status = 'proposed' AND claim IN ({})",
                    marks(names.len())
                ),
                &texts(names),
            )? {
                waiting.insert(row.get(0)?);
            }
        }
        self.judge_again(waiting)
    }

    /// Reads the rows of the changed claims, whose batches the entry
    /// touches.
    fn read_held(&mut self) -> Result<(), Failure> {
        let changed: Vec<&String> = self.changed.iter().collect();
        for names in changed.chunks(tables::NAMES) {
            for row in self.db.rows(
                &format!(
                    "SELECT {MEMBER} FROM waiting_batch_versions WHERE claim IN ({}) \
                     ORDER BY claim, version",
                    marks(names.len())
                ),
                &texts(names),
            )? {
                let member = Member::read(&row)?;
                self.touched
                    .entry(Key::read(&row, 8)?)
                    .or_insert_with(|| Touched {
                        fate: Fate::GoesOn,
                        ..Touched::starts()
                    })
                    .was
                    .push(member);
            }
        }
        Ok(())
    }

    /// The version `version` of the claim `name`, as the state holds it.
    fn found(&self, name: &str, version: &str) -> Option<(Kind, &Version)> {
        let claim = self.state.holding(name, version)?;
        Some((claim.kind, claim.version(version)?))
    }

    /// Why no person's accept of `name@version` alone would count.
    fn refused(&mut self, name: &str, version: &Version) -> Result<Option<String>, Failure> {
        if let Some((target, meant)) = superseded(version) {
            if self.state.holding(target, meant).is_none() {
                tables::load_whole(self.db, self.state, &[target])?;
            }
        }
        if stands_on_others(version.proposal.kind) {
            tables::load_related(self.db, self.state, &[name])?;
        }
        let named = Named {
            name: name.to_owned(),
            version: version.proposal.version.clone(),
        };
        Ok(judge::check_accepted(self.state, "", &[named]).err())
    }

    /// The row of `name@version`, of a changed claim, at `position`.
    fn changed_member(
        &mut self,
        name: &str,
        version: &str,
        position: u64,
    ) -> Result<Option<Member>, Failure> {
        let Some((kind, found)) = self.found(name, version) else {
            return Ok(None);
        };
        let found = found.clone();
        let waits = found.status == Status::Proposed;
        Ok(Some(Member {
            claim: name.to_owned(),
            version: version.to_owned(),
            position,
            kind,
            status: found.status,
            proposed_in: found.proposed_in,
            refused: if waits {
                self.refused(name, &found)?
            } else {
                None
            },
            supersedes: superseded(&found)
                .filter(|_| waits)
                .map(|(name, _)| name.to_owned()),
        }))
    }

    /// Lays each changed claim as it is after the entry over the batches
    /// that held it, and joins each version that the entry proposed or
    /// decided to the batches that it makes or belongs to now.
    fn follow_the_changed(&mut self) -> Result<(), Failure> {
        let keys: Vec<Key> = self.touched.keys().cloned().collect();
        for key in keys {
            let was = self.touched[&key].was.clone();
            let mut now = Vec::with_capacity(was.len());
            let mut ends = false;
            for row in &was {
                let Some(member) = self.changed_member(&row.claim, &row.version, row.position)?
                else {
                    continue;
                };
                let head = member.position == 0;
                match key.shape {
                    Shape::Narrative | Shape::Ruling if head && !member.waits() => ends = true,
                    // A revision takes only the versions that are proposed
                    // or accepted, beside its cause.
                    Shape::Revision if !head && !taken_by_a_cause(member.status) => {}
                    _ => now.push(member),
                }
            }
            let touched = self.touched.get_mut(&key).expect("a key of the map");
            touched.now = now;
            if ends {
                touched.fate = Fate::Ends;
            }
        }
        for (name, version) in self.moved() {
            let Some((kind, found)) = self.found(&name, &version) else {
                continue;
            };
            let (status, proposed_in) = (found.status, found.proposed_in);
            let includes = found.proposal.includes.clone();
            let cause = found.proposal.cause.clone();
            if kind == Kind::Narrative && status == Status::Proposed {
                self.start_narrative(&name, &version, &includes)?;
            }
            let Some((cause, meant)) = cause.as_deref().and_then(|cause| cause.split_once('@'))
            else {
                continue;
            };
            if !taken_by_a_cause(status) {
                continue;
            }
            let key = Key::new(Shape::Revision, cause, meant);
            if !self.touched.contains_key(&key) && self.stands(&key)? {
                self.touched.insert(
                    key.clone(),
                    Touched {
                        fate: Fate::GoesOn,
                        ..Touched::starts()
                    },
                );
            }
            if self.touched.contains_key(&key) {
                let member = self.changed_member(&name, &version, proposed_in)?;
                let touched = self.touched.get_mut(&key).expect("a key of the map");
                member.into_iter().for_each(|member| touched.take(member));
            } else if status == Status::Proposed {
                self.start_revision(key, cause, meant)?;
            }
        }
        Ok(())
    }

    /// Each version of a claim that the entry names that it proposed, or
    /// whose status it changed.
    fn moved(&self) -> Vec<(String, String)> {
        self.named
            .iter()
            .flat_map(|name| self.state.named(name))
            .flat_map(|claim| {
                let was = self.before.get(&claim.key());
                claim
                    .versions
                    .iter()
                    .filter(move |version| {
                        was.and_then(|was| was.status(version)) != Some(version.status)
                    })
                    .map(|version| (claim.name.clone(), version.proposal.version.clone()))
            })
            .collect()
    }

    /// Whether the batch `key` waited before the entry.
    fn stands(&self, key: &Key) -> Result<bool, Failure> {
        Ok(self
            .db
            .row(
                "SELECT 1 FROM waiting_batch_versions WHERE batch = ? AND shape = ? LIMIT 1",
                &binds![&key.batch, key.shape.as_str()],
            )?
            .is_some())
    }

    /// Starts the batch of the narrative `name@version`, with each version
    /// that it includes, by its place among them.
    fn start_narrative(
        &mut self,
        name: &str,
        version: &str,
        includes: &[String],
    ) -> Result<(), Failure> {
        let mut batch = Touched::starts();
        if let Some(head) = self.changed_member(name, version, 0)? {
            batch.take(head);
        }
        let mut members: Vec<Member> = Vec::new();
        for (at, stored) in includes.iter().enumerate() {
            let Some((included, meant)) = stored.split_once('@') else {
                continue;
            };
            if batch.holds(included, meant) || members.iter().any(|m| m.is(included, meant)) {
                continue;
            }
            let Some((kind, found)) = self.found(included, meant) else {
                continue;
            };
            members.push(Member {
                claim: included.to_owned(),
                version: meant.to_owned(),
                position: at as u64 + 1,
                kind,
                status: found.status,
                proposed_in: found.proposed_in,
                refused: None,
                supersedes: None,
            });
        }
        for member in self.taken(members)? {
            batch.take(member);
        }
        self.touched
            .insert(Key::new(Shape::Narrative, name, version), batch);
        Ok(())
    }

    /// Starts the batch of the cause `cause@meant`, with each proposed or
    /// accepted version that names it, by the entry that proposed it.
    fn start_revision(&mut self, key: Key, cause: &str, meant: &str) -> Result<(), Failure> {
        let mut batch = Touched::starts();
        tables::load_cited(
            self.db,
            self.state,
            &[(cause.to_owned(), meant.to_owned())].into(),
        )?;
        let mut members: Vec<Member> = Vec::new();
        if let Some((kind, found)) = self.found(cause, meant) {
            members.push(Member {
                claim: cause.to_owned(),
                version: meant.to_owned(),
                position: 0,
                kind,
                status: found.status,
                proposed_in: found.proposed_in,
                refused: None,
                supersedes: None,
            });
        }
        let mut naming = Vec::new();
        for row in self.db.rows(
            "SELECT versions.name, versions.version, claims.kind, versions.status, \
             versions.proposed_in FROM edges \
             JOIN versions ON versions.name = edges.name AND versions.version = edges.version \
             JOIN claims ON claims.name = versions.name AND claims.term = versions.term \
             WHERE edges.target_name = ? AND edges.target_version = ? AND edges.edge = 'cause' \
             AND versions.status IN ('proposed', 'accepted')",
            &binds![cause, meant],
        )? {
            let claim: String = row.get(0)?;
            let status: String = row.get(3)?;
            let proposed_in = row.get(4)?;
            if !self.changed.contains(&claim) {
                naming.push(Member {
                    claim,
                    version: row.get(1)?,
                    position: proposed_in,
                    kind: tables::kind_of(row.get(2)?)?,
                    status: tables::status_of(&status)?,
                    proposed_in,
                    refused: None,
                    supersedes: None,
                });
            }
        }
        for name in &self.changed {
            for claim in self.state.named(name) {
                naming.extend(
                    claim
                        .versions
                        .iter()
                        .filter(|version| version.proposal.cause.as_ref() == Some(&key.batch))
                        .filter(|version| taken_by_a_cause(version.status))
                        .map(|version| Member {
                            claim: claim.name.clone(),
                            version: version.proposal.version.clone(),
                            position: version.proposed_in,
                            kind: claim.kind,
                            status: version.status,
                            proposed_in: version.proposed_in,
                            refused: None,
                            supersedes: None,
                        }),
                );
            }
        }
        naming.sort_by_key(|member| member.position);
        members.extend(naming);
        for member in self.taken(members)? {
            batch.take(member);
        }
        self.touched.insert(key, batch);
        Ok(())
    }

    /// `members` as a batch that starts takes them: each with why no accept
    /// of it alone would count and the claim that it supersedes, where it
    /// waits. A version of a claim that the entry did not change waits in
    /// another batch, whose row says both, and which ends where it is a
    /// ruling: one read gives the rows of all of them.
    fn taken(&mut self, mut members: Vec<Member>) -> Result<Vec<Member>, Failure> {
        let mut unchanged: BTreeMap<(String, String), usize> = BTreeMap::new();
        for (at, member) in members.iter_mut().enumerate() {
            if !member.waits() {
                continue;
            }
            if self.changed.contains(&member.claim) {
                let judged =
                    self.changed_member(&member.claim, &member.version, member.position)?;
                if let Some(judged) = judged {
                    *member = judged;
                }
            } else {
                unchanged.insert((member.claim.clone(), member.version.clone()), at);
            }
        }
        let columns: Vec<String> = MEMBER
            .split(", ")
            .map(|column| format!("held.{column} AS {column}"))
            .collect();
        let wanted: Vec<(String, String)> = unchanged.keys().cloned().collect();
        let mut rows = Vec::new();
        for wanted in wanted.chunks(tables::NAMES) {
            let (values, binds) = tables::pairs(wanted);
            rows.extend(self.db.rows(
                &format!(
                    "SELECT {}, EXISTS (SELECT 1 FROM notes WHERE notes.claim = held.claim) \
                     AS noted FROM (VALUES {values}) AS wanted \
                     CROSS JOIN waiting_batch_versions AS held \
                     ON held.claim = wanted.column1 AND held.version = wanted.column2",
                    columns.join(", ")
                ),
                &binds,
            )?);
        }
        for row in rows {
            let held = Member::read(&row)?;
            let key = Key::read(&row, 8)?;
            let Some(at) = unchanged.get(&(held.claim.clone(), held.version.clone())) else {
                continue;
            };
            let member = &mut members[*at];
            if row.get(10)? {
                self.noted.insert(member.claim.clone());
            }
            member.refused.clone_from(&held.refused);
            member.supersedes.clone_from(&held.supersedes);
            if key.shape == Shape::Ruling {
                self.touched.insert(
                    key,
                    Touched {
                        fate: Fate::Ends,
                        was: vec![held],
                        now: Vec::new(),
                    },
                );
            }
        }
        Ok(members)
    }

    /// Sums each batch that goes on with a row that the entry changed, or
    /// with a waiting version, such as a relationship, that it has judged again, which can stand
    /// otherwise among the versions of its batch while its own row says the
    /// same, and ends each revision that no waiting version names the cause of.
    fn end_the_revisions(&mut self) -> Result<(), Failure> {
        let keys: Vec<Key> = self
            .touched
            .iter()
            .filter(|(_, batch)| {
                batch.fate == Fate::GoesOn
                    && (batch.was != batch.now || batch.now.iter().any(Member::joined))
            })
            .map(|(key, _)| key.clone())
            .collect();
        for key in keys {
            let mut sums = if key.shape == Shape::Ruling {
                Sums::default()
            } else {
                self.sums_beside(&key)?
            };
            let batch = self.touched.get_mut(&key).expect("a key of the map");
            sums.add(&batch.now);
            if key.shape == Shape::Revision && sums.beside_the_head(&key)? == 0 {
                batch.fate = Fate::Ends;
            } else {
                self.sums.insert(key, sums);
            }
        }
        Ok(())
    }

    /// The sums of the versions of the batch `key` that are of no changed
    /// claim, which SQLite adds up in one walk of the batch and gives as
    /// one row.
    fn sums_beside(&self, key: &Key) -> Result<Sums, Failure> {
        let mut sums = Sums::default();
        let mut binds = binds![&key.batch, key.shape.as_str()].to_vec();
        binds.extend(self.changed.iter().map(Bind::bind));
        let Some(row) = self.db.row(
            &format!(
                "SELECT COUNT(*) AS versions, COUNT(CASE WHEN status = 'proposed' THEN 1 END) \
                 AS proposed, COUNT(CASE WHEN status = 'accepted' THEN 1 END) AS accepted, \
                 COUNT(DISTINCT CASE WHEN status = 'proposed' THEN claim END) AS claims, \
                 COUNT(refused) AS refused, COUNT(supersedes) AS superseding, \
                 MIN(CASE WHEN status = 'proposed' THEN proposed_in END) AS since, \
                 MAX(CASE WHEN position = 0 THEN kind END) AS head_kind, \
                 MAX(CASE WHEN position = 0 THEN status END) AS head_status, \
                 MAX(CASE WHEN position = 0 THEN proposed_in END) AS head_proposed_in, \
                 COUNT(CASE WHEN status = 'proposed' AND (kind = 'relationship' \
                 OR kind = 'term' AND refused IS NOT NULL) THEN 1 END) \
                 AS relating \
                 FROM waiting_batch_versions WHERE batch = ? AND shape = ? \
                 AND claim NOT IN ({})",
                marks(self.changed.len())
            ),
            &binds,
        )?
        else {
            return Ok(sums);
        };
        let count = |at: usize| row.get::<u64>(at).map(|count| count as usize);
        sums.proposed = count(1)?;
        sums.accepted = count(2)?;
        sums.closed = count(0)? - sums.proposed - sums.accepted;
        sums.claims = count(3)?;
        sums.refused = count(4)?;
        sums.superseding = count(5)?;
        sums.relating = count(10)?;
        sums.since = row.get(6)?;
        if let (Some(kind), Some(status), Some(proposed_in)) = (
            row.get::<Option<String>>(7)?,
            row.get::<Option<String>>(8)?,
            row.get(9)?,
        ) {
            sums.head = Some((
                tables::kind_of(kind)?,
                tables::status_of(&status)?,
                proposed_in,
            ));
        }
        Ok(sums)
    }

    /// Makes a ruling of each waiting version that no other batch holds
    /// any longer, and ends the ruling of each that another batch holds.
    fn free_the_versions(&mut self) -> Result<(), Failure> {
        let waiting: Vec<(String, String)> = self
            .changed
            .iter()
            .flat_map(|name| self.state.named(name))
            .flat_map(|claim| {
                claim
                    .versions
                    .iter()
                    .filter(|version| version.status == Status::Proposed)
                    .map(|version| (claim.name.clone(), version.proposal.version.clone()))
            })
            .collect();
        for (name, version) in waiting {
            let ruling = Key::new(Shape::Ruling, &name, &version);
            let held = self.held(&name, &version);
            if let Some(batch) = self.touched.get_mut(&ruling) {
                if held {
                    batch.fate = Fate::Ends;
                }
            } else if !held {
                let mut batch = Touched::starts();
                if let Some(member) = self.changed_member(&name, &version, 0)? {
                    batch.take(member);
                }
                self.touched.insert(ruling, batch);
            }
        }
        let ended: Vec<Key> = self
            .touched
            .iter()
            .filter(|(key, batch)| batch.fate == Fate::Ends && key.shape != Shape::Ruling)
            .map(|(key, _)| key.clone())
            .collect();
        for key in ended {
            self.free_the_unchanged(&key)?;
        }
        Ok(())
    }

    /// Whether a narrative's or a revision's batch that the entry touches
    /// holds `name@version` after it.
    fn held(&self, name: &str, version: &str) -> bool {
        self.touched.iter().any(|(key, batch)| {
            key.shape != Shape::Ruling && batch.fate != Fate::Ends && batch.holds(name, version)
        })
    }

    /// Makes a ruling of each version that the batch `key`, which ends,
    /// alone held, of the claims that the entry did not change.
    fn free_the_unchanged(&mut self, key: &Key) -> Result<(), Failure> {
        let mut binds = binds![&key.batch, key.shape.as_str()].to_vec();
        binds.extend(self.changed.iter().map(Bind::bind));
        let columns: Vec<String> = MEMBER
            .split(", ")
            .map(|column| format!("held.{column}"))
            .collect();
        let rows = self.db.rows(
            &format!(
                "SELECT {}, other.batch AS other_batch, other.shape AS other_shape, versions.statement, versions.proposer, \
                 versions.repositories, \
                 EXISTS (SELECT 1 FROM notes WHERE notes.claim = held.claim) \
                 FROM waiting_batch_versions AS held \
                 JOIN versions ON versions.name = held.claim AND versions.version = held.version \
                 LEFT JOIN waiting_batch_versions AS other ON other.claim = held.claim \
                 AND other.version = held.version \
                 AND (other.batch <> held.batch OR other.shape <> held.shape) \
                 WHERE held.batch = ? AND held.shape = ? AND held.status = 'proposed' \
                 AND held.claim NOT IN ({})",
                columns.join(", "),
                marks(self.changed.len())
            ),
            &binds,
        )?;
        let mut free: BTreeMap<Key, (Member, Head)> = BTreeMap::new();
        let mut kept: BTreeSet<Key> = BTreeSet::new();
        for row in &rows {
            let mut member = Member::read(row)?;
            let ruling = Key::new(Shape::Ruling, &member.claim, &member.version);
            // Another batch that the entry does not end keeps it.
            if row.get::<Option<String>>(10)?.is_some() {
                let other = Key::read(row, 10)?;
                if self
                    .touched
                    .get(&other)
                    .is_none_or(|batch| batch.fate != Fate::Ends)
                {
                    kept.insert(ruling);
                    continue;
                }
            }
            if self.held(&member.claim, &member.version) {
                continue;
            }
            if row.get(15)? {
                self.noted.insert(member.claim.clone());
            }
            member.position = 0;
            let head = Head {
                kind: member.kind,
                title: row.get(12)?,
                proposer: row.get(13)?,
                repositories: row.get(14)?,
            };
            free.insert(ruling, (member, head));
        }
        for (ruling, (member, head)) in free {
            if kept.contains(&ruling) || self.touched.contains_key(&ruling) {
                continue;
            }
            let mut batch = Touched::starts();
            batch.take(member);
            self.touched.insert(ruling.clone(), batch);
            self.heads.insert(ruling, head);
        }
        Ok(())
    }

    /// Writes each batch that the entry touches: first those that end.
    fn write(mut self, writes: &mut Writes) -> Result<(), Failure> {
        for (key, _) in self
            .touched
            .iter()
            .filter(|(_, batch)| batch.fate == Fate::Ends)
        {
            for table in [
                "waiting_batches",
                "waiting_batch_versions",
                "waiting_batch_notes",
            ] {
                writes.exec(
                    &format!("DELETE FROM {table} WHERE batch = ? AND shape = ?"),
                    binds![&key.batch, key.shape.as_str()],
                );
            }
        }
        for (key, batch) in std::mem::take(&mut self.touched) {
            match batch.fate {
                Fate::Ends => {}
                Fate::Starts => self.write_whole(writes, &key, &batch)?,
                Fate::GoesOn => self.write_changed(writes, &key, &batch)?,
            }
        }
        Ok(())
    }

    /// Writes a batch that starts.
    fn write_whole(
        &mut self,
        writes: &mut Writes,
        key: &Key,
        batch: &Touched,
    ) -> Result<(), Failure> {
        let head = self.head(key)?;
        let mut sums = Sums::default();
        sums.add(&batch.now);
        let (since, counts, refused) = self.own(key, batch, &sums)?;
        let (claim, version) = key.head();
        writes.exec(
            "INSERT INTO waiting_batches (batch, shape, since, claim, version, kind, title, \
             counts, proposer, repositories, refused) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            binds![
                &key.batch,
                key.shape.as_str(),
                since,
                claim,
                version,
                head.kind.as_str(),
                head.title,
                counts,
                head.proposer,
                head.repositories,
                refused
            ],
        );
        for member in &batch.now {
            insert(writes, key, member);
        }
        let waiting: BTreeSet<&str> = batch
            .now
            .iter()
            .filter(|member| member.waits())
            .map(|member| member.claim.as_str())
            .collect();
        let read: Vec<&str> = waiting
            .iter()
            .copied()
            .filter(|name| {
                !self.named.contains(*name)
                    && (self.changed.contains(*name) || self.noted.contains(*name))
            })
            .collect();
        tables::load_whole(self.db, self.state, &read)?;
        tables::load_notes_on(self.db, self.state, &read)?;
        for name in waiting {
            if self.named.contains(name) || read.contains(&name) {
                self.write_notes(writes, key, name, &batch.now);
            }
        }
        Ok(())
    }

    /// Writes what the entry changed of a batch that goes on: its own row,
    /// the rows of the versions that it changed, and the notes of the
    /// claims that it names.
    fn write_changed(
        &mut self,
        writes: &mut Writes,
        key: &Key,
        batch: &Touched,
    ) -> Result<(), Failure> {
        if let Some(sums) = self.sums.remove(key) {
            for member in &batch.now {
                match batch
                    .was
                    .iter()
                    .find(|was| was.is(&member.claim, &member.version))
                {
                    None => insert(writes, key, member),
                    Some(was) if was != member => writes.exec(
                        "UPDATE waiting_batch_versions SET status = ?, refused = ?, \
                         supersedes = ? WHERE batch = ? AND shape = ? AND claim = ? AND version = ?",
                        binds![
                            member.status.as_str(),
                            &member.refused,
                            &member.supersedes,
                            &key.batch,
                            key.shape.as_str(),
                            &member.claim,
                            &member.version
                        ],
                    ),
                    Some(_) => {}
                }
            }
            for was in &batch.was {
                if !batch.holds(&was.claim, &was.version) {
                    writes.exec(
                        "DELETE FROM waiting_batch_versions \
                         WHERE batch = ? AND shape = ? AND claim = ? AND version = ?",
                        binds![&key.batch, key.shape.as_str(), &was.claim, &was.version],
                    );
                }
            }
            let (since, counts, refused) = self.own(key, batch, &sums)?;
            writes.exec(
                "UPDATE waiting_batches SET since = ?, counts = ?, refused = ? \
                 WHERE batch = ? AND shape = ?",
                binds![since, counts, refused, &key.batch, key.shape.as_str()],
            );
        }
        let names: BTreeSet<&str> = batch
            .was
            .iter()
            .chain(&batch.now)
            .map(|member| member.claim.as_str())
            .filter(|name| self.named.contains(*name))
            .collect();
        for name in names {
            self.rewrite_notes(writes, key, name, &batch.now);
        }
        Ok(())
    }

    /// Writes the notes of the claim that a note is on, in each batch that
    /// takes a waiting version of it.
    fn write_notes_alone(self, writes: &mut Writes) -> Result<(), Failure> {
        for (key, batch) in &self.touched {
            for name in &self.named {
                if batch.was.iter().any(Member::waits) {
                    self.rewrite_notes(writes, key, name, &batch.was);
                }
            }
        }
        Ok(())
    }

    /// Writes the notes on the claim `name` in the batch `key`, whose
    /// versions of it are among `members`, in place of its rows before.
    fn rewrite_notes(&self, writes: &mut Writes, key: &Key, name: &str, members: &[Member]) {
        if self.state.notes_of(name).is_empty() {
            return;
        }
        writes.exec(
            "DELETE FROM waiting_batch_notes WHERE batch = ? AND shape = ? AND claim = ?",
            binds![&key.batch, key.shape.as_str(), name],
        );
        self.write_notes(writes, key, name, members);
    }

    /// Writes each note on the claim `name` that a send back of the batch
    /// `key` names: each that no version answers once each version of the
    /// claim that the batch takes counts as rejected
    /// (a-send-back-names-each-note-that-its-reject-leaves-open).
    fn write_notes(&self, writes: &mut Writes, key: &Key, name: &str, members: &[Member]) {
        let rejected: Vec<Named> = members
            .iter()
            .filter(|member| member.waits() && member.claim == name)
            .map(|member| Named {
                name: member.claim.clone(),
                version: member.version.clone(),
            })
            .collect();
        for note in self.state.left_open(&rejected) {
            writes.exec(
                "INSERT INTO waiting_batch_notes (batch, shape, note, claim, entry, shown) \
                 VALUES (?, ?, ?, ?, ?, ?)",
                binds![
                    &key.batch,
                    key.shape.as_str(),
                    &note.name,
                    &note.claim,
                    note.noted_in,
                    Shown::of(self.state, note).json().to_string()
                ],
            );
        }
    }

    /// What the row of the batch `key` says of its head.
    fn head(&mut self, key: &Key) -> Result<Head, Failure> {
        if let Some(head) = self.heads.remove(key) {
            return Ok(head);
        }
        let (name, version) = key.head();
        if let Some(claim) = self
            .state
            .holding(name, version)
            .filter(|claim| claim.whole)
        {
            if let Some(found) = claim.version(version) {
                return Ok(Head {
                    kind: claim.kind,
                    title: found.proposal.statement.clone(),
                    proposer: tables::to_json(&found.proposer),
                    repositories: tables::to_json(&found.repositories),
                });
            }
        }
        let row = self
            .db
            .row(
                "SELECT claims.kind, versions.statement, versions.proposer, \
                 versions.repositories FROM versions JOIN claims ON claims.name = versions.name \
                 AND claims.term = versions.term WHERE versions.name = ? AND versions.version = ?",
                &binds![name, version],
            )?
            .ok_or_else(|| {
                Failure::not_run(format!(
                    "a view could not be read: it holds no version {}",
                    key.batch
                ))
            })?;
        Ok(Head {
            kind: tables::kind_of(row.get(0)?)?,
            title: row.get(1)?,
            proposer: row.get(2)?,
            repositories: row.get(3)?,
        })
    }

    /// What the batch's own row takes from its versions: the oldest entry,
    /// its counts in words, and why no person's accept of it would count.
    fn own(
        &mut self,
        key: &Key,
        batch: &Touched,
        sums: &Sums,
    ) -> Result<(u64, String, Option<String>), Failure> {
        let (kind, status, proposed_in) = sums.head(key)?;
        let since = sums
            .since
            .map_or(proposed_in, |since| since.min(proposed_in));
        let counts = Counts {
            shape: key.shape,
            kind,
            head_waits: status == Status::Proposed,
            proposed: sums.proposed,
            accepted: sums.accepted - usize::from(status == Status::Accepted),
        };
        Ok((since, counts.words(), self.refusal(key, batch, sums)?))
    }

    /// Why no person's accept of the batch would count: the closed
    /// versions that it takes, or the judge's own words on the versions
    /// that can refuse it. An accept is refused for a version that is
    /// refused alone, for two versions of one claim, or for a version that
    /// supersedes a claim with another version of the batch. Where no two
    /// versions are against each other, the judge's words are those on the
    /// first version that is refused alone, which its row holds. Else the
    /// judge reads those that can refuse it. A relationship that is refused
    /// alone can be accepted with its contexts, and two that are not can be
    /// refused together, and a term's move that is refused alone can be
    /// accepted with its context, so the judge reads each version of a batch
    /// that holds one.
    fn refusal(
        &mut self,
        key: &Key,
        batch: &Touched,
        sums: &Sums,
    ) -> Result<Option<String>, Failure> {
        let goes_on = batch.fate == Fate::GoesOn && key.shape != Shape::Ruling;
        if sums.closed > 0 {
            let closed = |member: &Member| !member.waits() && member.status != Status::Accepted;
            let mut all: Vec<Member> = batch.now.iter().filter(|m| closed(m)).cloned().collect();
            if goes_on && all.len() < sums.closed {
                all.extend(self.beside(
                    key,
                    "status NOT IN ('proposed', 'accepted')",
                    Vec::new(),
                )?);
            }
            all.sort_by_key(|member| member.position);
            return Ok(Some(batch::refusal_of_closed(all.into_iter().map(
                |member| {
                    (
                        format!("{}@{}", member.claim, member.version),
                        member.status,
                    )
                },
            ))));
        }
        let waiting = batch.now.iter().filter(|member| member.waits()).cloned();
        if sums.relating > 0 && key.shape != Shape::Ruling {
            let mut all: Vec<Member> = waiting.collect();
            if goes_on {
                all.extend(self.beside(key, "status = 'proposed'", Vec::new())?);
            }
            return self.judged(all);
        }
        if sums.superseding == 0 && sums.claims == sums.proposed {
            let mut refused: Vec<Member> = waiting.filter(|m| m.refused.is_some()).collect();
            if goes_on && refused.len() < sums.refused {
                refused.extend(self.beside(
                    key,
                    "refused IS NOT NULL ORDER BY position LIMIT 1",
                    Vec::new(),
                )?);
            }
            return Ok(first_refused(refused));
        }
        let mut all: Vec<Member> = waiting.collect();
        if goes_on {
            let superseded: Vec<String> = all.iter().filter_map(|m| m.supersedes.clone()).collect();
            // Another version of the same claim, looked for only where the
            // sums say that there is one.
            let twice = if sums.claims == sums.proposed {
                ""
            } else {
                "OR EXISTS (SELECT 1 FROM waiting_batch_versions AS other \
                 WHERE other.batch = waiting_batch_versions.batch \
                 AND other.shape = waiting_batch_versions.shape \
                 AND other.claim = waiting_batch_versions.claim AND other.status = 'proposed' \
                 AND other.version <> waiting_batch_versions.version) "
            };
            let filter = format!(
                "status = 'proposed' AND (refused IS NOT NULL OR supersedes IS NOT NULL {twice}\
                 OR claim IN (SELECT supersedes FROM waiting_batch_versions WHERE batch = ? \
                 AND shape = ? AND status = 'proposed' AND supersedes IS NOT NULL) \
                 OR claim IN ({}))",
                marks(superseded.len()),
            );
            let mut more = binds![&key.batch, key.shape.as_str()].to_vec();
            more.extend(superseded.into_iter().map(Bind::bind));
            all.extend(self.beside(key, &filter, more)?);
        }
        let mut claims: BTreeMap<String, usize> = BTreeMap::new();
        let mut targets: BTreeMap<String, usize> = BTreeMap::new();
        for member in &all {
            *claims.entry(member.claim.clone()).or_default() += 1;
            if let Some(target) = &member.supersedes {
                *targets.entry(target.clone()).or_default() += 1;
            }
        }
        // Whether another version of the batch is against `member`: one of
        // its claim, one that supersedes what it does, or one that it
        // supersedes or that supersedes it.
        let against = |member: &Member| {
            claims[&member.claim] > 1
                || targets.contains_key(&member.claim)
                || member
                    .supersedes
                    .as_ref()
                    .is_some_and(|target| targets[target] > 1 || claims.contains_key(target))
        };
        if !all.iter().any(against) {
            return Ok(first_refused(all));
        }
        all.retain(|member| member.refused.is_some() || against(member));
        self.judged(all)
    }

    /// The judge's own words on one accept of `all`, waiting versions of a
    /// batch, in the batch's order; none where it counts.
    fn judged(&mut self, mut all: Vec<Member>) -> Result<Option<String>, Failure> {
        all.sort_by_key(|member| member.position);
        let superseded: BTreeSet<String> =
            all.iter().filter_map(|m| m.supersedes.clone()).collect();
        let read: BTreeSet<&String> = all
            .iter()
            .map(|member| &member.claim)
            .chain(&superseded)
            .collect();
        let read: Vec<&String> = read.into_iter().collect();
        tables::load_whole(self.db, self.state, &read)?;
        let related: Vec<&String> = all
            .iter()
            .filter(|member| stands_on_others(member.kind))
            .map(|member| &member.claim)
            .collect();
        tables::load_related(self.db, self.state, &related)?;
        let named: Vec<Named> = all
            .into_iter()
            .map(|member| Named {
                name: member.claim,
                version: member.version,
            })
            .collect();
        Ok(judge::check_accepted(self.state, "", &named).err())
    }

    /// The versions of the batch `key` that `filter` selects with `more`,
    /// of no changed claim.
    fn beside(&self, key: &Key, filter: &str, more: Vec<SqlValue>) -> Result<Vec<Member>, Failure> {
        let mut binds = binds![&key.batch, key.shape.as_str()].to_vec();
        binds.extend(self.changed.iter().map(Bind::bind));
        binds.extend(more);
        self.db
            .rows(
                &format!(
                    "SELECT {MEMBER} FROM waiting_batch_versions WHERE batch = ? AND shape = ? \
                     AND claim NOT IN ({}) AND {filter}",
                    marks(self.changed.len())
                ),
                &binds,
            )?
            .iter()
            .map(Member::read)
            .collect()
    }
}

/// The judge's words on the first of `members`, in the order that a batch
/// takes them, that no person's accept takes alone.
fn first_refused(members: Vec<Member>) -> Option<String> {
    members
        .into_iter()
        .filter(|member| member.refused.is_some())
        .min_by_key(|member| member.position)
        .and_then(|member| member.refused)
}

/// Whether the judge reads claims of other names to judge the accept of a
/// version of `kind`: a relationship's contexts and the others of its pair,
/// and the context of a term.
fn stands_on_others(kind: Kind) -> bool {
    matches!(kind, Kind::Relationship | Kind::Term)
}

/// Whether a revision takes a version of `status` that names its cause.
fn taken_by_a_cause(status: Status) -> bool {
    matches!(status, Status::Proposed | Status::Accepted)
}

/// The claim and the version that `version` supersedes.
fn superseded(version: &Version) -> Option<(&str, &str)> {
    version
        .proposal
        .supersedes
        .as_ref()
        .and_then(|supersession| supersession.claim.split_once('@'))
}

/// Writes the row of `member` in the batch `key`.
fn insert(writes: &mut Writes, key: &Key, member: &Member) {
    writes.exec(
        "INSERT INTO waiting_batch_versions (batch, shape, claim, version, position, kind, \
         status, proposed_in, refused, supersedes) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        binds![
            &key.batch,
            key.shape.as_str(),
            &member.claim,
            &member.version,
            member.position,
            member.kind.as_str(),
            member.status.as_str(),
            member.proposed_in,
            &member.refused,
            &member.supersedes
        ],
    );
}
