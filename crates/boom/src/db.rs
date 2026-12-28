//! How boom reads the tables of a drive's store, which are its views,
//! and writes them.
//!
//! Every read goes through [`Db`]: SQL that reads, with its binds, and
//! the rows it gives, each its values in the order of the statement's
//! columns. The store's tables are read the same way wherever they are:
//! through weir-resident's read of them where a command holds the store alone,
//! through `boom host` where it answers, through a materializer's query
//! inside a commit, and through a connection of its own in memory, for
//! a replay. A materializer never writes: it gives the statements that
//! change the tables, which [`Writes`] gathers.

use std::borrow::{Borrow, Cow};
use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use rusqlite::types::ValueRef;
use serde_json::Value;

pub use boom_judge::db::{Bind, Db, FromValue, Row, SqlStatement, SqlValue, Stopped, Writes};

use crate::Failure;

/// A value as rusqlite binds it.
pub fn to_sql(value: &SqlValue) -> rusqlite::types::Value {
    match value {
        SqlValue::Null => rusqlite::types::Value::Null,
        SqlValue::Integer(number) => rusqlite::types::Value::Integer(*number),
        SqlValue::Real(real) => rusqlite::types::Value::Real(*real),
        SqlValue::Text(text) => rusqlite::types::Value::Text(text.clone()),
        SqlValue::Blob(bytes) => rusqlite::types::Value::Blob(bytes.clone()),
    }
}

/// A column's value as JSON: a blob as the array of its bytes, as
/// LiveStore gives it.
fn from_sql(value: ValueRef<'_>) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(number) => number.into(),
        ValueRef::Real(real) => real.into(),
        ValueRef::Text(text) => String::from_utf8_lossy(text).into(),
        ValueRef::Blob(bytes) => bytes.iter().map(|byte| Value::from(*byte)).collect(),
    }
}

/// A rusqlite error as boom gives it: the store could not be read or
/// written. The judge's [`Failure`] takes no rusqlite error itself, so
/// each rusqlite call of boom maps its error with this.
pub fn sqlite(error: rusqlite::Error) -> Failure {
    Failure::not_run(format!("the store could not be read or written: {error}"))
}

/// A connection read as a [`Db`]: one of boom's own, in memory or on a
/// file, or one that LiveStore holds, borrowed. It is the connection in
/// every other way.
pub struct Sqlite<C = rusqlite::Connection>(pub C);

impl<C: Borrow<rusqlite::Connection>> std::ops::Deref for Sqlite<C> {
    type Target = rusqlite::Connection;

    fn deref(&self) -> &rusqlite::Connection {
        self.0.borrow()
    }
}

impl<C: Borrow<rusqlite::Connection>> Db for Sqlite<C> {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        let mut statement = self.prepare_cached(sql).map_err(sqlite)?;
        let columns = statement.column_count();
        let rows = statement
            .query_map(
                rusqlite::params_from_iter(binds.iter().map(to_sql)),
                |row| {
                    (0..columns)
                        .map(|at| row.get_ref(at).map(from_sql))
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .map(Row)
                },
            )
            .map_err(sqlite)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sqlite)?;
        Ok(rows)
    }
}

/// Runs each of `writes` on `conn`, in order.
pub fn run(conn: &rusqlite::Connection, writes: &[SqlStatement]) -> Result<(), Failure> {
    for statement in writes {
        conn.prepare_cached(&statement.sql)
            .map_err(sqlite)?
            .execute(rusqlite::params_from_iter(
                statement.binds.iter().map(to_sql),
            ))
            .map_err(sqlite)?;
    }
    Ok(())
}

/// The reads of a materializer, through its query of the state database
/// inside the commit. LiveStore gives each row as an object of its
/// columns in their order.
pub struct Query<'a>(pub &'a livestore_schema::MaterializeContext<'a>);

impl Db for Query<'_> {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        let rows = self
            .0
            .query(sql, binds)
            .map_err(|error| Failure::not_run(format!("a table could not be read: {error}")))?;
        Ok(rows.into_iter().map(row_of_object).collect())
    }
}

/// A row given as an object of its columns, in their order.
pub fn row_of_object(row: Value) -> Row {
    match row {
        Value::Object(columns) => Row(columns.into_iter().map(|(_, value)| value).collect()),
        Value::Array(values) => Row(values),
        other => Row(vec![other]),
    }
}

/// `sql`, a statement that reads the store's tables, as weir-resident's read
/// of them takes it: refused where SQLite says that it writes, or that it
/// gives no rows, for that read runs any statement. It is prepared on a
/// database in memory that has the same tables, and never run there.
///
/// That read gives each row by the names of its columns, so where two have
/// one name, the statement is read through a table that names each apart.
pub fn that_reads(sql: &str) -> Result<Cow<'_, str>, Failure> {
    static TABLES: Mutex<Option<Sqlite>> = Mutex::new(None);
    let mut held = TABLES.lock().unwrap_or_else(PoisonError::into_inner);
    let tables = match &mut *held {
        Some(tables) => tables,
        none => none.insert(crate::ledger::in_memory()?),
    };
    let statement = tables
        .prepare(sql)
        .map_err(|error| Failure::refused(format!("no such statement reads: {error}")))?;
    if !statement.readonly() || statement.column_count() == 0 {
        return Err(Failure::refused(
            "a read takes a statement that reads, and this one writes",
        ));
    }
    let names = statement.column_names();
    let apart: BTreeSet<&str> = names.iter().copied().collect();
    if apart.len() == names.len() {
        return Ok(Cow::Borrowed(sql));
    }
    let columns: Vec<String> = (0..names.len()).map(|at| format!("c{at}")).collect();
    Ok(Cow::Owned(format!(
        "WITH boom_rows({}) AS (\n{}\n) SELECT * FROM boom_rows",
        columns.join(", "),
        sql.trim_end().trim_end_matches(';')
    )))
}
