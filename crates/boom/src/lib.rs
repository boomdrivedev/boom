//! boom keeps a store's claims, invariants, decisions and assumptions,
//! in a log on the machine: one SQLite file whose entries are appended,
//! never edited, and chained, so an entry changed or removed is found.
//! An agent proposes a version of a claim; only a person, signing with
//! a security key the store registers to them, accepts or rejects it
//! (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key). Every
//! answer is computed from the log (status-read-from-events;
//! views-computed-from-the-ledger): the views the store keeps beside it
//! are rebuilt from it whenever they are missing or behind.
//!
//! The binary is a thin command line over [`cli::run`], and `boom mcp`
//! serves an agent's program the commands it may run as tools, through
//! [`mcp::serve`].

// The judge's modules, which build as WebAssembly too, at their paths in
// boom.
pub use boom_judge::{
    act, binds, checkers, claim, context, entry, events, intent, judge, layout, narrative, notes,
    relationship, round, sends, tier, tree, view,
};
pub(crate) use boom_judge::{grouped, hex};
pub use boom_judge::{sha256_hex, Failure};

pub mod arrival;
pub mod batch;
pub mod beginning;
pub mod cli;
pub mod db;
pub mod decision;
pub mod elsewhere;
pub mod fetch;
pub mod files;
pub mod fit;
pub mod hook;
pub mod host;
pub mod host_log;
pub mod image;
pub mod import;
pub mod ledger;
pub mod ledger_file;
pub mod lineage;
pub mod managed;
pub mod mcp;
pub mod outline;
pub mod page;
pub mod repository;
pub mod rule;
pub mod rules;
pub mod search;
pub mod send;
pub mod settings;
pub mod sign;
pub mod store;
pub mod terms;
pub mod version;

// The tests in the crate name it as the tests in `tests/` do.
#[cfg(test)]
extern crate self as boom;

#[cfg(test)]
mod tests;
