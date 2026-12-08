//! A person's notes not yet sent, and the sends after a reader's
//! position, each computed from the store's tables alone, in the one form
//! that `boom send`, `boom sends`, `boom page` and the WebAssembly module
//! give (booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends,
//! the-person-sends-the-notes-written-outside-a-round-in-one-act,
//! a-reader-keeps-its-own-position).

use serde_json::{json, Value};

use crate::binds;
use crate::claim::Origin;
use crate::db::Db;
use crate::entry::{Act, Actor, Entry, Selected};
use crate::judge::{Note, State};
use crate::tables;
use crate::Failure;

/// A note as a send gives it: its name, the version and paragraph that it
/// is on, its selected words, its words, its person and the elaboration
/// that its version came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentNote {
    /// Its name.
    pub note: String,
    /// The claim whose version it is on.
    pub claim: String,
    /// The version it is on.
    pub version: String,
    /// The paragraph's number.
    pub paragraph: u64,
    /// The words selected in the paragraph, where it holds some.
    pub selected: Option<Selected>,
    /// Its words.
    pub words: String,
    /// The person who wrote it.
    pub person: String,
    /// The elaboration that the version it is on came from, where its
    /// origin names one.
    pub elaboration: Option<Origin>,
}

impl SentNote {
    /// `note` as a send gives it, its elaboration read from `state`.
    pub fn of(state: &State, note: &Note) -> SentNote {
        SentNote {
            note: note.name.clone(),
            claim: note.claim.clone(),
            version: note.version.clone(),
            paragraph: note.paragraph,
            selected: note.selected.clone(),
            words: note.words.clone(),
            person: note.person.clone(),
            elaboration: state.elaboration_of(note).cloned(),
        }
    }

    /// The note as JSON: `note`, `claim`, `version`, `paragraph`,
    /// `selected`, `words`, `person` and `elaboration`, each null where it
    /// holds none.
    pub fn json(&self) -> Value {
        json!({
            "note": self.note,
            "claim": self.claim,
            "version": self.version,
            "paragraph": self.paragraph,
            "selected": self.selected.as_ref().map(|selected| json!({
                "words": selected.words,
                "before": selected.before,
                "after": selected.after,
            })),
            "words": self.words,
            "person": self.person,
            "elaboration": self.elaboration.as_ref().map(elaboration_json),
        })
    }
}

/// An elaboration as JSON: its `repository`, its `name` and its
/// `reference` as a person writes it.
fn elaboration_json(origin: &Origin) -> Value {
    match origin {
        Origin::Elaboration { repository, name } => json!({
            "repository": repository,
            "name": name,
            "reference": origin.words(),
        }),
        other => json!({ "reference": other.words() }),
    }
}

/// A counted send: its entry's number, its person, its time and each note
/// it names, in the order written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Send {
    /// The number of its entry.
    pub entry: u64,
    /// The person who sent.
    pub person: String,
    /// When, in Unix seconds, as the person's clock read.
    pub at: u64,
    /// The notes it sent.
    pub notes: Vec<SentNote>,
}

impl Send {
    /// The send as JSON: `entry`, `person`, `at` and `notes`, each note as
    /// [`SentNote::json`] gives it.
    pub fn json(&self) -> Value {
        json!({
            "entry": self.entry,
            "person": self.person,
            "at": self.at,
            "notes": self.notes.iter().map(SentNote::json).collect::<Vec<_>>(),
        })
    }
}

/// The sends after a reader's position, and the log's last entry that the
/// tables hold, which the reader saves as its next position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sends {
    /// Each counted send after the position, the oldest first.
    pub sends: Vec<Send>,
    /// The greatest number of an entry that the tables hold; 0 for an
    /// empty store.
    pub head: u64,
}

/// The notes of `person` not yet sent, in the order written, read from
/// the tables of `db`: the notes that `boom send` sends.
pub fn unsent(db: &dyn Db, person: &str) -> Result<Vec<SentNote>, Failure> {
    let state = tables::notes_state(db)?;
    Ok(state
        .unsent(person)
        .into_iter()
        .map(|note| SentNote::of(&state, note))
        .collect())
}

/// Each counted send after the entry `after`, the oldest first, with the
/// greatest number of an entry that the tables of `db` hold.
pub fn sends(db: &dyn Db, after: u64) -> Result<Sends, Failure> {
    let unread = |why: String| Failure::not_run(format!("a view could not be read: {why}"));
    let head: Option<u64> = db
        .row("SELECT MAX(seq) FROM acts", &[])?
        .map(|row| row.get(0))
        .transpose()?
        .flatten();
    let rows = db.rows(
        "SELECT seq, signed FROM acts WHERE act = 'sent' AND counted = 1 AND seq > ? ORDER BY seq",
        &binds![after],
    )?;
    let mut sends = Vec::with_capacity(rows.len());
    if !rows.is_empty() {
        let state = tables::notes_state(db)?;
        for row in rows {
            let seq: u64 = row.get(0)?;
            let signed: String = row.get(1)?;
            let entry =
                Entry::parse(&signed).map_err(|why| unread(format!("entry {seq}: {why}")))?;
            let (Actor::Person(person), Act::Sent { notes }) = (&entry.actor, &entry.act) else {
                return Err(unread(format!("entry {seq} is no person's send")));
            };
            let notes = notes
                .iter()
                .map(|name| {
                    state
                        .notes
                        .get(name)
                        .map(|note| SentNote::of(&state, note))
                        .ok_or_else(|| {
                            unread(format!(
                                "the table notes holds no note {name}, which entry {seq} sent"
                            ))
                        })
                })
                .collect::<Result<Vec<_>, Failure>>()?;
            sends.push(Send {
                entry: seq,
                person: person.clone(),
                at: entry.at,
                notes,
            });
        }
    }
    Ok(Sends {
        sends,
        head: head.unwrap_or(0),
    })
}
