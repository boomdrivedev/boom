//! The WebAssembly module's exports, for a JavaScript host through
//! wasm-bindgen: the store's tables, the materializer, the read of a
//! table's rows, the batches that wait on a person, the batches that each
//! accept or reject closed and a narrative's page, each the code that the
//! machine runs, in JSON text
//! (booms-webassembly-judge-speaks-json-text-to-a-javascript-host). Each
//! export that reads the tables takes the host's `read`, a function of a
//! statement's SQL and its binds as JSON text that gives its rows as JSON
//! text, which the host runs on its own SQLite.

use js_sys::Function;
use wasm_bindgen::prelude::*;

use crate::host::{self, Reads};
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

/// The page of the version `version` of the narrative `claim`, as JSON
/// text in the form of an example's page, each image that the version
/// names at `address` and its fingerprint, read through `read`; `null`
/// where `claim` is no narrative or has no version `version`. Throws an
/// `Error` that says why where `read` throws or gives no rows, or where
/// the tables lack the body or a version that the narrative includes.
#[wasm_bindgen]
pub fn narrative(
    claim: &str,
    version: &str,
    address: &str,
    read: &Function,
) -> Result<String, JsError> {
    host::narrative(claim, version, address, &reads(read)).map_err(thrown)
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
