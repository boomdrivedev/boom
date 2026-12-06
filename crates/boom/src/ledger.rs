//! The LiveStore schema of a drive's boom store: its tables, and the
//! materializer of each event (record-store, "The views are the store's
//! tables"; booms-ledger-is-the-drives-boom-store).
//!
//! Each table is one of boom's views, made by LiveStore's materializers
//! from the store's events. Each materializer is one function of boom's
//! judge: it reads the event's entry from its signed part, reads the rows
//! it needs through the materializer's query, judges the entry by the
//! rules of its rule set, and gives the statements that change the
//! tables, so an entry that fails boom's checks counts for nothing, its
//! judgment kept with why. A materializer adds each event's leaf to the
//! tree, whatever its entry holds (record-log, "The log is proved by a
//! hash tree").
//!
//! A materializer takes its event's arguments as they are, whatever they
//! hold, and holds them to the schema itself: an event that does not hold
//! to its schema counts for nothing, where LiveStore would refuse to
//! materialize it, and the store would stop (ledger-events, "Each event
//! is checked against its schema").

use std::sync::{Arc, LazyLock};

use livestore_schema::{
    Column, Event as _, EventDef, MaterializeContext, MaterializeError, Schema, SqlStatement, Table,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::db::{self, Db, Query, Writes};
use crate::events::v1;
use crate::Failure;

fn text(name: &str) -> Column {
    Column::text(name)
}

fn int(name: &str) -> Column {
    Column::integer(name)
}

/// The store's tables: today's views, the blobs, the files, the design book, the
/// words of the claims that stand, what waits on a person, and the tree.
pub static TABLES: LazyLock<Vec<Table>> = LazyLock::new(|| {
    vec![
        Table::new("persons")
            .column(text("name").primary_key())
            .column(text("key"))
            .column(int("owner"))
            .column(int("registered_in")),
        Table::new("claims")
            .column(text("name").primary_key())
            .column(text("term").primary_key())
            .column(text("kind"))
            .column(text("standing").nullable()),
        Table::new("versions")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("base").nullable())
            .column(text("statement"))
            .column(text("scenarios"))
            .column(text("body").nullable())
            .column(text("proposer"))
            .column(int("proposed_in"))
            .column(text("status"))
            .column(text("decided_by").nullable())
            .column(int("decided_in").nullable())
            .column(text("reason").nullable())
            .column(text("repositories"))
            .column(text("contexts"))
            .column(text("imported").nullable())
            .column(text("proposal")),
        Table::new("repositories")
            .column(text("name").primary_key())
            .column(text("remote"))
            .column(int("session"))
            .column(text("set_by"))
            .column(int("set_in")),
        Table::new("judgments")
            .column(int("seq").primary_key())
            .column(int("counted"))
            .column(text("reason").nullable()),
        Table::new("edges")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("edge").primary_key())
            .column(int("position").primary_key())
            .column(text("target_name").nullable())
            .column(text("target_version").nullable())
            .column(text("artifact").nullable())
            .column(text("origin").nullable())
            .index("edges_target", &["target_name"])
            .index("edges_artifact", &["artifact"]),
        Table::new("paths")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(int("position").primary_key())
            .column(text("repository"))
            .column(text("pattern"))
            .index("paths_repository", &["repository"]),
        Table::new("bindings")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("context").primary_key())
            .column(text("context_version"))
            .index("bindings_context", &["context"]),
        Table::new("notes")
            .column(text("name").primary_key())
            .column(text("narrative"))
            .column(text("version"))
            .column(int("paragraph"))
            .column(text("fingerprint"))
            .column(text("words"))
            .column(text("person"))
            .column(int("at"))
            .column(int("noted_in"))
            .index("notes_narrative", &["narrative"]),
        Table::new("acts")
            .column(int("seq").primary_key())
            .column(text("act_hash"))
            .column(text("act"))
            .column(int("counted"))
            .column(text("signer").nullable())
            .column(text("signed"))
            .column(text("signature").nullable())
            .index("acts_hash", &["act_hash"])
            .index("acts_signer", &["signer"]),
        Table::new("links")
            .column(int("seq").primary_key())
            .column(int("position").primary_key())
            .column(text("target"))
            .index("links_target", &["target"]),
        Table::new("approvals")
            .column(text("act_hash").primary_key())
            .column(int("seq"))
            .column(text("plan"))
            .column(text("covers")),
        Table::new("changes")
            .column(text("act_hash").primary_key())
            .column(int("seq"))
            .column(text("repository"))
            .column(text("name"))
            .column(text("version"))
            .column(text("base").nullable())
            .index("changes_name", &["repository", "name"]),
        Table::new("change_files")
            .column(text("act_hash").primary_key())
            .column(text("path").primary_key())
            .column(text("sha256"))
            .index("change_files_sha256", &["sha256"]),
        Table::new("blobs")
            .column(text("fingerprint").primary_key())
            .column(text("bytes")),
        // Each file that an event lists, by its fingerprint, and its size:
        // its bytes lie beside the store (ledger-events, "An event lists
        // the files that its entry names first").
        Table::new("files")
            .column(text("fingerprint").primary_key())
            .column(int("size")),
        // The design book: each narrative in its order, with its part,
        // its chapter, its section and its mark, after the row of its
        // outline (views).
        Table::new("book")
            .column(int("position").primary_key())
            .column(text("part"))
            .column(text("chapter"))
            .column(text("section"))
            .column(text("name"))
            .column(text("version"))
            .column(text("title"))
            .column(text("status"))
            .column(int("open_notes"))
            .column(int("held"))
            .column(text("body").nullable()),
        // The words of each claim that stands, which a search puts in its
        // table in memory (claim-search).
        Table::new("search")
            .column(text("name").primary_key())
            .column(text("term").primary_key())
            .column(text("version"))
            .column(text("legacy").nullable())
            .column(text("statement"))
            .column(text("section").nullable())
            .column(text("scenarios"))
            .column(text("body").nullable()),
        // Each version that waits on a person, its author and the entry
        // that proposed it (narrative-page, "The batches that wait on a
        // person").
        Table::new("waiting")
            .column(text("name").primary_key())
            .column(text("term"))
            .column(text("version").primary_key())
            .column(text("author"))
            .column(int("proposed_in"))
            .index("waiting_proposed_in", &["proposed_in"]),
        Table::new("tree")
            .column(int("number").primary_key())
            .column(text("leaf"))
            .column(text("head")),
        Table::new("tree_edge")
            .column(int("level").primary_key())
            .column(text("hash")),
    ]
});

/// The hash of the tables' shape, which names the file of the store's
/// tables, `state<hash>.db`: a change of shape names another file, and
/// the store builds its tables again from the log.
pub fn state_hash() -> String {
    livestore_schema::migration::state_hash(TABLES.iter())
}

/// The names of the store's tables, in the order of [`TABLES`].
pub fn table_names() -> Vec<&'static str> {
    TABLES.iter().map(|table| table.name.as_str()).collect()
}

/// An event as the log holds it: its place, its name, its writer, the
/// client id and the session id, and its arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Logged {
    /// Its number in the log, from 1.
    pub number: u64,
    /// The number of the event before it.
    pub parent: u64,
    /// Its name.
    pub name: String,
    /// The client id that LiveStore records with it.
    pub client: String,
    /// The session id that LiveStore records with it.
    pub session: String,
    /// Its arguments.
    pub args: Value,
}

impl Logged {
    fn placed(&self) -> crate::tree::Placed<'_> {
        crate::tree::Placed {
            number: self.number,
            parent: self.parent,
            name: &self.name,
            client: &self.client,
            session: &self.session,
            args: &self.args,
        }
    }
}

/// The statements that materialize `event`, read against `db`, the
/// tables before it: its leaf and the tree's head at it, then its entry
/// judged and, where it counts, the rows it changes.
pub fn materialize(event: &Logged, db: &dyn Db) -> Result<Vec<SqlStatement>, Failure> {
    let mut writes = Writes::default();
    grow_tree(event, db, &mut writes)?;
    crate::store::materialize_entry(event, db, &mut writes)?;
    Ok(writes.0)
}

/// Adds `event`'s leaf to the tree: its row in `tree`, with the head at
/// it, and the tree's right edge after it.
fn grow_tree(event: &Logged, db: &dyn Db, writes: &mut Writes) -> Result<(), Failure> {
    let mut edge = crate::tree::Edge::new();
    for row in db.rows("SELECT level, hash FROM tree_edge", &[])? {
        edge.insert(
            u32::try_from(row.get::<i64>(0)?).unwrap_or(0),
            row.get::<String>(1)?,
        );
    }
    let leaf = crate::tree::leaf(&event.placed());
    crate::tree::push(&mut edge, leaf.clone());
    let head = crate::tree::head(&edge);
    writes.exec(
        "INSERT OR REPLACE INTO tree (number, leaf, head) VALUES (?, ?, ?)",
        crate::binds![event.number, leaf, head],
    );
    writes.exec("DELETE FROM tree_edge", Vec::new());
    for (level, hash) in edge {
        writes.exec(
            "INSERT INTO tree_edge (level, hash) VALUES (?, ?)",
            crate::binds![i64::from(level), hash],
        );
    }
    Ok(())
}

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
raw_event!(Proposed, v1::Proposed);
raw_event!(Accepted, v1::Accepted);
raw_event!(RepositorySet, v1::RepositorySet);
raw_event!(Rejected, v1::Rejected);
raw_event!(Withdrawn, v1::Withdrawn);
raw_event!(Noted, v1::Noted);
raw_event!(Approved, v1::Approved);
raw_event!(Recorded, v1::Recorded);
raw_event!(Appended, v1::Appended);

/// The event `name` with the arguments `args` as they are, for another
/// program's commit of an event that boom would not write, as a test
/// commits one; none for a name that is not one of boom's events.
pub fn raw(name: &str, args: Value) -> Option<livestore_schema::EventInput> {
    Some(match name {
        "v1.Registered" => Registered(args).into(),
        "v1.Proposed" => Proposed(args).into(),
        "v1.Accepted" => Accepted(args).into(),
        "v1.RepositorySet" => RepositorySet(args).into(),
        "v1.Rejected" => Rejected(args).into(),
        "v1.Withdrawn" => Withdrawn(args).into(),
        "v1.Noted" => Noted(args).into(),
        "v1.Approved" => Approved(args).into(),
        "v1.Recorded" => Recorded(args).into(),
        "v1.Appended" => Appended(args).into(),
        _ => return None,
    })
}

/// The store's LiveStore schema: its tables, and the materializer of each
/// event.
pub fn schema() -> Arc<Schema> {
    let mut builder = Schema::builder();
    for table in TABLES.iter() {
        builder = builder.table(table.clone());
    }
    builder
        .materialize::<Registered, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Proposed, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Accepted, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<RepositorySet, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Rejected, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Withdrawn, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Noted, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Approved, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Recorded, _>(|raw, context| materialize_in(raw.0, context))
        .materialize::<Appended, _>(|raw, context| materialize_in(raw.0, context))
        .build()
}

/// A connection in memory holding the store's tables, empty.
pub fn in_memory() -> Result<rusqlite::Connection, Failure> {
    let conn = rusqlite::Connection::open_in_memory()?;
    for table in TABLES.iter() {
        for statement in table.ddl() {
            conn.execute_batch(&statement)?;
        }
    }
    Ok(conn)
}

/// The tables that `events`, in order, make, replayed in memory by the
/// same materializers the store runs (record-store, "boom verify checks
/// the log and rebuilds the views").
pub fn replay(events: &[Logged]) -> Result<rusqlite::Connection, Failure> {
    let conn = in_memory()?;
    for event in events {
        let writes = materialize(event, &conn)?;
        db::run(&conn, &writes)?;
    }
    Ok(conn)
}

/// Each row of the table `table` read through `db`, in order, as JSON.
pub fn rows_of(db: &dyn Db, table: &str) -> Result<Vec<Value>, Failure> {
    let table = TABLES
        .iter()
        .find(|known| known.name == table)
        .ok_or_else(|| Failure::not_run(format!("the store has no table {table}")))?;
    let columns: Vec<String> = table
        .columns
        .iter()
        .map(|column| format!("\"{}\"", column.name))
        .collect();
    let keys: Vec<String> = table
        .columns
        .iter()
        .filter(|column| column.primary_key)
        .map(|column| format!("\"{}\"", column.name))
        .collect();
    let order = if keys.is_empty() {
        columns.join(", ")
    } else {
        keys.join(", ")
    };
    let sql = format!(
        "SELECT {} FROM \"{}\" ORDER BY {order}",
        columns.join(", "),
        table.name
    );
    Ok(db
        .rows(&sql, &[])?
        .into_iter()
        .map(|row| Value::Array(row.0))
        .collect())
}

/// Each typed event of the schema, for the tests to name.
pub fn names() -> [&'static str; 10] {
    [
        v1::Registered::NAME,
        v1::Proposed::NAME,
        v1::Accepted::NAME,
        v1::RepositorySet::NAME,
        v1::Rejected::NAME,
        v1::Withdrawn::NAME,
        v1::Noted::NAME,
        v1::Approved::NAME,
        v1::Recorded::NAME,
        v1::Appended::NAME,
    ]
}
