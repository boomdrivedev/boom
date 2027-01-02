//! The store's tables as the judge reads and writes them: the state of
//! the judge for the claims an entry names, loaded from the tables
//! before it, and the rows that an entry that counts changes. The
//! materializer of each event judges its entry here
//! ([`materialize_entry`]), reading through its host's [`Db`] and giving
//! the statements that change the tables.

use std::collections::{BTreeMap, BTreeSet};

use crate::batch_rows::{self, Counted};
use crate::binds;
use crate::book_rows;
use crate::book_table;
use crate::claim::{Binding, Kind, Origin, Proposal};
use crate::db::{Bind, Db, Row, SqlValue, Writes};
use crate::entry::{
    self, Act, Actor, Blob, Entry, Event, File, Imported, IntentAnswer, IntentVersion,
};
use crate::intent::{Held, Intent, IntentState, Moved};
use crate::judge::{self, Claim, Judgment, Person, State, Status, Version};
use crate::ledger::{Logged, Pages};
use crate::map_rows;
use crate::relationship::Relationship;
use crate::Failure;

thread_local! {
    static ENTRIES_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static VERSIONS_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static ROWS_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The number of rows this thread has read from a store's tables, of
/// every table, for a test to count what one command reads.
pub fn rows_read() -> u64 {
    ROWS_READ.with(std::cell::Cell::get)
}

/// The number of versions this thread has read from a store's tables,
/// for a test to count what one command loads.
pub fn versions_read() -> u64 {
    VERSIONS_READ.with(std::cell::Cell::get)
}

/// The number of the log's events this thread has read from a store, for
/// a test to count what one command reads.
pub fn entries_read() -> u64 {
    ENTRIES_READ.with(std::cell::Cell::get)
}

/// Counts `entries` of the log's events read on this thread.
pub fn count_read(entries: usize) {
    ENTRIES_READ.with(|read| read.set(read.get() + entries as u64));
}

/// Counts `rows` read from a store's tables on this thread.
pub fn count_rows(rows: usize) {
    ROWS_READ.with(|read| read.set(read.get() + rows as u64));
}

/// The versions that an entry cites, each by its claim's name and itself. An
/// empty version asks for the claim and, of a context, its shown version.
pub(crate) type Cited = BTreeSet<(String, String)>;

/// The claim and the version that `stored`, `<name>@<version>`, names.
pub(crate) fn cited(stored: &str) -> Option<(String, String)> {
    stored
        .split_once('@')
        .map(|(name, version)| (name.to_owned(), version.to_owned()))
}

/// The claim `name` with no version of it, but a context's shown one.
pub(crate) fn shown_of(name: &str) -> (String, String) {
    (name.to_owned(), String::new())
}

/// The part of the state a command needs: the claims it names, and, for an
/// import, the versions that came in from the same file. A command loads
/// only these rows from the tables.
///
/// A claim of `names` is read whole, each version with its proposer and
/// its proposal, with its notes and the claims that its versions
/// supersede; so are the claim of each note of `notes` and, where asked,
/// each outline. A version of `cited`, and each that an import finds, is
/// read short: that version, and of a context its shown version, from the
/// other columns of `versions` alone, with no note, no supersession and no
/// body read for it ([`load_cited`]). A claim of both is read whole.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scope {
    /// The claims named, read whole: those that an act proposes,
    /// accepts, rejects, withdraws or notes on.
    pub names: BTreeSet<String>,
    /// The versions cited, each by its claim's name and itself, read
    /// short: those that a proposal's edges and contexts, and an
    /// approval's or a change record's covers, name.
    pub cited: BTreeSet<(String, String)>,
    /// The claims, among `names`, that a deprecation takes out of force. Of
    /// each that is a context, each relationship that names it and each
    /// accepted term that binds it are read whole, which the judge holds the
    /// deprecation to.
    pub deprecated: BTreeSet<String>,
    /// The records that an import brings, each by its file's name and its
    /// number or id, whose versions the store may hold already.
    pub imported: BTreeSet<(String, Option<String>)>,
    /// The notes named, by their names, which an answer, a send back or a
    /// send names, each read with the claim that it is on.
    pub notes: BTreeSet<String>,
    /// The versions, each by its claim's name and itself, whose bodies'
    /// paragraphs the judge reads, to check a note on one of them.
    pub paragraphs: BTreeSet<(String, String)>,
    /// Whether every outline is needed too, which the judge reads for the
    /// one design book of a store.
    pub outlines: bool,
    /// The act hashes the entries link, and the act hash of each entry
    /// of another tool, which the judge finds among the counted entries
    /// (boom-refuses-a-link-to-an-entry-its-log-does-not-hold), each with
    /// the approval that it is, where it is one.
    pub acts: BTreeSet<String>,
    /// The plans that the entries approve, each by the SHA-256 of its
    /// document, whose counted approvals the judge reads.
    pub plans: BTreeSet<String>,
    /// The change records named, each by its repository and its name.
    pub changes: BTreeSet<(String, String)>,
    /// The entries that the signed acts name in their `read_up_to`, by
    /// number, whose heads the judge reads.
    pub reads: BTreeSet<u64>,
    /// The persons whose signed acts are judged, whose last signed acts
    /// the judge reads.
    pub signers: BTreeSet<String>,
    /// The intents named, by name: an act on an intent's, with the two
    /// that a split makes, and each that a version of a claim names.
    pub intents: BTreeSet<String>,
    /// The pairs of contexts named, each by its two names sorted: those of
    /// each relationship that an act proposes. Each relationship of the
    /// two is read whole, for the judge to find a term that crosses
    /// already, and no other relationship.
    pub pairs: BTreeSet<Vec<String>>,
}

/// The record that `imported` names, as [`Scope::imported`] holds it.
pub fn record_of(imported: &Imported) -> (String, Option<String>) {
    (imported.from.clone(), imported.legacy.clone())
}

impl Scope {
    /// The claims `names` names.
    pub fn names<I: IntoIterator<Item = S>, S: Into<String>>(names: I) -> Scope {
        Scope {
            names: names.into_iter().map(Into::into).collect(),
            ..Scope::default()
        }
    }

    /// What judging `entries` needs, each entry with its signed part as
    /// written, which holds each field that its read passed over.
    pub fn of<'a>(entries: impl IntoIterator<Item = (&'a Entry, &'a str)>) -> Scope {
        let mut scope = Scope::default();
        for (entry, signed) in entries {
            scope.acts.extend(entry.act.links().iter().cloned());
            if let Some(read) = &entry.read {
                scope.reads.insert(read.read_up_to.number);
                if let Actor::Person(person) = &entry.actor {
                    scope.signers.insert(person.clone());
                }
            }
            scope.intents.extend(crate::intent::names_of(&entry.act));
            match &entry.act {
                // Every person and every key is read for each entry of a
                // person.
                Act::Registered { .. } | Act::KeyAdded { .. } | Act::KeyRemoved { .. } => {}
                Act::Other { .. } => {
                    scope.acts.insert(entry::act_hash(signed));
                }
                Act::Recorded { change, .. } => {
                    scope
                        .changes
                        .insert((change.repository.clone(), change.name.clone()));
                }
                Act::Approved { plan, covers, .. } => {
                    scope.plans.insert(plan.clone());
                    scope
                        .cited
                        .extend(covers.iter().filter_map(|covered| cited(covered)));
                }
                Act::Proposed {
                    claim,
                    imported,
                    attach,
                    ..
                } => {
                    scope.names.insert(claim.name.clone());
                    scope.imported.extend(imported.as_deref().map(record_of));
                    scope.outlines |= claim.kind == Kind::Outline;
                    // The versions its edges and its contexts name, for the
                    // judge to find the versions they meant, and the notes
                    // that it answers.
                    scope
                        .notes
                        .extend(claim.answers.iter().map(|answer| answer.note.clone()));
                    if let Some(relationship) = &claim.relationship {
                        scope.pairs.insert(pair_of(relationship));
                        scope.cited.extend(related_versions(relationship));
                    }
                    scope.cited.extend(
                        claim
                            .source
                            .iter()
                            .chain(&claim.changes)
                            .chain(&claim.includes)
                            .chain(&claim.narratives)
                            .chain(&claim.cause)
                            .chain(claim.supersessions().iter().map(|one| &one.claim))
                            .chain(crate::judge::contexts(attach.as_ref()))
                            .filter_map(|edge| cited(edge)),
                    );
                }
                Act::Rejected {
                    versions, round, ..
                } => {
                    scope
                        .names
                        .extend(versions.iter().map(|named| named.name.clone()));
                    // The notes a send back names, for the judge to find
                    // each one whatever claim it is on.
                    scope.notes.extend(
                        round
                            .as_ref()
                            .map_or(&[][..], entry::Round::notes)
                            .iter()
                            .cloned(),
                    );
                }
                Act::Accepted { versions } | Act::Withdrawn { versions, .. } => {
                    scope
                        .names
                        .extend(versions.iter().map(|named| named.name.clone()));
                }
                Act::Deprecated { versions, .. } => {
                    let names = versions.iter().map(|named| named.name.clone());
                    scope.names.extend(names.clone());
                    scope.deprecated.extend(names);
                }
                Act::Noted {
                    name,
                    version,
                    paragraph,
                    ..
                } => {
                    scope.names.insert(name.clone());
                    // Paragraph 0 is the statement, which no body holds.
                    if *paragraph > 0 {
                        scope.paragraphs.insert((name.clone(), version.clone()));
                    }
                }
                Act::Sent { notes } => {
                    scope.notes.extend(notes.iter().cloned());
                }
                Act::Repository { .. }
                | Act::IntentProposed { .. }
                | Act::IntentAnswered { .. }
                | Act::IntentMarkedDone { .. }
                | Act::IntentReopened { .. }
                | Act::IntentCanceled { .. } => {}
            }
        }
        scope
    }
}

/// The names of the two contexts of `relationship`, sorted.
fn pair_of(relationship: &Relationship) -> Vec<String> {
    relationship.pair().into_iter().map(str::to_owned).collect()
}

/// The versions of the contexts and of the terms that `relationship` names.
fn related_versions(relationship: &Relationship) -> impl Iterator<Item = (String, String)> + '_ {
    relationship
        .contexts()
        .into_iter()
        .chain(
            relationship
                .terms
                .iter()
                .map(|crossing| crossing.term.as_str()),
        )
        .filter_map(cited)
}

/// The most names, or pairs of a name and a version, that one read binds:
/// SQLite's oldest limit is 999 binds.
pub(crate) const NAMES: usize = 400;

/// `?` for each of `count` binds.
pub(crate) fn marks(count: usize) -> String {
    vec!["?"; count].join(", ")
}

/// The binds of `names`.
pub(crate) fn texts<S: AsRef<str>>(names: &[S]) -> Vec<SqlValue> {
    names.iter().map(|name| name.as_ref().bind()).collect()
}

/// The rows of a `VALUES` of `pairs`, `(?, ?)` for each, with their binds.
pub(crate) fn pairs(pairs: &[(String, String)]) -> (String, Vec<SqlValue>) {
    let binds = pairs
        .iter()
        .flat_map(|(name, version)| [name.bind(), version.bind()])
        .collect();
    (vec!["(?, ?)"; pairs.len()].join(", "), binds)
}

/// The first of `named` that neither `carried` nor the store holds,
/// where there is one: as a blob, or, where `files`, as a file that an
/// event before lists.
fn missing(
    db: &dyn Db,
    named: Vec<String>,
    carried: &[Blob],
    files: bool,
) -> Result<Option<String>, Failure> {
    for named in named {
        let held = carried.iter().any(|blob| blob.fingerprint == named)
            || held_blob(db, &named)?
            || (files && listed_file(db, &named)?);
        if !held {
            return Ok(Some(named));
        }
    }
    Ok(None)
}

/// Whether the store holds the blob named `fingerprint`.
pub fn held_blob(db: &dyn Db, fingerprint: &str) -> Result<bool, Failure> {
    Ok(db
        .row(
            "SELECT 1 FROM blobs WHERE fingerprint = ?",
            &binds![fingerprint],
        )?
        .is_some())
}

/// Whether an event lists the file `fingerprint`.
fn listed_file(db: &dyn Db, fingerprint: &str) -> Result<bool, Failure> {
    Ok(db
        .row(
            "SELECT 1 FROM files WHERE fingerprint = ?",
            &binds![fingerprint],
        )?
        .is_some())
}

/// Whether an event before names the file `fingerprint`: lists it, or,
/// as an older boom's event, carries it.
pub fn named_file(db: &dyn Db, fingerprint: &str) -> Result<bool, Failure> {
    Ok(listed_file(db, fingerprint)? || held_blob(db, fingerprint)?)
}

/// Why the files that `listed` gives differ from the files that `entry`
/// names and that no event before names, where they do. An event whose
/// files differ from its entry's counts for nothing.
fn files_differ(db: &dyn Db, entry: &Entry, listed: &[File]) -> Result<Option<String>, Failure> {
    let named = entry.files_named();
    for file in listed {
        if !named.contains(&file.fingerprint) {
            continue;
        }
        if named_file(db, &file.fingerprint)? {
            return Ok(Some(format!(
                "its event lists the file {}, which an event before it names",
                file.fingerprint
            )));
        }
    }
    for fingerprint in named {
        if !listed.iter().any(|file| file.fingerprint == fingerprint)
            && !named_file(db, &fingerprint)?
        {
            return Ok(Some(format!(
                "it names the file {fingerprint}, which its event does not list and no event before it names"
            )));
        }
    }
    Ok(None)
}

/// The statements that judge the entry of `event`, read against `db`,
/// and write what it changes: its judgment, its act, the blobs it
/// carries, the files it lists and, where it counts, the rows it
/// touches. An event that does not hold to its schema, whose name is not
/// its act's, whose blob does not hash or is no body of its version,
/// whose files differ from its entry's, or whose entry names a body that
/// no event carries, counts for nothing.
pub fn materialize_entry(
    event: &Logged,
    db: &dyn Db,
    writes: &mut Writes,
    pages: Pages,
) -> Result<(), Failure> {
    let seq = event.number;
    let refuse = |writes: &mut Writes, signed: &str, signature: Option<&str>, why: String| {
        write_judgment(
            writes,
            seq,
            &Judgment {
                counted: false,
                reason: Some(why),
            },
        );
        write_act(writes, seq, signed, None, false, None, signature);
    };
    let read = match Event::read(&event.name, &event.args, crate::checkers::own()) {
        Ok(read) => read,
        Err(why) => {
            let signed = Event::signed_of(&event.args);
            refuse(writes, &signed, None, why);
            return Ok(());
        }
    };
    let signature = read.signature.as_deref();
    let entry = match Entry::parse(&read.signed) {
        Ok(entry) => entry,
        Err(why) => {
            refuse(writes, &read.signed, signature, why);
            return Ok(());
        }
    };
    if let Err(why) = read.check(&entry) {
        refuse(writes, &read.signed, signature, why);
        return Ok(());
    }
    // The files that the event lists, where they are those that its
    // entry names first, as the blobs it carries, whether or not the
    // judge counts it.
    let differ = match &read.files {
        Some(listed) => files_differ(db, &entry, listed)?,
        None => None,
    };
    if differ.is_none() {
        for file in read.files.iter().flatten() {
            writes.exec(
                "INSERT OR IGNORE INTO files (fingerprint, size) VALUES (?, ?)",
                binds![file.fingerprint.as_str(), file.size],
            );
        }
    }
    for blob in &read.blobs {
        use base64::Engine as _;
        writes.exec(
            "INSERT OR IGNORE INTO blobs (fingerprint, bytes) VALUES (?, ?)",
            binds![
                blob.fingerprint.as_str(),
                base64::engine::general_purpose::STANDARD.encode(&blob.bytes)
            ],
        );
    }
    let mut state = load_judged(db, &entry, &read.signed)?;
    let carried: Vec<&[u8]> = read.blobs.iter().map(|blob| &blob.bytes[..]).collect();
    read_layout(db, &mut state, &entry, &carried);
    let signer = judge::signed_by(&state, &entry, &read.signed, signature);
    let before = before(&state);
    let mut judgment = judge::step(&mut state, seq, &read.signed, signature);
    if let (true, Some(why)) = (judgment.counted, differ) {
        judgment = Judgment {
            counted: false,
            reason: Some(why),
        };
    }
    if judgment.counted {
        // An event that lists its files carries its bodies; an older
        // boom's event carries each blob
        // (an-event-with-no-files-is-an-older-booms-and-carries-each-blob).
        let named = match &read.files {
            Some(_) => entry.bodies_named(),
            None => entry.blobs_named(),
        };
        if let Some(named) = missing(db, named, &read.blobs, read.files.is_none())? {
            judgment = Judgment {
                counted: false,
                reason: Some(format!(
                    "it names the blob {named}, which neither its event nor an event before it carries"
                )),
            };
        }
    }
    if judgment.counted {
        let written = read_body_of(db, &mut state, &entry, &read.blobs);
        write_touched(writes, &before, &state, &entry)?;
        let first = map_rows::write(db, writes, &before, &state, &entry)?;
        if pages == Pages::Written {
            book_rows::write(
                db,
                writes,
                &before,
                &state,
                &entry,
                &first,
                written.as_ref(),
            )?;
        }
        book_table::write(db, writes, &before, &state, &entry.act)?;
        let counted = Counted {
            entry: &entry,
            number: seq,
            signer: signer.as_deref(),
        };
        batch_rows::write_closed(db, writes, &mut state, counted)?;
        batch_rows::write_waiting(db, writes, &before, &mut state, &entry)?;
    }
    write_judgment(writes, seq, &judgment);
    write_act(
        writes,
        seq,
        &read.signed,
        Some(&entry),
        judgment.counted,
        signer.as_deref(),
        signature,
    );
    Ok(())
}

/// What an act changes of a version after its proposal: its status, who
/// decided it, the entry that did, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Decision {
    status: Status,
    decided_by: Option<String>,
    decided_in: Option<u64>,
    reason: Option<String>,
}

impl Decision {
    fn of(version: &Version) -> Decision {
        Decision {
            status: version.status,
            decided_by: version.decided_by.clone(),
            decided_in: version.decided_in,
            reason: version.reason.clone(),
        }
    }
}

/// A claim as the tables hold it before an entry: its accepted version,
/// the decision of each of its versions, and the version that answers
/// each note on them that the state holds.
#[derive(Debug, Default)]
pub(crate) struct Was {
    standing: Option<String>,
    versions: BTreeMap<String, Decision>,
    answers: BTreeMap<String, Option<String>>,
}

impl Was {
    /// Whether `claim` has another accepted version than it had.
    pub(crate) fn stands_otherwise(&self, claim: &Claim) -> bool {
        self.standing != claim.standing
    }

    /// The accepted version that the claim had, where it had one.
    pub(crate) fn standing(&self) -> Option<&str> {
        self.standing.as_deref()
    }

    /// The status that `version` had, where it was there.
    pub(crate) fn status(&self, version: &Version) -> Option<Status> {
        self.versions
            .get(&version.proposal.version)
            .map(|decision| decision.status)
    }

    /// How many of the notes on its versions were open.
    pub(crate) fn open_notes(&self) -> usize {
        self.answers
            .values()
            .filter(|answer| answer.is_none())
            .count()
    }

    /// Whether the narrative was closed, as `view::closed` says it of one:
    /// each of its versions was rejected or withdrawn, or it had left force
    /// and none waited.
    pub(crate) fn closed(&self) -> bool {
        let is = |wanted: Status| {
            self.versions
                .values()
                .any(|decision| decision.status == wanted)
        };
        let left_force = self.standing.is_none()
            && self.versions.values().any(|decision| {
                decision.decided_in.is_some()
                    && matches!(decision.status, Status::Superseded | Status::Deprecated)
            });
        (left_force && !is(Status::Proposed))
            || self
                .versions
                .values()
                .all(|decision| matches!(decision.status, Status::Rejected | Status::Withdrawn))
    }

    /// Whether the note `note` was there and `answer`, a version or none
    /// where the note is open, answered it.
    pub(crate) fn answered_by(&self, note: &str, answer: Option<&str>) -> bool {
        self.answers
            .get(note)
            .is_some_and(|held| held.as_deref() == answer)
    }
}

/// Each note of `state` that is on a version of `claim`, with the version
/// that answers it, where one does.
pub(crate) fn answers<'a>(
    state: &'a State,
    claim: &'a Claim,
) -> impl Iterator<Item = (&'a judge::Note, Option<&'a str>)> {
    state
        .notes
        .values()
        .filter(|note| note.claim == claim.name && claim.version(&note.version).is_some())
        .map(|note| {
            let answer = state
                .answer_of(note)
                .map(|(version, _)| version.proposal.version.as_str());
            (note, answer)
        })
}

/// Each claim read whole, as the tables hold it before an entry.
pub(crate) type Before = BTreeMap<judge::Key, Was>;

/// Each claim that `state` holds whole, before its entry is applied, to
/// find what the entry changes.
fn before(state: &State) -> Before {
    state
        .claims
        .iter()
        .filter(|(_, claim)| claim.whole)
        .map(|(key, claim)| {
            let was = Was {
                standing: claim.standing.clone(),
                versions: claim
                    .versions
                    .iter()
                    .map(|version| (version.proposal.version.clone(), Decision::of(version)))
                    .collect(),
                answers: answers(state, claim)
                    .map(|(note, answer)| (note.name.clone(), answer.map(str::to_owned)))
                    .collect(),
            };
            (key.clone(), was)
        })
        .collect()
}

/// Writes the rows an entry that counts touched.
fn write_touched(
    writes: &mut Writes,
    before: &Before,
    state: &State,
    entry: &Entry,
) -> Result<(), Failure> {
    match &entry.act {
        // Their rows are written with the entry's act (write_act).
        Act::Other { .. } | Act::Approved { .. } | Act::Recorded { .. } => {}
        Act::Sent { notes } => {
            for name in notes {
                write_note(writes, &state.notes[name]);
            }
        }
        Act::Registered { person, .. } => write_person(writes, &state.persons[person]),
        Act::KeyAdded { person, key } | Act::KeyRemoved { person, key } => {
            let key = ssh_key::PublicKey::from_openssh(key).map_err(|error| {
                Failure::not_run(format!("a counted key does not read: {error}"))
            })?;
            if let Some(held) = state.persons[person].key_of(&key) {
                write_key(writes, person, held);
            }
        }
        Act::Proposed { claim, .. } => {
            write_claim(writes, before, holding(state, &claim.name, &claim.version))?;
        }
        Act::Accepted { versions } => {
            for named in versions {
                write_claim(writes, before, holding(state, &named.name, &named.version))?;
                // Each claim that the accept took out of force, or the wider
                // term that it moved.
                for superseded in judge::superseded_by(state, &named.name, &named.version) {
                    write_claim(writes, before, superseded)?;
                }
            }
        }
        Act::Rejected {
            versions, round, ..
        } => {
            for named in versions {
                write_claim(writes, before, holding(state, &named.name, &named.version))?;
            }
            // Each note that a send back names, sent with it.
            for name in round.as_ref().map_or(&[][..], entry::Round::notes) {
                write_note(writes, &state.notes[name]);
            }
        }
        Act::Withdrawn { versions, .. } | Act::Deprecated { versions, .. } => {
            for named in versions {
                write_claim(writes, before, holding(state, &named.name, &named.version))?;
            }
        }
        Act::Repository { name, .. } => write_repository(writes, &state.repositories[name]),
        Act::IntentProposed { .. }
        | Act::IntentAnswered { .. }
        | Act::IntentMarkedDone { .. }
        | Act::IntentReopened { .. }
        | Act::IntentCanceled { .. } => {
            for name in crate::intent::names_of(&entry.act) {
                if let Some(intent) = state.intents.get(&name) {
                    write_intent(writes, intent);
                }
            }
        }
        Act::Noted {
            name,
            version,
            paragraph,
            words,
            selected,
            ..
        } => {
            let person = match &entry.actor {
                Actor::Person(person) => person.as_str(),
                Actor::Agent { .. } => "",
            };
            let note = crate::narrative::note_name(
                name,
                version,
                *paragraph,
                words,
                person,
                selected.as_ref(),
            );
            write_note(writes, &state.notes[&note]);
        }
    }
    Ok(())
}

/// Writes the act of the entry numbered `seq`, whose signed part as
/// stored is `signed`: its act hash, whether it counts, the person whose
/// key signed it, its signed part and its signature; and, where it
/// counts, each of its links, its approval and its change record, which
/// the views of the links read.
fn write_act(
    writes: &mut Writes,
    seq: u64,
    signed: &str,
    entry: Option<&Entry>,
    counted: bool,
    signer: Option<&str>,
    signature: Option<&str>,
) {
    let act = entry.map_or_else(
        || {
            serde_json::from_str::<serde_json::Value>(signed)
                .ok()
                .and_then(|value| value.get("act")?.as_str().map(str::to_owned))
                .unwrap_or_default()
        },
        |entry| entry.act.name().to_owned(),
    );
    writes.exec(
        "INSERT OR REPLACE INTO acts (seq, act_hash, act, counted, signer, signed, signature) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        binds![
            seq,
            entry::act_hash(signed),
            act,
            counted,
            signer,
            signed,
            signature
        ],
    );
    if let Some(entry) = entry.filter(|_| counted) {
        if let Act::Approved { plan, covers, .. } = &entry.act {
            writes.exec(
                "INSERT OR REPLACE INTO approvals (act_hash, seq, plan, covers) VALUES (?, ?, ?, ?)",
                binds![entry::act_hash(signed), seq, plan, to_json(covers)],
            );
        }
        if let Act::Recorded { change, .. } = &entry.act {
            writes.exec(
                "INSERT OR REPLACE INTO changes (act_hash, seq, repository, name, version, base) \
                 VALUES (?, ?, ?, ?, ?, ?)",
                binds![
                    entry::act_hash(signed),
                    seq,
                    &change.repository,
                    &change.name,
                    &change.version,
                    &change.base
                ],
            );
            for file in &change.files {
                writes.exec(
                    "INSERT OR REPLACE INTO change_files (act_hash, path, sha256) VALUES (?, ?, ?)",
                    binds![entry::act_hash(signed), &file.path, &file.sha256],
                );
            }
        }
        for (position, target) in entry.act.links().iter().enumerate() {
            writes.exec(
                "INSERT OR REPLACE INTO links (seq, position, target) VALUES (?, ?, ?)",
                binds![seq, position, target],
            );
        }
    }
}

/// Reads into `state` the counted entries whose act hash `filter`
/// selects, the first of each act hash, each with the approval that it is,
/// where it is one.
fn load_acts(
    db: &dyn Db,
    state: &mut State,
    filter: &str,
    params: &[SqlValue],
) -> Result<(), Failure> {
    let rows = db.rows(
        &format!(
            "SELECT acts.act_hash AS act_hash, acts.seq AS seq, acts.act AS act, \
             approvals.seq AS approved_in, approvals.plan AS plan, approvals.covers AS covers \
             FROM acts LEFT JOIN approvals ON approvals.act_hash = acts.act_hash \
             WHERE acts.counted = 1 {filter} ORDER BY acts.seq"
        ),
        params,
    )?;
    for row in rows {
        let hash: String = row.get(0)?;
        if let Some(seq) = row.get(3)? {
            let covers: String = row.get(5)?;
            state.approvals.insert(
                hash.clone(),
                judge::Approval {
                    seq,
                    plan: row.get(4)?,
                    covers: from_json(&covers)?,
                },
            );
        }
        let seq: u64 = row.get(1)?;
        let act: String = row.get(2)?;
        state.acts.entry(hash).or_insert(judge::Acted { seq, act });
    }
    Ok(())
}

/// Reads into `state` the change record `(repository, name)`, with each of
/// its versions and the version a counted landing links first; nothing
/// where the store holds none.
pub fn load_change(
    db: &dyn Db,
    state: &mut State,
    repository: &str,
    name: &str,
) -> Result<(), Failure> {
    let key = (repository.to_owned(), name.to_owned());
    if state.changes.contains_key(&key) {
        return Ok(());
    }
    let versions = db
        .rows(
            "SELECT act_hash, seq, version, base FROM changes WHERE repository = ? AND name = ? ORDER BY seq",
            &binds![repository, name],
        )?
        .into_iter()
        .map(|row| {
            Ok(judge::ChangeVersion {
                act_hash: row.get(0)?,
                seq: row.get(1)?,
                version: row.get(2)?,
                base: row.get(3)?,
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    if versions.is_empty() {
        return Ok(());
    }
    let landed: Option<String> = db
        .row(
            "SELECT changes.version FROM changes JOIN links ON links.target = changes.act_hash \
             JOIN acts ON acts.seq = links.seq \
             WHERE changes.repository = ? AND changes.name = ? AND acts.act = ? AND acts.counted = 1 \
             ORDER BY acts.seq LIMIT 1",
            &binds![repository, name, judge::LANDED],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    for version in &versions {
        state.recorded.insert(
            version.act_hash.clone(),
            (key.0.clone(), key.1.clone(), version.version.clone()),
        );
    }
    state.changes.insert(
        key,
        judge::ChangeRecord {
            repository: repository.to_owned(),
            name: name.to_owned(),
            versions,
            landed,
        },
    );
    Ok(())
}

/// The change records whose versions `filter` selects, each by its
/// repository and its name.
fn change_names(
    db: &dyn Db,
    filter: &str,
    params: &[SqlValue],
) -> Result<Vec<(String, String)>, Failure> {
    db.rows(
        &format!(
            "SELECT DISTINCT repository, name FROM changes {filter} ORDER BY repository, name"
        ),
        params,
    )?
    .into_iter()
    .map(|row| Ok((row.get(0)?, row.get(1)?)))
    .collect()
}

/// Reads into `state` the counted approval of the plan `plan`, where one
/// approves it.
fn load_approval_of(db: &dyn Db, state: &mut State, plan: &str) -> Result<(), Failure> {
    for row in db.rows(
        "SELECT act_hash, seq, plan, covers FROM approvals WHERE plan = ?",
        &binds![plan],
    )? {
        let covers: String = row.get(3)?;
        state.approvals.insert(
            row.get(0)?,
            judge::Approval {
                seq: row.get(1)?,
                plan: row.get(2)?,
                covers: from_json(&covers)?,
            },
        );
    }
    Ok(())
}

fn write_note(writes: &mut Writes, note: &judge::Note) {
    writes.exec(
        "INSERT OR REPLACE INTO notes (name, claim, version, paragraph, fingerprint, words, \
         person, at, noted_in, selected, before, after, sent_in) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        binds![
            &note.name,
            &note.claim,
            &note.version,
            note.paragraph,
            &note.fingerprint,
            &note.words,
            &note.person,
            note.at,
            note.noted_in,
            note.selected
                .as_ref()
                .map(|selected| selected.words.clone()),
            note.selected
                .as_ref()
                .map(|selected| selected.before.clone()),
            note.selected
                .as_ref()
                .map(|selected| selected.after.clone()),
            note.sent_in
        ],
    );
}

/// Reads into `state` the notes `filter` selects.
fn load_notes(
    db: &dyn Db,
    state: &mut State,
    filter: &str,
    params: &[SqlValue],
) -> Result<(), Failure> {
    let rows = db.rows(
        &format!(
            "SELECT name, claim, version, paragraph, fingerprint, words, person, at, noted_in, \
             selected, before, after, sent_in FROM notes {filter}"
        ),
        params,
    )?;
    for row in rows {
        let selected: Option<String> = row.get(9)?;
        let before: Option<String> = row.get(10)?;
        let after: Option<String> = row.get(11)?;
        let note = judge::Note {
            name: row.get(0)?,
            claim: row.get(1)?,
            selected: selected.map(|words| crate::entry::Selected {
                words,
                before: before.unwrap_or_default(),
                after: after.unwrap_or_default(),
            }),
            version: row.get(2)?,
            paragraph: row.get(3)?,
            fingerprint: row.get(4)?,
            words: row.get(5)?,
            person: row.get(6)?,
            at: row.get(7)?,
            noted_in: row.get(8)?,
            sent_in: row.get(12)?,
        };
        state.notes.insert(note.name.clone(), note);
    }
    Ok(())
}

/// The claim of `state` that holds `name@version`, an entry that counts
/// named.
fn holding<'a>(state: &'a State, name: &str, version: &str) -> &'a Claim {
    state
        .holding(name, version)
        .expect("a counted entry's version is in the state")
}

/// A version that an entry proposes, read one time: its body, empty where
/// it has none or its bytes are not text, and its paragraphs, the
/// statement as paragraph 0.
pub struct Written {
    /// The body's text.
    pub body: String,
    /// The version's paragraphs.
    pub paragraphs: Vec<crate::narrative::Numbered>,
}

/// Where `entry` proposes a version, of any kind, reads it: its body from
/// `pending`, the blobs carried with it, or else from the store. It puts
/// the body's paragraphs into `state`, for the judge to check a note on
/// it. None where the entry proposes no version.
pub fn read_body_of(
    db: &dyn Db,
    state: &mut State,
    entry: &Entry,
    pending: &[Blob],
) -> Option<Written> {
    let Act::Proposed { claim, .. } = &entry.act else {
        return None;
    };
    let text = claim.body.as_ref().and_then(|body| {
        let bytes = match pending.iter().find(|blob| &blob.fingerprint == body) {
            Some(blob) => blob.bytes.clone(),
            None => blob(db, body).ok()?,
        };
        String::from_utf8(bytes).ok()
    });
    let held = text.is_some();
    let body = text.unwrap_or_default();
    let paragraphs = crate::narrative::numbered(&claim.statement, &body);
    if let (Some(fingerprint), true) = (&claim.body, held) {
        state
            .paragraphs
            .insert(fingerprint.clone(), crate::narrative::held_of(&paragraphs));
    }
    Some(Written { body, paragraphs })
}

/// Where `entry` proposes an outline with a body, reads the body's layout
/// into `state`, for the judge to check: from `carried`, the bodies given
/// with the entry, or else from the store.
pub fn read_layout(db: &dyn Db, state: &mut State, entry: &Entry, carried: &[&[u8]]) {
    state.read_layout(entry, carried);
    if let Some(body) = judge::body_of_outline(entry) {
        load_layout(db, state, body);
    }
}

/// Reads the layout of the body `fingerprint` into `state`, where the store
/// holds the body.
fn load_layout(db: &dyn Db, state: &mut State, fingerprint: &str) {
    if state.layouts.contains_key(fingerprint) {
        return;
    }
    if let Ok(bytes) = blob(db, fingerprint) {
        state.keep_layout(fingerprint, &bytes);
    }
}

/// Reads into `state` the layout of the shown version of each outline that
/// it holds.
pub(crate) fn load_layouts(db: &dyn Db, state: &mut State) {
    let bodies: Vec<String> = state
        .claims
        .values()
        .filter(|claim| claim.kind == Kind::Outline)
        .filter_map(|claim| crate::view::shown(claim)?.proposal.body.clone())
        .collect();
    for body in bodies {
        load_layout(db, state, &body);
    }
}

/// Reads the paragraphs of the body `fingerprint` into `state`, where the
/// store holds it as text; a body it does not hold has none, and a note on
/// it is refused.
fn read_paragraphs(db: &dyn Db, state: &mut State, fingerprint: &str) {
    if state.paragraphs.contains_key(fingerprint) {
        return;
    }
    if let Some(text) = blob(db, fingerprint)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
    {
        state
            .paragraphs
            .insert(fingerprint.to_owned(), crate::narrative::held(&text));
    }
}

/// Reads the paragraphs of each version with a body of each claim of
/// `state` read whole, of any kind; a claim read short has none read.
fn read_all_paragraphs(db: &dyn Db, state: &mut State) {
    let bodies: Vec<String> = state
        .claims
        .values()
        .filter(|claim| claim.whole)
        .flat_map(|claim| claim.versions.iter())
        .filter_map(|version| version.proposal.body.clone())
        .collect();
    for body in bodies {
        read_paragraphs(db, state, &body);
    }
}

fn write_judgment(writes: &mut Writes, seq: u64, judgment: &Judgment) {
    writes.exec(
        "INSERT OR REPLACE INTO judgments (seq, counted, reason) VALUES (?, ?, ?)",
        binds![seq, judgment.counted, &judgment.reason],
    );
}

fn write_repository(writes: &mut Writes, repository: &judge::Repository) {
    writes.exec(
        "INSERT OR REPLACE INTO repositories (name, remote, session, set_by, set_in) VALUES (?, ?, ?, ?, ?)",
        binds![
            &repository.name,
            &repository.remote,
            repository.session,
            &repository.set_by,
            repository.set_in
        ],
    );
}

/// The repositories the tables hold, by name.
pub fn repositories(db: &dyn Db) -> Result<Vec<judge::Repository>, Failure> {
    db.rows(
        "SELECT name, remote, session, set_by, set_in FROM repositories ORDER BY name",
        &[],
    )?
    .into_iter()
    .map(|row| {
        Ok(judge::Repository {
            name: row.get(0)?,
            remote: row.get(1)?,
            session: row.get(2)?,
            set_by: row.get(3)?,
            set_in: row.get(4)?,
        })
    })
    .collect()
}

/// Writes the person's row, and the row of each of their keys.
fn write_person(writes: &mut Writes, person: &Person) {
    writes.exec(
        "INSERT OR REPLACE INTO persons (name, owner, registered_in) VALUES (?, ?, ?)",
        binds![&person.name, person.owner, person.registered_in],
    );
    for held in &person.keys {
        write_key(writes, &person.name, held);
    }
}

/// Writes the row of the key `held` of `person`.
fn write_key(writes: &mut Writes, person: &str, held: &judge::HeldKey) {
    writes.exec(
        "INSERT OR REPLACE INTO keys (key, person, added_in, removed_in) VALUES (?, ?, ?, ?)",
        binds![
            crate::sign::key_line(&held.key),
            person,
            held.added_in,
            held.removed_in
        ],
    );
}

pub(crate) fn to_json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("a view's field is JSON")
}

/// Writes what an entry changed of `claim`, which `before` holds as it
/// was: the rows of each version that was not there, the decision of each
/// version whose decision differs, and the claim's own row and its words
/// where another version stands. A version's proposal and binding never
/// change after its entry, so a version that is as it was has no row to
/// write. It writes only a claim read whole, since a claim read short
/// holds no proposer and no whole proposal to write. Given one read
/// short, it writes nothing and fails, which stops the fold.
fn write_claim(writes: &mut Writes, before: &Before, claim: &Claim) -> Result<(), Failure> {
    if !claim.whole {
        return Err(Failure::not_run(format!(
            "the judge read {} without its proposals, and writes no row of it",
            claim.name
        )));
    }
    let term = &claim.binding.column();
    let was = before.get(&claim.key());
    if was.is_none_or(|was| was.stands_otherwise(claim)) {
        writes.exec(
            "INSERT OR REPLACE INTO claims (name, term, kind, standing) VALUES (?, ?, ?, ?)",
            binds![&claim.name, term, claim.kind.as_str(), &claim.standing],
        );
        write_search(writes, claim, term);
    }
    for version in &claim.versions {
        let decision = Decision::of(version);
        match was.and_then(|was| was.versions.get(&version.proposal.version)) {
            None => write_version(writes, claim, term, version),
            Some(held) if *held != decision => {
                writes.exec(
                    "UPDATE versions SET status = ?, decided_by = ?, decided_in = ?, reason = ? \
                     WHERE name = ? AND version = ?",
                    binds![
                        decision.status.as_str(),
                        decision.decided_by,
                        decision.decided_in,
                        decision.reason,
                        &claim.name,
                        &version.proposal.version
                    ],
                );
                if held.status == Status::Proposed && version.status != Status::Proposed {
                    writes.exec(
                        "DELETE FROM waiting WHERE name = ? AND version = ?",
                        binds![&claim.name, &version.proposal.version],
                    );
                }
            }
            Some(_) => {}
        }
    }
    Ok(())
}

/// Writes the rows of `version`, a version of `claim` that the tables
/// lack: its row of `versions`, its edges, its globs, the contexts that
/// it binds, the intents that it names and, where it waits on a person,
/// its row of `waiting`, with its author and the entry that proposed it.
fn write_version(writes: &mut Writes, claim: &Claim, term: &str, version: &Version) {
    writes.exec(
        "INSERT INTO versions (name, term, version, base, statement, scenarios, body, \
         proposer, proposed_in, status, decided_by, decided_in, reason, repositories, \
         contexts, imported, proposal, correlation) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        binds![
            &claim.name,
            term,
            &version.proposal.version,
            &version.proposal.base,
            &version.proposal.statement,
            to_json(&version.proposal.scenarios),
            &version.proposal.body,
            to_json(&version.proposer),
            version.proposed_in,
            version.status.as_str(),
            &version.decided_by,
            version.decided_in,
            &version.reason,
            to_json(&version.repositories),
            to_json(&version.contexts),
            version.imported.as_ref().map(to_json),
            to_json(&version.proposal),
            &version.correlation,
        ],
    );
    write_edges(writes, &claim.name, term, &version.proposal);
    write_scope(writes, &claim.name, term, version);
    for (position, stored) in version.proposal.intents.iter().enumerate() {
        let (intent, intent_version) = stored.split_once('@').unwrap_or((stored, ""));
        writes.exec(
            "INSERT INTO claim_intents (name, term, version, position, intent, intent_version) \
             VALUES (?, ?, ?, ?, ?, ?)",
            binds![
                &claim.name,
                term,
                &version.proposal.version,
                position,
                intent,
                intent_version
            ],
        );
    }
    if version.status == Status::Proposed {
        writes.exec(
            "INSERT INTO waiting (name, term, version, author, proposed_in) VALUES (?, ?, ?, ?, ?)",
            binds![
                &claim.name,
                term,
                &version.proposal.version,
                to_json(&version.proposer),
                version.proposed_in
            ],
        );
    }
}

/// Writes the rows of `intent`: its row of `intents` and a row of
/// `intent_versions` for each of its versions.
fn write_intent(writes: &mut Writes, intent: &Intent) {
    writes.exec(
        "DELETE FROM intent_versions WHERE name = ?",
        binds![&intent.name],
    );
    writes.exec(
        "INSERT OR REPLACE INTO intents (name, state, words, first_in, changed_in) \
         VALUES (?, ?, ?, ?, ?)",
        binds![
            &intent.name,
            intent.state.as_str(),
            &intent.words,
            intent.first_in,
            intent.changed_in
        ],
    );
    for held in &intent.versions {
        writes.exec(
            "INSERT INTO intent_versions (name, version, base, subject, body, split_from, \
             proposer, proposed_in, status, answer, answered_by, answered_in) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            binds![
                &intent.name,
                &held.intent.version,
                &held.intent.base,
                &held.intent.subject,
                &held.intent.body,
                held.intent
                    .split_from
                    .as_ref()
                    .map(|from| format!("{}@{}", from.name, from.version)),
                to_json(&held.proposer),
                held.proposed_in,
                held.status.as_str(),
                held.answer.map(IntentAnswer::as_str),
                &held.answered_by,
                held.answered_in
            ],
        );
    }
}

/// Reads into `state` the intents that `filter` selects from `intents`,
/// each with its versions and the mark done, reopen or cancel that last
/// moved it.
pub fn load_intents(
    db: &dyn Db,
    state: &mut State,
    filter: &str,
    params: &[SqlValue],
) -> Result<(), Failure> {
    let rows = db.rows(
        &format!(
            "SELECT name, state, words, first_in, changed_in FROM intents {filter} \
             ORDER BY first_in, name"
        ),
        params,
    )?;
    for row in rows {
        let name: String = row.get(0)?;
        if state.intents.contains_key(&name) {
            continue;
        }
        let named: String = row.get(1)?;
        let intent_state = IntentState::from_name(&named).ok_or_else(|| {
            Failure::not_run(format!(
                "a view could not be read: no intent's state {named}"
            ))
        })?;
        let changed_in: u64 = row.get(4)?;
        let mut intent = Intent {
            name: name.clone(),
            state: intent_state,
            words: row.get(2)?,
            first_in: row.get(3)?,
            changed_in,
            versions: Vec::new(),
            last: moved_in(db, changed_in)?,
        };
        for row in db.rows(
            "SELECT version, base, subject, body, split_from, proposer, proposed_in, status, \
             answer, answered_by, answered_in FROM intent_versions WHERE name = ? \
             ORDER BY proposed_in, version",
            &binds![&name],
        )? {
            let split_from: Option<String> = row.get(4)?;
            let proposer: String = row.get(5)?;
            let status: String = row.get(7)?;
            let answer: Option<String> = row.get(8)?;
            intent.versions.push(Held {
                intent: IntentVersion {
                    name: name.clone(),
                    version: row.get(0)?,
                    base: row.get(1)?,
                    subject: row.get(2)?,
                    body: row.get(3)?,
                    split_from: split_from.as_deref().and_then(|from| {
                        from.split_once('@').map(|(name, version)| entry::Named {
                            name: name.to_owned(),
                            version: version.to_owned(),
                        })
                    }),
                },
                proposer: from_json(&proposer)?,
                proposed_in: row.get(6)?,
                status: status_of(&status)?,
                answer: answer
                    .map(|answer| from_json(&serde_json::Value::String(answer).to_string()))
                    .transpose()?,
                answered_by: row.get(9)?,
                answered_in: row.get(10)?,
            });
        }
        state.intents.insert(name, intent);
    }
    Ok(())
}

/// The mark done, reopen or cancel of the counted entry `seq`, where it
/// is one, which a repeat of it reads.
fn moved_in(db: &dyn Db, seq: u64) -> Result<Option<Moved>, Failure> {
    let Some(row) = db.row(
        "SELECT signed FROM acts WHERE seq = ? AND counted = 1 \
         AND act IN ('intent_marked_done', 'intent_reopened', 'intent_canceled')",
        &binds![seq],
    )?
    else {
        return Ok(None);
    };
    let signed: String = row.get(0)?;
    let Ok(entry) = Entry::parse(&signed) else {
        return Ok(None);
    };
    let (Actor::Person(person), Some((_, version))) = (&entry.actor, entry.act.intent_target())
    else {
        return Ok(None);
    };
    Ok(Some(Moved {
        act: entry.act.name().to_owned(),
        person: person.clone(),
        version: version.to_owned(),
        seq,
    }))
}

/// The words of `claim` in the table `search` where it stands, which a
/// search reads.
fn write_search(writes: &mut Writes, claim: &Claim, term: &str) {
    writes.exec(
        "DELETE FROM search WHERE name = ? AND term = ?",
        binds![&claim.name, term],
    );
    let Some(version) = claim
        .standing
        .as_deref()
        .and_then(|standing| claim.version(standing))
    else {
        return;
    };
    let imported = version.imported.as_ref();
    // A relationship is found by the names of its contexts and its terms,
    // which it keeps where an imported claim keeps its section.
    let section = version
        .proposal
        .relationship
        .as_ref()
        .map(Relationship::searched)
        .or_else(|| imported.and_then(|imported| imported.section.clone()));
    writes.exec(
        "INSERT INTO search (name, term, version, legacy, statement, section, scenarios, body) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        binds![
            &claim.name,
            term,
            &version.proposal.version,
            imported.and_then(|imported| imported.legacy.as_deref()),
            &version.proposal.statement,
            section,
            to_json(&version.proposal.scenarios),
            &version.proposal.body,
        ],
    );
}

/// A row for each glob of a context version, with its repository and its
/// pattern, and a row for each context a version binds, with the version
/// of the context that the binding meant.
fn write_scope(writes: &mut Writes, name: &str, term: &str, version: &Version) {
    for (position, glob) in version.proposal.paths.iter().enumerate() {
        let (repository, pattern) = glob.split_once(':').unwrap_or(("", glob));
        writes.exec(
            "INSERT INTO paths (name, term, version, position, repository, pattern) \
             VALUES (?, ?, ?, ?, ?, ?)",
            binds![
                name,
                term,
                &version.proposal.version,
                position,
                repository,
                pattern
            ],
        );
    }
    for stored in &version.contexts {
        let (context, meant) = stored.split_once('@').unwrap_or((stored, ""));
        writes.exec(
            "INSERT INTO bindings (name, term, version, context, context_version) \
             VALUES (?, ?, ?, ?, ?)",
            binds![name, term, &version.proposal.version, context, meant],
        );
    }
}

/// A row for each edge of a version, in its order: each `source` and
/// `changes` with the claim and the version it meant, each `origin` with
/// its form and, for a file, its fingerprint, each version it supersedes,
/// and, for a relationship, each context that it `relates` and each term
/// that `crosses` it. Its base is the `base` of its
/// row in `versions`.
fn write_edges(writes: &mut Writes, name: &str, term: &str, proposal: &Proposal) {
    let cause: Vec<String> = proposal.cause.iter().cloned().collect();
    let supersedes: Vec<String> = proposal
        .supersessions()
        .iter()
        .map(|supersession| supersession.claim.clone())
        .collect();
    let related = proposal.relationship.as_ref();
    let relates: Vec<String> = related
        .map(|relationship| relationship.contexts())
        .unwrap_or_default()
        .into_iter()
        .map(str::to_owned)
        .collect();
    let crosses: Vec<String> = related
        .map(|relationship| relationship.terms.as_slice())
        .unwrap_or_default()
        .iter()
        .map(|crossing| crossing.term.clone())
        .collect();
    let insert =
        "INSERT INTO edges (name, term, version, edge, position, target_name, target_version, \
                  artifact, origin) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)";
    for (edge, edges) in [
        ("source", &proposal.source),
        ("changes", &proposal.changes),
        ("includes", &proposal.includes),
        ("narratives", &proposal.narratives),
        ("cause", &cause),
        ("supersedes", &supersedes),
        ("relates", &relates),
        ("crosses", &crosses),
    ] {
        for (position, stored) in edges.iter().enumerate() {
            let (target_name, target_version) = stored.split_once('@').unwrap_or((stored, ""));
            writes.exec(
                insert,
                binds![
                    name,
                    term,
                    &proposal.version,
                    edge,
                    position,
                    target_name,
                    target_version,
                    None::<String>,
                    None::<String>,
                ],
            );
        }
    }
    for (position, origin) in proposal.origin.iter().enumerate() {
        let artifact = match origin {
            Origin::File { fingerprint, .. } => Some(fingerprint.as_str()),
            Origin::Git { .. } | Origin::Elaboration { .. } => None,
        };
        writes.exec(
            insert,
            binds![
                name,
                term,
                &proposal.version,
                "origin",
                position,
                None::<String>,
                None::<String>,
                artifact,
                to_json(origin),
            ],
        );
    }
}

/// The name of each relationship with a version that names both contexts of
/// `pair`, as the rows `relates` of `edges` hold them, sorted.
pub(crate) fn relationships_of(db: &dyn Db, pair: &[String]) -> Result<Vec<String>, Failure> {
    let [first, second] = pair else {
        return Ok(Vec::new());
    };
    db.rows(
        "SELECT DISTINCT one.name FROM edges AS one JOIN edges AS other \
         ON other.name = one.name AND other.version = one.version AND other.edge = 'relates' \
         WHERE one.edge = 'relates' AND one.target_name = ? AND other.target_name = ? \
         ORDER BY one.name",
        &binds![first, second],
    )?
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

/// The name of each term of the context `context` with a version that waits
/// on a person, sorted.
pub(crate) fn waiting_terms_of(db: &dyn Db, context: &str) -> Result<Vec<String>, Failure> {
    db.rows(
        "SELECT DISTINCT name FROM waiting WHERE term = ? ORDER BY name",
        &binds![Binding::Context(context.to_owned()).column()],
    )?
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

/// The name of each relationship with a version that names the context
/// `context`, sorted.
pub(crate) fn relationships_with(db: &dyn Db, context: &str) -> Result<Vec<String>, Failure> {
    db.rows(
        "SELECT DISTINCT name FROM edges WHERE edge = 'relates' AND target_name = ? ORDER BY name",
        &binds![context],
    )?
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

/// Reads into `state` what the judge reads to judge an accept of a version
/// of a relationship of a claim of `names`, where one is one: each other
/// relationship of the same two contexts, whole, and the contexts, short;
/// and, where one is a term of a context, that context, short, which a move
/// to it waits for. The word's other terms are read with it, by name. A
/// claim that `state` holds stays as it is.
pub(crate) fn load_related<S: AsRef<str>>(
    db: &dyn Db,
    state: &mut State,
    names: &[S],
) -> Result<(), Failure> {
    let mut contexts = Cited::new();
    let mut related: BTreeSet<Vec<String>> = BTreeSet::new();
    for claim in names.iter().flat_map(|name| state.named(name.as_ref())) {
        contexts.extend(claim.binding.context().map(shown_of));
        related.extend(
            claim
                .versions
                .iter()
                .filter_map(|version| version.proposal.relationship.as_ref())
                .map(pair_of),
        );
    }
    load_pairs(db, state, &related)?;
    contexts.extend(related.iter().flatten().map(|name| shown_of(name)));
    contexts.retain(|(name, _)| state.named(name).is_empty());
    load_cited(db, state, &contexts)
}

/// Reads whole into `state` each relationship of the two contexts of one of
/// `pairs`.
fn load_pairs(
    db: &dyn Db,
    state: &mut State,
    pairs: &BTreeSet<Vec<String>>,
) -> Result<(), Failure> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for pair in pairs {
        names.extend(relationships_of(db, pair)?);
    }
    let names: Vec<String> = names.into_iter().collect();
    load_whole(db, state, &names)
}

/// Reads whole into `state`, of each claim of `names` that is a context,
/// each relationship with a version that names it and each accepted term
/// that binds it.
fn load_naming_contexts(
    db: &dyn Db,
    state: &mut State,
    names: &BTreeSet<String>,
) -> Result<(), Failure> {
    let mut naming: BTreeSet<String> = BTreeSet::new();
    for name in names {
        if !state
            .named(name)
            .iter()
            .any(|claim| claim.kind == Kind::Context)
        {
            continue;
        }
        naming.extend(relationships_with(db, name)?);
        for row in db.rows(
            "SELECT DISTINCT claims.name FROM bindings JOIN claims ON claims.name = bindings.name \
             AND claims.term = bindings.term AND claims.standing = bindings.version \
             WHERE bindings.context = ? AND claims.kind = 'term' ORDER BY claims.name",
            &binds![name],
        )? {
            naming.insert(row.get(0)?);
        }
    }
    let naming: Vec<String> = naming.into_iter().collect();
    load_whole(db, state, &naming)
}

/// The name of each claim with a version that supersedes a version of the
/// claim `name`, as the rows `supersedes` of `edges` hold them, sorted.
fn superseding_names(db: &dyn Db, name: &str) -> Result<Vec<String>, Failure> {
    db.rows(
        "SELECT DISTINCT name FROM edges WHERE edge = 'supersedes' AND target_name = ? \
         ORDER BY name",
        &binds![name],
    )?
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

/// The log's last entry, `(number, the tree's head there)`: `(0, the head
/// of no leaves)` for an empty log.
pub fn head_entry(db: &dyn Db) -> Result<(u64, String), Failure> {
    Ok(db
        .row(
            "SELECT number, head FROM tree ORDER BY number DESC LIMIT 1",
            &[],
        )?
        .map(|row| Ok::<_, Failure>((row.get(0)?, row.get(1)?)))
        .transpose()?
        .unwrap_or((0, crate::tree::EMPTY.to_owned())))
}

/// The tree's head at the entry numbered `seq`, where the tree holds it.
pub fn head_at(db: &dyn Db, seq: u64) -> Result<Option<String>, Failure> {
    if seq == 0 {
        return Ok(Some(crate::tree::EMPTY.to_owned()));
    }
    db.row("SELECT head FROM tree WHERE number = ?", &binds![seq])?
        .map(|row| row.get(0))
        .transpose()
}

/// The state the tables hold, built from `persons`, `claims` and
/// `versions` with no event of the log read
/// (an-agent-gets-a-repositorys-rules-from-boom-query-each-claim-attached-to-the-repositories-it-binds).
/// It is the state a replay of the log builds.
pub fn load_state(db: &dyn Db) -> Result<State, Failure> {
    let mut state = State::default();
    load_persons(db, &mut state)?;
    load_repositories(db, &mut state)?;
    load_claims(db, &mut state, "", &[])?;
    load_notes(db, &mut state, "", &[])?;
    load_acts(db, &mut state, "", &[])?;
    load_intents(db, &mut state, "", &[])?;
    for (repository, name) in change_names(db, "", &[])? {
        load_change(db, &mut state, &repository, &name)?;
    }
    read_all_paragraphs(db, &mut state);
    load_layouts(db, &mut state);
    Ok(state)
}

/// The part of the state the tables hold that `scope` names, with every
/// person and every repository, and the number that the next entry takes.
/// Read whole, the claims it names with the claims their versions
/// supersede, the claims whose versions superseded one that left force
/// and their notes, each note it names with its claim and that
/// claim's notes, each relationship of the contexts that a relationship
/// among them joins and of each pair that it names, and, where it asks,
/// each outline; then read short, the versions that it cites and those
/// that an import finds. No other claim's rows are read.
pub fn load_state_for(db: &dyn Db, scope: &Scope) -> Result<State, Failure> {
    let mut state = State::default();
    load_persons(db, &mut state)?;
    load_repositories(db, &mut state)?;
    load_scope(db, &mut state, scope)?;
    state.next = head_entry(db)?.0 + 1;
    Ok(state)
}

/// What the materializer reads to judge `entry`, whose signed part as
/// stored is `signed`: the part of the state that it names, and no more.
/// The judge reads the persons and their keys for an act of a person alone,
/// and the repositories for a repository that an owner sets and for an
/// outline with a body, whose text names repositories; the number that the
/// entry takes is its event's.
fn load_judged(db: &dyn Db, entry: &Entry, signed: &str) -> Result<State, Failure> {
    let mut state = State::default();
    if let Actor::Person(_) = &entry.actor {
        load_persons(db, &mut state)?;
    }
    if matches!(entry.act, Act::Repository { .. }) || judge::body_of_outline(entry).is_some() {
        load_repositories(db, &mut state)?;
    }
    load_scope(db, &mut state, &Scope::of([(entry, signed)]))?;
    Ok(state)
}

/// Reads into `state` what `scope` names. The claims, the versions and the
/// notes of one part are read together, however many there are.
fn load_scope(db: &dyn Db, state: &mut State, scope: &Scope) -> Result<(), Failure> {
    let names: Vec<&String> = scope.names.iter().collect();
    load_whole(db, state, &names)?;
    // The claims that their versions supersede, which an accept takes out
    // of force.
    let superseded: BTreeSet<String> = names
        .iter()
        .flat_map(|name| state.named(name))
        .flat_map(|claim| &claim.versions)
        .flat_map(|version| version.proposal.supersessions())
        .filter_map(|supersession| supersession.claim.split_once('@'))
        .map(|(target, _)| target.to_owned())
        .collect();
    let superseded: Vec<String> = superseded.into_iter().collect();
    load_whole(db, state, &superseded)?;
    // The claims whose versions superseded a claim that left force, for the
    // judge to name the one that did.
    let mut superseding: BTreeSet<String> = BTreeSet::new();
    for name in &names {
        if state.named(name).iter().any(|claim| claim.left_force()) {
            superseding.extend(superseding_names(db, name)?);
        }
    }
    let superseding: Vec<String> = superseding.into_iter().collect();
    load_whole(db, state, &superseding)?;
    load_notes_on(db, state, &names)?;
    // Each note that an answer, a send back or a send names, with the claim
    // that it is on, for the judge to read whether a round waits on its
    // version and whether a version answers it.
    let lacking: Vec<&String> = scope
        .notes
        .iter()
        .filter(|note| !state.notes.contains_key(*note))
        .collect();
    for lacking in lacking.chunks(NAMES) {
        load_notes(
            db,
            state,
            &format!("WHERE name IN ({})", marks(lacking.len())),
            &texts(lacking),
        )?;
    }
    let noted: BTreeSet<String> = lacking
        .iter()
        .filter_map(|note| state.notes.get(*note))
        .filter(|note| state.named(&note.claim).is_empty())
        .map(|note| note.claim.clone())
        .collect();
    let noted: Vec<String> = noted.into_iter().collect();
    load_whole(db, state, &noted)?;
    load_notes_on(db, state, &noted)?;
    if scope.outlines {
        load_claims(db, state, "WHERE kind = 'outline'", &[])?;
    }
    // Each relationship named with the others of its two contexts, which an
    // accept of it is judged against, once each claim named is read whole.
    load_related(db, state, &names)?;
    load_pairs(db, state, &scope.pairs)?;
    load_naming_contexts(db, state, &scope.deprecated)?;
    // What it cites, short: the judge reads of each only its claim's kind
    // and accepted version, and the columns of the version.
    let mut wanted = scope.cited.clone();
    wanted.extend(crossing_already(state, scope));
    for record in &scope.imported {
        wanted.extend(versions_from(db, record)?);
    }
    load_cited(db, state, &wanted)?;
    for (name, version) in &scope.paragraphs {
        let body = state
            .holding(name, version)
            .and_then(|claim| claim.version(version))
            .and_then(|version| version.proposal.body.clone());
        if let Some(body) = body {
            read_paragraphs(db, state, &body);
        }
    }
    let acts: Vec<&String> = scope.acts.iter().collect();
    for acts in acts.chunks(NAMES) {
        let marks = marks(acts.len());
        load_acts(
            db,
            state,
            &format!("AND acts.act_hash IN ({marks})"),
            &texts(acts),
        )?;
        // The change record of a version that an entry links, for a
        // landing to mark it landed.
        for (repository, name) in
            change_names(db, &format!("WHERE act_hash IN ({marks})"), &texts(acts))?
        {
            load_change(db, state, &repository, &name)?;
        }
    }
    for (repository, name) in &scope.changes {
        load_change(db, state, repository, name)?;
    }
    for name in &scope.intents {
        load_intents(db, state, "WHERE name = ?", &binds![name])?;
    }
    for plan in &scope.plans {
        load_approval_of(db, state, plan)?;
    }
    for number in &scope.reads {
        if let Some(head) = head_at(db, *number)? {
            state.heads.insert(*number, head);
        }
    }
    for person in &scope.signers {
        if let Some(act) = last_signed(db, person)? {
            state.signed_last.insert(person.clone(), act);
        }
    }
    Ok(())
}

/// Each version of a term that crosses a relationship of `state` between
/// the contexts of a pair of `scope`, where `scope` cites a version of the
/// same word: the judge finds by it which term of the word crosses already.
fn crossing_already(state: &State, scope: &Scope) -> Cited {
    state
        .claims
        .values()
        .filter(|claim| claim.kind == Kind::Relationship)
        .flat_map(|claim| &claim.versions)
        .filter(|version| matches!(version.status, Status::Accepted | Status::Proposed))
        .filter_map(|version| version.proposal.relationship.as_ref())
        .filter(|relationship| scope.pairs.contains(&pair_of(relationship)))
        .flat_map(|relationship| &relationship.terms)
        .filter_map(|crossing| cited(&crossing.term))
        .filter(|(term, _)| scope.cited.iter().any(|(name, _)| name == term))
        .collect()
}

/// Each version that came in from the file `from`, or with the number or
/// the id `legacy`, among which the judge finds the record that an import
/// names. SQLite looks for the two in the JSON of `imported`, as
/// [`to_json`] writes it, over the versions that came in from a file: the
/// `+` keeps it from the primary key's order, by which it walks every
/// version.
fn versions_from(
    db: &dyn Db,
    (from, legacy): &(String, Option<String>),
) -> Result<Vec<(String, String)>, Failure> {
    let from = format!("\"from\":{}", to_json(from));
    let legacy = legacy.as_ref().map_or_else(
        || from.clone(),
        |legacy| format!("\"legacy\":{}", to_json(legacy)),
    );
    db.rows(
        "SELECT name, version FROM versions WHERE imported > '' \
         AND (instr(imported, ?) > 0 OR instr(imported, ?) > 0) ORDER BY +name, +version",
        &binds![from, legacy],
    )?
    .into_iter()
    .map(|row| Ok((row.get(0)?, row.get(1)?)))
    .collect()
}

/// Reads into `state` the notes on each claim named in `names`. They are
/// read with the versions that they are on, so that LiveStore's cache of
/// reads drops this read at the next write of a version, as it drops the
/// claims' other reads. A read of the notes alone stays in that cache until
/// a note is written: one for each entry, which each later write runs
/// through, and a log of many entries then takes a time that grows as its
/// square.
pub(crate) fn load_notes_on<S: AsRef<str>>(
    db: &dyn Db,
    state: &mut State,
    names: &[S],
) -> Result<(), Failure> {
    for names in names.chunks(NAMES) {
        load_notes(
            db,
            state,
            &format!(
                "WHERE claim IN ({}) AND EXISTS (SELECT 1 FROM versions WHERE versions.name = \
                 notes.claim AND versions.version = notes.version)",
                marks(names.len())
            ),
            &texts(names),
        )?;
    }
    Ok(())
}

/// Reads whole into `state` each claim named in `names`, in one read for all
/// of them, in place of one that it holds short; none that it holds whole.
/// The tables hold a claim as it was before the entry being folded, so
/// after the judge it is for claims that the entry does not change.
pub(crate) fn load_whole<S: AsRef<str>>(
    db: &dyn Db,
    state: &mut State,
    names: &[S],
) -> Result<(), Failure> {
    let lacking: BTreeSet<&str> = names
        .iter()
        .map(AsRef::as_ref)
        .filter(|name| {
            let held = state.named(name);
            held.is_empty() || !held.iter().all(|claim| claim.whole)
        })
        .collect();
    let lacking: Vec<&str> = lacking.into_iter().collect();
    state
        .claims
        .retain(|(name, _), _| !lacking.contains(&name.as_str()));
    for names in lacking.chunks(NAMES) {
        load_claims(
            db,
            state,
            &format!("WHERE claims.name IN ({})", marks(names.len())),
            &texts(names),
        )?;
    }
    Ok(())
}

/// Gives `state` what `read`, the read of `person`'s act, is held to:
/// the tree's head that it names, `person`'s last signed act, and the
/// number its entry takes.
pub fn held_to(state: &mut State, person: &str, read: &entry::Read) {
    state
        .heads
        .insert(read.read_up_to.number, read.read_up_to.head.clone());
    match &read.signers_last_act {
        Some(act) => {
            state.signed_last.insert(person.to_owned(), act.clone());
        }
        None => {
            state.signed_last.remove(person);
        }
    }
    state.next = read.read_up_to.number + 1;
}

/// The act hash of `person`'s last signed act in the log, counted or
/// not, where they signed one, which their next signed act names.
pub fn last_signed(db: &dyn Db, person: &str) -> Result<Option<String>, Failure> {
    db.row(
        "SELECT act_hash FROM acts WHERE signer = ? ORDER BY seq DESC LIMIT 1",
        &binds![person],
    )?
    .map(|row| row.get(0))
    .transpose()
}

/// The name of each claim with a proposed version, as the tables hold it:
/// the claims that the batches that wait on a person start from.
pub fn proposed_names(db: &dyn Db) -> Result<BTreeSet<String>, Failure> {
    db.rows("SELECT DISTINCT name FROM waiting", &[])?
        .into_iter()
        .map(|row| row.get(0))
        .collect()
}

/// The name of each claim with an accepted version whose cause is
/// `cause`, `<name>@<version>`, as the tables hold it.
pub fn accepted_by_cause(db: &dyn Db, cause: &str) -> Result<Vec<String>, Failure> {
    let (name, version) = cause.split_once('@').unwrap_or((cause, ""));
    db.rows(
        "SELECT DISTINCT edges.name FROM edges JOIN versions ON versions.name = edges.name \
         AND versions.version = edges.version WHERE edges.target_name = ? \
         AND edges.target_version = ? AND edges.edge = 'cause' AND versions.status = 'accepted'",
        &binds![name, version],
    )?
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

/// A counted act that decides versions, an accept or a reject: its
/// number, its act, the person whose key signed it and its signed part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deciding {
    /// The number of its entry.
    pub seq: u64,
    /// `accepted` or `rejected`.
    pub act: String,
    /// The person whose key signed it.
    pub signer: Option<String>,
    /// Its signed part as stored.
    pub signed: String,
}

/// The rows of `acts` that decide versions: each that counted and whose
/// act is an accept or a reject.
const DECIDING: &str = "counted = 1 AND act IN ('accepted', 'rejected')";

/// Each counted accept and reject, as the tables hold it, in the order
/// of their numbers: the acts that close the batches that waited.
pub fn deciding_acts(db: &dyn Db) -> Result<Vec<Deciding>, Failure> {
    db.rows(
        &format!("SELECT seq, act, signer, signed FROM acts WHERE {DECIDING} ORDER BY seq"),
        &[],
    )?
    .into_iter()
    .map(|row| {
        Ok(Deciding {
            seq: row.get(0)?,
            act: row.get(1)?,
            signer: row.get(2)?,
            signed: row.get(3)?,
        })
    })
    .collect()
}

/// The name of each claim with a version that a counted accept or reject
/// decided, as the tables hold it.
pub fn decided_names(db: &dyn Db) -> Result<BTreeSet<String>, Failure> {
    db.rows(
        &format!(
            "SELECT DISTINCT name FROM versions WHERE decided_in IN (SELECT seq FROM acts WHERE {DECIDING})"
        ),
        &[],
    )?
    .into_iter()
    .map(|row| row.get(0))
    .collect()
}

/// What the open notes of an elaboration read: every note, with the
/// claims of any kind that the notes are on and their versions.
pub fn notes_state(db: &dyn Db) -> Result<State, Failure> {
    load_state_for(db, &notes_scope(db)?)
}

/// What the notes of every claim read: each claim that a note is on, with
/// its versions and its notes.
pub fn notes_scope(db: &dyn Db) -> Result<Scope, Failure> {
    let names = db
        .rows("SELECT DISTINCT claim FROM notes", &[])?
        .iter()
        .map(|row| row.get::<String>(0))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Scope::names(names))
}

/// What the views of a store read: each narrative, each context and each
/// outline with their versions, the layout of each outline's shown version,
/// and every note; no other claim.
pub fn view_state(db: &dyn Db) -> Result<State, Failure> {
    let mut state = State::default();
    load_claims(
        db,
        &mut state,
        "WHERE kind IN ('narrative', 'context', 'outline')",
        &[],
    )?;
    load_layouts(db, &mut state);
    load_notes(db, &mut state, "", &[])?;
    Ok(state)
}

/// What the levels of a store read: each invariant, decision, assumption,
/// term, context and narrative with their versions, and every note; no
/// act, approval, change or paragraph
/// (booms-judge-crate-gives-each-level-with-the-claims-that-bind-it).
pub fn levels_state(db: &dyn Db) -> Result<State, Failure> {
    let mut state = State::default();
    load_claims(
        db,
        &mut state,
        "WHERE kind IN ('invariant', 'decision', 'assumption', 'term', 'context', 'narrative')",
        &[],
    )?;
    load_notes(db, &mut state, "", &[])?;
    Ok(state)
}

/// The names of the repositories that the table `repositories` holds, by
/// name.
pub fn repository_names(db: &dyn Db) -> Result<Vec<String>, Failure> {
    db.rows("SELECT name FROM repositories ORDER BY name", &[])?
        .into_iter()
        .map(|row| row.get(0))
        .collect()
}

/// Reads into `state` every person with each key that they held, in one
/// read.
fn load_persons(db: &dyn Db, state: &mut State) -> Result<(), Failure> {
    let mut first: Option<(u64, String)> = None;
    for row in db.rows(
        "SELECT persons.name AS name, persons.owner AS owner, \
         persons.registered_in AS registered_in, keys.key AS key, keys.added_in AS added_in, \
         keys.removed_in AS removed_in \
         FROM persons LEFT JOIN keys ON keys.person = persons.name ORDER BY keys.added_in",
        &[],
    )? {
        let name: String = row.get(0)?;
        let registered_in: u64 = row.get(2)?;
        if first.as_ref().is_none_or(|(seq, _)| registered_in < *seq) {
            first = Some((registered_in, name.clone()));
        }
        let owner: bool = row.get(1)?;
        let person = state.persons.entry(name.clone()).or_insert_with(|| Person {
            name,
            keys: Vec::new(),
            owner,
            registered_in,
        });
        let Some(key) = row.get::<Option<String>>(3)? else {
            continue;
        };
        person.keys.push(judge::HeldKey {
            key: ssh_key::PublicKey::from_openssh(&key)
                .map_err(|error| Failure::not_run(format!("a view could not be read: {error}")))?,
            added_in: row.get(4)?,
            removed_in: row.get(5)?,
        });
    }
    state.first_owner = first.map(|(_, name)| name);
    Ok(())
}

/// Reads into `state` every repository that the store registers.
fn load_repositories(db: &dyn Db, state: &mut State) -> Result<(), Failure> {
    for repository in repositories(db)? {
        state
            .repositories
            .insert(repository.name.clone(), repository);
    }
    Ok(())
}

/// The columns of a claim, then those of one of its versions, read whole,
/// which [`claim_of`] and [`whole_version`] read. Each has a name of its
/// own, since a JavaScript host gives a row as an object of its columns.
const WHOLE: &str = "claims.name AS name, claims.term AS term, claims.kind AS kind, \
     claims.standing AS standing, versions.proposed_in AS proposed_in, \
     versions.status AS status, versions.decided_by AS decided_by, \
     versions.decided_in AS decided_in, versions.reason AS reason, \
     versions.repositories AS repositories, versions.contexts AS contexts, \
     versions.imported AS imported, versions.correlation AS correlation, \
     versions.proposer AS proposer, versions.proposal AS proposal";

/// The same columns of a claim and of one of its versions, read short: each
/// column of `versions` but `proposer` and `proposal`, the last five in
/// their place.
const SHORT: &str = "claims.name AS name, claims.term AS term, claims.kind AS kind, \
     claims.standing AS standing, versions.proposed_in AS proposed_in, \
     versions.status AS status, versions.decided_by AS decided_by, \
     versions.decided_in AS decided_in, versions.reason AS reason, \
     versions.repositories AS repositories, versions.contexts AS contexts, \
     versions.imported AS imported, versions.correlation AS correlation, \
     versions.version AS version, versions.base AS base, \
     versions.statement AS statement, versions.scenarios AS scenarios, versions.body AS body";

/// Reads into `state` the claims `filter` selects from `claims`, whole, each
/// with its versions, its proposers and its proposals, in the order
/// proposed; with `standing IS NOT NULL` in the filter, each one's accepted
/// version alone. One read gives the claims and their versions, and a column
/// that both tables have needs its table's name in `filter`. A claim that
/// `state` holds already is passed over, read as it was.
pub fn load_claims(
    db: &dyn Db,
    state: &mut State,
    filter: &str,
    params: &[SqlValue],
) -> Result<(), Failure> {
    let accepted_only = if filter.contains("standing IS NOT NULL") {
        "AND versions.version = claims.standing"
    } else {
        ""
    };
    let rows = db.rows(
        &format!(
            "SELECT {WHOLE} FROM claims LEFT JOIN versions ON versions.name = claims.name \
             AND versions.term = claims.term {accepted_only} {filter} \
             ORDER BY claims.name, claims.term, versions.proposed_in"
        ),
        params,
    )?;
    let mut read: BTreeMap<judge::Key, Claim> = BTreeMap::new();
    let mut versions = 0;
    for row in rows {
        let (key, claim) = claim_of(&row, true)?;
        if state.claims.contains_key(&key) {
            continue;
        }
        let claim = read.entry(key).or_insert(claim);
        if row.get::<Option<u64>>(4)?.is_some() {
            let proposal: String = row.get(14)?;
            let proposer: String = row.get(13)?;
            let version = version_of(&row, from_json(&proposal)?, from_json(&proposer)?)?;
            claim.versions.push(version);
            versions += 1;
        }
    }
    VERSIONS_READ.with(|read| read.set(read.get() + versions));
    state.claims.extend(read);
    Ok(())
}

/// Reads short into `state` each version of `cited`, in one read for all of
/// them: its claim's kind and accepted version, and the version itself from
/// the columns of `versions` but `proposer` and `proposal`; and, of a
/// context, its shown version too, the accepted one or else the newest,
/// whose repositories say where a claim that binds it belongs. A claim is
/// there though it has no such version. The version's proposal holds the
/// claim's name and kind and the version's version, base, statement,
/// scenarios and body, and no other part, and its proposer is an agent with
/// no provenance
/// (booms-judge-reads-a-claim-that-an-event-only-cites-without-its-proposals).
/// A name that `state` holds whole stays as it is, and one that it holds
/// short gains the versions that it lacks.
pub(crate) fn load_cited(db: &dyn Db, state: &mut State, cited: &Cited) -> Result<(), Failure> {
    let lacking: Vec<(String, String)> = cited
        .iter()
        .filter(|(name, version)| {
            state.holding(name, version).is_none()
                && !state.named(name).iter().any(|claim| claim.whole)
        })
        .cloned()
        .collect();
    let mut versions = 0;
    for lacking in lacking.chunks(NAMES) {
        let (values, binds) = pairs(lacking);
        let rows = db.rows(
            &format!(
                "SELECT {SHORT} FROM (VALUES {values}) AS cited \
                 CROSS JOIN claims ON claims.name = cited.column1 \
                 LEFT JOIN versions ON versions.name = claims.name \
                 AND versions.term = claims.term \
                 AND versions.version IN (cited.column2, CASE WHEN claims.kind = 'context' \
                 THEN COALESCE(claims.standing, (SELECT newest.version \
                 FROM versions AS newest WHERE newest.name = claims.name \
                 AND newest.term = claims.term ORDER BY newest.proposed_in DESC LIMIT 1)) END)"
            ),
            &binds,
        )?;
        for row in rows {
            let (key, claim) = claim_of(&row, false)?;
            let claim = state.claims.entry(key).or_insert(claim);
            let Some(version) = row.get::<Option<String>>(13)? else {
                continue;
            };
            versions += 1;
            if claim.version(&version).is_some() {
                continue;
            }
            let found = version_of(
                &row,
                short_proposal(&row, claim, version)?,
                Actor::Agent {
                    provenance: String::new(),
                },
            )?;
            let at = claim
                .versions
                .partition_point(|held| held.proposed_in < found.proposed_in);
            claim.versions.insert(at, found);
        }
    }
    VERSIONS_READ.with(|read| read.set(read.get() + versions));
    Ok(())
}

/// The claim that the first columns of [`WHOLE`] and of [`SHORT`] in `row`
/// give, with no version yet, and its key.
fn claim_of(row: &Row, whole: bool) -> Result<(judge::Key, Claim), Failure> {
    let name: String = row.get(0)?;
    let term: String = row.get(1)?;
    let binding = Binding::read(&term);
    Ok((
        judge::key(&name, Some(&binding)),
        Claim {
            name,
            kind: kind_of(row.get(2)?)?,
            binding,
            standing: row.get(3)?,
            versions: Vec::new(),
            whole,
        },
    ))
}

/// The version of `proposal` by `proposer` that the columns that [`WHOLE`]
/// and [`SHORT`] share give in `row`.
fn version_of(row: &Row, proposal: Proposal, proposer: Actor) -> Result<Version, Failure> {
    let status: String = row.get(5)?;
    let repositories: String = row.get(9)?;
    let contexts: String = row.get(10)?;
    let imported: Option<String> = row.get(11)?;
    Ok(Version {
        proposal,
        repositories: from_json(&repositories)?,
        contexts: from_json(&contexts)?,
        proposer,
        proposed_in: row.get(4)?,
        status: status_of(&status)?,
        decided_by: row.get(6)?,
        decided_in: row.get(7)?,
        reason: row.get(8)?,
        imported: imported.as_deref().map(from_json).transpose()?,
        correlation: row.get(12)?,
    })
}

/// The proposal of `version` of `claim` that the last columns of [`SHORT`]
/// in `row` give.
fn short_proposal(row: &Row, claim: &Claim, version: String) -> Result<Proposal, Failure> {
    let scenarios: String = row.get(16)?;
    Ok(Proposal {
        name: claim.name.clone(),
        kind: claim.kind,
        version,
        base: row.get(14)?,
        statement: row.get(15)?,
        scenarios: from_json(&scenarios)?,
        body: row.get(17)?,
        images: Vec::new(),
        replaces: Vec::new(),
        paths: Vec::new(),
        history: None,
        source: Vec::new(),
        changes: Vec::new(),
        origin: Vec::new(),
        includes: Vec::new(),
        answers: Vec::new(),
        view: None,
        narratives: Vec::new(),
        cause: None,
        supersedes: None,
        intents: Vec::new(),
        relationship: None,
        testing_tier: None,
        planning_tier: None,
    })
}

/// The kind that a column names `name`.
pub(crate) fn kind_of(name: String) -> Result<Kind, Failure> {
    serde_json::from_value(serde_json::Value::String(name))
        .map_err(|error| Failure::not_run(format!("a view could not be read: {error}")))
}

/// The status that a column names `name`.
pub(crate) fn status_of(name: &str) -> Result<Status, Failure> {
    Status::from_name(name)
        .ok_or_else(|| Failure::not_run(format!("a view could not be read: no status {name}")))
}

/// The value that `text`, the JSON that a column holds, gives as `T`.
pub fn from_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, Failure> {
    serde_json::from_str(text)
        .map_err(|error| Failure::not_run(format!("a view could not be read: {error}")))
}

/// The bytes of the blob named `fingerprint`, checked against it: not
/// run where they do not hash to it, or there are none.
pub fn blob(db: &dyn Db, fingerprint: &str) -> Result<Vec<u8>, Failure> {
    use base64::Engine as _;
    let kept: Option<String> = db
        .row(
            "SELECT bytes FROM blobs WHERE fingerprint = ?",
            &binds![fingerprint],
        )?
        .map(|row| row.get(0))
        .transpose()?;
    let bytes = kept.map(|kept| base64::engine::general_purpose::STANDARD.decode(kept));
    match bytes {
        Some(Ok(bytes)) if crate::sha256_hex(&bytes) == fingerprint => Ok(bytes),
        Some(_) => Err(Failure::not_run(format!(
            "the blob {fingerprint} is unreadable: its bytes no longer match its fingerprint"
        ))),
        None => Err(Failure::not_run(format!(
            "the blob {fingerprint} is unreadable: the store does not hold it"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::Named;
    use crate::memory::Memory;

    /// A version of `name` held by the store.
    #[allow(clippy::too_many_arguments)]
    fn held(
        name: &str,
        subject: &str,
        base: Option<&str>,
        proposer: Actor,
        proposed_in: u64,
        status: Status,
        answer: Option<(IntentAnswer, &str, u64)>,
        split_from: Option<Named>,
    ) -> Held {
        Held {
            intent: crate::intent::version(
                name,
                base.map(str::to_owned),
                subject,
                proposed_in.is_multiple_of(2).then(|| "b".repeat(64)),
                split_from,
            ),
            proposer,
            proposed_in,
            status,
            answer: answer.map(|(answer, _, _)| answer),
            answered_by: answer.map(|(_, person, _)| person.to_owned()),
            answered_in: answer.map(|(_, _, seq)| seq),
        }
    }

    fn agent() -> Actor {
        Actor::Agent {
            provenance: "run-1".to_owned(),
        }
    }

    fn ada() -> Actor {
        Actor::Person("ada".to_owned())
    }

    /// An intent of each state, as the judge holds it.
    fn intents() -> Vec<Intent> {
        let proposed = held(
            "a-proposed-one",
            "A proposed one.",
            None,
            agent(),
            2,
            Status::Proposed,
            None,
            None,
        );
        let first = held(
            "an-intent-in-progress",
            "One in progress.",
            None,
            agent(),
            3,
            Status::Superseded,
            None,
            None,
        );
        let second = held(
            "an-intent-in-progress",
            "One in progress, sharper.",
            Some(&first.intent.version),
            agent(),
            4,
            Status::Accepted,
            Some((IntentAnswer::Accept, "ada", 5)),
            None,
        );
        let done = held(
            "a-done-one",
            "A done one.",
            None,
            ada(),
            6,
            Status::Accepted,
            None,
            None,
        );
        let canceled = held(
            "a-canceled-one",
            "A canceled one.",
            None,
            ada(),
            8,
            Status::Accepted,
            None,
            None,
        );
        let rejected = held(
            "a-rejected-one",
            "A rejected one.",
            None,
            agent(),
            10,
            Status::Rejected,
            Some((IntentAnswer::Reject, "bo", 11)),
            None,
        );
        let split = held(
            "a-split-one",
            "A split one.",
            None,
            agent(),
            12,
            Status::Rejected,
            Some((IntentAnswer::Split, "ada", 13)),
            None,
        );
        let half = held(
            "a-half",
            "A half.",
            None,
            ada(),
            13,
            Status::Proposed,
            None,
            Some(Named {
                name: "a-split-one".to_owned(),
                version: split.intent.version.clone(),
            }),
        );
        let intent = |name: &str,
                      state,
                      words: Option<&Held>,
                      first_in,
                      changed_in,
                      versions: Vec<Held>,
                      last| Intent {
            name: name.to_owned(),
            state,
            words: words.map(|held| held.intent.version.clone()),
            first_in,
            changed_in,
            versions,
            last,
        };
        let moved = |act: &str, held: &Held, seq| Moved {
            act: act.to_owned(),
            person: "ada".to_owned(),
            version: held.intent.version.clone(),
            seq,
        };
        vec![
            intent(
                "a-proposed-one",
                IntentState::Proposed,
                None,
                2,
                2,
                vec![proposed],
                None,
            ),
            intent(
                "an-intent-in-progress",
                IntentState::InProgress,
                Some(&second),
                3,
                5,
                vec![first, second.clone()],
                None,
            ),
            intent(
                "a-done-one",
                IntentState::Done,
                Some(&done),
                6,
                7,
                vec![done.clone()],
                Some(moved("intent_marked_done", &done, 7)),
            ),
            intent(
                "a-canceled-one",
                IntentState::Canceled,
                Some(&canceled),
                8,
                9,
                vec![canceled.clone()],
                Some(moved("intent_canceled", &canceled, 9)),
            ),
            intent(
                "a-rejected-one",
                IntentState::Rejected,
                None,
                10,
                11,
                vec![rejected],
                None,
            ),
            intent(
                "a-split-one",
                IntentState::Split,
                None,
                12,
                13,
                vec![split],
                None,
            ),
            intent(
                "a-half",
                IntentState::Proposed,
                None,
                13,
                13,
                vec![half],
                None,
            ),
        ]
    }

    /// One intent of each state, with its versions, written to the
    /// tables and read back, the mark done and the cancel that last moved
    /// two of them read from their counted acts.
    #[test]
    fn the_intents_read_back() {
        let db = Memory::new();
        let mut writes = Writes::default();
        let written = intents();
        for intent in &written {
            write_intent(&mut writes, intent);
            if let Some(last) = &intent.last {
                let entry = Entry {
                    at: 1_763_424_600,
                    rules: crate::judge::INTENTS,
                    actor: ada(),
                    read: None,
                    act: if last.act == "intent_marked_done" {
                        Act::IntentMarkedDone {
                            name: intent.name.clone(),
                            version: last.version.clone(),
                        }
                    } else {
                        Act::IntentCanceled {
                            name: intent.name.clone(),
                            version: last.version.clone(),
                        }
                    },
                };
                write_act(
                    &mut writes,
                    last.seq,
                    &entry.signed_part(),
                    Some(&entry),
                    true,
                    Some("ada"),
                    None,
                );
            }
        }
        db.run(&writes.0);
        let states: Vec<String> = db
            .rows("SELECT state FROM intents ORDER BY first_in, name", &[])
            .unwrap()
            .into_iter()
            .map(|row| row.get(0).unwrap())
            .collect();
        assert_eq!(
            states,
            [
                "proposed",
                "in_progress",
                "done",
                "canceled",
                "rejected",
                "split",
                "proposed"
            ]
        );
        let mut state = State::default();
        load_intents(&db, &mut state, "", &[]).unwrap();
        assert_eq!(state.intents.len(), written.len());
        for intent in &written {
            assert_eq!(
                state.intents.get(&intent.name),
                Some(intent),
                "{}",
                intent.name
            );
        }
        let mut one = State::default();
        load_intents(&db, &mut one, "WHERE name = ?", &binds!["a-done-one"]).unwrap();
        assert_eq!(one.intents.keys().collect::<Vec<_>>(), ["a-done-one"]);
    }

    /// A version with a correlation id and one with none, each written by
    /// the materializer, keep it whether the judge reads the claim whole or
    /// short.
    #[test]
    fn a_version_keeps_its_correlation_id() {
        let db = Memory::new();
        let mut cited = Cited::new();
        let written = [
            ("money-has-currency", Some("Refunds, round 2")),
            ("prices-in-cents", None),
        ];
        for (number, (name, correlation)) in (1..).zip(written) {
            let claim = Proposal::new(
                Kind::Invariant,
                name,
                "An amount names its currency.",
                Vec::new(),
                None,
                None,
                None,
            );
            cited.insert((name.to_owned(), claim.version.clone()));
            let entry = Entry {
                at: 1_763_424_600,
                rules: crate::judge::RULES,
                actor: agent(),
                read: None,
                act: Act::Proposed {
                    claim: Box::new(claim),
                    imported: None,
                    attach: None,
                    correlation: correlation.map(str::to_owned),
                },
            };
            let made = Event::of(&entry.signed_part(), None, &[]);
            let event = Logged {
                number,
                parent: number - 1,
                name: made.name.clone(),
                client: "a-client".to_owned(),
                session: "a-session".to_owned(),
                args: made.args(),
            };
            db.run(&crate::ledger::materialize(&event, &db).unwrap());
        }
        let mut whole = State::default();
        load_claims(&db, &mut whole, "", &[]).unwrap();
        let mut short = State::default();
        load_cited(&db, &mut short, &cited).unwrap();
        for state in [&whole, &short] {
            for (name, correlation) in written {
                let claims = state.named(name);
                assert_eq!(claims.len(), 1, "{name}");
                assert_eq!(claims[0].versions.len(), 1, "{name}");
                assert_eq!(
                    claims[0].versions[0].correlation.as_deref(),
                    correlation,
                    "{name}"
                );
            }
        }
        assert!(whole.named("prices-in-cents")[0].whole);
        assert!(!short.named("prices-in-cents")[0].whole);
    }

    /// Two events with one signed part of another tool, which holds a field
    /// that the judge does not know: the first counts, and the second is
    /// found as its repeat by the bytes that the log holds.
    #[test]
    fn another_tools_entry_is_found_by_its_signed_part_as_written() {
        let entry = Entry {
            at: 1_763_424_600,
            rules: crate::judge::RULES,
            actor: agent(),
            read: None,
            act: Act::Other {
                act: "sluice.landed".to_owned(),
                links: Vec::new(),
                content: r#"{"revision":"abc"}"#.to_owned(),
            },
        };
        let written = entry.signed_part();
        let signed = written.replace(r#""content":"#, r#""seen_on":"a page","content":"#);
        assert_ne!(signed, written);
        let made = Event::of(&signed, None, &[]);
        assert_eq!(made.name, "v1.Appended");
        let db = Memory::new();
        for number in 1..=2 {
            let event = Logged {
                number,
                parent: number - 1,
                name: made.name.clone(),
                client: "a-client".to_owned(),
                session: "a-session".to_owned(),
                args: made.args(),
            };
            db.run(&crate::ledger::materialize(&event, &db).unwrap());
        }
        let judged: Vec<(bool, Option<String>)> = db
            .rows("SELECT counted, reason FROM judgments ORDER BY seq", &[])
            .unwrap()
            .into_iter()
            .map(|row| (row.get(0).unwrap(), row.get(1).unwrap()))
            .collect();
        assert_eq!(judged[0], (true, None));
        assert!(!judged[1].0, "{judged:?}");
        let why = judged[1].1.as_deref().unwrap();
        assert_eq!(why, "repeats entry 1");
    }
}
