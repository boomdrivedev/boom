//! The signed part of a person's act on a batch that waits: their accept,
//! their send back with the notes that it leaves open, or their drop,
//! written from the store's tables alone, judged as the act of a key that
//! the person holds, with the bytes that their signature signs over it.
//! The machine and the page write one signed part for one act through it,
//! so no other language holds a copy of what a person signs
//! (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch;
//! a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop). It gives
//! too the author of each version that a person's accept or reject names,
//! so the cloud's typed method refuses a member's act on their own
//! proposal with no copy of the judge
//! (a-boom-record-is-accepted-only-by-a-member-who-may-accept-it).

use crate::batch::{self, Named};
use crate::binds;
use crate::db::Db;
use crate::entry::{self, Act, Actor, Entry, Round};
use crate::judge::{self, Note, Proof, Verdict};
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
    let registered = db
        .row("SELECT name FROM persons WHERE name = ?", &binds![person])?
        .is_some();
    if !registered {
        return Err(Failure::refused(format!(
            "no person {person} is registered"
        )));
    }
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
    let fixed = asked.fixed;
    let head = tables::head_at(db, fixed)?.ok_or_else(|| {
        Failure::refused(format!("the store's tree holds no head at entry {fixed}"))
    })?;
    let read = entry::Read {
        read_up_to: entry::ReadUpTo {
            number: fixed,
            head,
        },
        signers_last_act: tables::last_signed(db, person)?,
    };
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
    let key = state
        .persons
        .get(person)
        .ok_or_else(|| Failure::refused(format!("no person {person} is registered")))?
        .held()
        .next()
        .map(|held| held.key.clone())
        .ok_or_else(|| Failure::refused(format!("{person} holds no key")))?;
    match judge::judge(&state, &entry, &signed, Proof::ToBeSigned(&key)) {
        Verdict::Counts => {}
        Verdict::Refused(why) => return Err(Failure::Refused(why)),
        Verdict::Repeats(seq) => {
            return Err(Failure::refused(format!(
                "the act repeats entry {seq}, and adds nothing"
            )))
        }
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
