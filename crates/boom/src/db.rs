//! How boom reads the tables of a drive's store, and writes them
//! (record-store, "The views are the store's tables").
//!
//! Every read goes through [`Db`]: SQL that reads, with its binds, and
//! the rows it gives, each its values in the order of the statement's
//! columns. The store's tables are read the same way wherever they are:
//! through the store's leader where a command holds the store alone,
//! through `boom host` where it answers, through a materializer's query
//! inside a commit, and through a connection of its own in memory, for
//! a replay. A materializer never writes: it gives the statements that
//! change the tables, which [`Writes`] gathers.

use rusqlite::types::ValueRef;
use serde_json::Value;

pub use livestore_schema::{SqlStatement, SqlValue};

use crate::Failure;

/// One row a read gives: its values, in the order of the statement's
/// columns.
#[derive(Debug, Clone, PartialEq)]
pub struct Row(pub Vec<Value>);

/// What reads a store's tables.
pub trait Db {
    /// The rows that `sql`, a statement that reads, gives with `binds`.
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure>;

    /// The one row that `sql` gives, or none.
    fn row(&self, sql: &str, binds: &[SqlValue]) -> Result<Option<Row>, Failure> {
        Ok(self.rows(sql, binds)?.into_iter().next())
    }
}

impl Row {
    /// The value at `at`, read as `T`.
    pub fn get<T: FromValue>(&self, at: usize) -> Result<T, Failure> {
        let value = self.0.get(at).unwrap_or(&Value::Null);
        T::from_value(value).ok_or_else(|| {
            Failure::not_run(format!(
                "a table could not be read: its column {at} holds {value}"
            ))
        })
    }
}

/// A value a row's column holds, read as Rust.
pub trait FromValue: Sized {
    /// The value, or none where it is not one of these.
    fn from_value(value: &Value) -> Option<Self>;
}

impl FromValue for String {
    fn from_value(value: &Value) -> Option<Self> {
        value.as_str().map(str::to_owned)
    }
}

impl FromValue for i64 {
    fn from_value(value: &Value) -> Option<Self> {
        value
            .as_i64()
            .or_else(|| value.as_f64().map(|real| real as i64))
    }
}

impl FromValue for u64 {
    fn from_value(value: &Value) -> Option<Self> {
        i64::from_value(value).map(|number| u64::try_from(number).unwrap_or(0))
    }
}

impl FromValue for bool {
    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Bool(truth) => Some(*truth),
            other => i64::from_value(other).map(|number| number != 0),
        }
    }
}

impl<T: FromValue> FromValue for Option<T> {
    fn from_value(value: &Value) -> Option<Self> {
        if value.is_null() {
            Some(None)
        } else {
            T::from_value(value).map(Some)
        }
    }
}

/// A value bound to a statement.
pub trait Bind {
    /// The value, as SQLite takes it.
    fn bind(self) -> SqlValue;
}

impl Bind for SqlValue {
    fn bind(self) -> SqlValue {
        self
    }
}

impl Bind for &str {
    fn bind(self) -> SqlValue {
        SqlValue::Text(self.to_owned())
    }
}

impl Bind for &String {
    fn bind(self) -> SqlValue {
        SqlValue::Text(self.clone())
    }
}

impl Bind for String {
    fn bind(self) -> SqlValue {
        SqlValue::Text(self)
    }
}

impl Bind for i64 {
    fn bind(self) -> SqlValue {
        SqlValue::Integer(self)
    }
}

impl Bind for u64 {
    fn bind(self) -> SqlValue {
        SqlValue::Integer(i64::try_from(self).expect("a number fits SQLite's integer"))
    }
}

impl Bind for usize {
    fn bind(self) -> SqlValue {
        (self as u64).bind()
    }
}

impl Bind for bool {
    fn bind(self) -> SqlValue {
        SqlValue::Integer(i64::from(self))
    }
}

impl<T: Bind> Bind for Option<T> {
    fn bind(self) -> SqlValue {
        self.map_or(SqlValue::Null, Bind::bind)
    }
}

impl Bind for &Option<String> {
    fn bind(self) -> SqlValue {
        self.as_deref().bind()
    }
}

/// The binds of a statement, each through [`Bind`].
#[macro_export]
macro_rules! binds {
    ($($value:expr),* $(,)?) => {
        [$($crate::db::Bind::bind($value)),*]
    };
}

/// The statements a write gives, in order, for whoever runs them: a
/// materializer gives them to LiveStore, and a replay in memory runs
/// them on its own connection.
#[derive(Debug, Default)]
pub struct Writes(pub Vec<SqlStatement>);

impl Writes {
    /// Adds the statement `sql` with `binds`.
    pub fn exec(&mut self, sql: &str, binds: impl Into<Vec<SqlValue>>) {
        self.0.push(SqlStatement::new(sql, binds.into()));
    }
}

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

impl From<rusqlite::Error> for Failure {
    fn from(error: rusqlite::Error) -> Self {
        Failure::not_run(format!("the store could not be read or written: {error}"))
    }
}

impl Db for rusqlite::Connection {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        let mut statement = self.prepare_cached(sql)?;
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
            )?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

/// Runs each of `writes` on `conn`, in order.
pub fn run(conn: &rusqlite::Connection, writes: &[SqlStatement]) -> Result<(), Failure> {
    for statement in writes {
        conn.prepare_cached(&statement.sql)?
            .execute(rusqlite::params_from_iter(
                statement.binds.iter().map(to_sql),
            ))?;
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
