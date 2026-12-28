//! How boom's judge reads the tables of a drive's store, which are its
//! views, and writes them.
//!
//! Every read goes through [`Db`]: SQL that reads, with its binds, and
//! the rows it gives, each its values in the order of the statement's
//! columns. Its host gives the [`Db`]: boom's store, a connection of
//! boom's own, or a JavaScript host's function in the WebAssembly build.
//! A materializer never writes: it gives the statements that change the
//! tables, which [`Writes`] gathers.

use serde::{Deserialize, Serialize};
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

    /// The event that stopped the tables, which hold each event before it
    /// and none from it on: none where they hold the whole log, as tables
    /// that are read with no log beside them do.
    fn stopped(&self) -> Result<Option<Stopped>, Failure> {
        Ok(None)
    }
}

/// The event that stopped a store's tables: one that the judge neither
/// reads nor passes over, or whose entry is of a rule set later than the
/// judge's (no-event-stops-a-stores-tables,
/// each-event-is-critical-unless-its-schema-marks-it-skippable).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stopped {
    /// Its number in the log.
    pub number: u64,
    /// Its name.
    pub event: String,
    /// The rule set of its entry, where the judge reads the event and does
    /// not know the rule set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<u64>,
}

impl Stopped {
    /// What a reader of the tables says of them.
    pub fn words(&self) -> String {
        let Stopped { number, event, .. } = self;
        match self.rules {
            None => format!(
                "the tables are stale: they stop before entry {number}, {event}, which this boom does not read; a newer boom reads it"
            ),
            Some(rules) => format!(
                "the tables are stale: they stop before entry {number}, {event}, of rule set {rules}, which this boom does not know; a newer boom judges it"
            ),
        }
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
