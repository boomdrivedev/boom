//! The judge for a host that speaks JSON text, as a JavaScript host
//! does: an event as the log holds it, read from its JSON; the store's
//! tables, the statements of an event, a table's rows, the batches that
//! wait on a person, each with its open notes, the batches that each
//! accept or reject closed, a person's notes not yet sent, the sends
//! after a position, the page of a version of any claim, with its notes,
//! the design book, each level of the store with the invariants, the
//! decisions, the assumptions and the terms that bind it, the signed part
//! of a person's accept, send back or drop of one batch that waits or of
//! several, and of
//! their act on an intent, each with the
//! bytes that its signature signs, the signed part of a person's note,
//! which no key signs, and the authors of the versions that a
//! person's accept or reject names, each given as JSON; and the reads of
//! the tables through a function of the host's, which takes a statement's
//! SQL and its binds as JSON and gives its rows as JSON
//! (booms-webassembly-judge-speaks-json-text-to-a-javascript-host,
//! booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch,
//! booms-judge-crate-gives-each-level-with-the-claims-that-bind-it,
//! booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch).
//! It builds on every target, and the WebAssembly module exports it.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::act::{
    self, Asked, AskedOfIntent, AskedOfNewIntent, AskedOfNote, Ending, Head, IntentMove, Made,
    WrittenOfIntent, WrittenOfNewIntent,
};
use crate::batch::{self, Batch, Beside, Closed, RestsOnClosed, Shape};
use crate::db::{Db, Row, SqlStatement, SqlValue, Stopped};
use crate::ledger::{self, Logged, TABLES};
use crate::notes::Shown;
use crate::page::{self, Page};
use crate::secret::{self, Found, Passes};
use crate::sends::{self, Send, SentNote};
use crate::view;
use crate::Failure;

/// The fields of an event as the log holds it, in the order a refusal
/// looks for them.
const FIELDS: [&str; 6] = ["number", "parent", "name", "client", "session", "args"];

/// The event that `text` gives, as the log holds it. Refused, saying
/// why, where the text is not JSON, is not an object, lacks one of its
/// fields or holds a field of the wrong form.
pub fn event(text: &str) -> Result<Logged, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("the event is not JSON: {error}"))?;
    let Value::Object(fields) = &value else {
        return Err(format!("the event is not a JSON object: {value}"));
    };
    if let Some(missing) = FIELDS.iter().find(|field| !fields.contains_key(**field)) {
        return Err(format!("the event has no {missing}"));
    }
    serde_json::from_value(value)
        .map_err(|error| format!("the event is not as the log holds it: {error}"))
}

/// The reads of the tables through the host's function: it takes a
/// statement's SQL and its binds, a JSON array, and gives the statement's
/// rows, a JSON array of rows, each an array of its columns' values, or
/// why it could not.
pub struct Reads<F>(pub F);

impl<F: Fn(&str, &str) -> Result<String, String>> Db for Reads<F> {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        let binds = serde_json::to_string(binds)
            .map_err(|error| Failure::not_run(format!("a bind is not JSON: {error}")))?;
        let rows = (self.0)(sql, &binds).map_err(|why| {
            Failure::not_run(format!("the host could not read the tables: {why}"))
        })?;
        let rows: Vec<Vec<Value>> = serde_json::from_str(&rows).map_err(|error| {
            Failure::not_run(format!(
                "the host gave rows that are not a JSON array of rows: {error}"
            ))
        })?;
        Ok(rows.into_iter().map(Row).collect())
    }
}

/// The store's tables, a JSON array: each table's `name`, its `columns`,
/// each with its `name`, its `type` and whether it is `nullable`, its
/// `primaryKey`, the names of its key's columns, and the statements that
/// `create` it and its indexes.
pub fn tables() -> String {
    Value::Array(
        TABLES
            .iter()
            .map(|table| {
                json!({
                    "name": table.name,
                    "columns": table
                        .columns
                        .iter()
                        .map(|column| json!({
                            "name": column.name,
                            "type": column.ty.as_sql(),
                            "nullable": column.nullable,
                        }))
                        .collect::<Vec<_>>(),
                    "primaryKey": table
                        .columns
                        .iter()
                        .filter(|column| column.primary_key)
                        .map(|column| column.name.as_str())
                        .collect::<Vec<_>>(),
                    "create": table.ddl(),
                })
            })
            .collect(),
    )
    .to_string()
}

/// `statements` as a JSON array, each its `sql` and its `bindValues`.
pub fn statements(statements: &[SqlStatement]) -> String {
    Value::Array(
        statements
            .iter()
            .map(|statement| json!({ "sql": statement.sql, "bindValues": statement.binds }))
            .collect(),
    )
    .to_string()
}

/// The statements that materialize the event that `event` gives, read
/// against `db`, the tables before it, as JSON. Refused where the text is
/// no event; an event whose entry boom refuses counts for nothing, and
/// gives the statements of its judgment.
pub fn materialize(event: &str, db: &dyn Db) -> Result<String, Failure> {
    let event = self::event(event).map_err(Failure::Refused)?;
    Ok(statements(&ledger::materialize(&event, db)?))
}

/// The stop that the event that `event` gives makes, where the tables hold
/// each event before it, as a JSON object of its `number`, its `event`,
/// its name, its `rules`, the entry's rule set where that is what the
/// judge does not know, else null, and `words`, what a reader says of the
/// tables; none where the judge reads or skips the event. Refused where
/// the text is no event. A host asks it of the event after the last that
/// `tree` holds, and marks its tables stale where it gives one
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
pub fn stopped(event: &str) -> Result<Option<String>, Failure> {
    let event = self::event(event).map_err(Failure::Refused)?;
    Ok(
        ledger::stop_at(event.number, &event.name, &event.args).map(|stop| {
            json!({
                "number": stop.number,
                "event": stop.event,
                "rules": stop.rules,
                "words": stop.words(),
            })
            .to_string()
        }),
    )
}

/// What the judge does with an event `name`: `read`, `skip` or `stop`, by
/// its name alone. An event that it reads stops the tables too where its
/// entry is of a rule set later than the judge's, which [`stopped`] tells
/// from the whole event. A host names the stop in each act that it asks for
/// ([`act`]).
pub fn reading(name: &str) -> &'static str {
    crate::entry::class_of(name).word()
}

/// Each row of the table `table` read through `db`, in the order of
/// [`ledger::rows_of`], as a JSON array of objects of their columns.
pub fn rows(table: &str, db: &dyn Db) -> Result<String, Failure> {
    let rows = ledger::rows_of(db, table)?;
    let columns: Vec<&str> = TABLES
        .iter()
        .find(|known| known.name == table)
        .map(|known| {
            known
                .columns
                .iter()
                .map(|column| column.name.as_str())
                .collect()
        })
        .unwrap_or_default();
    Ok(Value::Array(
        rows.into_iter()
            .map(|row| {
                let Value::Array(values) = row else {
                    return row;
                };
                Value::Object(
                    columns
                        .iter()
                        .map(|column| (*column).to_owned())
                        .zip(values)
                        .collect::<Map<String, Value>>(),
                )
            })
            .collect(),
    )
    .to_string())
}

/// Each batch that waits on a person, read through `db`, the oldest
/// first, each judged as the accept of the person `accepter`, and of no
/// person where `accepter` is empty, as a JSON array of each batch's
/// [`Batch::json`], the form of an example's `waiting`
/// (booms-judge-crate-computes-the-batches-that-wait-on-a-person).
pub fn waiting(accepter: &str, db: &dyn Db) -> Result<String, Failure> {
    let accepter = Some(accepter).filter(|accepter| !accepter.is_empty());
    let waiting = batch::waiting(db, accepter)?;
    Ok(Value::Array(waiting.batches.iter().map(Batch::json).collect()).to_string())
}

/// Each batch that a person's counted accept or reject closed, read
/// through `db`, the oldest first, as a JSON array of each batch's
/// [`Closed::json`], the form of an example's `closed`
/// (booms-judge-crate-gives-the-batches-that-each-accept-or-reject-closed).
pub fn closed(db: &dyn Db) -> Result<String, Failure> {
    Ok(Value::Array(batch::closed(db)?.iter().map(Closed::json).collect()).to_string())
}

/// The notes of the person `person` not yet sent, read through `db`, in
/// the order written, as a JSON array of each note's [`SentNote::json`],
/// the form of an example's `unsent`
/// (booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends).
pub fn unsent(person: &str, db: &dyn Db) -> Result<String, Failure> {
    Ok(Value::Array(
        sends::unsent(db, person)?
            .iter()
            .map(SentNote::json)
            .collect(),
    )
    .to_string())
}

/// Each counted send after the entry `after`, read through `db`, the
/// oldest first, as a JSON array of each send's [`Send::json`], the form
/// of an example's `sends`
/// (booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends).
pub fn sends(after: u64, db: &dyn Db) -> Result<String, Failure> {
    Ok(Value::Array(
        sends::sends(db, after)?
            .sends
            .iter()
            .map(Send::json)
            .collect(),
    )
    .to_string())
}

/// The page of the version `version` of the claim `claim`, of any kind,
/// read through `db`, each image that the version names at `address` and
/// its fingerprint, as the JSON text of [`Page::json`]; `null` where no
/// claim `claim` has the version `version`
/// (booms-judge-crate-gives-the-page-of-a-version-of-any-claim). It keeps
/// the name that the cloud's page calls it by, from when it gave a
/// narrative's page alone.
pub fn narrative(
    claim: &str,
    version: &str,
    address: &str,
    db: &dyn Db,
) -> Result<String, Failure> {
    Ok(page::page(db, claim, version, address)?
        .as_ref()
        .map_or(Value::Null, Page::json)
        .to_string())
}

/// The design book of the outline `outline`, or of the view `book` where
/// `outline` is empty, read through `db`, as JSON text in the form in
/// which `boom show <outline> --json` gives `book`, the form of an
/// example's `book`; `null` where the tables hold no outline `outline`
/// (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).
pub fn book(outline: &str, db: &dyn Db) -> Result<String, Failure> {
    let outline = Some(outline).filter(|outline| !outline.is_empty());
    let book = view::book_of(db, outline)?;
    serde_json::to_string(&book)
        .map_err(|error| Failure::not_run(format!("the book is not JSON: {error}")))
}

/// Each level of the store read through `db`, the whole system, then each
/// repository by name, each followed by its contexts by name, each with
/// the invariants, the decisions, the assumptions and the terms that bind
/// it, as a JSON array of each level's [`view::Level::json`], the form of
/// an example's `levels`
/// (booms-judge-crate-gives-each-level-with-the-claims-that-bind-it).
pub fn levels(db: &dyn Db) -> Result<String, Failure> {
    Ok(Value::Array(view::levels_of(db)?.iter().map(view::Level::json).collect()).to_string())
}

/// The fields of the act that a host asks for, in the order a refusal
/// looks for them; `reason` may be left out.
const ACT_FIELDS: [&str; 6] = ["act", "claim", "version", "person", "at", "fixed"];

/// The same of an act on an elaboration's batch, which its correlation id
/// names.
const ELABORATION_FIELDS: [&str; 5] = ["act", "correlation", "person", "at", "fixed"];

/// The greatest whole number that a JavaScript number holds exactly,
/// 2^53 - 1.
const SAFE: f64 = 9_007_199_254_740_991.0;

/// The act as a host gives it, its whole numbers read before it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActFields {
    act: String,
    #[serde(default)]
    claim: Option<String>,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    alone: bool,
    #[serde(default)]
    correlation: Option<String>,
    person: String,
    #[serde(rename = "at")]
    _at: Value,
    #[serde(rename = "fixed")]
    _fixed: Value,
    #[serde(default)]
    reason: Option<String>,
}

/// The fields of an act on several batches, in the order a refusal looks
/// for them; `reason` may be left out.
const SEVERAL_FIELDS: [&str; 5] = ["act", "batches", "person", "at", "fixed"];

/// An act on several batches as `act` reads it, its numbers read apart
/// ([`whole`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeveralFields {
    act: String,
    batches: Vec<HeadFields>,
    person: String,
    #[serde(rename = "at")]
    _at: Value,
    #[serde(rename = "fixed")]
    _fixed: Value,
    #[serde(default)]
    reason: Option<String>,
}

/// A batch of an act: by its head, whose `shape` may be left out, or an
/// elaboration's by its correlation id alone; or, with `alone` true, the
/// one version that `claim` and `version` name, whatever batch it waits in.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeadFields {
    #[serde(default)]
    claim: Option<String>,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    alone: bool,
    #[serde(default)]
    shape: Option<String>,
    #[serde(default)]
    correlation: Option<String>,
}

impl HeadFields {
    /// The batch that it names, refused where its shape is none of a
    /// batch's, or where it names a batch in both ways or in neither.
    fn head(self) -> Result<Head, String> {
        if self.alone {
            return match (self.claim, self.version, self.shape, self.correlation) {
                (Some(claim), Some(version), None, None) => Ok(Head::alone(claim, version)),
                _ => Err(
                    "a version alone is named by its claim and version, with no shape and no correlation"
                        .to_owned(),
                ),
            };
        }
        let (claim, version) =
            match (self.claim, self.version, self.correlation) {
                (Some(claim), Some(version), None) => (claim, version),
                (None, None, Some(id)) if self.shape.is_none() => return Ok(Head::Correlation(id)),
                _ => return Err(
                    "a batch is named by its head's claim and version, or by its correlation alone"
                        .to_owned(),
                ),
            };
        let shape = self
            .shape
            .map(|name| {
                Shape::from_name(&name).ok_or_else(|| {
                    format!(
                        "a batch's shape is elaboration, narrative, revision or ruling: {name} is not"
                    )
                })
            })
            .transpose()?;
        Ok(Head::Version {
            claim,
            version,
            shape,
        })
    }
}

/// The fields that an act on an intent takes, in the order a refusal looks
/// for them; `into` and `starts` may be left out.
const INTENT_ACT_FIELDS: [&str; 6] = ["act", "intent", "version", "person", "at", "fixed"];

/// An act on an intent as `act` reads it, its numbers read apart
/// ([`whole`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IntentActFields {
    act: String,
    intent: String,
    version: String,
    person: String,
    #[serde(rename = "at")]
    _at: Value,
    #[serde(rename = "fixed")]
    _fixed: Value,
    #[serde(default)]
    into: Vec<MadeFields>,
    #[serde(default)]
    starts: Option<String>,
}

/// The fields that a person's new intent takes, in the order a refusal
/// looks for them; `intent` and `body` may be left out.
const NEW_INTENT_FIELDS: [&str; 5] = ["act", "subject", "person", "at", "fixed"];

/// A person's new intent as `act` reads it, its numbers read apart
/// ([`whole`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewIntentFields {
    #[serde(rename = "act")]
    _act: Value,
    #[serde(default)]
    intent: Option<String>,
    subject: String,
    #[serde(default)]
    body: Option<String>,
    person: String,
    #[serde(rename = "at")]
    _at: Value,
    #[serde(rename = "fixed")]
    _fixed: Value,
}

/// An intent that a split makes, as `act` reads it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MadeFields {
    name: String,
    subject: String,
}

/// The fields that a note takes, in the order a refusal looks for them;
/// `selected` may be left out.
const NOTE_FIELDS: [&str; 6] = ["claim", "version", "paragraph", "words", "person", "at"];

/// A note as `note` reads it, its numbers read apart ([`whole`]).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoteFields {
    claim: String,
    version: String,
    #[serde(rename = "paragraph")]
    _paragraph: Value,
    words: String,
    person: String,
    #[serde(rename = "at")]
    _at: Value,
    #[serde(default)]
    selected: Option<String>,
}

/// `value` as a whole number from 0 to 2^53 - 1, where it is one.
fn whole(value: &Value) -> Option<u64> {
    let number = value.as_f64()?;
    if !(number.is_finite() && number.fract() == 0.0 && (0.0..=SAFE).contains(&number)) {
        return None;
    }
    // A whole number of 0 to 2^53 - 1 converts to u64 exactly.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some(number as u64)
}

/// Why [`act`] or [`note`] gives no signed part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// What was asked holds a secret's form, so no key signs it and no log
    /// keeps it: a refusal of its own form, for a page to mark the place in
    /// the field.
    Secret {
        /// What was asked, `act` or `note`.
        what: &'static str,
        /// Where it holds it.
        found: Found,
    },
    /// Any other refusal, or a call that could not run.
    Failure(Failure),
}

impl From<Failure> for Refusal {
    fn from(failure: Failure) -> Refusal {
        Refusal::Failure(failure)
    }
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Failure {
        match refusal {
            Refusal::Failure(failure) => failure,
            Refusal::Secret { what, found } => Failure::Refused(format!(
                "the {what} holds a secret in the field `{}`, on line {}: {}. Take it out, and replace the secret where it is in use",
                found.field, found.line, found.form
            )),
        }
    }
}

/// `found` as JSON text of `field`, `line`, `from`, `to` and `form`.
pub fn secret_json(found: &Found) -> String {
    json!({
        "field": found.field,
        "line": found.line,
        "from": found.letters.start,
        "to": found.letters.end,
        "form": found.form.to_string(),
    })
    .to_string()
}

/// The ending that `word`, the words of a reject's `round`, names.
fn ending_of(word: &str) -> Result<Ending, String> {
    match word {
        "accept" => Ok(Ending::Accept),
        "send_back" => Ok(Ending::SendBack),
        "drop" => Ok(Ending::Drop),
        other => Err(format!(
            "an act is accept, send_back or drop: {other} is not"
        )),
    }
}

/// The act on an intent that `word`, the word of its command, names, a
/// split into `into`, an accept with what it `starts`; refused where
/// another act names intents to make or what it starts.
fn move_of(word: &str, into: Vec<Made>, starts: Option<String>) -> Result<IntentMove, String> {
    let starts_work = starts.is_some();
    let named = match word {
        "accept" => IntentMove::Accept { starts },
        "reject" => IntentMove::Reject,
        "split" => IntentMove::Split(into.clone()),
        "done" => IntentMove::Done,
        "reopen" => IntentMove::Reopen,
        "cancel" => IntentMove::Cancel,
        other => {
            return Err(format!(
            "an act on an intent is propose, accept, reject, split, done, reopen or cancel: {other} is not"
        ))
        }
    };
    if starts_work && word != "accept" {
        return Err(format!(
            "only an accept names what it starts: this act is {word}"
        ));
    }
    if !into.is_empty() && word != "split" {
        return Err(format!(
            "only a split names the intents it makes: this act is {word}"
        ));
    }
    Ok(named)
}

/// The time `at` of `fields`, refused where it is not a whole number of 0
/// or more.
fn at_of(fields: &Map<String, Value>) -> Result<u64, String> {
    whole(&fields["at"]).ok_or_else(|| {
        format!(
            "at is a time in seconds, a whole number of 0 or more: {} is not",
            fields["at"]
        )
    })
}

/// The numbers `at` and `fixed` of an act's `fields`, refused where one is
/// not a whole number of 0 or more.
fn at_and_fixed(fields: &Map<String, Value>) -> Result<(u64, u64), String> {
    let at = at_of(fields)?;
    let fixed = whole(&fields["fixed"]).ok_or_else(|| {
        format!(
            "fixed is the number of an entry, a whole number of 0 or more: {} is not",
            fields["fixed"]
        )
    })?;
    Ok((at, fixed))
}

/// The signed part of the act that `text` asks for, read through `db`,
/// with the bytes that a signature signs over it, as JSON text of
/// `signed`, the signed part as written, and `signed_data`, the base64url
/// of the bytes with no padding, the challenge of a passkey's signature
/// (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch).
/// `text` is a JSON object of `person`, `at`, the time in seconds,
/// `fixed`, the newest event that the host's store had fixed, and the act.
/// An act on a batch gives `act`, `accept`, `send_back` or `drop`, `claim`
/// and `version` of the batch's head, and `reason`, which may be left out.
/// An act on an elaboration's batch may give `correlation`, its correlation
/// id, in place of the two, also where one version of the id is left.
/// An act on several batches gives, in place of `claim` and `version`,
/// `batches`, a JSON array of the head of each batch that it answers, its
/// `claim`, its `version` and its `shape`, which may be left out, or the
/// `correlation` alone of an elaboration's batch: one
/// signed part takes all of them, or the act is refused and names the batch
/// that refuses it, in words that start `the batch of <claim>@<version>`,
/// or `the batch of <correlation>`.
/// Beside a `claim` and a `version`, in either form, `alone` true names
/// that one version, whatever batch it waits in: an accept of a narrative
/// takes each waiting version that it includes, and an accept that lacks a waiting
/// source or cause of a version named alone is refused, naming it.
/// A send back, of a batch or of a version alone, takes too each waiting
/// narrative that includes a version that it takes, as `boom reject
/// --send-back` does.
/// An act on a batch gives too what its person reads before they sign
/// (the-book-and-the-drawer-take-notes-and-send-them), each an array:
/// `takes`, each version of the act in its order, its `claim`, `version` and
/// `kind`, with `why` the act takes it where `text` does not name it, else
/// null, and `notes`, the notes of its claim that a send back names, each as
/// a batch that waits gives a note; `remains`, each version that goes on waiting though the act
/// touches it, with `why`; and `rests_on_closed`, each source or cause of an
/// accepted version that is rejected, withdrawn or a replaced draft, the
/// accepted `claim` and `version`, `on`, that source with its `status`,
/// `now`, the `version` and `status` of its claim that counts now or null,
/// and the same in `words`.
/// An act on an intent gives `intent`, its name, in place of `claim`:
/// `act`, `accept`, `reject`, `split`, `done`, `reopen` or `cancel`,
/// `version`, the version that waits for an answer and the intent's words
/// for the other three, and, for a split, `into`, the two intents that it
/// makes, each its `name` and its `subject`. An accept may give `starts`,
/// the digest of what it starts, 64 lowercase hexadecimal characters, which
/// the signed part then holds as given; where one press accepts several
/// intents, the host asks for each accept with the same digest.
/// A person's new intent gives `act` `propose`, `subject`, one line, and,
/// where it has them, `intent`, its name, and `body`, the rest of its words
/// as text; it gives no `version`, which the judge computes. With no name,
/// the judge makes one from the subject that no intent holds. Its answer
/// gives, beside `signed` and `signed_data`, `intent`, the name, `version`,
/// and `body`, the fingerprint by which the event names the body that it
/// carries, or null. Where an intent that is proposed or in progress has the
/// same subject, spaces and case apart, there is nothing to sign, and the
/// answer is `stands` alone: that intent's name as `intent`, its `version`
/// with the subject and its `state`.
/// An act on a batch or on an intent may give `stopped`, the
/// event that stopped the host's tables as [`stopped`] gives it, its
/// `number`, its `event` and its `rules`, or null: the judge reads the
/// tables and no log, so only the host knows it, and it gives no bytes to
/// sign where one is named. Refused, saying why, where the text is not
/// JSON, is not an object, lacks a field, names another act,
/// gives a time or an entry that is not a whole number from 0 to
/// 2^53 - 1, holds a field of another form or one that it does not read,
/// gives a reason with an accept, `into` with an act that is no split or
/// `starts` with an act on an intent that is no accept,
/// or repeats an act that the log holds from the person, and with the
/// judge's words where the judge refuses the act ([`act::written`],
/// [`act::written_of_intent`], [`act::written_of_new_intent`]). Before any
/// of these it is refused where it holds a secret ([`Refusal::Secret`]).
pub fn act(text: &str, db: &dyn Db) -> Result<String, Refusal> {
    let fields = &fields_of(text, "act")?;
    if fields.get("act").and_then(Value::as_str) == Some("propose") {
        return Ok(new_intent(fields, db)?);
    }
    if fields.contains_key("intent") {
        let asked = asked_of_intent(fields).map_err(Failure::Refused)?;
        return match act::written_of_intent(db, &asked)? {
            WrittenOfIntent::ToSign(written) => Ok(json!({
                "signed": written.signed,
                "signed_data": URL_SAFE_NO_PAD.encode(&written.signed_data),
            })
            .to_string()),
            WrittenOfIntent::Repeats { seq, .. } => Err(act::repeated(seq).into()),
        };
    }
    let asked = asked_of_batch(fields).map_err(Failure::Refused)?;
    let written = act::written(db, &asked)?;
    let takes: Vec<Value> = written
        .takes
        .iter()
        .map(|named| {
            let with = written.goes_with.iter().find(|with| with.named == *named);
            json!({
                "claim": named.name,
                "version": named.version,
                "kind": named.kind.as_str(),
                "why": with.map(|with| &with.why),
                "notes": written.notes_at(named).into_iter().map(Shown::json).collect::<Vec<_>>(),
            })
        })
        .collect();
    let remains: Vec<Value> = written.remains.iter().map(Beside::json).collect();
    let rests_on_closed: Vec<Value> = written
        .rests_on_closed
        .iter()
        .map(RestsOnClosed::json)
        .collect();
    Ok(json!({
        "signed": written.signed,
        "signed_data": URL_SAFE_NO_PAD.encode(&written.signed_data),
        "takes": takes,
        "remains": remains,
        "rests_on_closed": rests_on_closed,
    })
    .to_string())
}

/// The signed part of the new intent that `fields` ask for, or the intent
/// that stands with the same words, as [`act`] gives them.
fn new_intent(fields: &Map<String, Value>, db: &dyn Db) -> Result<String, Failure> {
    let asked = asked_of_new_intent(fields).map_err(Failure::Refused)?;
    let given = match act::written_of_new_intent(db, &asked)? {
        WrittenOfNewIntent::ToSign {
            signed,
            signed_data,
            intent,
        } => json!({
            "signed": signed,
            "signed_data": URL_SAFE_NO_PAD.encode(&signed_data),
            "intent": intent.name,
            "version": intent.version,
            "body": intent.body,
        }),
        WrittenOfNewIntent::Stands(stands) => json!({
            "stands": {
                "intent": stands.name,
                "version": stands.version,
                "state": stands.state.as_str(),
            },
        }),
    };
    Ok(given.to_string())
}

/// The new intent that `fields` ask for.
fn asked_of_new_intent(fields: &Map<String, Value>) -> Result<AskedOfNewIntent, String> {
    holds_each(fields, "act", &NEW_INTENT_FIELDS)?;
    let (at, fixed) = at_and_fixed(fields)?;
    let read: NewIntentFields = as_read(fields, "act")?;
    Ok(AskedOfNewIntent {
        name: read.intent,
        subject: read.subject,
        body: read.body,
        person: read.person,
        at,
        fixed,
    })
}

/// The signed part of the note that `text` asks for, read through `db`, as
/// JSON text of `note`, the note's name, and `signed`, the signed part as
/// written, which its host appends with no signature
/// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one). `text` is a
/// JSON object of `claim`, `version`, `paragraph`, 0 for the statement,
/// `words`, `person`, `at`, the time in seconds, `selected`, the words
/// selected in the paragraph, which may be left out or null, and
/// `stopped`, as [`act`] takes it. Refused, saying why, where the text is
/// not JSON, is not an object, lacks a field, gives a paragraph or a time
/// that is not a whole number from 0 to 2^53 - 1, holds a field of another
/// form or one that it does not read, or asks for a note that the log holds,
/// and with the judge's words where the judge refuses it ([`act::noted`]).
/// Before any of these it is refused where it holds a secret
/// ([`Refusal::Secret`]).
pub fn note(text: &str, db: &dyn Db) -> Result<String, Refusal> {
    let fields = fields_of(text, "note")?;
    let asked = asked_of_note(&fields).map_err(Failure::Refused)?;
    let prepared = act::noted(db, &asked)?;
    if let Some(seq) = prepared.repeats {
        return Err(
            Failure::refused(format!("the note repeats entry {seq}, and adds nothing")).into(),
        );
    }
    Ok(json!({ "note": prepared.note, "signed": prepared.signed }).to_string())
}

/// The note that `fields` ask for.
fn asked_of_note(fields: &Map<String, Value>) -> Result<AskedOfNote, String> {
    holds_each(fields, "note", &NOTE_FIELDS)?;
    let at = at_of(fields)?;
    let paragraph = whole(&fields["paragraph"]).ok_or_else(|| {
        format!(
            "paragraph is the number of a paragraph, a whole number of 0 or more: {} is not",
            fields["paragraph"]
        )
    })?;
    let read: NoteFields = as_read(fields, "note")?;
    Ok(AskedOfNote {
        claim: read.claim,
        version: read.version,
        paragraph,
        words: read.words,
        selected: read.selected,
        person: read.person,
        at,
    })
}

/// The fields of `text`, the JSON object of `what`, an act or a note, less
/// `stopped`. Refused where the text is no JSON object or holds a secret,
/// and not run where `stopped` names the event that stopped the host's
/// tables. The look for a secret comes first, since a later refusal can
/// repeat a value that it does not read.
fn fields_of(text: &str, what: &'static str) -> Result<Map<String, Value>, Refusal> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| Failure::Refused(format!("the {what} is not JSON: {error}")))?;
    // A correlation id names a batch and is in no signed part, so the
    // machine holds it to nothing here either.
    let passes = Passes {
        runs: false,
        field: Some("correlation"),
    };
    if let Some(found) = secret::first_in(&value, passes) {
        return Err(Refusal::Secret { what, found });
    }
    let Value::Object(mut fields) = value else {
        return Err(Failure::Refused(format!("the {what} is not a JSON object: {value}")).into());
    };
    if let Some(stopped) = fields.remove("stopped") {
        let stopped: Option<Stopped> = serde_json::from_value(stopped.clone()).map_err(|_| {
            Failure::Refused(format!(
                "stopped is null, or the number and the event that stopped the tables: {stopped} is not"
            ))
        })?;
        if let Some(stopped) = stopped {
            return Err(Failure::not_run(stopped.words()).into());
        }
    }
    Ok(fields)
}

/// Refuses `fields`, those of `what`, where they lack one of `needed`,
/// naming the first.
fn holds_each(fields: &Map<String, Value>, what: &str, needed: &[&str]) -> Result<(), String> {
    match needed.iter().find(|field| !fields.contains_key(**field)) {
        Some(missing) => Err(format!("the {what} has no {missing}")),
        None => Ok(()),
    }
}

/// `fields`, those of `what`, as `T` reads them.
fn as_read<T: serde::de::DeserializeOwned>(
    fields: &Map<String, Value>,
    what: &str,
) -> Result<T, String> {
    serde_json::from_value(Value::Object(fields.clone()))
        .map_err(|error| format!("the {what} is not as boom reads it: {error}"))
}

/// The act on one batch or on several that `fields` ask for.
fn asked_of_batch(fields: &Map<String, Value>) -> Result<Asked, String> {
    let several = fields.contains_key("batches");
    let needed: &[&str] = if several {
        &SEVERAL_FIELDS
    } else if fields.contains_key("correlation") {
        &ELABORATION_FIELDS
    } else {
        &ACT_FIELDS
    };
    holds_each(fields, "act", needed)?;
    // An act of another form is refused with the other fields' forms.
    if let Some(word) = fields["act"].as_str() {
        ending_of(word)?;
    }
    let (at, fixed) = at_and_fixed(fields)?;
    let (act, batches, person, reason) = if several {
        let read: SeveralFields = as_read(fields, "act")?;
        let heads = read.batches.into_iter().map(HeadFields::head);
        let heads = heads.collect::<Result<Vec<_>, _>>()?;
        (read.act, heads, read.person, read.reason)
    } else {
        let read: ActFields = as_read(fields, "act")?;
        let head = HeadFields {
            claim: read.claim,
            version: read.version,
            alone: read.alone,
            shape: None,
            correlation: read.correlation,
        }
        .head()?;
        (read.act, vec![head], read.person, read.reason)
    };
    let ending = ending_of(&act)?;
    let reason = reason.unwrap_or_default();
    if ending == Ending::Accept && !reason.is_empty() {
        return Err("an accept gives no reason".to_owned());
    }
    Ok(Asked {
        ending,
        batches,
        person,
        at,
        fixed,
        reason,
    })
}

/// The act on an intent that `fields` ask for.
fn asked_of_intent(fields: &Map<String, Value>) -> Result<AskedOfIntent, String> {
    holds_each(fields, "act", &INTENT_ACT_FIELDS)?;
    // An act of another form is refused with the other fields' forms.
    if let Some(word) = fields["act"].as_str() {
        move_of(word, Vec::new(), None)?;
    }
    let (at, fixed) = at_and_fixed(fields)?;
    let read: IntentActFields = as_read(fields, "act")?;
    let into = read
        .into
        .into_iter()
        .map(|made| Made {
            name: made.name,
            subject: made.subject,
        })
        .collect();
    Ok(AskedOfIntent {
        act: move_of(&read.act, into, read.starts)?,
        intent: read.intent,
        version: read.version,
        person: read.person,
        at,
        fixed,
    })
}

/// The authors of the person's accept or reject whose signed part, as
/// written, is `signed`, read through `db`, as JSON text of `person`,
/// `versions`, each with its `claim`, its `version` and its `author` in
/// the form of an entry's actor, and `by_author`, true where the person
/// proposed a version that the act names; refused with the judge's words
/// where it refuses ([`act::authors`]).
pub fn authors(signed: &str, db: &dyn Db) -> Result<String, Failure> {
    let authors = act::authors(db, signed)?;
    Ok(authors_json(&authors).to_string())
}

/// The authors of a person's act as JSON.
pub fn authors_json(authors: &act::Authors) -> Value {
    json!({
        "person": authors.person,
        "versions": authors
            .versions
            .iter()
            .map(|version| json!({
                "claim": version.claim,
                "version": version.version,
                "author": version.author,
            }))
            .collect::<Vec<_>>(),
        "by_author": authors.by_author,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A read through the host's function gives its rows, and a read that
    /// fails, or gives rows that are not JSON, could not run, carrying the
    /// host's words.
    #[test]
    fn the_hosts_function_reads_the_tables() {
        let reads = Reads(|sql: &str, binds: &str| {
            assert_eq!(sql, "SELECT ?");
            assert_eq!(binds, r#"["ada",1,null]"#);
            Ok(r#"[["ada",1]]"#.to_owned())
        });
        let rows = reads
            .rows(
                "SELECT ?",
                &[
                    SqlValue::Text("ada".to_owned()),
                    SqlValue::Integer(1),
                    SqlValue::Null,
                ],
            )
            .unwrap();
        assert_eq!(rows, vec![Row(vec![json!("ada"), json!(1)])]);
        let failing = Reads(|_: &str, _: &str| Err("no such table".to_owned()));
        assert!(matches!(
            failing.rows("SELECT 1", &[]),
            Err(Failure::NotRun(why)) if why.contains("no such table")
        ));
        let garbled = Reads(|_: &str, _: &str| Ok("rows".to_owned()));
        assert!(matches!(
            garbled.rows("SELECT 1", &[]),
            Err(Failure::NotRun(_))
        ));
    }

    /// The tables as JSON name each table of the store with its key and
    /// the statements that create it.
    #[test]
    fn the_tables_as_json() {
        let tables: Value = serde_json::from_str(&tables()).unwrap();
        let claims = tables
            .as_array()
            .unwrap()
            .iter()
            .find(|table| table["name"] == "claims")
            .unwrap();
        assert_eq!(claims["primaryKey"], json!(["name", "term"]));
        assert_eq!(
            claims["columns"][3],
            json!({ "name": "standing", "type": "text", "nullable": true })
        );
        assert!(claims["create"][0]
            .as_str()
            .unwrap()
            .starts_with("create table if not exists \"claims\""));
        assert_eq!(tables.as_array().unwrap().len(), TABLES.len());
    }

    /// The tables name those of the batches, each with its columns and
    /// its key, by which a page knows that the materializer writes them.
    #[test]
    fn the_tables_name_the_batches() {
        let tables: Value = serde_json::from_str(&tables()).unwrap();
        let named: Vec<(&str, Vec<&str>, &Value)> = tables
            .as_array()
            .unwrap()
            .iter()
            .filter(|table| table["name"].as_str().unwrap().contains("batch"))
            .map(|table| {
                let columns = table["columns"].as_array().unwrap();
                (
                    table["name"].as_str().unwrap(),
                    columns
                        .iter()
                        .map(|column| column["name"].as_str().unwrap())
                        .collect(),
                    &table["primaryKey"],
                )
            })
            .collect();
        assert_eq!(
            named,
            [
                (
                    "waiting_batches",
                    vec![
                        "batch",
                        "shape",
                        "since",
                        "claim",
                        "version",
                        "kind",
                        "title",
                        "counts",
                        "proposer",
                        "repositories",
                        "refused",
                        "correlation"
                    ],
                    &json!(["batch", "shape"]),
                ),
                (
                    "waiting_batch_versions",
                    vec![
                        "batch",
                        "shape",
                        "claim",
                        "version",
                        "position",
                        "kind",
                        "status",
                        "proposed_in",
                        "refused",
                        "supersedes"
                    ],
                    &json!(["batch", "shape", "claim", "version"]),
                ),
                (
                    "waiting_batch_notes",
                    vec!["batch", "shape", "note", "claim", "entry", "shown"],
                    &json!(["batch", "shape", "note"]),
                ),
                (
                    "closed_batches",
                    vec![
                        "number",
                        "position",
                        "shape",
                        "claim",
                        "version",
                        "kind",
                        "title",
                        "act",
                        "person",
                        "at",
                        "reason",
                        "correlation"
                    ],
                    &json!(["number", "position"]),
                ),
            ]
        );
    }

    /// The tables name the six of the context map, each with its columns
    /// and its key, by which a page knows that the materializer writes the
    /// map.
    #[test]
    fn the_tables_name_the_map() {
        let tables: Value = serde_json::from_str(&tables()).unwrap();
        let named: Vec<(&str, Vec<&str>, &Value)> = tables
            .as_array()
            .unwrap()
            .iter()
            .filter(|table| table["name"].as_str().unwrap().starts_with("map_"))
            .map(|table| {
                let columns = table["columns"].as_array().unwrap();
                (
                    table["name"].as_str().unwrap(),
                    columns
                        .iter()
                        .map(|column| column["name"].as_str().unwrap())
                        .collect(),
                    &table["primaryKey"],
                )
            })
            .collect();
        assert_eq!(
            named,
            [
                (
                    "map_repositories",
                    vec![
                        "repository",
                        "invariants",
                        "decisions",
                        "assumptions",
                        "terms"
                    ],
                    &json!(["repository"]),
                ),
                (
                    "map_contexts",
                    vec![
                        "context",
                        "version",
                        "statement",
                        "repositories",
                        "invariants",
                        "decisions",
                        "assumptions",
                        "terms"
                    ],
                    &json!(["context"]),
                ),
                (
                    "map_relationships",
                    vec![
                        "relationship",
                        "version",
                        "statement",
                        "pattern",
                        "words",
                        "line",
                        "first_context",
                        "second_context",
                        "equals",
                        "first_roles",
                        "second_roles"
                    ],
                    &json!(["relationship"]),
                ),
                (
                    "map_claims",
                    vec![
                        "relationship",
                        "position",
                        "claim",
                        "version",
                        "kind",
                        "statement",
                        "in_narrative"
                    ],
                    &json!(["relationship", "position"]),
                ),
                (
                    "map_terms",
                    vec![
                        "relationship",
                        "position",
                        "term",
                        "version",
                        "statement",
                        "context"
                    ],
                    &json!(["relationship", "position"]),
                ),
                (
                    "map_narratives",
                    vec!["crossed", "narrative", "kind", "version", "title"],
                    &json!(["crossed", "narrative"]),
                ),
            ]
        );
    }

    /// The tables name those of the book's pages, each with its columns
    /// and its key, by which a page knows that the materializer writes
    /// them, and the index on `claim` of the two that a page reads by it.
    #[test]
    fn the_tables_name_the_pages() {
        let tables: Value = serde_json::from_str(&tables()).unwrap();
        for (name, columns, key) in [
            (
                "levels",
                &["level", "repository", "context", "context_version"][..],
                json!(["level"]),
            ),
            (
                "level_claims",
                &["level", "claim", "version"],
                json!(["level", "claim", "version"]),
            ),
            (
                "page_paragraphs",
                &["claim", "version", "number", "kind", "fingerprint", "html"],
                json!(["claim", "version", "number"]),
            ),
            (
                "page_claims",
                &[
                    "claim",
                    "version",
                    "position",
                    "included",
                    "included_version",
                    "paragraph",
                ],
                json!(["claim", "version", "position"]),
            ),
            (
                "page_notes",
                &[
                    "note",
                    "claim",
                    "version",
                    "paragraph",
                    "entry",
                    "open",
                    "shown",
                ],
                json!(["note"]),
            ),
            (
                "page_relationships",
                &["claim", "version", "relationship", "line"],
                json!(["claim", "version"]),
            ),
            (
                "page_tiers",
                &[
                    "claim",
                    "version",
                    "testing_tier",
                    "planning_tier",
                    "lighter",
                ],
                json!(["claim", "version"]),
            ),
        ] {
            let table = tables
                .as_array()
                .unwrap()
                .iter()
                .find(|table| table["name"] == name)
                .unwrap_or_else(|| panic!("no table {name}"));
            let held: Vec<&str> = table["columns"]
                .as_array()
                .unwrap()
                .iter()
                .map(|column| column["name"].as_str().unwrap())
                .collect();
            assert_eq!(held, columns, "{name}");
            assert_eq!(table["primaryKey"], key, "{name}");
            let indexed = table["create"].as_array().unwrap().iter().any(|create| {
                let create = create.as_str().unwrap();
                create.contains(" index ") && create.contains("(\"claim\")")
            });
            assert_eq!(
                indexed,
                ["level_claims", "page_notes"].contains(&name),
                "{name}: {}",
                table["create"]
            );
        }
    }

    /// The table `versions` gives, among the statements that create it,
    /// the one that creates its index on `name`, `term` and
    /// `proposed_in`, which the read of a claim's versions in the order
    /// proposed searches.
    #[test]
    fn the_tables_index_versions_by_claim() {
        let tables: Value = serde_json::from_str(&tables()).unwrap();
        let versions = tables
            .as_array()
            .unwrap()
            .iter()
            .find(|table| table["name"] == "versions")
            .unwrap();
        let creates: Vec<&str> = versions["create"]
            .as_array()
            .unwrap()
            .iter()
            .map(|statement| statement.as_str().unwrap())
            .collect();
        assert!(
            creates.iter().any(|statement| statement.contains(
                r#"index if not exists "versions_claim" on "versions" ("name", "term", "proposed_in")"#
            )),
            "{creates:?}"
        );
    }

    /// The statements as JSON, each its SQL and its binds.
    #[test]
    fn the_statements_as_json() {
        let written = statements(&[SqlStatement::new(
            "INSERT INTO judgments (seq, counted, reason) VALUES (?, ?, ?)",
            vec![SqlValue::Integer(1), SqlValue::Integer(1), SqlValue::Null],
        )]);
        assert_eq!(
            serde_json::from_str::<Value>(&written).unwrap(),
            json!([{
                "sql": "INSERT INTO judgments (seq, counted, reason) VALUES (?, ?, ?)",
                "bindValues": [1, 1, null],
            }])
        );
    }

    /// Tables with no proposed version give no batch that waits, for a
    /// person or for no person.
    #[test]
    fn no_batch_waits_where_no_version_is_proposed() {
        let empty = Reads(|_: &str, _: &str| Ok("[]".to_owned()));
        assert_eq!(waiting("", &empty).unwrap(), "[]");
        assert_eq!(waiting("ada", &empty).unwrap(), "[]");
    }

    /// Tables with no act give no batch that an act closed.
    #[test]
    fn no_batch_is_closed_where_no_act_is() {
        let empty = Reads(|_: &str, _: &str| Ok("[]".to_owned()));
        assert_eq!(closed(&empty).unwrap(), "[]");
    }

    /// Tables with no note give no note not yet sent and no send, and a
    /// read that fails gives neither, carrying the host's words.
    #[test]
    fn no_note_not_yet_sent_and_no_send_where_no_row_is() {
        let empty = Reads(|_: &str, _: &str| Ok("[]".to_owned()));
        assert_eq!(unsent("chuck", &empty).unwrap(), "[]");
        assert_eq!(sends(0, &empty).unwrap(), "[]");
        let failing = Reads(|_: &str, _: &str| Err("no such table: notes".to_owned()));
        for read in [unsent("chuck", &failing), sends(0, &failing)] {
            assert!(
                matches!(&read, Err(Failure::NotRun(why)) if why.contains("no such table: notes")),
                "{read:?}"
            );
        }
    }

    /// Tables with no row give a book with no outline and no narrative,
    /// and no book of an outline that they do not hold; a read that fails
    /// gives no book, carrying the host's words.
    #[test]
    fn the_book_where_no_row_is() {
        let empty = Reads(|_: &str, _: &str| Ok("[]".to_owned()));
        let book: Value = serde_json::from_str(&book("", &empty).unwrap()).unwrap();
        assert_eq!(
            book,
            json!({
                "outline": null,
                "system": { "narratives": [], "sections": [] },
                "repositories": [],
            })
        );
        assert_eq!(super::book("no-such-outline", &empty).unwrap(), "null");
        let failing = Reads(|_: &str, _: &str| Err("no such table: book".to_owned()));
        for outline in ["", "no-such-outline"] {
            let read = super::book(outline, &failing);
            assert!(
                matches!(&read, Err(Failure::NotRun(why)) if why.contains("no such table: book")),
                "{read:?}"
            );
        }
    }

    /// Tables with no row give the one level `system` with no claim, and a
    /// read that fails gives no level, carrying the host's words.
    #[test]
    fn the_levels_where_no_row_is() {
        let empty = Reads(|_: &str, _: &str| Ok("[]".to_owned()));
        let levels: Value = serde_json::from_str(&levels(&empty).unwrap()).unwrap();
        assert_eq!(
            levels,
            json!([{
                "level": "system",
                "repository": null,
                "context": null,
                "accepted": [],
                "proposed": [],
            }])
        );
        let failing = Reads(|_: &str, _: &str| Err("no such table: claims".to_owned()));
        let read = super::levels(&failing);
        assert!(
            matches!(&read, Err(Failure::NotRun(why)) if why.contains("no such table: claims")),
            "{read:?}"
        );
    }

    /// Tables with no claim give no page.
    #[test]
    fn no_page_where_no_claim_is() {
        let empty = Reads(|_: &str, _: &str| Ok("[]".to_owned()));
        assert_eq!(
            narrative("boom-end-to-end", "aaaaaaaaaaaa", "blob:sha256-", &empty).unwrap(),
            "null"
        );
    }
}
