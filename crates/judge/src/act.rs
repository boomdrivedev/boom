//! The signed part of a person's act on a batch that waits: their accept,
//! their send back with the notes that it leaves open, or their drop; and
//! of a person's act on an intent: their accept, reject or split of a
//! version that waits, or their mark done, reopen or cancel. Each is
//! written from the store's tables alone, judged as the act of a key that
//! the person holds, with the bytes that their signature signs over it.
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

use crate::batch::{self, Named};
use crate::binds;
use crate::db::Db;
use crate::entry::{self, Act, Actor, Entry, IntentAnswer, Round};
use crate::intent;
use crate::judge::{self, Note, Proof, State, Verdict};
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

/// The act that a person asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// How it ends the round.
    pub ending: Ending,
    /// The claim of the batch's head, as the batches that wait give it.
    pub claim: String,
    /// The version of the batch's head.
    pub version: String,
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
/// a signature signs over it, the versions that it takes and the notes
/// that a send back names.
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
    /// The notes that a send back names, in the order written; none for
    /// an accept or a drop.
    pub notes: Vec<Note>,
}

/// The act `asked` of its person on the batch that waits headed by its
/// `claim@version`, written from the tables on `db` and judged as the act
/// of a key that the person holds, before any key signs it. Refused,
/// saying why, where the store registers no such person, no batch that
/// waits is headed by that version, Boom refuses the accept of the batch,
/// the store's tree holds no head at `fixed`, or the judge refuses the
/// entry.
pub fn written(db: &dyn Db, asked: &Asked) -> Result<Written, Failure> {
    let person = asked.person.as_str();
    registered(db, person)?;
    let waiting = batch::waiting(db, Some(person))?;
    let Some(batch) = waiting
        .batches
        .into_iter()
        .find(|batch| batch.head.name == asked.claim && batch.head.version == asked.version)
    else {
        return Err(Failure::refused(format!(
            "the batch of {}@{} waits no more",
            asked.claim, asked.version
        )));
    };
    if asked.ending == Ending::Accept {
        if let Some(why) = &batch.refusal {
            return Err(Failure::refused(format!("Boom refuses this accept: {why}")));
        }
    }
    let read = read_up_to(db, person, asked.fixed)?;
    let mut state = tables::load_state_for(
        db,
        &Scope::names(batch.takes.versions.iter().map(|named| named.name.clone())),
    )?;
    tables::held_to(&mut state, person, &read);
    let versions = batch.proposed();
    let mut notes: Vec<Note> = Vec::new();
    let act = match asked.ending {
        Ending::Accept => Act::Accepted { versions },
        Ending::SendBack => {
            notes = state.left_open(&versions).into_iter().cloned().collect();
            Act::Rejected {
                versions,
                reason: asked.reason.clone(),
                round: Some(Round::SendBack {
                    notes: notes.iter().map(|note| note.name.clone()).collect(),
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
    let signed_data = sign::signed_data(signed.as_bytes());
    Ok(Written {
        entry,
        signed,
        signed_data,
        takes: batch.takes.versions,
        notes,
    })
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
    Accept,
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
            IntentMove::Accept => "accept",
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
            IntentMove::Accept | IntentMove::Reject | IntentMove::Split(_)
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

/// A person's act on an intent, as the judge gives it.
#[derive(Debug, Clone)]
pub enum WrittenOfIntent {
    /// The act written, for the person's key to sign.
    ToSign {
        /// The entry.
        entry: Box<Entry>,
        /// The entry's signed part, as written.
        signed: String,
        /// The bytes that a person's signature signs over `signed`
        /// ([`sign::signed_data`]).
        signed_data: Vec<u8>,
    },
    /// The log holds the act from the person already, as this entry.
    Repeats(u64),
}

/// The act `asked` of its person on an intent, written from the tables on
/// `db` and judged as the act of a key that the person holds, before any
/// key signs it: `boom intent accept` and its siblings write through it,
/// and so does the page, so both sign one signed part for one act. A
/// split's intents are each a first version with no body, split from the
/// version answered (a-split-intent-reads-split). Refused, saying why,
/// where the store registers no such person, the store's tree holds no
/// head at `fixed`, or the judge refuses the entry.
pub fn written_of_intent(db: &dyn Db, asked: &AskedOfIntent) -> Result<WrittenOfIntent, Failure> {
    let person = asked.person.as_str();
    registered(db, person)?;
    let read = read_up_to(db, person, asked.fixed)?;
    let name = asked.intent.clone();
    let version = asked.version.clone();
    let answered = |answer, into| Act::IntentAnswered {
        name: name.clone(),
        version: version.clone(),
        answer,
        into,
    };
    let act = match &asked.act {
        IntentMove::Accept => answered(IntentAnswer::Accept, Vec::new()),
        IntentMove::Reject => answered(IntentAnswer::Reject, Vec::new()),
        IntentMove::Split(into) => answered(
            IntentAnswer::Split,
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
        return Ok(WrittenOfIntent::Repeats(seq));
    }
    let signed_data = sign::signed_data(signed.as_bytes());
    Ok(WrittenOfIntent::ToSign {
        entry: Box::new(entry),
        signed,
        signed_data,
    })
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
