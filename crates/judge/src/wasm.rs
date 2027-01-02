//! The WebAssembly module's exports, for a JavaScript host through
//! wasm-bindgen: the store's tables, the materializer, the read of a
//! table's rows, the batches that wait on a person, each with its open
//! notes, the batches that each accept or reject closed, a person's notes
//! not yet sent, the sends after a position, the page of a version of any
//! claim, with its notes, the design book, each level of the store with
//! the claims that bind it, the signed part of a person's accept, send
//! back or drop of a batch that waits, and of their act on an intent, each
//! with the bytes that its signature signs, the signed part of a person's
//! note, which no key signs, and the author of each version that a person's
//! accept or reject names, each the code that the machine runs, in JSON text
//! (booms-webassembly-judge-speaks-json-text-to-a-javascript-host,
//! booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch,
//! booms-judge-crate-gives-each-level-with-the-claims-that-bind-it,
//! booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch,
//! a-boom-record-is-accepted-only-by-a-member-who-may-accept-it). Each
//! export that reads the tables takes the host's `read`, a function of a
//! statement's SQL and its binds as JSON text that gives its rows as JSON
//! text, which the host runs on its own SQLite.

use js_sys::Function;
use wasm_bindgen::prelude::*;

use crate::host::{self, Reads, Refusal};
use crate::Failure;

/// The store's tables as JSON text: each table's `name`, `columns`,
/// `primaryKey` and the statements that `create` it.
#[wasm_bindgen]
pub fn tables() -> String {
    host::tables()
}

/// The statements that materialize `event`, the JSON text of an event as
/// the log holds it, read through `read`, as JSON text of `{ sql,
/// bindValues }`. Throws an `Error` that says why where the text is no
/// event, or where `read` throws or gives no rows.
#[wasm_bindgen]
pub fn materialize(event: &str, read: &Function) -> Result<String, JsError> {
    host::materialize(event, &reads(read)).map_err(thrown)
}

/// The stop that `event`, the JSON text of an event as the log holds it,
/// makes where the tables hold each event before it, as JSON text of `{
/// number, event, rules, words }`, and undefined where it makes none. A
/// host asks it of the event after the last that `tree` holds, and marks
/// its tables stale with `words` where it gives one. Throws an `Error`
/// that says why where the text is no event.
#[wasm_bindgen]
pub fn stopped(event: &str) -> Result<Option<String>, JsError> {
    host::stopped(event).map_err(thrown)
}

/// What the judge does with an event `name`, by its name alone: `read`
/// where it reads it, `skip` where it passes over it, and `stop` where the
/// tables stop before it. An event that it reads stops the tables too
/// where its entry is of a rule set that the judge does not know, which
/// `stopped` tells.
#[wasm_bindgen]
pub fn reading(name: &str) -> String {
    host::reading(name).to_owned()
}

/// Each row of `table`, in the order of its primary key, as JSON text of
/// objects of its columns, read through `read`.
#[wasm_bindgen]
pub fn rows(table: &str, read: &Function) -> Result<String, JsError> {
    host::rows(table, &reads(read)).map_err(thrown)
}

/// Each batch that waits on a person, the oldest first, judged as the
/// accept of `accepter`, and of no person where it is empty, as JSON text
/// in the form of an example's `waiting`, read through `read`. Throws an
/// `Error` that says why where `read` throws or gives no rows.
#[wasm_bindgen]
pub fn waiting(accepter: &str, read: &Function) -> Result<String, JsError> {
    host::waiting(accepter, &reads(read)).map_err(thrown)
}

/// Each batch that a person's accept or reject closed, the oldest first,
/// as JSON text in the form of an example's `closed`, read through
/// `read`. It takes no person: a closed batch is judged as no one's
/// accept. Throws an `Error` that says why where `read` throws or gives
/// no rows.
#[wasm_bindgen]
pub fn closed(read: &Function) -> Result<String, JsError> {
    host::closed(&reads(read)).map_err(thrown)
}

/// The notes of the person `person` not yet sent, in the order written,
/// as JSON text in the form of an example's `unsent`, read through
/// `read`. Throws an `Error` that says why where `read` throws or gives no
/// rows.
#[wasm_bindgen]
pub fn unsent(person: &str, read: &Function) -> Result<String, JsError> {
    host::unsent(person, &reads(read)).map_err(thrown)
}

/// Each counted send after the entry `after`, a JavaScript number, the
/// oldest first, as JSON text in the form of an example's `sends`, read
/// through `read`. Throws an `Error` that says why where `after` is not a
/// whole number of 0 or more, or where `read` throws or gives no rows.
#[wasm_bindgen]
pub fn sends(after: f64, read: &Function) -> Result<String, JsError> {
    const SAFE: f64 = 9_007_199_254_740_991.0;
    if !(after.is_finite() && after.fract() == 0.0 && (0.0..=SAFE).contains(&after)) {
        return Err(JsError::new(&format!(
            "after is the number of an entry, a whole number of 0 or more: {after} is not"
        )));
    }
    // A whole number of 0 to 2^53 - 1 converts to u64 exactly.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let after = after as u64;
    host::sends(after, &reads(read)).map_err(thrown)
}

/// The page of the version `version` of the claim `claim`, of any kind,
/// as JSON text in the form of an example's page, each image that the
/// version names at `address` and its fingerprint, read through `read`;
/// `null` where no claim `claim` has the version `version`. Throws an
/// `Error` that says why where `read` throws or gives no rows, or where
/// the tables lack the body or a version that a narrative includes.
#[wasm_bindgen]
pub fn narrative(
    claim: &str,
    version: &str,
    address: &str,
    read: &Function,
) -> Result<String, JsError> {
    host::narrative(claim, version, address, &reads(read)).map_err(thrown)
}

/// The design book of the outline `outline`, or of the view `book` where
/// `outline` is empty, as JSON text in the form of an example's `book`,
/// read through `read`; `null` where the tables hold no outline
/// `outline`. Throws an `Error` that says why where `read` throws or gives
/// no rows.
#[wasm_bindgen]
pub fn book(outline: &str, read: &Function) -> Result<String, JsError> {
    host::book(outline, &reads(read)).map_err(thrown)
}

/// Each level of the store, the whole system, then each repository by
/// name, each followed by its contexts by name, each with the accepted and
/// the proposed versions of the invariants, the decisions, the
/// assumptions and the terms that bind it, as JSON text in the form of an
/// example's `levels`, read through `read`. Throws an `Error` that says
/// why where `read` throws or gives no rows.
#[wasm_bindgen]
pub fn levels(read: &Function) -> Result<String, JsError> {
    host::levels(&reads(read)).map_err(thrown)
}

/// The signed part of a person's act on a batch that waits, or on an
/// intent, read through `read`. For a batch, `asked` is JSON text of
/// `act`, `accept`, `send_back` or `drop`, `claim` and `version` of the
/// batch's head as `waiting` gives them, `person`, `at`, the time in
/// seconds, `fixed`, the number of the newest event that the host's store
/// had fixed, and `reason`, which may be left out. For several batches, it
/// gives, in place of `claim` and `version`, `batches`, an array of each
/// batch's `claim`, `version` and `shape`, which may be left out: one
/// signed part answers all of them, or the `Error`'s message starts with
/// the batch that refuses it, `the batch of <claim>@<version>`. `alone`
/// true beside a `claim` and a `version` names that one version, whatever
/// batch it waits in, and the others of the batch go on waiting. An accept
/// of a narrative takes each waiting version that it includes, and a send
/// back, of a batch or of a version alone, each waiting narrative that
/// includes a version that it takes. For an
/// intent, it gives
/// `intent`, the intent's name, in place of `claim`, no `reason`, and as
/// `act` `accept`, `reject` or `split` of the `version` that waits, or
/// `done`, `reopen` or `cancel` of the `version` that is the intent's
/// words; a split gives `into`, the two intents that it makes, each its
/// `name` and `subject`. A person's new intent is `act` `propose` with its
/// `subject` and, where it has them, `intent`, its name, and `body`, the
/// rest of its words; the answer then gives too the name as `intent`, the
/// `version` and the body's fingerprint as `body`, or, where an intent that
/// is proposed or in progress has the same subject, `stands` alone, with
/// that `intent`, its `version` and its `state`, and nothing to sign.
/// Either gives `stopped`, the object that the
/// function `stopped` gave of the event that stopped the host's tables,
/// where one did, and the judge then gives nothing to sign. Gives JSON
/// text of `signed`, the signed part as the person's key
/// signs it, and `signed_data`, the base64url with no padding of the
/// bytes that a signature signs over it, the challenge of a passkey's
/// signature. For an act on batches it gives too what the person reads
/// before they sign: `takes`, each version that the act takes, its `claim`,
/// `version` and `kind`, with `why` where `asked` does not name it, else
/// null, and `notes`, those that a send back names on it; `remains`, each version that goes on waiting though the act
/// touches it, with `why`; and `rests_on_closed`, each accepted `claim` and
/// `version` with `on`, a source or cause of it that is rejected, withdrawn
/// or a replaced draft, `now`, the version of that claim that counts, and
/// the same in `words`. Throws an `Error` that says why where it does not read
/// `asked`, where the judge refuses the act, or where `read` throws or
/// gives no rows. Where a text of `asked` but a correlation id holds a
/// secret's form, that `Error` alone has `secret`, the place and no part of
/// the value: `field`, the JSON Pointer in `asked`, `line`, counted from 1,
/// `from` and `to`, between which the field's text holds it as `slice`
/// counts, and `form`, the form's name.
#[wasm_bindgen]
pub fn act(asked: &str, read: &Function) -> Result<String, JsValue> {
    host::act(asked, &reads(read)).map_err(refused)
}

/// The signed part of a person's note on a paragraph of a version of any
/// claim, read through `read`: `asked` is JSON text of `claim`, `version`,
/// `paragraph`, its number, 0 for the statement, `words`, `person`, `at`,
/// the time in seconds, `selected`, the words selected in the paragraph,
/// which may be left out, and `stopped`, as `act` takes it. Gives JSON text
/// of `note`, the note's name, and `signed`, the signed part, which the host
/// appends as it is with no signature: no key signs a note, so it gives no
/// bytes to sign (a-note-takes-no-touch-and-the-end-of-a-round-takes-one).
/// Throws an `Error` that says why where it does not read `asked`, where the
/// log holds the note already, naming its entry, where the judge refuses the
/// note, or where `read` throws or gives no rows, and, where a text of
/// `asked` holds a secret's form, one with `secret`, as `act` throws it.
#[wasm_bindgen]
pub fn note(asked: &str, read: &Function) -> Result<String, JsValue> {
    host::note(asked, &reads(read)).map_err(refused)
}

/// The authors of a person's accept or reject, read through `read`:
/// `signed` is its signed part as written, as the person's key signed it.
/// Gives JSON text of `person`, the person who acts, `versions`, each
/// version that the act names in its order with its `claim`, its
/// `version` and its `author`, a person or an agent in the form of an
/// entry's actor, and `by_author`, true where the person proposed one of
/// them, so the cloud's typed method refuses an act on the person's own
/// proposal with no copy of the judge. Throws an `Error` with the judge's
/// words where `signed` is not an entry that boom reads, is of an act that
/// is neither an accept nor a reject, names an actor that is no person or
/// a version that the tables do not hold, or where `read` throws or gives
/// no rows.
#[wasm_bindgen]
pub fn authors(signed: &str, read: &Function) -> Result<String, JsError> {
    host::authors(signed, &reads(read)).map_err(thrown)
}

/// The tables read through the host's `read`.
fn reads(read: &Function) -> Reads<impl Fn(&str, &str) -> Result<String, String> + '_> {
    Reads(move |sql: &str, binds: &str| {
        let rows = read
            .call2(
                &JsValue::NULL,
                &JsValue::from_str(sql),
                &JsValue::from_str(binds),
            )
            .map_err(|thrown| {
                thrown
                    .dyn_ref::<js_sys::Error>()
                    .map(|error| String::from(error.message()))
                    .or_else(|| thrown.as_string())
                    .unwrap_or_else(|| format!("{thrown:?}"))
            })?;
        rows.as_string()
            .ok_or_else(|| "its read gave no text".to_owned())
    })
}

/// A failure as the `Error` that the host's call throws, with its words.
fn thrown(failure: Failure) -> JsError {
    match failure {
        Failure::Refused(why) | Failure::NotRun(why) => JsError::new(&why),
    }
}

/// The refusal of an act or a note as the `Error` that the host's call
/// throws, with `secret`, the place, where it is for a secret.
fn refused(refusal: Refusal) -> JsValue {
    let place = match &refusal {
        Refusal::Secret { found, .. } => js_sys::JSON::parse(&host::secret_json(found)).ok(),
        Refusal::Failure(_) => None,
    };
    let error = JsValue::from(thrown(refusal.into()));
    if let Some(place) = place {
        // An `Error` just made takes a property.
        let _ = js_sys::Reflect::set(&error, &JsValue::from_str("secret"), &place);
    }
    error
}
