//! The batches as rows, for a reader that runs no judge: the statements
//! that one counted entry gives for the tables of the batches, so that a
//! page reads the batches that wait on a person and the batches that each
//! act closed with SQL alone (a-stores-materializers-write-what-a-view-reads).
//! The rows are what `batch::waiting`, judged for no person, and
//! `batch::closed` compute from the tables, which boom's commands do.

use std::collections::BTreeSet;

use crate::batch;
use crate::binds;
use crate::db::{Db, Writes};
use crate::entry::{Act, Entry};
use crate::judge::{State, Version};
use crate::tables::{self, Reading};
use crate::Failure;

/// A counted entry as its rows are written: its number, and the person
/// whose key signed it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Counted<'a> {
    pub entry: &'a Entry,
    pub number: u64,
    pub signer: Option<&'a str>,
}

/// Writes a row for each batch that a person's accept or reject closed.
/// `state`, after the act, holds whole each claim that it names; only the
/// causes that it lacks are read.
pub(crate) fn write_closed(
    db: &dyn Db,
    writes: &mut Writes,
    state: &mut State,
    act: Counted<'_>,
) -> Result<(), Failure> {
    if !matches!(act.entry.act, Act::Accepted { .. } | Act::Rejected { .. }) {
        return Ok(());
    }
    let causes: BTreeSet<String> = decided(state, act.number)
        .into_iter()
        .filter_map(|(_, version)| version.proposal.cause.as_deref()?.split_once('@'))
        .map(|(name, _)| name.to_owned())
        .collect();
    for name in causes {
        if state.named(&name).is_empty() {
            tables::load_claims(db, state, "WHERE name = ?", &binds![name], Reading::Short)?;
        }
    }
    let set = decided(state, act.number);
    let closed = batch::closed_of_act(state, &set, act.entry, act.number, act.signer);
    for (position, closed) in closed.into_iter().enumerate() {
        writes.exec(
            "INSERT INTO closed_batches (number, position, shape, claim, version, kind, title, \
             act, person, at, reason) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            binds![
                closed.number,
                position,
                closed.shape.as_str(),
                closed.head.name,
                closed.head.version,
                closed.head.kind.as_str(),
                closed.title,
                closed.act,
                closed.person,
                closed.at,
                closed.reason
            ],
        );
    }
    Ok(())
}

/// Each version of `state` that the entry `number` decided, with its
/// claim's name.
fn decided(state: &State, number: u64) -> Vec<(&str, &Version)> {
    state
        .claims
        .values()
        .flat_map(|claim| {
            claim
                .versions
                .iter()
                .map(move |version| (claim.name.as_str(), version))
        })
        .filter(|(_, version)| version.decided_in == Some(number))
        .collect()
}
