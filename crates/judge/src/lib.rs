//! Boom's judge: the reading of each entry of a drive's boom store, each
//! event held to boom's store schema, the signature check, the store's
//! tables, the materializer, which gives the statements that change the
//! tables for each event, reading the tables before it through its host
//! (booms-judge-is-one-crate-that-the-page-runs-as-webassembly), the
//! batches that wait on a person and those that each act closed, computed
//! from the tables, which the materializer also writes as rows for a
//! reader that runs no judge, as it writes the context map: each
//! repository, each accepted context and each accepted relationship, and
//! the levels and the page of each version of every claim, a paragraph
//! without its words, which no command of boom's and no page of `boom page`
//! reads, and of the design book the rows that an event changes
//! (a-stores-materializers-write-what-a-view-reads), a person's
//! notes not yet sent and the sends after a reader's position
//! (booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends), the
//! page of a version of any claim, each paragraph's HTML with the claims
//! that it names (booms-judge-crate-gives-a-narratives-page), and the
//! design book, with each note of a page and each open note of a waiting
//! batch in one form
//! (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch),
//! each level of the store, the whole system, each repository and each
//! context, with the invariants, the decisions, the assumptions and the
//! terms that bind it
//! (booms-judge-crate-gives-each-level-with-the-claims-that-bind-it),
//! and the signed part of a person's accept, send back or drop of a batch
//! that waits, with the bytes that their signature signs over it
//! (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch).
//!
//! The crate holds no SQLite, no runtime and no network, so it builds
//! for the machine, where boom runs it, and as a WebAssembly module for
//! a JavaScript host, from the same source.

pub mod act;
pub mod batch;
mod batch_rows;
mod book_rows;
mod book_table;
pub mod checkers;
pub mod claim;
pub mod context;
pub mod db;
pub mod entry;
// The events as `weir schema gen` writes them from the pinned set, which
// boom's tests hold to what weir writes byte for byte: rustfmt leaves
// them as written, as treefmt does.
#[rustfmt::skip]
pub mod events;
pub mod host;
pub mod html;
pub mod intent;
pub mod judge;
pub mod layout;
pub mod ledger;
mod map_rows;
#[cfg(test)]
mod memory;
pub mod narrative;
pub mod notes;
pub mod page;
pub mod policy;
pub mod relationship;
pub mod repository;
pub mod round;
pub mod secret;
pub mod sends;
pub mod sign;
pub mod tables;
pub mod tree;
pub mod view;
// The WebAssembly module's exports, through wasm-bindgen.
#[cfg(target_arch = "wasm32")]
mod wasm;

/// Why a command did not do what it was asked: it refused, exit 2, or
/// it could not run, exit 3. Either way nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The command refuses: its arguments, or the store's rules, do not
    /// allow what it asks.
    Refused(String),
    /// The command could not run: no store, an altered store, an
    /// unreadable blob, or a key's program that did not sign.
    NotRun(String),
}

impl Failure {
    /// A refusal with these words.
    pub fn refused(why: impl Into<String>) -> Self {
        Failure::Refused(why.into())
    }

    /// A command that could not run, with these words.
    pub fn not_run(why: impl Into<String>) -> Self {
        Failure::NotRun(why.into())
    }
}

/// The lowercase hexadecimal of `bytes`.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    out
}

/// `count` in decimal digits, each group of three from the right parted
/// by a space, as boom writes a size: `1 048 576`.
pub fn grouped(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(digit);
    }
    out
}

/// The SHA-256 of `bytes`, in lowercase hexadecimal.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex(&Sha256::digest(bytes))
}
