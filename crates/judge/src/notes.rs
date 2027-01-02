//! A note as Boom shows it, in the one JSON form that `boom show`,
//! `boom query --elaboration`, a version's page, a waiting batch and the
//! WebAssembly module give
//! (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).

use serde_json::{json, Value};

use crate::claim::Origin;
use crate::entry::Selected;
use crate::judge::{Note, State};

/// A note as shown: the note, the elaboration that its version came
/// from, and the version that answers it with its answer, where one does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The note.
    pub note: Note,
    /// The elaboration that the version it is on came from, where that
    /// version's origin names one.
    pub elaboration: Option<Origin>,
    /// The correlation id of the version it is on, where that version has
    /// one: the run of work that made it.
    pub correlation: Option<String>,
    /// The version that answers it and its words; none while it is open.
    pub answer: Option<Answered>,
}

/// The answer to a note: the version of its claim that answers it, and
/// its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    /// The version that answers the note.
    pub version: String,
    /// The words of its answer.
    pub words: String,
}

impl Shown {
    /// `note` as shown, its elaboration, its correlation id and its answer read from `state`.
    pub fn of(state: &State, note: &Note) -> Shown {
        Shown {
            note: note.clone(),
            elaboration: state.elaboration_of(note).cloned(),
            correlation: state.correlation_of(note).map(str::to_owned),
            answer: state.answer_of(note).map(|(by, words)| Answered {
                version: by.proposal.version.clone(),
                words: words.to_owned(),
            }),
        }
    }

    /// Whether no version answers the note.
    pub fn open(&self) -> bool {
        self.answer.is_none()
    }

    /// The note as JSON: `note`, `claim`, `version`, `paragraph`,
    /// `fingerprint`, `selected`, `person`, `words`, `at`, `entry`, the
    /// entry that holds it, `elaboration`, `correlation`, `status`, `open` or
    /// `answered`, and `answer`, its `version` and `words`, each null
    /// where it holds none.
    pub fn json(&self) -> Value {
        let note = &self.note;
        json!({
            "note": note.name,
            "claim": note.claim,
            "version": note.version,
            "paragraph": note.paragraph,
            "fingerprint": note.fingerprint,
            "selected": selected_json(note.selected.as_ref()),
            "person": note.person,
            "words": note.words,
            "at": note.at,
            "entry": note.noted_in,
            "elaboration": self.elaboration.as_ref().map(elaboration_json),
            "correlation": self.correlation,
            "status": if self.open() { "open" } else { "answered" },
            "answer": self.answer.as_ref().map(|answer| json!({
                "version": answer.version,
                "words": answer.words,
            })),
        })
    }
}

/// A note's selected words as JSON: `words`, `before` and `after`, or
/// null where it holds none.
pub fn selected_json(selected: Option<&Selected>) -> Value {
    selected.map_or(Value::Null, |selected| {
        json!({
            "words": selected.words,
            "before": selected.before,
            "after": selected.after,
        })
    })
}

/// An elaboration as JSON: its `repository`, its `name` and its
/// `reference` as a person writes it.
pub fn elaboration_json(origin: &Origin) -> Value {
    match origin {
        Origin::Elaboration { repository, name } => json!({
            "repository": repository,
            "name": name,
            "reference": origin.words(),
        }),
        other => json!({ "reference": other.words() }),
    }
}
