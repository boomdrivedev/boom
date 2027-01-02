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
//!
//! Where a version with a correlation id is near, the batches come from the
//! judge's own grouping ([`Rows::write_by_the_judge`]): one more version of
//! an id can make a batch of versions that waited in several. The record
//! then reads the waiting versions that can share a batch with one that it
//! changed, however many versions the id ever proposed, and writes only
//! the rows that differ.

use std::collections::{BTreeMap, BTreeSet};

use crate::batch::{self, Batch, Counts, Shape};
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
             act, person, at, reason, correlation) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
                closed.reason,
                closed.correlation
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

/// A batch as its rows name it: its head, `<claim>@<version>`, or the
/// correlation id of an elaboration's, and its shape.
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
    /// Why no person's accept of the version alone would count, or, of a
    /// narrative that its batch's accept leaves waiting, the closed versions
    /// that it includes.
    refused: Option<String>,
    /// The claims that the version supersedes, in its order, while it
    /// waits. Its column holds them with one space between two names, and
    /// is null where there is none.
    supersedes: Vec<String>,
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
            supersedes: row
                .get::<Option<String>>(7)?
                .iter()
                .flat_map(|names| names.split(' '))
                .map(str::to_owned)
                .collect(),
        })
    }

    /// Its column `supersedes`.
    fn supersedes_column(&self) -> Option<String> {
        (!self.supersedes.is_empty()).then(|| self.supersedes.join(" "))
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
#[derive(Debug, Clone, PartialEq, Eq)]
struct Head {
    kind: Kind,
    title: String,
    /// Its proposer and its repositories, each as the JSON that
    /// `versions` holds.
    proposer: String,
    repositories: String,
    correlation: Option<String>,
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
    /// The narratives among the proposed versions.
    narratives: usize,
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
                    self.superseding += usize::from(!member.supersedes.is_empty());
                    self.narratives += usize::from(member.kind == Kind::Narrative);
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
        | Act::Withdrawn { versions, .. }
        | Act::Deprecated { versions, .. } => {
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
                .flat_map(|named| judge::superseded_by(state, &named.name, &named.version))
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
    if rows.near_a_correlation()? {
        return rows.write_by_the_judge(writes);
    }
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
                    "SELECT DISTINCT held.claim FROM edges \
                     CROSS JOIN waiting_batch_versions AS held ON held.claim = edges.name \
                     AND held.version = edges.version \
                     WHERE edges.target_name IN ({}) AND edges.edge = 'supersedes' \
                     AND held.status = 'proposed'",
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
        let lacking: Vec<&str> = superseded(version)
            .filter(|(target, meant)| self.state.holding(target, meant).is_none())
            .map(|(target, _)| target)
            .collect();
        tables::load_whole(self.db, self.state, &lacking)?;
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
            supersedes: names_superseded(&found),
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
                supersedes: Vec::new(),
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
                supersedes: Vec::new(),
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
                    supersedes: Vec::new(),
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
                            supersedes: Vec::new(),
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
    /// of it alone would count and the claims that it supersedes, where it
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
                 AS relating, \
                 COUNT(CASE WHEN status = 'proposed' AND kind = 'narrative' THEN 1 END) \
                 AS narratives \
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
        sums.narratives = count(11)?;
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
                 EXISTS (SELECT 1 FROM notes WHERE notes.claim = held.claim) AS noted, \
                 versions.correlation \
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
                correlation: row.get(16)?,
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
            end(writes, key);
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
        let own = Own {
            since,
            claim: claim.to_owned(),
            version: version.to_owned(),
            head,
            counts,
            refused,
        };
        own.insert(writes, key);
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
                            member.supersedes_column(),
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
                    remove(writes, key, was);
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
            insert_note(writes, key, &Shown::of(self.state, note));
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
                    correlation: found.correlation.clone(),
                });
            }
        }
        let row = self
            .db
            .row(
                "SELECT claims.kind, versions.statement, versions.proposer, \
                 versions.repositories, versions.correlation FROM versions JOIN claims ON claims.name = versions.name \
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
            correlation: row.get(4)?,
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
            kinds: Vec::new(),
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
    /// that holds one. So it does where a narrative of the batch includes a
    /// claim that another version of it can take out of force
    /// ([`Rows::an_include_can_leave`]).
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
        if key.shape != Shape::Ruling
            && (sums.relating > 0 || self.an_include_can_leave(key, batch, sums, goes_on)?)
        {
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
            let superseded: Vec<String> = all.iter().flat_map(|m| m.supersedes.clone()).collect();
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
                 OR claim IN (SELECT edges.target_name FROM waiting_batch_versions AS held \
                 CROSS JOIN edges ON edges.name = held.claim AND edges.version = held.version \
                 WHERE held.batch = ? AND held.shape = ? AND held.status = 'proposed' \
                 AND held.supersedes IS NOT NULL AND edges.edge = 'supersedes') \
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
            for target in &member.supersedes {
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
                    .iter()
                    .any(|target| targets[target] > 1 || claims.contains_key(target))
        };
        if !all.iter().any(against) {
            return Ok(first_refused(all));
        }
        all.retain(|member| member.refused.is_some() || against(member));
        self.judged(all)
    }

    /// Whether a waiting narrative of the batch includes a claim of which the
    /// batch takes another version that waits, or that one of its waiting
    /// versions supersedes: the judge then reads whether one accept takes an
    /// accepted version that the narrative includes out of force. The
    /// versions of changed claims are those of `batch`, and SQLite finds the
    /// others in one walk of the batch and of their edges, and gives one row
    /// at most.
    fn an_include_can_leave(
        &self,
        key: &Key,
        batch: &Touched,
        sums: &Sums,
        goes_on: bool,
    ) -> Result<bool, Failure> {
        if sums.narratives == 0 || sums.proposed < 2 {
            return Ok(false);
        }
        // Each waiting narrative whose edges the tables hold, each version
        // that a narrative of a changed claim includes, and each claim that
        // a waiting version of `batch` can take out of force, with that
        // version where it is one of the claim's own.
        let mut narratives: Vec<[&str; 2]> = Vec::new();
        let mut included: Vec<[&str; 2]> = Vec::new();
        let mut taking: Vec<[&str; 2]> = Vec::new();
        for member in batch.now.iter().filter(|member| member.waits()) {
            taking.push([&member.claim, &member.version]);
            taking.extend(member.supersedes.iter().map(|target| [target.as_str(), ""]));
            if member.kind != Kind::Narrative {
                continue;
            }
            if !self.changed.contains(&member.claim) {
                narratives.push([&member.claim, &member.version]);
            } else if let Some((_, found)) = self.found(&member.claim, &member.version) {
                included.extend(
                    found
                        .proposal
                        .includes
                        .iter()
                        .filter_map(|stored| stored.split_once('@'))
                        .map(|(name, version)| [name, version]),
                );
            }
        }
        // A batch that starts has no row yet: each version of it is in
        // `batch`.
        let (beside, beside_binds) = if goes_on {
            let mut binds = binds![&key.batch, key.shape.as_str()].to_vec();
            binds.extend(self.changed.iter().map(Bind::bind));
            (
                format!(
                    "SELECT claim, version, kind, supersedes FROM waiting_batch_versions \
                     WHERE batch = ? AND shape = ? AND status = 'proposed' \
                     AND claim NOT IN ({})",
                    marks(self.changed.len())
                ),
                binds,
            )
        } else {
            (
                "SELECT NULL, NULL, NULL, NULL WHERE 0".to_owned(),
                Vec::new(),
            )
        };
        let mut binds = beside_binds;
        for given in [&narratives, &included, &taking] {
            binds.push(tables::to_json(given).bind());
        }
        let given =
            "SELECT json_extract(value, '$[0]'), json_extract(value, '$[1]') FROM json_each(?)";
        Ok(self
            .db
            .row(
                &format!(
                    "WITH beside(claim, version, kind, supersedes) AS ({beside}), \
                     narratives(claim, version) AS ({given} UNION ALL \
                     SELECT claim, version FROM beside WHERE kind = 'narrative'), \
                     included(claim, version) AS ({given} UNION ALL \
                     SELECT edges.target_name, edges.target_version FROM narratives \
                     CROSS JOIN edges ON edges.name = narratives.claim \
                     AND edges.version = narratives.version AND edges.edge = 'includes'), \
                     taking(claim, version) AS ({given} UNION ALL \
                     SELECT claim, version FROM beside UNION ALL \
                     SELECT edges.target_name, '' FROM beside \
                     CROSS JOIN edges ON edges.name = beside.claim \
                     AND edges.version = beside.version AND edges.edge = 'supersedes' \
                     WHERE beside.supersedes IS NOT NULL) \
                     SELECT 1 FROM included CROSS JOIN taking ON taking.claim = included.claim \
                     AND taking.version <> included.version LIMIT 1"
                ),
                &binds,
            )?
            .is_some())
    }

    /// The judge's own words on one accept of `all`, waiting versions of a
    /// batch, in the batch's order; none where it counts.
    fn judged(&mut self, mut all: Vec<Member>) -> Result<Option<String>, Failure> {
        all.sort_by_key(|member| member.position);
        let superseded: BTreeSet<String> = all.iter().flat_map(|m| m.supersedes.clone()).collect();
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

    /// Whether the entry can change a batch in which a correlation id
    /// counts: it touches an elaboration's batch, or it proposes, decides or
    /// judges again a version with an id, or a version that shares a batch
    /// with one, or with one that an elaboration's batch takes.
    fn near_a_correlation(&self) -> Result<bool, Failure> {
        if self
            .touched
            .keys()
            .any(|key| key.shape == Shape::Elaboration)
        {
            return Ok(true);
        }
        let moved: BTreeSet<(String, String)> = self.moved().into_iter().collect();
        let changed = self
            .changed
            .iter()
            .flat_map(|name| self.state.named(name))
            .flat_map(|claim| {
                claim
                    .versions
                    .iter()
                    .map(move |version| (claim.name.clone(), version))
            })
            .filter(|(_, version)| version.correlation.is_some());
        for (name, version) in changed {
            if version.status == Status::Proposed
                || moved.contains(&(name, version.proposal.version.clone()))
            {
                return Ok(true);
            }
        }
        let mut causes: BTreeSet<(String, String)> = BTreeSet::new();
        for (name, version) in &moved {
            let Some((_, found)) = self.found(name, version) else {
                continue;
            };
            let includes_one = found
                .proposal
                .includes
                .iter()
                .filter_map(|stored| stored.split_once('@'))
                .filter_map(|(included, meant)| self.found(included, meant))
                .any(|(_, held)| held.status == Status::Proposed && held.correlation.is_some());
            if includes_one {
                return Ok(true);
            }
            causes.extend(found.proposal.cause.as_deref().and_then(tables::cited));
        }
        let causes: Vec<(String, String)> = causes.into_iter().collect();
        for causes in causes.chunks(tables::NAMES) {
            let (values, binds) = tables::pairs(causes);
            let near = self.db.row(
                &format!(
                    "WITH wanted AS (VALUES {values}) \
                     SELECT 1 FROM wanted CROSS JOIN versions ON versions.name = wanted.column1 \
                     AND versions.version = wanted.column2 \
                     WHERE versions.status = 'proposed' AND versions.correlation IS NOT NULL \
                     UNION ALL \
                     SELECT 1 FROM wanted CROSS JOIN waiting_batch_versions AS held \
                     ON held.claim = wanted.column1 AND held.version = wanted.column2 \
                     WHERE held.shape = 'elaboration' \
                     UNION ALL \
                     SELECT 1 FROM wanted CROSS JOIN edges ON edges.target_name = wanted.column1 \
                     AND edges.target_version = wanted.column2 AND edges.edge = 'cause' \
                     CROSS JOIN versions ON versions.name = edges.name \
                     AND versions.version = edges.version \
                     WHERE versions.status = 'proposed' AND versions.correlation IS NOT NULL \
                     LIMIT 1"
                ),
                &binds,
            )?;
            if near.is_some() {
                return Ok(true);
            }
        }
        // A ruling whose own version changed holds no other, and its version
        // has no id.
        let held: Vec<(String, String)> = self
            .touched
            .iter()
            .filter(|(key, batch)| {
                key.shape != Shape::Ruling || batch.was.iter().all(|member| member.position > 0)
            })
            .map(|(key, _)| (key.batch.clone(), key.shape.as_str().to_owned()))
            .collect();
        for held in held.chunks(tables::NAMES) {
            let (values, binds) = tables::pairs(held);
            let near = self.db.row(
                &format!(
                    "SELECT 1 FROM (VALUES {values}) AS wanted \
                     CROSS JOIN waiting_batch_versions AS held ON held.batch = wanted.column1 \
                     AND held.shape = wanted.column2 \
                     CROSS JOIN versions ON versions.name = held.claim \
                     AND versions.version = held.version \
                     WHERE held.status = 'proposed' AND (versions.correlation IS NOT NULL \
                     OR EXISTS (SELECT 1 FROM waiting_batch_versions AS other \
                     WHERE other.claim = held.claim AND other.version = held.version \
                     AND other.shape = 'elaboration')) LIMIT 1"
                ),
                &binds,
            )?;
            if near.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Writes the batches that the entry changes as the judge groups them:
    /// it reads each waiting version that can share a batch with one that
    /// the entry changed, has [`batch::batches`] group and judge them, and
    /// writes each row that differs from the rows before the entry.
    fn write_by_the_judge(mut self, writes: &mut Writes) -> Result<(), Failure> {
        let near = self.read_near()?;
        let was = self.rows_before(&near)?;
        let now: BTreeMap<Key, Laid> = batch::batches(self.state, "")
            .iter()
            .filter(|batch| {
                let versions = batch.takes.versions.iter();
                versions
                    .map(|named| (named.name.clone(), named.version.clone()))
                    .any(|named| near.contains(&named))
            })
            .map(|batch| self.laid(batch))
            .collect::<Result<_, _>>()?;
        for key in was.keys().filter(|key| !now.contains_key(key)) {
            end(writes, key);
        }
        for (key, laid) in &now {
            match was.get(key) {
                None => {
                    laid.own.insert(writes, key);
                    for member in &laid.members {
                        insert(writes, key, member);
                    }
                    for shown in &laid.notes {
                        insert_note(writes, key, shown);
                    }
                }
                Some(before) => laid.write_over(writes, key, before),
            }
        }
        Ok(())
    }

    /// Reads whole into the state each version that waits after the entry
    /// and can share a batch with one that the entry changed, and gives
    /// them: from each version, those of its correlation id, those that it
    /// includes and the narratives that include it, and those that name one
    /// cause with it or name it as theirs. It reads too what the judge reads
    /// to judge their accepts, and their notes.
    fn read_near(&mut self) -> Result<BTreeSet<(String, String)>, Failure> {
        let mut next: BTreeSet<(String, String)> = self.moved().into_iter().collect();
        for name in &self.changed {
            for claim in self.state.named(name) {
                next.extend(
                    claim
                        .versions
                        .iter()
                        .filter(|version| version.status == Status::Proposed)
                        .map(|version| (claim.name.clone(), version.proposal.version.clone())),
                );
            }
        }
        let touched: BTreeSet<Key> = self.touched.keys().cloned().collect();
        for (_, member) in self.members_of(&touched)? {
            if member.waits() || member.position == 0 {
                next.insert((member.claim, member.version));
            }
        }
        let mut read: BTreeSet<(String, String)> = BTreeSet::new();
        let mut waiting: BTreeSet<(String, String)> = BTreeSet::new();
        let mut ids: BTreeSet<String> = BTreeSet::new();
        loop {
            let level: Vec<(String, String)> = next.difference(&read).cloned().collect();
            next.clear();
            if level.is_empty() {
                break;
            }
            read.extend(level.iter().cloned());
            let names: Vec<&String> = level.iter().map(|(name, _)| name).collect();
            tables::load_whole(self.db, self.state, &names)?;
            let mut carried: BTreeSet<String> = BTreeSet::new();
            let mut included: tables::Cited = tables::Cited::new();
            for (name, version) in &level {
                let Some((_, found)) = self.found(name, version) else {
                    continue;
                };
                if found.status == Status::Proposed {
                    waiting.insert((name.clone(), version.clone()));
                    carried.extend(found.correlation.clone());
                    included.extend(
                        found
                            .proposal
                            .includes
                            .iter()
                            .filter_map(|stored| tables::cited(stored)),
                    );
                    next.extend(found.proposal.cause.as_deref().and_then(tables::cited));
                }
            }
            tables::load_cited(self.db, self.state, &included)?;
            next.extend(included.into_iter().filter(|(name, version)| {
                self.found(name, version)
                    .is_some_and(|(_, found)| found.status == Status::Proposed)
            }));
            let carried: Vec<String> = carried.difference(&ids).cloned().collect();
            next.extend(self.carrying(&carried)?);
            ids.extend(carried);
            next.extend(self.naming(&level, &waiting)?);
        }
        let claims: BTreeSet<&String> = waiting.iter().map(|(name, _)| name).collect();
        let claims: Vec<&String> = claims.into_iter().collect();
        let superseded: BTreeSet<String> = waiting
            .iter()
            .filter_map(|(name, version)| self.found(name, version))
            .flat_map(|(_, found)| superseded(found))
            .map(|(target, _)| target.to_owned())
            .collect();
        let superseded: Vec<String> = superseded.into_iter().collect();
        tables::load_whole(self.db, self.state, &superseded)?;
        tables::load_related(self.db, self.state, &claims)?;
        // The state holds the notes of the claims that the entry names, as
        // the entry leaves them.
        let noted: Vec<&String> = claims
            .into_iter()
            .filter(|name| !self.named.contains(*name))
            .collect();
        tables::load_notes_on(self.db, self.state, &noted)?;
        Ok(waiting)
    }

    /// Each waiting version that carries a correlation id of `ids`, after
    /// the entry, through the index of `versions`.
    fn carrying(&self, ids: &[String]) -> Result<Vec<(String, String)>, Failure> {
        let mut found = Vec::new();
        for ids in ids.chunks(tables::NAMES) {
            for row in self.db.rows(
                &format!(
                    "SELECT name, version FROM versions \
                     WHERE correlation IN ({}) AND status = 'proposed'",
                    marks(ids.len())
                ),
                &texts(ids),
            )? {
                let name: String = row.get(0)?;
                if !self.changed.contains(&name) {
                    found.push((name, row.get(1)?));
                }
            }
        }
        // `changed` holds each version of the claims that the entry changed
        // that waits, and [`Rows::read_near`] starts from them.
        Ok(found)
    }

    /// Each waiting version, after the entry, of a claim that the entry did
    /// not change, that names one of `level` as its cause, or that is a
    /// narrative that includes one of `level` that is among `waiting`. An
    /// accepted version that names a cause is read into the state too, since
    /// the cause's batch gives it.
    fn naming(
        &mut self,
        level: &[(String, String)],
        waiting: &BTreeSet<(String, String)>,
    ) -> Result<Vec<(String, String)>, Failure> {
        let mut found = Vec::new();
        let mut accepted: BTreeSet<String> = BTreeSet::new();
        for level in level.chunks(tables::NAMES) {
            let (values, binds) = tables::pairs(level);
            for row in self.db.rows(
                &format!(
                    "SELECT edges.name, edges.version, edges.edge, versions.status, \
                     edges.target_name, edges.target_version FROM (VALUES {values}) AS wanted \
                     CROSS JOIN edges ON edges.target_name = wanted.column1 \
                     AND edges.target_version = wanted.column2 \
                     CROSS JOIN versions ON versions.name = edges.name \
                     AND versions.version = edges.version \
                     WHERE edges.edge = 'cause' AND versions.status IN ('proposed', 'accepted') \
                     OR edges.edge = 'includes' AND versions.status = 'proposed'"
                ),
                &binds,
            )? {
                let name: String = row.get(0)?;
                let edge: String = row.get(2)?;
                let status: String = row.get(3)?;
                if self.changed.contains(&name)
                    || edge == "includes" && !waiting.contains(&(row.get(4)?, row.get(5)?))
                {
                    continue;
                }
                if status == Status::Proposed.as_str() {
                    found.push((name, row.get(1)?));
                } else {
                    accepted.insert(name);
                }
            }
        }
        let accepted: Vec<String> = accepted.into_iter().collect();
        tables::load_whole(self.db, self.state, &accepted)?;
        Ok(found)
    }

    /// The rows of the versions of each batch of `keys`, before the entry.
    fn members_of(&self, keys: &BTreeSet<Key>) -> Result<Vec<(Key, Member)>, Failure> {
        let columns: Vec<String> = MEMBER
            .split(", ")
            .map(|column| format!("held.{column} AS {column}"))
            .collect();
        self.of_batches(
            keys,
            &format!(
                "SELECT {} FROM wanted CROSS JOIN waiting_batch_versions AS held",
                columns.join(", ")
            ),
        )?
        .iter()
        .map(|row| Ok((Key::read(row, 8)?, Member::read(row)?)))
        .collect()
    }

    /// The rows that `read`, a read of a table of the batches as `held`
    /// beside `wanted`, gives of the batches `keys`.
    fn of_batches(&self, keys: &BTreeSet<Key>, read: &str) -> Result<Vec<Row>, Failure> {
        let keys: Vec<(String, String)> = keys
            .iter()
            .map(|key| (key.batch.clone(), key.shape.as_str().to_owned()))
            .collect();
        let mut rows = Vec::new();
        for keys in keys.chunks(tables::NAMES) {
            let (values, binds) = tables::pairs(keys);
            rows.extend(self.db.rows(
                &format!(
                    "WITH wanted AS (VALUES {values}) {read} \
                     ON held.batch = wanted.column1 AND held.shape = wanted.column2"
                ),
                &binds,
            )?);
        }
        Ok(rows)
    }

    /// The rows, before the entry, of each batch that it touches and of
    /// each that holds a version of `near`.
    fn rows_before(
        &self,
        near: &BTreeSet<(String, String)>,
    ) -> Result<BTreeMap<Key, Was>, Failure> {
        let mut keys: BTreeSet<Key> = self.touched.keys().cloned().collect();
        let near: Vec<(String, String)> = near.iter().cloned().collect();
        for near in near.chunks(tables::NAMES) {
            let (values, binds) = tables::pairs(near);
            for row in self.db.rows(
                &format!(
                    "SELECT DISTINCT held.batch, held.shape FROM (VALUES {values}) AS wanted \
                     CROSS JOIN waiting_batch_versions AS held ON held.claim = wanted.column1 \
                     AND held.version = wanted.column2"
                ),
                &binds,
            )? {
                keys.insert(Key::read(&row, 0)?);
            }
        }
        let mut was: BTreeMap<Key, Was> = BTreeMap::new();
        for row in self.of_batches(
            &keys,
            "SELECT held.batch, held.shape, held.since, held.claim, held.version, held.kind, \
             held.title, held.counts, held.proposer, held.repositories, held.refused, \
             held.correlation FROM wanted CROSS JOIN waiting_batches AS held",
        )? {
            let own = Own {
                since: row.get(2)?,
                claim: row.get(3)?,
                version: row.get(4)?,
                head: Head {
                    kind: tables::kind_of(row.get(5)?)?,
                    title: row.get(6)?,
                    proposer: row.get(8)?,
                    repositories: row.get(9)?,
                    correlation: row.get(11)?,
                },
                counts: row.get(7)?,
                refused: row.get(10)?,
            };
            was.insert(
                Key::read(&row, 0)?,
                Was {
                    own,
                    members: Vec::new(),
                    notes: BTreeMap::new(),
                },
            );
        }
        for (key, member) in self.members_of(&keys)? {
            if let Some(was) = was.get_mut(&key) {
                was.members.push(member);
            }
        }
        for row in self.of_batches(
            &keys,
            "SELECT held.batch, held.shape, held.note, held.shown \
             FROM wanted CROSS JOIN waiting_batch_notes AS held",
        )? {
            if let Some(was) = was.get_mut(&Key::read(&row, 0)?) {
                was.notes.insert(row.get(2)?, row.get(3)?);
            }
        }
        Ok(was)
    }

    /// The rows of `batch`, as the judge gives it, by their key.
    fn laid(&self, batch: &Batch) -> Result<(Key, Laid), Failure> {
        let key = match batch.elaboration() {
            Some(id) => Key {
                batch: id.to_owned(),
                shape: batch.shape,
            },
            None => Key::new(batch.shape, &batch.head.name, &batch.head.version),
        };
        let places = self.places(batch);
        let mut members = Vec::new();
        for named in batch
            .takes
            .versions
            .iter()
            .chain(&batch.takes.accepted)
            .chain(&batch.takes.closed)
        {
            let (_, found) = self.found(&named.name, &named.version).ok_or_else(|| {
                Failure::not_run(format!(
                    "a view could not be read: it holds no version {}",
                    named.target()
                ))
            })?;
            let waits = named.status == Status::Proposed;
            // A version that the batch's accept leaves waiting says why,
            // so a reader of the rows names it
            // (the-book-and-the-drawer-take-notes-and-send-them).
            let left = batch.remains().iter().find(|left| left.named == *named);
            members.push(Member {
                claim: named.name.clone(),
                version: named.version.clone(),
                position: places
                    .get(&named.target())
                    .copied()
                    .unwrap_or(found.proposed_in),
                kind: named.kind,
                status: named.status,
                proposed_in: found.proposed_in,
                refused: match left {
                    Some(left) => Some(left.why.clone()),
                    None if waits => judge::check_accepted(self.state, "", &[named.entry()]).err(),
                    None => None,
                },
                supersedes: names_superseded(found),
            });
        }
        let own = Own {
            since: batch.since,
            claim: batch.head.name.clone(),
            version: batch.head.version.clone(),
            head: Head {
                kind: batch.head.kind,
                title: batch.title.clone(),
                proposer: tables::to_json(&batch.proposer),
                repositories: tables::to_json(&batch.repositories),
                correlation: batch.correlation.clone(),
            },
            counts: batch.counts(),
            refused: batch.refusal.clone(),
        };
        Ok((
            key,
            Laid {
                own,
                members,
                notes: batch.notes.clone(),
            },
        ))
    }

    /// The position of each version of `batch`, by `<claim>@<version>`: 0
    /// for its head, and for a claim that a narrative includes its place
    /// among the includes; a revision's other versions have none here, since
    /// they stand by their entries. Of an elaboration, each version that
    /// carries the id stands by the entry that proposed it, and what a
    /// narrative includes right after the narrative, so a version that
    /// comes or goes moves no other row.
    fn places(&self, batch: &Batch) -> BTreeMap<String, u64> {
        let mut places = BTreeMap::new();
        let mut follow = |named: &batch::Named, at: u64| {
            places.entry(named.target()).or_insert(at);
            if let Some((_, found)) = self.found(&named.name, &named.version) {
                for (place, stored) in (1..PLACES).zip(&found.proposal.includes) {
                    places.entry(stored.clone()).or_insert(at + place);
                }
            }
        };
        match batch.elaboration() {
            None => follow(&batch.head, 0),
            Some(id) => {
                for named in &batch.takes.versions {
                    let found = self.found(&named.name, &named.version);
                    let own = found.filter(|(_, held)| held.correlation.as_deref() == Some(id));
                    if let Some((_, held)) = own {
                        follow(named, held.proposed_in * PLACES);
                    }
                }
            }
        }
        places
    }
}

/// The positions that an elaboration's batch keeps for one entry: its
/// version's, then one for each claim that it includes.
const PLACES: u64 = 1 << 16;

/// The row of a batch in `waiting_batches`, less its key.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Own {
    since: u64,
    /// The claim and the version of its head.
    claim: String,
    version: String,
    head: Head,
    counts: String,
    refused: Option<String>,
}

impl Own {
    fn insert(&self, writes: &mut Writes, key: &Key) {
        writes.exec(
            "INSERT INTO waiting_batches (batch, shape, since, claim, version, kind, title, \
             counts, proposer, repositories, refused, correlation) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            binds![
                &key.batch,
                key.shape.as_str(),
                self.since,
                &self.claim,
                &self.version,
                self.head.kind.as_str(),
                &self.head.title,
                &self.counts,
                &self.head.proposer,
                &self.head.repositories,
                &self.refused,
                &self.head.correlation
            ],
        );
    }

    fn update(&self, writes: &mut Writes, key: &Key) {
        writes.exec(
            "UPDATE waiting_batches SET since = ?, claim = ?, version = ?, kind = ?, title = ?, \
             counts = ?, proposer = ?, repositories = ?, refused = ?, correlation = ? \
             WHERE batch = ? AND shape = ?",
            binds![
                self.since,
                &self.claim,
                &self.version,
                self.head.kind.as_str(),
                &self.head.title,
                &self.counts,
                &self.head.proposer,
                &self.head.repositories,
                &self.refused,
                &self.head.correlation,
                &key.batch,
                key.shape.as_str()
            ],
        );
    }
}

/// The rows of a batch before an entry: its own, those of its versions, and
/// its notes by name, each as shown.
#[derive(Debug)]
struct Was {
    own: Own,
    members: Vec<Member>,
    notes: BTreeMap<String, String>,
}

/// The rows of a batch as the judge gives it after an entry.
#[derive(Debug)]
struct Laid {
    own: Own,
    members: Vec<Member>,
    notes: Vec<Shown>,
}

impl Laid {
    /// Writes each row of the batch `key` that differs from `was`.
    fn write_over(&self, writes: &mut Writes, key: &Key, was: &Was) {
        if self.own != was.own {
            self.own.update(writes, key);
        }
        for member in &self.members {
            let held = was
                .members
                .iter()
                .find(|held| held.is(&member.claim, &member.version));
            if held == Some(member) {
                continue;
            }
            if held.is_some() {
                remove(writes, key, member);
            }
            insert(writes, key, member);
        }
        for held in &was.members {
            if !self
                .members
                .iter()
                .any(|member| member.is(&held.claim, &held.version))
            {
                remove(writes, key, held);
            }
        }
        for shown in &self.notes {
            let held = was.notes.get(&shown.note.name);
            let given = shown.json().to_string();
            if held == Some(&given) {
                continue;
            }
            if held.is_some() {
                remove_note(writes, key, &shown.note.name);
            }
            insert_note(writes, key, shown);
        }
        for name in was.notes.keys() {
            if !self.notes.iter().any(|shown| shown.note.name == *name) {
                remove_note(writes, key, name);
            }
        }
    }
}

/// Removes each row of the batch `key`, which waits no longer.
fn end(writes: &mut Writes, key: &Key) {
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

/// Removes the row of `member` in the batch `key`.
fn remove(writes: &mut Writes, key: &Key, member: &Member) {
    writes.exec(
        "DELETE FROM waiting_batch_versions \
         WHERE batch = ? AND shape = ? AND claim = ? AND version = ?",
        binds![
            &key.batch,
            key.shape.as_str(),
            &member.claim,
            &member.version
        ],
    );
}

/// Writes the row of the note `shown` in the batch `key`.
fn insert_note(writes: &mut Writes, key: &Key, shown: &Shown) {
    writes.exec(
        "INSERT INTO waiting_batch_notes (batch, shape, note, claim, entry, shown) \
         VALUES (?, ?, ?, ?, ?, ?)",
        binds![
            &key.batch,
            key.shape.as_str(),
            &shown.note.name,
            &shown.note.claim,
            shown.note.noted_in,
            shown.json().to_string()
        ],
    );
}

/// Removes the row of the note `name` in the batch `key`.
fn remove_note(writes: &mut Writes, key: &Key, name: &str) {
    writes.exec(
        "DELETE FROM waiting_batch_notes WHERE batch = ? AND shape = ? AND note = ?",
        binds![&key.batch, key.shape.as_str(), name],
    );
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

/// Each claim that `version` supersedes, with the version that it names.
fn superseded(version: &Version) -> impl Iterator<Item = (&str, &str)> {
    version
        .proposal
        .supersessions()
        .iter()
        .filter_map(|supersession| supersession.claim.split_once('@'))
}

/// The name of each claim that `version` supersedes, while it waits.
fn names_superseded(version: &Version) -> Vec<String> {
    superseded(version)
        .filter(|_| version.status == Status::Proposed)
        .map(|(name, _)| name.to_owned())
        .collect()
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
            member.supersedes_column()
        ],
    );
}
