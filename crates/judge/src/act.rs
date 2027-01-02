//! The signed part of a person's act on one batch that waits, or on several
//! in one entry: their accept, their send back with the notes that it
//! leaves open, or their drop; and
//! of a person's act on an intent: their accept, reject or split of a
//! version that waits, their mark done, reopen or cancel, or a new intent
//! of their own (what-a-member-makes-is-approved-by-their-act). Each is
//! written from the store's tables alone, judged as the act of a key that
//! the person holds, with the bytes that their signature signs over it.
//! It writes too the signed part of a person's note on a paragraph, which
//! no key signs, so it gives no bytes for one
//! (a-note-takes-no-touch-and-the-end-of-a-round-takes-one).
//! The machine and the page write one signed part for one act through it,
//! so no other language holds a copy of what a person signs
//! (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch;
//! a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop;
//! a-person-accepts-rejects-or-splits-an-intents-version;
//! an-intent-is-proposed-in-progress-done-or-canceled). It gives
//! too the author of each version that a person's accept or reject names,
//! so the cloud's typed method refuses a member's act on their own
//! proposal with no copy of the judge
//! (a-boom-record-is-accepted-only-by-a-member-who-may-accept-it).

use crate::batch::{self, Batch, Beside, Named, RestsOnClosed, Shape, Together, Waiting};
use crate::binds;
use crate::db::Db;
use crate::entry::{self, Act, Actor, Entry, IntentAnswer, IntentVersion, Round};
use crate::intent;
use crate::judge::{self, Note, Proof, State, Status, Verdict};
use crate::narrative;
use crate::notes::Shown;
use crate::sign;
use crate::tables::{self, Scope};
use crate::Failure;

/// How a person's act ends their round on a batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The accept of each proposed version that the batch takes.
    Accept,
    /// The reject of each of them, naming each note that it leaves open.
    SendBack,
    /// The reject of each of them, naming no note.
    Drop,
}

impl Ending {
    /// The ending in the words of a reject's `round`: `accept`,
    /// `send_back` or `drop`.
    pub fn as_str(self) -> &'static str {
        match self {
            Ending::Accept => "accept",
            Ending::SendBack => "send_back",
            Ending::Drop => "drop",
        }
    }
}

/// What a person's act names: a batch by its head, or an elaboration's by
/// its correlation id, since its head can change while it waits; or one
/// version that waits, alone, whatever batch it waits in, since a batch
/// groups the answers and never binds them together
/// (the-book-and-the-drawer-take-notes-and-send-them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Head {
    /// The batch that a version heads.
    Version {
        /// The claim of the batch's head, as the batches that wait give it.
        claim: String,
        /// The version of the batch's head.
        version: String,
        /// The batch's shape, which tells apart the two batches that one
        /// version heads as a narrative and as a cause; with none, the first
        /// that waits.
        shape: Option<Shape>,
    },
    /// The elaboration's batch of a correlation id, or the one version of
    /// the id that still waits, with what goes with it alone
    /// ([`Waiting::left_of`]).
    Correlation(String),
    /// One version that waits, with what goes with it alone
    /// ([`Waiting::alone`]); the others of its batch go on waiting.
    Alone {
        /// The version's claim.
        claim: String,
        /// The version.
        version: String,
    },
}

impl Head {
    /// The first batch that waits headed by `claim@version`.
    pub fn of(claim: impl Into<String>, version: impl Into<String>) -> Head {
        Head::Version {
            claim: claim.into(),
            version: version.into(),
            shape: None,
        }
    }

    /// The version `claim@version` alone.
    pub fn alone(claim: impl Into<String>, version: impl Into<String>) -> Head {
        Head::Alone {
            claim: claim.into(),
            version: version.into(),
        }
    }

    /// Whether it names `batch`, one of those that wait; a version alone
    /// names none.
    pub(crate) fn names(&self, batch: &Batch) -> bool {
        match self {
            Head::Version {
                claim,
                version,
                shape,
            } => {
                batch.head.name == *claim
                    && batch.head.version == *version
                    && shape.is_none_or(|shape| batch.shape == shape)
            }
            Head::Correlation(id) => batch.elaboration() == Some(id),
            Head::Alone { .. } => false,
        }
    }

    /// The batch in the words of a refusal.
    fn words(&self) -> String {
        match self {
            Head::Version { claim, version, .. } | Head::Alone { claim, version } => {
                format!("{claim}@{version}")
            }
            Head::Correlation(id) => id.clone(),
        }
    }
}

/// The act that a person asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// How it ends the round.
    pub ending: Ending,
    /// Each batch, and each version alone, that it answers, in the order
    /// that its entry names their versions: all of them in one entry, or
    /// none.
    pub batches: Vec<Head>,
    /// The person who acts.
    pub person: String,
    /// When they act, in seconds since the Unix epoch.
    pub at: u64,
    /// The number of the newest event that the host's store had fixed,
    /// which the act names as how far its person had read.
    pub fixed: u64,
    /// The reason of a send back or a drop; empty where it gives none.
    pub reason: String,
}

/// The act written: its entry, its signed part as written, the bytes that
/// a signature signs over it, the versions that it takes, the notes that a
/// send back names, and what its person reads before their key signs: what
/// goes with the versions that they named, what goes on waiting, and what
/// an accepted version rests on that is closed, each with why
/// (the-book-and-the-drawer-take-notes-and-send-them).
#[derive(Debug, Clone)]
pub struct Written {
    /// The entry.
    pub entry: Entry,
    /// The entry's signed part, as written.
    pub signed: String,
    /// The bytes that a person's signature signs over `signed`
    /// ([`sign::signed_data`]).
    pub signed_data: Vec<u8>,
    /// Each proposed version that the act takes, in its order.
    pub takes: Vec<Named>,
    /// Of `takes`, each version that the act's batches do not name
    /// themselves, with why the act takes it.
    pub goes_with: Vec<Beside>,
    /// Each version that goes on waiting though the act touches it: a
    /// narrative that an accept leaves out, since it includes a closed
    /// version, a version that only that narrative brought into the batch, or
    /// a narrative that includes a version that a reject takes.
    pub remains: Vec<Beside>,
    /// Each source or cause of an accepted version that is closed.
    pub rests_on_closed: Vec<RestsOnClosed>,
    /// The notes that a send back names, in the order written; none for
    /// an accept or a drop.
    pub notes: Vec<Shown>,
}

impl Written {
    /// The notes that the act names on the version `taken` of `takes`, so
    /// that a page shows them before the key signs: each note of its claim,
    /// also one on another version of the claim. Where the act takes several
    /// versions of one claim, each note is given one time, at its own version,
    /// else at the first.
    pub fn notes_at(&self, taken: &Named) -> Vec<&Shown> {
        let holds = |note: &Note| {
            let mut of_claim = self.takes.iter().filter(|named| named.name == note.claim);
            of_claim
                .clone()
                .find(|named| named.version == note.version)
                .or_else(|| of_claim.next())
        };
        self.notes
            .iter()
            .filter(|shown| holds(&shown.note) == Some(taken))
            .collect()
    }
}

/// The act `asked` of its person on each batch that waits that it names,
/// one entry for all of them, written from the tables on `db` and judged
/// as the act of a key that the person holds, before any key signs it.
/// The entry names each version of the batches one time, in their order,
/// and a send back each note that it leaves open. Refused, saying why,
/// where the store registers no such person, it names no batch or one
/// twice, no batch that waits is headed by a version that it names, no
/// version that waits carries a correlation id that it names, Boom
/// refuses the accept of the batches, the store's tree holds no head at
/// `fixed`, the judge refuses the entry, an accept takes a version alone
/// and not one that it rests on and that waits ([`Waiting::rests_on`]), or the person had not read a
/// version that it takes ([`had_read`]). An act on several batches writes
/// nothing where one of them is refused, and the refusal starts with that
/// batch, `the batch of <claim>@<version>`, or of an elaboration's
/// correlation id. Not run where the tables
/// stopped.
pub fn written(db: &dyn Db, asked: &Asked) -> Result<Written, Failure> {
    goes_on(db)?;
    let person = asked.person.as_str();
    registered(db, person)?;
    let waiting = batch::waiting(db, Some(person))?;
    let alone: Vec<Option<Batch>> = asked
        .batches
        .iter()
        .map(|head| match head {
            Head::Alone { claim, version } => waiting.alone(claim, version, asked.ending),
            Head::Correlation(id) => waiting.left_of(id, asked.ending),
            Head::Version { .. } => None,
        })
        .collect();
    let picked = picked(db, &waiting, &asked.batches, &alone)?;
    if asked.ending == Ending::Accept {
        accepted_whole(&waiting, &picked)?;
    }
    let together = Together {
        taken: picked,
        left_out: Vec::new(),
    };
    let takes: Vec<Named> = match asked.ending {
        Ending::Accept => together.versions().into_iter().cloned().collect(),
        Ending::SendBack => sent_back(&waiting, &together.taken),
        Ending::Drop => every(&together.taken),
    };
    let read = read_up_to(db, person, asked.fixed)?;
    let mut state = tables::load_state_for(
        db,
        &Scope::names(takes.iter().map(|named| named.name.clone())),
    )?;
    tables::held_to(&mut state, person, &read);
    let versions: Vec<entry::Named> = takes.iter().map(Named::entry).collect();
    let (remains, rests_on_closed) = if asked.ending == Ending::Accept {
        // What is left of an elaboration is judged as a batch named whole.
        let one_by_one: Vec<&Batch> = asked
            .batches
            .iter()
            .zip(&together.taken)
            .filter(|(head, _)| matches!(head, Head::Alone { .. }))
            .map(|(_, batch)| *batch)
            .collect();
        with_what_it_rests_on(&waiting, &one_by_one, asked.batches.len() > 1, &versions)?;
        let left = together.taken.iter().flat_map(|batch| batch.remains());
        let remains = batch::still_waiting(left, &versions);
        (remains, batch::rests_on_closed(db, &versions)?)
    } else {
        (waiting.left_by_reject(&versions), Vec::new())
    };
    let goes_with = waiting.goes_with(&asked.batches, asked.ending, &takes);
    let mut notes: Vec<Shown> = Vec::new();
    let act = match asked.ending {
        Ending::Accept => Act::Accepted { versions },
        Ending::SendBack => {
            notes = state
                .left_open(&versions)
                .into_iter()
                .map(|note| Shown::of(&state, note))
                .collect();
            Act::Rejected {
                versions,
                reason: asked.reason.clone(),
                round: Some(Round::SendBack {
                    notes: notes.iter().map(|shown| shown.note.name.clone()).collect(),
                }),
            }
        }
        Ending::Drop => Act::Rejected {
            versions,
            reason: asked.reason.clone(),
            round: Some(Round::Drop),
        },
    };
    let entry = Entry {
        at: asked.at,
        rules: judge::RULES,
        actor: Actor::Person(person.to_owned()),
        read: Some(read),
        act,
    };
    let signed = entry.signed_part();
    if let Verdict::Repeats(seq) = judged(&state, &entry, &signed, person)? {
        return Err(repeated(seq));
    }
    had_read_each(&state, &entry, &waiting, asked.ending, &together.taken)?;
    let signed_data = sign::signed_data(signed.as_bytes());
    Ok(Written {
        entry,
        signed,
        signed_data,
        takes,
        goes_with,
        remains,
        rests_on_closed,
        notes,
    })
}

/// What a send back of `batches` takes: each proposed version of them, then
/// each other waiting narrative that includes one, in the order proposed, as
/// `boom reject --send-back` takes them
/// (the-book-and-the-drawer-take-notes-and-send-them).
fn sent_back(waiting: &Waiting, batches: &[&Batch]) -> Vec<Named> {
    let mut takes = every(batches);
    let versions: Vec<entry::Named> = takes.iter().map(Named::entry).collect();
    let narratives = waiting.left_by_reject(&versions);
    takes.extend(narratives.into_iter().map(|narrative| narrative.named));
    takes
}

/// Each proposed version of `batches`, one time, in their order: what a
/// drop of them takes.
fn every(batches: &[&Batch]) -> Vec<Named> {
    let mut every: Vec<Named> = Vec::new();
    for named in batches.iter().flat_map(|batch| &batch.takes.versions) {
        if !every.contains(named) {
            every.push(named.clone());
        }
    }
    every
}

/// The batches that `heads` name, in their order: one of `waiting`, or, for
/// a version alone and for the one version left of a correlation id, the
/// one of `alone` at its place. Refused
/// where `heads` is empty, names a batch twice, or names one that waits no
/// more; where it names several, that refusal says what became of the
/// version.
fn picked<'a>(
    db: &dyn Db,
    waiting: &'a Waiting,
    heads: &[Head],
    alone: &'a [Option<Batch>],
) -> Result<Vec<&'a Batch>, Failure> {
    if heads.is_empty() {
        return Err(Failure::refused(
            "an act names a batch: this one names none",
        ));
    }
    let mut picked: Vec<&Batch> = Vec::with_capacity(heads.len());
    for (at, head) in heads.iter().enumerate() {
        let found = alone[at]
            .as_ref()
            .or_else(|| waiting.batches.iter().find(|batch| head.names(batch)));
        let Some(batch) = found else {
            return Err(Failure::refused(match head {
                Head::Version { claim, version, .. } => {
                    let became = if heads.len() > 1 {
                        became(db, claim, version)?
                    } else {
                        String::new()
                    };
                    format!("the batch of {claim}@{version} waits no more{became}")
                }
                Head::Alone { claim, version } => format!(
                    "the batch of {claim}@{version} waits no more{}",
                    became(db, claim, version)?
                ),
                Head::Correlation(id) => format!(
                    "the batch of {id} does not wait: no proposed version carries that correlation id"
                ),
            }));
        };
        if heads[..at].contains(head) || picked.iter().any(|before| std::ptr::eq(*before, batch)) {
            return Err(Failure::refused(format!(
                "the batch of {} is named twice: an act names each batch one time",
                head.words()
            )));
        }
        picked.push(batch);
    }
    Ok(picked)
}

/// What became of `claim@version`, which heads no batch that waits, as the
/// end of its refusal: `: it is <status>`. Empty where the store holds no
/// such version, or where it is proposed and waits in another batch.
fn became(db: &dyn Db, claim: &str, version: &str) -> Result<String, Failure> {
    let state = tables::load_state_for(db, &Scope::names([claim.to_owned()]))?;
    Ok(state
        .holding(claim, version)
        .and_then(|held| held.version(version))
        .map(|held| held.status)
        .filter(|status| *status != Status::Proposed)
        .map(|status| format!(": it is {}", status.as_str()))
        .unwrap_or_default())
}

/// Refuses the accept of `picked`, batches of `waiting`, where Boom refuses
/// one entry that accepts them all, naming the batch where they are
/// several.
fn accepted_whole(waiting: &Waiting, picked: &[&Batch]) -> Result<(), Failure> {
    let refused = |why: &str| format!("Boom refuses this accept: {why}");
    match picked {
        [batch] => match &batch.refusal {
            Some(why) => Err(Failure::refused(refused(why))),
            None => Ok(()),
        },
        _ => match waiting.refused_of(picked) {
            Some((batch, why)) => Err(of_batch(batch, &refused(&why))),
            None => Ok(()),
        },
    }
}

/// Refuses the accept of `taken` where one of `alone`, the versions that it
/// takes alone, rests on a version that waits and that it lacks: the
/// refusal names each to take with it, and no accept takes one in silence.
/// Where the act answers `several`, it starts with the first that lacks one.
fn with_what_it_rests_on(
    waiting: &Waiting,
    alone: &[&Batch],
    several: bool,
    taken: &[entry::Named],
) -> Result<(), Failure> {
    let resting: Vec<entry::Named> = alone.iter().flat_map(|batch| batch.proposed()).collect();
    let Some(why) = waiting.rests_on(&resting, taken) else {
        return Ok(());
    };
    let why = format!("Boom refuses this accept: {why}");
    let first = alone
        .iter()
        .find(|batch| waiting.rests_on(&batch.proposed(), taken).is_some());
    Err(match first {
        Some(batch) if several => of_batch(batch, &why),
        _ => Failure::refused(why),
    })
}

/// The refusal `why` of an act on several batches, for its batch `batch`.
fn of_batch(batch: &Batch, why: &str) -> Failure {
    Failure::refused(format!("the batch of {}: {why}", batch.name()))
}

/// [`had_read`] of `entry`, an act on the batches `picked` of `waiting` that
/// ends as `ending`, its refusal naming the batch where they are several.
fn had_read_each(
    state: &State,
    entry: &Entry,
    waiting: &Waiting,
    ending: Ending,
    picked: &[&Batch],
) -> Result<(), Failure> {
    let Err(why) = had_read(state, entry) else {
        return Ok(());
    };
    if picked.len() > 1 {
        for batch in picked {
            let versions = if ending == Ending::SendBack {
                let takes = sent_back(waiting, &[batch]);
                takes.iter().map(Named::entry).collect()
            } else {
                batch.proposed()
            };
            let alone = Entry {
                act: Act::Accepted { versions },
                ..entry.clone()
            };
            if let Err(why) = had_read(state, &alone) {
                return Err(of_batch(batch, &why));
            }
        }
    }
    Err(Failure::Refused(why))
}

/// Not run where the tables stopped, naming the event that stopped them:
/// an act is judged against the whole log, and none is signed on a part of
/// it (no-event-stops-a-stores-tables).
fn goes_on(db: &dyn Db) -> Result<(), Failure> {
    match db.stopped()? {
        Some(stopped) => Err(Failure::not_run(stopped.words())),
        None => Ok(()),
    }
}

/// How the refusal of an act on a version names a version that its signer
/// had not read ([`had_read`]).
pub const UNREAD_VERSION: &str = "was proposed after the last entry that its signer had read";

/// How the refusal of a mark done, a reopen or a cancel names an intent
/// that another person moved since its signer read the log ([`had_read`]).
pub const UNREAD_MOVE: &str = "was moved after the last entry that its signer had read";

/// Whether the signer of `entry`, a person's act, had read what it acts
/// on, by the entry that its `read_up_to` names. Refused, saying why:
///
/// - an accept, a reject or an answer on a version, or a mark done, a
///   reopen or a cancel by an intent's words, where the version was
///   proposed after that entry. The tree's head there says nothing of
///   the version's words, and a version's name holds 48 bits of them;
/// - a mark done, a reopen or a cancel of an intent that another person
///   moved after that entry: it was made for an earlier life of the
///   intent.
///
/// It holds an act where it is written, and is no rule of the judge: an
/// act that the log holds counts as it did
/// (a-signed-act-links-only-what-is-fixed-when-it-is-signed). An entry
/// that names no `read_up_to`, as an agent's or a person's note, is held to
/// nothing.
pub fn had_read(state: &State, entry: &Entry) -> Result<(), String> {
    let (Actor::Person(person), Some(read)) = (&entry.actor, &entry.read) else {
        return Ok(());
    };
    let read = read.read_up_to.number;
    let held = |name: &str, version: &str, proposed_in: Option<u64>| {
        match proposed_in {
        Some(proposed_in) if proposed_in > read => Err(format!(
            "{name}@{version} {UNREAD_VERSION}: entry {proposed_in} proposed it, and {person} had read up to entry {read}"
        )),
        _ => Ok(()),
    }
    };
    let claims = |name: &str, version: &str| {
        let found = state
            .holding(name, version)
            .and_then(|claim| claim.version(version));
        held(name, version, found.map(|found| found.proposed_in))
    };
    match &entry.act {
        Act::Accepted { versions }
        | Act::Rejected { versions, .. }
        | Act::Deprecated { versions, .. } => versions
            .iter()
            .try_for_each(|named| claims(&named.name, &named.version)),
        Act::IntentAnswered { name, version, .. }
        | Act::IntentMarkedDone { name, version }
        | Act::IntentReopened { name, version }
        | Act::IntentCanceled { name, version } => {
            let Some(intent) = state.intents.get(name) else {
                return Ok(());
            };
            let found = intent.version(version);
            held(name, version, found.map(|found| found.proposed_in))?;
            if matches!(entry.act, Act::IntentAnswered { .. }) || intent.changed_in <= read {
                return Ok(());
            }
            match intent.changed_by() {
                Some(other) if other != person => Err(format!(
                    "the intent {name} {UNREAD_MOVE}: {other} moved it by entry {}, and {person} had read up to entry {read}",
                    intent.changed_in
                )),
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

/// Refuses a person whom the store does not register.
fn registered(db: &dyn Db, person: &str) -> Result<(), Failure> {
    match db.row("SELECT name FROM persons WHERE name = ?", &binds![person])? {
        Some(_) => Ok(()),
        None => Err(Failure::refused(format!(
            "no person {person} is registered"
        ))),
    }
}

/// What an act of `person` names of the log, read up to the entry
/// `fixed`: the tree's head there, and the person's last signed act.
/// Refused where the store's tree holds no head there.
fn read_up_to(db: &dyn Db, person: &str, fixed: u64) -> Result<entry::Read, Failure> {
    let head = tables::head_at(db, fixed)?.ok_or_else(|| {
        Failure::refused(format!("the store's tree holds no head at entry {fixed}"))
    })?;
    Ok(entry::Read {
        read_up_to: entry::ReadUpTo {
            number: fixed,
            head,
        },
        signers_last_act: tables::last_signed(db, person)?,
    })
}

/// The judge's verdict of `entry`, whose signed part is `signed`, as the
/// act of a key that `person` holds, which signs it next: that it counts,
/// or the entry that it repeats. Refused, with the judge's words, where it
/// would count for nothing.
fn judged(state: &State, entry: &Entry, signed: &str, person: &str) -> Result<Verdict, Failure> {
    let key = state
        .persons
        .get(person)
        .ok_or_else(|| Failure::refused(format!("no person {person} is registered")))?
        .held()
        .next()
        .map(|held| held.key.clone())
        .ok_or_else(|| Failure::refused(format!("{person} holds no key")))?;
    match judge::judge(state, entry, signed, Proof::ToBeSigned(&key)) {
        Verdict::Refused(why) => Err(Failure::Refused(why)),
        verdict => Ok(verdict),
    }
}

/// The refusal of an act that repeats the entry `seq`, for a caller that
/// asks for a signed part.
pub fn repeated(seq: u64) -> Failure {
    Failure::refused(format!("the act repeats entry {seq}, and adds nothing"))
}

/// The note that a person asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskedOfNote {
    /// The claim that it is on.
    pub claim: String,
    /// The claim's version, of any status.
    pub version: String,
    /// The paragraph's number: 0 for the statement.
    pub paragraph: u64,
    /// The note's words.
    pub words: String,
    /// The words selected in the paragraph, as a person gives them, where
    /// the note is on some.
    pub selected: Option<String>,
    /// The person who writes it.
    pub person: String,
    /// When they write it, in seconds since the Unix epoch.
    pub at: u64,
}

/// A person's note prepared: its entry and its signed part, which a writer
/// appends as written with no signature, and what a writer says of it.
#[derive(Debug, Clone)]
pub struct PreparedNote {
    /// The entry.
    pub entry: Entry,
    /// The entry's signed part, as written.
    pub signed: String,
    /// The note's name.
    pub note: String,
    /// The fingerprint of its paragraph.
    pub fingerprint: String,
    /// The words selected in its paragraph, with the words around them.
    pub selected: Option<entry::Selected>,
    /// The entry that holds this note already, where one does: appending it
    /// again adds nothing.
    pub repeats: Option<u64>,
}

/// The note `asked` of its person, prepared from the tables on `db` and
/// judged with no signature, for `boom note`, the page and another host
/// alike, so each writes one form
/// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one). It names
/// neither how far the person had read nor their last signed act, so it
/// waits for no push. Refused, saying why, where the store registers no
/// such person, the tables hold no such version, the version has no such
/// paragraph, the words are empty, or the paragraph does not hold the
/// selected words one time. Not run where the tables stopped.
pub fn noted(db: &dyn Db, asked: &AskedOfNote) -> Result<PreparedNote, Failure> {
    goes_on(db)?;
    registered(db, &asked.person)?;
    let AskedOfNote {
        claim: name,
        version,
        paragraph,
        ..
    } = asked;
    let mut scope = Scope::names([name.clone()]);
    if *paragraph > 0 {
        scope.paragraphs.insert((name.clone(), version.clone()));
    }
    let state = tables::load_state_for(db, &scope)?;
    let (fingerprint, held_words) = paragraph_of(&state, name, version, *paragraph)?;
    let words = asked.words.replace("\r\n", "\n");
    if words.trim().is_empty() {
        return Err(Failure::refused("a note holds words: this one is empty"));
    }
    let selected = asked
        .selected
        .as_deref()
        .map(|given| {
            narrative::select(&held_words, given).map_err(|why| {
                Failure::refused(format!("paragraph {paragraph} of {name}@{version} {why}"))
            })
        })
        .transpose()?;
    let note = narrative::note_name(
        name,
        version,
        *paragraph,
        &words,
        &asked.person,
        selected.as_ref(),
    );
    let entry = Entry {
        at: asked.at,
        rules: judge::RULES,
        actor: Actor::Person(asked.person.clone()),
        read: None,
        act: Act::Noted {
            name: name.clone(),
            version: version.clone(),
            paragraph: *paragraph,
            fingerprint: fingerprint.clone(),
            words,
            selected: selected.clone(),
        },
    };
    let signed = entry.signed_part();
    let repeats = match judge::judge(&state, &entry, &signed, Proof::Unsigned) {
        Verdict::Counts => None,
        Verdict::Repeats(seq) => Some(seq),
        Verdict::Refused(why) => return Err(Failure::Refused(why)),
    };
    Ok(PreparedNote {
        entry,
        signed,
        note,
        fingerprint,
        selected,
        repeats,
    })
}

/// The fingerprint and the words of paragraph `paragraph` of
/// `name@version`: its statement as paragraph 0, then the paragraphs of
/// its body from 1. Refused where `state` holds no such version, or the
/// version no such paragraph.
fn paragraph_of(
    state: &State,
    name: &str,
    version: &str,
    paragraph: u64,
) -> Result<(String, String), Failure> {
    let Some(found) = state
        .holding(name, version)
        .and_then(|claim| claim.version(version))
    else {
        return Err(Failure::refused(if state.named(name).is_empty() {
            format!("the store holds no version {name}@{version}: no claim has the name {name}")
        } else {
            format!("the store holds no version {name}@{version}: the claim {name} has no version {version}")
        }));
    };
    let Some(at) = paragraph.checked_sub(1) else {
        let statement = &found.proposal.statement;
        return Ok((
            narrative::statement_fingerprint(statement),
            narrative::one_space(statement),
        ));
    };
    let held: &[narrative::Held] = match &found.proposal.body {
        None => &[],
        Some(body) => state.paragraphs.get(body).ok_or_else(|| {
            Failure::not_run(format!(
                "the store does not hold the body of {name}@{version}"
            ))
        })?,
    };
    usize::try_from(at)
        .ok()
        .and_then(|at| held.get(at))
        .map(|held| (held.fingerprint.clone(), held.words.clone()))
        .ok_or_else(|| {
            Failure::refused(format!(
                "{name}@{version} has {}: it has no paragraph {paragraph}",
                judge::version_paragraphs_words(held.len())
            ))
        })
}

/// An intent that a split makes, as the person who splits names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    /// Its name.
    pub name: String,
    /// Its subject, one line.
    pub subject: String,
}

/// A person's act on an intent: an answer to its version that waits
/// (a-person-accepts-rejects-or-splits-an-intents-version), or a move of
/// the intent, which names its words
/// (an-intent-is-proposed-in-progress-done-or-canceled).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntentMove {
    /// The accept of a version that waits.
    Accept {
        /// The digest of what the accept starts, which the page made of
        /// what it shows, where it starts work. One press that accepts
        /// several intents gives each accept the same digest.
        starts: Option<String>,
    },
    /// The reject of a version that waits.
    Reject,
    /// The split of a proposed intent into the intents given, which the
    /// judge holds to two.
    Split(Vec<Made>),
    /// The mark done of an intent in progress.
    Done,
    /// The reopen of a done intent.
    Reopen,
    /// The cancel of an intent in progress.
    Cancel,
}

impl IntentMove {
    /// The act in the word of its command, `boom intent <word>`.
    pub fn as_str(&self) -> &'static str {
        match self {
            IntentMove::Accept { .. } => "accept",
            IntentMove::Reject => "reject",
            IntentMove::Split(_) => "split",
            IntentMove::Done => "done",
            IntentMove::Reopen => "reopen",
            IntentMove::Cancel => "cancel",
        }
    }

    /// Whether it answers a version that waits, rather than naming the
    /// intent's words.
    pub fn answers(&self) -> bool {
        matches!(
            self,
            IntentMove::Accept { .. } | IntentMove::Reject | IntentMove::Split(_)
        )
    }
}

/// The act on an intent that a person asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskedOfIntent {
    /// The act.
    pub act: IntentMove,
    /// The intent's name.
    pub intent: String,
    /// The version that the act names: the one that waits for an answer,
    /// the intent's words for a move.
    pub version: String,
    /// The person who acts.
    pub person: String,
    /// When they act, in seconds since the Unix epoch.
    pub at: u64,
    /// The number of the newest event that the host's store had fixed,
    /// which the act names as how far its person had read.
    pub fixed: u64,
}

/// A person's act on an intent, as the judge gives it: the act for their
/// key to sign, or the entry that holds it from them already, with nothing
/// to sign.
#[derive(Debug, Clone)]
pub enum WrittenOfIntent {
    /// The act, which their key signs next.
    ToSign(Box<IntentToSign>),
    /// The act that the log holds from the person already: no key signs it
    /// again, so it carries no signed part and no bytes.
    Repeats {
        /// The entry that holds it.
        seq: u64,
        /// The act.
        act: Act,
    },
}

/// A person's act on an intent that their key signs next.
#[derive(Debug, Clone)]
pub struct IntentToSign {
    /// The entry.
    pub entry: Entry,
    /// The entry's signed part, as written.
    pub signed: String,
    /// The bytes that a person's signature signs over `signed`
    /// ([`sign::signed_data`]).
    pub signed_data: Vec<u8>,
    /// The version that the act names, as the log holds it, for the person
    /// to read before their key signs.
    pub words: IntentVersion,
}

/// A new intent that a person writes down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskedOfNewIntent {
    /// Its name; with none, the judge makes one from the subject
    /// ([`intent::free_name`]).
    pub name: Option<String>,
    /// Its subject, one line.
    pub subject: String,
    /// The rest of its words, as the event carries them.
    pub body: Option<String>,
    /// The person whose intent it is.
    pub person: String,
    /// When they write it down, in seconds since the Unix epoch.
    pub at: u64,
    /// The number of the newest event that the host's store had fixed,
    /// which the act names as how far its person had read.
    pub fixed: u64,
}

/// A person's new intent, as the judge gives it.
#[derive(Debug, Clone)]
pub enum WrittenOfNewIntent {
    /// The act, which their key signs next.
    ToSign {
        /// The entry's signed part, as written.
        signed: String,
        /// The bytes that a person's signature signs over `signed`
        /// ([`sign::signed_data`]).
        signed_data: Vec<u8>,
        /// The intent's first version, which the act proposes.
        intent: IntentVersion,
    },
    /// An intent that is proposed or in progress holds the same words
    /// ([`intent::standing`]), so there is nothing to sign.
    Stands(intent::Standing),
}

/// The first version of the new intent `asked` of its person, written from
/// the tables on `db` as the entry that `boom intent propose --key` writes,
/// and judged as the act of a key that the person holds, before any key
/// signs it. It is their accept, so the intent is in progress once they sign
/// (what-a-member-makes-is-approved-by-their-act). Refused, saying why,
/// where the store registers no such person, the subject is no line of
/// words, the body is larger than a body holds, the store's tree holds no
/// head at `fixed`, or the judge refuses the entry, as where an intent holds
/// the name with other words. Not run where the tables stopped.
pub fn written_of_new_intent(
    db: &dyn Db,
    asked: &AskedOfNewIntent,
) -> Result<WrittenOfNewIntent, Failure> {
    goes_on(db)?;
    let person = asked.person.as_str();
    registered(db, person)?;
    let subject = asked.subject.as_str();
    intent::check_subject(subject).map_err(Failure::Refused)?;
    if let Some(name) = &asked.name {
        intent::check_name(name).map_err(Failure::Refused)?;
    }
    let body = asked.body.as_deref().map(str::as_bytes);
    if let Some(body) = body {
        entry::body_fits(body).map_err(Failure::Refused)?;
    }
    if let Some(stands) = intent::standing(db, subject)? {
        return Ok(WrittenOfNewIntent::Stands(stands));
    }
    let name = match &asked.name {
        Some(name) => name.clone(),
        None => intent::free_name(db, subject)?,
    };
    let proposed = intent::version(&name, None, subject, body.map(crate::sha256_hex), None);
    let read = read_up_to(db, person, asked.fixed)?;
    let mut state = tables::load_state_for(
        db,
        &Scope {
            intents: std::iter::once(name).collect(),
            ..Scope::default()
        },
    )?;
    tables::held_to(&mut state, person, &read);
    let entry = Entry {
        at: asked.at,
        rules: judge::RULES,
        actor: Actor::Person(person.to_owned()),
        read: Some(read),
        act: Act::IntentProposed {
            intent: Box::new(proposed.clone()),
        },
    };
    let signed = entry.signed_part();
    if let Verdict::Repeats(seq) = judged(&state, &entry, &signed, person)? {
        return Err(repeated(seq));
    }
    let signed_data = sign::signed_data(signed.as_bytes());
    Ok(WrittenOfNewIntent::ToSign {
        signed,
        signed_data,
        intent: proposed,
    })
}

/// The act `asked` of its person on an intent, written from the tables on
/// `db` and judged as the act of a key that the person holds, before any
/// key signs it: `boom intent accept` and its siblings write through it,
/// and so does the page, so both sign one signed part for one act. A
/// split's intents are each a first version with no body, split from the
/// version answered (a-split-intent-reads-split). An accept holds what it
/// starts as `asked` gives it, so the person signs what the page shows.
/// Refused, saying why, where what an accept starts is no digest,
/// where the store registers no such person, the store's tree holds no
/// head at `fixed`, the judge refuses the entry, or the person had not read
/// what it acts on ([`had_read`]). Not run where the tables stopped.
pub fn written_of_intent(db: &dyn Db, asked: &AskedOfIntent) -> Result<WrittenOfIntent, Failure> {
    goes_on(db)?;
    let person = asked.person.as_str();
    registered(db, person)?;
    let read = read_up_to(db, person, asked.fixed)?;
    let name = asked.intent.clone();
    let version = asked.version.clone();
    let answered = |answer, starts, into| Act::IntentAnswered {
        name: name.clone(),
        version: version.clone(),
        answer,
        starts,
        into,
    };
    let act = match &asked.act {
        IntentMove::Accept { starts } => {
            if let Some(starts) = starts {
                intent::check_starts(starts).map_err(Failure::Refused)?;
            }
            answered(IntentAnswer::Accept, starts.clone(), Vec::new())
        }
        IntentMove::Reject => answered(IntentAnswer::Reject, None, Vec::new()),
        IntentMove::Split(into) => answered(
            IntentAnswer::Split,
            None,
            into.iter()
                .map(|made| {
                    let from = entry::Named {
                        name: name.clone(),
                        version: version.clone(),
                    };
                    intent::version(
                        made.name.trim(),
                        None,
                        made.subject.trim(),
                        None,
                        Some(from),
                    )
                })
                .collect(),
        ),
        IntentMove::Done => Act::IntentMarkedDone { name, version },
        IntentMove::Reopen => Act::IntentReopened { name, version },
        IntentMove::Cancel => Act::IntentCanceled { name, version },
    };
    // The intents that a split makes are read too, for the judge to find
    // whether an intent holds their names.
    let mut state = tables::load_state_for(
        db,
        &Scope {
            intents: intent::names_of(&act).into_iter().collect(),
            ..Scope::default()
        },
    )?;
    tables::held_to(&mut state, person, &read);
    let entry = Entry {
        at: asked.at,
        rules: judge::RULES,
        actor: Actor::Person(person.to_owned()),
        read: Some(read),
        act,
    };
    let signed = entry.signed_part();
    if let Verdict::Repeats(seq) = judged(&state, &entry, &signed, person)? {
        return Ok(WrittenOfIntent::Repeats {
            seq,
            act: entry.act,
        });
    }
    had_read(&state, &entry).map_err(Failure::Refused)?;
    let words = state
        .intents
        .get(&asked.intent)
        .and_then(|intent| intent.version(&asked.version))
        .map(|held| held.intent.clone())
        .ok_or_else(|| {
            Failure::refused(format!(
                "the intent {} holds no version {}",
                asked.intent, asked.version
            ))
        })?;
    let signed_data = sign::signed_data(signed.as_bytes());
    Ok(WrittenOfIntent::ToSign(Box::new(IntentToSign {
        entry,
        signed,
        signed_data,
        words,
    })))
}

/// A version that a person's act names, with its author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authored {
    /// The claim's name.
    pub claim: String,
    /// The version.
    pub version: String,
    /// Who proposed it, a person or an agent, in the form of an entry's
    /// actor.
    pub author: Actor,
}

/// The authors of a person's accept or reject: the person who acts, each
/// version that it names with its author, and whether the person is the
/// author of any of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authors {
    /// The person who acts.
    pub person: String,
    /// Each version that the act names, in its order, with its author.
    pub versions: Vec<Authored>,
    /// Whether the person proposed a version that the act names.
    pub by_author: bool,
}

/// The authors of the person's accept or reject whose signed part, as
/// written, is `signed`, from the tables on `db`: the person, each
/// version that it names, by `name` and `version` or in `versions`, in
/// its order, with the actor of the entry that proposed it, and
/// `by_author`, true where the person proposed one of them. The cloud's
/// typed method refuses a member's act on their own proposal by it,
/// holding no copy of the judge
/// (a-boom-record-is-accepted-only-by-a-member-who-may-accept-it).
/// Refused, saying why, where `signed` is not an entry that boom reads,
/// is of an act that is neither an accept nor a reject, names an actor
/// that is no person, or names a version that the tables do not hold.
pub fn authors(db: &dyn Db, signed: &str) -> Result<Authors, Failure> {
    let entry = Entry::parse(signed).map_err(|why| {
        Failure::refused(format!(
            "the signed part is not an entry that boom reads: {why}"
        ))
    })?;
    let versions = match &entry.act {
        Act::Accepted { versions } | Act::Rejected { versions, .. } => versions,
        other => {
            return Err(Failure::refused(format!(
            "only an accept or a reject names the versions that it answers: the act {} names none",
            other.name()
        )))
        }
    };
    let Actor::Person(person) = &entry.actor else {
        return Err(Failure::refused(
            "an accept or a reject is a person's act: its actor is an agent".to_owned(),
        ));
    };
    let state = tables::load_state_for(
        db,
        &Scope::names(versions.iter().map(|named| named.name.clone())),
    )?;
    let mut authored = Vec::with_capacity(versions.len());
    for named in versions {
        let version = state
            .holding(&named.name, &named.version)
            .and_then(|claim| claim.version(&named.version))
            .ok_or_else(|| {
                Failure::refused(format!("the log holds no {}@{}", named.name, named.version))
            })?;
        authored.push(Authored {
            claim: named.name.clone(),
            version: named.version.clone(),
            author: version.proposer.clone(),
        });
    }
    let by_author = authored
        .iter()
        .any(|version| version.author == Actor::Person(person.clone()));
    Ok(Authors {
        person: person.clone(),
        versions: authored,
        by_author,
    })
}
