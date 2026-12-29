//! The one check of a new entry: what an event that boom is about to commit
//! holds, looked at before a person's key signs it and again at its commit
//! (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).
//!
//! The words that somebody wrote keep each path that they hold, and hold no
//! secret's form. The forms are weir's, by the same call as weir's own check
//! of a commit makes, and boom has no pattern of its own
//! (a-capability-is-built-once-in-the-context-responsible-for-it). What boom
//! adds is where: weir sees a signed part as one line of JSON and a body as
//! base64, and boom gives the field of the entry, and the claim and the line
//! of the body. No refusal gives any part of what it found
//! (no-tool-repeats-a-secret-or-a-private-name).

use serde_json::Value;
use weir_instance::Checkers;
use weir_words::{first_secret, first_secret_in_written, SecretForm};

use crate::entry::{fields_not_known, held_to_schema, Act, Entry, Event};
use crate::ledger::{fields, IDENTIFIERS, SIGNED, SPOKEN};

/// What the bodies that an event carries are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bodies {
    /// Written new, by whoever proposes the entry: each is held to the check.
    New,
    /// Moved with an old ledger, which nobody writes now: none is.
    Moved,
}

/// A client id of the length of each store's own, for weir's check of an
/// event's size where no store is open to give its own.
const ANY_CLIENT: &str = "00000000000000000000000000000000";

/// Whether `event`, whose bodies are `bodies`, may be committed: the first of
/// these that it fails, in words that hold no part of a value.
///
/// 1. No text of its signed part holds a secret's form, but for the long run
///    that a key is, in an act on a key.
/// 2. It holds whole to its schema, by the checkers that `checkers` hold.
/// 3. Its signed part holds no field that the definition of its entry does
///    not name, at any depth: boom's judge reads past such a field, so a
///    misspelled one would be written for good and pass unseen
///    (a-reader-ignores-properties-its-pinned-set-lacks).
/// 4. An accept of an intent's version holds what it starts as a digest, and
///    no other answer holds it ([`crate::intent::check_new`]).
/// 5. No body that it carries new holds a secret's form.
/// 6. It passes weir's check of a commit.
///
/// An act is held to the first five, and to weir's as its store speaks its
/// events, before its key signs too ([`words`]).
pub fn check(event: &Event, bodies: Bodies, checkers: &dyn Checkers) -> Result<(), String> {
    check_args(&event.name, &event.args(), bodies, checkers)
}

/// [`check`] of the event `name` with the arguments `args`, as a program
/// gives them to `boom host`.
pub fn check_args(
    name: &str,
    args: &Value,
    bodies: Bodies,
    checkers: &dyn Checkers,
) -> Result<(), String> {
    words(name, args, bodies, checkers)?;
    weir_resident::check::check(&SPOKEN, &fields(), None, ANY_CLIENT, None, name, args)
        .map_err(|unfit| format!("the event {name} does not fit the store: {unfit}"))
}

/// [`check_args`] but for weir's check of a commit, which a look before a
/// person's key signs makes as the open store speaks its events
/// ([`crate::store::takes`]): its signed part's secrets, its schema, the
/// fields of its signed part, what an accept starts and its new bodies, in
/// that order.
pub(crate) fn words(
    name: &str,
    args: &Value,
    bodies: Bodies,
    checkers: &dyn Checkers,
) -> Result<(), String> {
    signed_part(name, &Event::signed_of(args))?;
    held_to_schema(name, args, checkers)?;
    let event = Event::read(name, args, checkers)?;
    known_fields(name, &event.signed)?;
    crate::intent::check_new(&event.signed)
        .map_err(|why| format!("the event {name} does not hold to its entry's form: {why}"))?;
    if bodies == Bodies::New {
        new_bodies(&event)?;
    }
    Ok(())
}

/// Refuses `signed`, the signed part of the event `name`, where it holds a
/// field that its entry's definition does not name, by the place of each and
/// no part of a value.
fn known_fields(name: &str, signed: &str) -> Result<(), String> {
    let places: Vec<String> = fields_not_known(name, signed)
        .into_iter()
        .map(|place| {
            if place.is_empty() {
                "its root".to_owned()
            } else {
                place
            }
        })
        .collect();
    if places.is_empty() {
        return Ok(());
    }
    Err(format!(
        "the event {name} holds a field that boom does not know in its entry, {SIGNED}: {}",
        places.join(", ")
    ))
}

/// Holds each text of `signed`, the signed part of the event `name`, to the
/// check. A signed part that is no JSON is left to the checks after it.
fn signed_part(name: &str, signed: &str) -> Result<(), String> {
    let Ok(entry) = serde_json::from_str::<Value>(signed) else {
        return Ok(());
    };
    let of_a_key = IDENTIFIERS.contains(&(name, SIGNED));
    let look = |words: &str| {
        if of_a_key {
            first_secret(words, &[SecretForm::PrivateKey, SecretForm::Token])
        } else {
            first_secret_in_written(words)
        }
    };
    match first_in(&entry, &mut String::new(), &look) {
        None => Ok(()),
        Some((field, line, form)) => Err(format!(
            "the event {name} holds a secret in the field `{field}` of its entry, `{SIGNED}`, on line {line}: {form}. Take it out, and replace the secret where it is in use"
        )),
    }
}

/// The first text of `value` in which `look` finds a secret: its JSON
/// Pointer in the entry, the line and the form. A key of an object that
/// holds one is named by the object alone, for its own place repeats it.
fn first_in(
    value: &Value,
    place: &mut String,
    look: &impl Fn(&str) -> Option<(usize, SecretForm)>,
) -> Option<(String, usize, SecretForm)> {
    let found = |place: &str, (line, form)| (place.to_owned(), line, form);
    match value {
        Value::String(words) => look(words).map(|at| found(place, at)),
        Value::Array(values) => values.iter().enumerate().find_map(|(number, value)| {
            under(place, &number.to_string(), |place| {
                first_in(value, place, look)
            })
        }),
        Value::Object(values) => values.iter().find_map(|(key, value)| {
            look(key)
                .map(|at| found(place, at))
                .or_else(|| under(place, key, |place| first_in(value, place, look)))
        }),
        Value::Null | Value::Bool(_) | Value::Number(_) => None,
    }
}

/// What `then` gives at the place `step` under `place`, which it leaves as it
/// was.
fn under<T>(place: &mut String, step: &str, then: impl FnOnce(&mut String) -> T) -> T {
    let above = place.len();
    place.push('/');
    place.push_str(&step.replace('~', "~0").replace('/', "~1"));
    let given = then(place);
    place.truncate(above);
    given
}

/// Whether `words` hold no secret's form, so an answer may give them.
pub fn holds_no_secret(words: &str) -> bool {
    first_secret_in_written(words).is_none()
}

/// Whether each body that `event` carries would pass as a new one.
pub fn bodies_pass(event: &Event) -> bool {
    new_bodies(event).is_ok()
}

/// Holds each body that `event` carries to the check. An event carries a body
/// only where no event before it did, so this is each body that is new.
fn new_bodies(event: &Event) -> Result<(), String> {
    for blob in &event.blobs {
        let words = String::from_utf8_lossy(&blob.bytes);
        if let Some((line, form)) = first_secret_in_written(&words) {
            return Err(format!(
                "the body of {} holds a secret on line {line}: {form}. Shorten an example, with an ellipsis in place of the rest, or take the secret out and replace it where it is in use",
                body_of(event, &blob.fingerprint)
            ));
        }
    }
    Ok(())
}

/// The claim or the intent whose body the entry of `event` names as
/// `fingerprint`, in words, or the event where it names no such body.
fn body_of(event: &Event, fingerprint: &str) -> String {
    let names = |body: &Option<String>| body.as_deref() == Some(fingerprint);
    let named = Entry::parse(&event.signed)
        .ok()
        .and_then(|entry| match entry.act {
            Act::Proposed { claim, .. } if names(&claim.body) => {
                Some(format!("the claim {}", claim.name))
            }
            Act::IntentProposed { intent } if names(&intent.body) => {
                Some(format!("the intent {}", intent.name))
            }
            Act::IntentAnswered { into, .. } => into
                .iter()
                .find(|intent| names(&intent.body))
                .map(|intent| format!("the intent {}", intent.name)),
            _ => None,
        });
    named.unwrap_or_else(|| format!("the event {}", event.name))
}
