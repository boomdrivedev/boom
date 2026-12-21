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

use std::sync::LazyLock;

pub use boom_judge::ledger::{materialize, rows_of, state_hash, table_names, Logged, TABLES};
use livestore_schema::{
    EventDef, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use weir_resident::check::Spoken;

use crate::db::{self, Query};
use crate::events::{v1, v2, v5, v6, v7};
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
    materialize(&logged(context, args), &Query(context)).map_err(|failure| {
        MaterializeError::Other(match failure {
            Failure::Refused(why) | Failure::NotRun(why) => why,
        })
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
raw_event!(PrivateNameAdded, v2::PrivateNameAdded);
raw_event!(PrivateNameRemoved, v2::PrivateNameRemoved);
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
raw_event!(IntentProposed, v6::IntentProposed);
raw_event!(IntentAnswered, v7::IntentAnswered);
raw_event!(V6IntentAnswered, v6::IntentAnswered);
raw_event!(V7RepositorySet, v7::RepositorySet);
raw_event!(IntentMarkedDone, v6::IntentMarkedDone);
raw_event!(IntentReopened, v6::IntentReopened);
raw_event!(IntentCanceled, v6::IntentCanceled);

/// The event `name` with the arguments `args` as they are, for another
/// program's commit of an event that boom would not write, as a test
/// commits one, found by the name that weir's Rust gives its event
/// (a-reader-names-each-event-by-its-stores-generated-definition); none
/// for a name that is not one of boom's events.
pub fn raw(name: &str, args: Value) -> Option<livestore_schema::EventInput> {
    Some(match name {
        <Registered as livestore_schema::Event>::NAME => Registered(args).into(),
        <KeyAdded as livestore_schema::Event>::NAME => KeyAdded(args).into(),
        <KeyRemoved as livestore_schema::Event>::NAME => KeyRemoved(args).into(),
        <PrivateNameAdded as livestore_schema::Event>::NAME => PrivateNameAdded(args).into(),
        <PrivateNameRemoved as livestore_schema::Event>::NAME => PrivateNameRemoved(args).into(),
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
        <IntentProposed as livestore_schema::Event>::NAME => IntentProposed(args).into(),
        <IntentAnswered as livestore_schema::Event>::NAME => IntentAnswered(args).into(),
        <V6IntentAnswered as livestore_schema::Event>::NAME => V6IntentAnswered(args).into(),
        <V7RepositorySet as livestore_schema::Event>::NAME => V7RepositorySet(args).into(),
        <IntentMarkedDone as livestore_schema::Event>::NAME => IntentMarkedDone(args).into(),
        <IntentReopened as livestore_schema::Event>::NAME => IntentReopened(args).into(),
        <IntentCanceled as livestore_schema::Event>::NAME => IntentCanceled(args).into(),
        _ => return None,
    })
}

/// boom's store as the cloud speaks it, which each opening of the store
/// gives beside [`schema`], so that weir checks each event of a commit as
/// the cloud would check its push. Its versions are those of boom's store
/// that `boomdrivedev/schemas` publishes marked stable, which production
/// speaks, and whose folder boom holds as published: 1, 5, 6 and 7, and
/// not the generated `VERSIONS`
/// (boom-speaks-each-published-version-of-its-store-that-it-holds-whole).
/// Version 2, the events of a key's add and its removal, of a private
/// name's add and its removal, and of a member's accept and reject, which
/// the cloud writes under the member's own permission, is in the schema
/// and its Rust, and weir refuses each of its events, since boom's folder
/// holds a private name's events, which the published version 2 does not:
/// no commit of boom's records a key's or a private name's add or
/// removal, or a member's act as version 2. boom materializes each event
/// of version 2 that syncs to it all the same, since weir checks a commit
/// and never a pull
/// (a-members-act-on-a-batch-is-written-by-a-typed-method-under-their-own-permission). Its check is the one that weir
/// writes from `schema/`. No event of boom's names its maker, as the
/// cloud's definition of boom's store names none: a person's authority is
/// the signature in `signed`.
pub const SPOKEN: Spoken = Spoken {
    versions: &[1, 5, 6, 7],
    check: crate::events::check,
    makers: &[],
};

/// The store's LiveStore schema: its tables, and the materializer of each
/// event. Version 6's answer to an intent's version, in the words that
/// version 7 replaces, and version 7's repository settings are
/// materialized too, so the log holds each entry that syncs to the store,
/// and the judge counts each for nothing, as none that boom reads
/// ([`boom_judge::entry::UNREAD`]). It is given unbuilt, as weir-resident's
/// opening takes it, which adds its table of the build and builds it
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
        .materialize::<PrivateNameAdded, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<PrivateNameRemoved, _>(|raw, context| materialize_in(raw.0, context))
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
        .materialize::<IntentProposed, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<IntentAnswered, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<V6IntentAnswered, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<V7RepositorySet, _>(|raw, context| materialize_in(raw.0, context))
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
