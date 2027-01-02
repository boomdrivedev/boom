//! The LiveStore schema of a drive's boom store: its tables, and the
//! materializer of each event (booms-ledger-is-the-drives-boom-store).
//!
//! The tables and the materializer are boom's judge's
//! ([`boom_judge::ledger`]). Each of the schema's materializers calls
//! [`materialize`] with the event as the log holds it, reading through
//! the materializer's query of the tables inside the commit. Each event's
//! arguments come to it as they are, whatever they hold, and the judge
//! holds them to the schema itself: an event that does not hold to its
//! schema counts for nothing, where LiveStore would refuse to materialize
//! it, and the store would stop.

use std::collections::BTreeSet;
use std::sync::{LazyLock, Mutex, PoisonError};

use boom_judge::entry::{class_of, Class};
pub use boom_judge::ledger::{
    materialize, rows_of, state_hash, stop_at, table_names, Logged, TABLES,
};
use livestore_schema::{
    EventDef, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use weir_resident::check::{Fields, Spoken};

use crate::db::{self, Query};
use crate::events::{v1, v2, v5, v6, v7, v8};
use crate::Failure;

/// The event that a materializer is given, as the log holds it.
fn logged(context: &MaterializeContext<'_>, args: Value) -> Logged {
    let event = context.event;
    Logged {
        number: u64::try_from(event.seq_num.global).unwrap_or(0),
        parent: u64::try_from(event.parent_seq_num.global).unwrap_or(0),
        name: event.name.clone(),
        client: event.client_id.clone(),
        session: event.session_id.clone(),
        args,
    }
}

fn materialize_in(
    args: Value,
    context: &MaterializeContext<'_>,
) -> Result<Vec<SqlStatement>, MaterializeError> {
    let event = logged(context, args);
    if let Some(words) = passed_over(class_of(&event.name), &event) {
        eprintln!("{words}");
    }
    materialize(&event, &Query(context)).map_err(|failure| {
        MaterializeError::Other(match failure {
            Failure::Refused(why) | Failure::NotRun(why) => why,
        })
    })
}

/// What this process says of `event`, whose class is `class`: that it
/// passed over it, where the class is skip and it has not said so of this
/// event before, as where the store materializes an event again.
pub fn passed_over(class: Class, event: &Logged) -> Option<String> {
    static SAID: Mutex<BTreeSet<(u64, String, String)>> = Mutex::new(BTreeSet::new());
    let first = class == Class::Skip
        && SAID.lock().unwrap_or_else(PoisonError::into_inner).insert((
            event.number,
            event.name.clone(),
            event.client.clone(),
        ));
    first.then(|| {
        format!(
            "boom: it passed over entry {}, {}, which it does not read and its schema marks skippable",
            event.number, event.name
        )
    })
}

/// An event of boom's schema whose arguments a materializer takes as they
/// are, so that it holds them to the schema itself. Its definition is the
/// one weir's Rust gives the event, so LiveStore keeps the same hash of
/// its schema.
macro_rules! raw_event {
    ($raw:ident, $typed:ty) => {
        /// The event's arguments, as they are.
        #[derive(Serialize, Deserialize, Debug, Clone)]
        #[serde(transparent)]
        pub struct $raw(pub Value);

        impl livestore_schema::Event for $raw {
            const NAME: &'static str = <$typed as livestore_schema::Event>::NAME;

            fn def() -> &'static EventDef<Self> {
                static DEF: LazyLock<EventDef<$raw>> = LazyLock::new(|| {
                    let typed = <$typed as livestore_schema::Event>::def();
                    EventDef::__derive(
                        &typed.name,
                        false,
                        typed
                            .schema
                            .clone()
                            .expect("an event weir writes has its schema"),
                        None,
                        &[],
                    )
                });
                &DEF
            }
        }
    };
}

raw_event!(Registered, v1::Registered);
raw_event!(KeyAdded, v2::KeyAdded);
raw_event!(KeyRemoved, v2::KeyRemoved);
raw_event!(Proposed, v1::Proposed);
raw_event!(Accepted, v1::Accepted);
raw_event!(V2Accepted, v2::Accepted);
raw_event!(RepositorySet, v1::RepositorySet);
raw_event!(Rejected, v1::Rejected);
raw_event!(V2Rejected, v2::Rejected);
raw_event!(Withdrawn, v1::Withdrawn);
raw_event!(Noted, v1::Noted);
raw_event!(Sent, v1::Sent);
raw_event!(Approved, v1::Approved);
raw_event!(Recorded, v1::Recorded);
raw_event!(Appended, v1::Appended);
raw_event!(V5Proposed, v5::Proposed);
raw_event!(V7Proposed, v7::Proposed);
raw_event!(V8Proposed, v8::Proposed);
raw_event!(Deprecated, v8::Deprecated);
raw_event!(IntentProposed, v6::IntentProposed);
raw_event!(IntentAnswered, v7::IntentAnswered);
raw_event!(IntentMarkedDone, v6::IntentMarkedDone);
raw_event!(IntentReopened, v6::IntentReopened);
raw_event!(IntentCanceled, v6::IntentCanceled);

/// The event `name`, one that the judge reads, with the arguments `args`
/// as they are, found by the name that weir's Rust gives its event
/// (a-reader-names-each-event-by-its-stores-generated-definition); none
/// for another name.
pub fn raw(name: &str, args: Value) -> Option<livestore_schema::EventInput> {
    Some(match name {
        <Registered as livestore_schema::Event>::NAME => Registered(args).into(),
        <KeyAdded as livestore_schema::Event>::NAME => KeyAdded(args).into(),
        <KeyRemoved as livestore_schema::Event>::NAME => KeyRemoved(args).into(),
        <Proposed as livestore_schema::Event>::NAME => Proposed(args).into(),
        <Accepted as livestore_schema::Event>::NAME => Accepted(args).into(),
        <V2Accepted as livestore_schema::Event>::NAME => V2Accepted(args).into(),
        <RepositorySet as livestore_schema::Event>::NAME => RepositorySet(args).into(),
        <Rejected as livestore_schema::Event>::NAME => Rejected(args).into(),
        <V2Rejected as livestore_schema::Event>::NAME => V2Rejected(args).into(),
        <Withdrawn as livestore_schema::Event>::NAME => Withdrawn(args).into(),
        <Noted as livestore_schema::Event>::NAME => Noted(args).into(),
        <Sent as livestore_schema::Event>::NAME => Sent(args).into(),
        <Approved as livestore_schema::Event>::NAME => Approved(args).into(),
        <Recorded as livestore_schema::Event>::NAME => Recorded(args).into(),
        <Appended as livestore_schema::Event>::NAME => Appended(args).into(),
        <V5Proposed as livestore_schema::Event>::NAME => V5Proposed(args).into(),
        <V7Proposed as livestore_schema::Event>::NAME => V7Proposed(args).into(),
        <V8Proposed as livestore_schema::Event>::NAME => V8Proposed(args).into(),
        <Deprecated as livestore_schema::Event>::NAME => Deprecated(args).into(),
        <IntentProposed as livestore_schema::Event>::NAME => IntentProposed(args).into(),
        <IntentAnswered as livestore_schema::Event>::NAME => IntentAnswered(args).into(),
        <IntentMarkedDone as livestore_schema::Event>::NAME => IntentMarkedDone(args).into(),
        <IntentReopened as livestore_schema::Event>::NAME => IntentReopened(args).into(),
        <IntentCanceled as livestore_schema::Event>::NAME => IntentCanceled(args).into(),
        _ => return None,
    })
}

/// boom's store as the cloud speaks it, which each opening of the store
/// gives beside [`schema`], so that weir checks each event of a commit as
/// the cloud would check its push. Its events are each event of the pinned
/// set, by the list that weir generates, since the cloud publishes the set
/// (a-tool-builds-each-schema-only-from-its-pinned-set), and the
/// builder of its checkers is the one that weir writes with it. No event
/// of boom's names its maker, as the cloud's definition of boom's store
/// names none: a person's authority is the signature in `signed`.
pub const SPOKEN: Spoken = Spoken {
    names: crate::events::NAMES,
    checker: crate::events::checker,
    makers: &[],
};

/// The fields that hold words that a person or an agent wrote: the signed
/// part of each event that [`IDENTIFIERS`] does not name. A path stands in
/// it as it was written, and no secret does
/// (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).
/// A test holds these two lists to each event of the generated Rust, so an
/// event that a later set adds fails it until someone gives it a reading.
pub const WRITTEN: &[(&str, &str)] = &[
    ("v1.Accepted", SIGNED),
    ("v1.Appended", SIGNED),
    ("v1.Approved", SIGNED),
    ("v1.Noted", SIGNED),
    ("v1.Proposed", SIGNED),
    ("v1.Recorded", SIGNED),
    ("v1.Rejected", SIGNED),
    ("v1.RepositorySet", SIGNED),
    ("v1.Sent", SIGNED),
    ("v1.Withdrawn", SIGNED),
    ("v2.Accepted", SIGNED),
    ("v2.Rejected", SIGNED),
    ("v3.Recorded", SIGNED),
    ("v5.Proposed", SIGNED),
    ("v6.IntentAnswered", SIGNED),
    ("v6.IntentCanceled", SIGNED),
    ("v6.IntentMarkedDone", SIGNED),
    ("v6.IntentProposed", SIGNED),
    ("v6.IntentReopened", SIGNED),
    ("v7.IntentAnswered", SIGNED),
    ("v7.Proposed", SIGNED),
    ("v7.RepositorySet", SIGNED),
    ("v8.Deprecated", SIGNED),
    ("v8.Proposed", SIGNED),
    ("v8.RepositorySet", SIGNED),
];

/// The fields that hold an identifier: the signed part of each act on a
/// key, which holds the key itself, each event's signature, and the bytes
/// of each blob in base64, whose text [`crate::fit`] reads, since base64
/// is itself a long run of mixed characters.
pub const IDENTIFIERS: &[(&str, &str)] = &[
    ("v1.Registered", SIGNED),
    ("v2.KeyAdded", SIGNED),
    ("v2.KeyRemoved", SIGNED),
    ("v1.Accepted", SIGNATURE),
    ("v1.Appended", SIGNATURE),
    ("v1.Approved", SIGNATURE),
    ("v1.Noted", SIGNATURE),
    ("v1.Proposed", SIGNATURE),
    ("v1.Recorded", SIGNATURE),
    ("v1.Registered", SIGNATURE),
    ("v1.Rejected", SIGNATURE),
    ("v1.RepositorySet", SIGNATURE),
    ("v1.Sent", SIGNATURE),
    ("v1.Withdrawn", SIGNATURE),
    ("v2.Accepted", SIGNATURE),
    ("v2.KeyAdded", SIGNATURE),
    ("v2.KeyRemoved", SIGNATURE),
    ("v2.Rejected", SIGNATURE),
    ("v3.Recorded", SIGNATURE),
    ("v5.Proposed", SIGNATURE),
    ("v6.IntentAnswered", SIGNATURE),
    ("v6.IntentCanceled", SIGNATURE),
    ("v6.IntentMarkedDone", SIGNATURE),
    ("v6.IntentProposed", SIGNATURE),
    ("v6.IntentReopened", SIGNATURE),
    ("v7.IntentAnswered", SIGNATURE),
    ("v7.Proposed", SIGNATURE),
    ("v7.RepositorySet", SIGNATURE),
    ("v8.Deprecated", SIGNATURE),
    ("v8.Proposed", SIGNATURE),
    ("v8.RepositorySet", SIGNATURE),
    ("v1.Accepted", BYTES),
    ("v1.Appended", BYTES),
    ("v1.Approved", BYTES),
    ("v1.Noted", BYTES),
    ("v1.Proposed", BYTES),
    ("v1.Recorded", BYTES),
    ("v1.Registered", BYTES),
    ("v1.Rejected", BYTES),
    ("v1.RepositorySet", BYTES),
    ("v1.Sent", BYTES),
    ("v1.Withdrawn", BYTES),
    ("v2.Accepted", BYTES),
    ("v2.KeyAdded", BYTES),
    ("v2.KeyRemoved", BYTES),
    ("v2.Rejected", BYTES),
    ("v3.Recorded", BYTES),
    ("v5.Proposed", BYTES),
    ("v6.IntentAnswered", BYTES),
    ("v6.IntentCanceled", BYTES),
    ("v6.IntentMarkedDone", BYTES),
    ("v6.IntentProposed", BYTES),
    ("v6.IntentReopened", BYTES),
    ("v7.IntentAnswered", BYTES),
    ("v7.Proposed", BYTES),
    ("v7.RepositorySet", BYTES),
    ("v8.Deprecated", BYTES),
    ("v8.Proposed", BYTES),
    ("v8.RepositorySet", BYTES),
];

/// The field of an event that holds its entry's signed part.
pub const SIGNED: &str = "/signed";

/// The field of an event that holds its signature.
pub const SIGNATURE: &str = "/signature";

/// The field of an event that holds the bytes of each blob that it
/// carries.
pub const BYTES: &str = "/blobs/*/bytes";

/// What boom says of the fields of its events, which each opening of the
/// store gives beside [`SPOKEN`].
pub fn fields() -> Fields {
    Fields {
        written: WRITTEN,
        identifiers: IDENTIFIERS,
        ..Fields::default()
    }
}

/// The store's LiveStore schema: its tables, and the materializer of each
/// event that the judge reads or skips. Any other event has none, so
/// LiveStore keeps it in the log and changes no table, and the judge gives
/// nothing for the events after it: the tables stop before it, and the
/// store's sync goes on (no-event-stops-a-stores-tables). So they do
/// before an entry of a rule set later than the judge's, whose
/// materializer gives nothing ([`stop_at`]). The schema is given
/// unbuilt, as weir-resident's opening takes it, which adds its table of
/// the build and builds it
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub fn schema() -> SchemaBuilder {
    let mut builder = Schema::builder();
    for table in TABLES.iter() {
        builder = builder.table(table.clone());
    }
    builder
        .materialize::<Registered, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<KeyAdded, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<KeyRemoved, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Proposed, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Accepted, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<V2Accepted, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<RepositorySet, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Rejected, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<V2Rejected, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Withdrawn, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Noted, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Sent, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Approved, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Recorded, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Appended, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<V5Proposed, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<V7Proposed, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<V8Proposed, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Deprecated, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<IntentProposed, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<IntentAnswered, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<IntentMarkedDone, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<IntentReopened, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<IntentCanceled, _>(|raw, context| materialize_in(raw.0, context))
}

/// A connection in memory holding the store's tables, empty.
pub fn in_memory() -> Result<db::Sqlite, Failure> {
    let conn = rusqlite::Connection::open_in_memory().map_err(db::sqlite)?;
    for table in TABLES.iter() {
        for statement in table.ddl() {
            conn.execute_batch(&statement).map_err(db::sqlite)?;
        }
    }
    Ok(db::Sqlite(conn))
}

/// The tables that `events`, in order, make, replayed in memory by the
/// same materializers the store runs, for `boom verify` to compare with
/// the store's tables.
pub fn replay(events: &[Logged]) -> Result<db::Sqlite, Failure> {
    let conn = in_memory()?;
    for event in events {
        let writes = materialize(event, &conn)?;
        db::run(&conn, &writes)?;
    }
    Ok(conn)
}
