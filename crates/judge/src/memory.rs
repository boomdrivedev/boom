//! The store's tables in memory, for the judge's tests.

use crate::db::{Db, Row, SqlStatement, SqlValue};
use crate::Failure;

/// The store's tables in SQLite in memory, read as a [`Db`].
pub struct Memory(rusqlite::Connection);

fn to_sql(value: &SqlValue) -> rusqlite::types::Value {
    match value {
        SqlValue::Null => rusqlite::types::Value::Null,
        SqlValue::Integer(number) => rusqlite::types::Value::Integer(*number),
        SqlValue::Real(real) => rusqlite::types::Value::Real(*real),
        SqlValue::Text(text) => rusqlite::types::Value::Text(text.clone()),
        SqlValue::Blob(bytes) => rusqlite::types::Value::Blob(bytes.clone()),
    }
}

impl Memory {
    /// The tables, empty.
    pub fn new() -> Memory {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        for table in crate::ledger::TABLES.iter() {
            for statement in table.ddl() {
                conn.execute_batch(&statement).unwrap();
            }
        }
        Memory(conn)
    }

    /// Runs `statements`, in order.
    pub fn run(&self, statements: &[SqlStatement]) {
        for statement in statements {
            self.0
                .execute(
                    &statement.sql,
                    rusqlite::params_from_iter(statement.binds.iter().map(to_sql)),
                )
                .unwrap();
        }
    }
}

impl Db for Memory {
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Row>, Failure> {
        let mut statement = self.0.prepare(sql).unwrap();
        let columns = statement.column_count();
        let rows = statement
            .query_map(
                rusqlite::params_from_iter(binds.iter().map(to_sql)),
                |row| {
                    (0..columns)
                        .map(|at| {
                            Ok(match row.get_ref(at)? {
                                rusqlite::types::ValueRef::Null => serde_json::Value::Null,
                                rusqlite::types::ValueRef::Integer(number) => number.into(),
                                rusqlite::types::ValueRef::Real(real) => real.into(),
                                rusqlite::types::ValueRef::Text(text) => {
                                    String::from_utf8_lossy(text).into()
                                }
                                rusqlite::types::ValueRef::Blob(_) => serde_json::Value::Null,
                            })
                        })
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .map(Row)
                },
            )
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        Ok(rows)
    }
}
