# Proposal

## Why

The cloud's page shows the batches that wait on a person and the batches that were closed. It runs Boom's whole judge over its copy of the store at each read to learn them. On a drive of about 9,000 records, the closed batches alone take 31,788 queries for 31,252 rows. That holds a slowed phone's page for about 6 seconds, and the time grows with the log. A person has accepted that the copy's materializer writes these batches as rows and that the page only reads them (`a-stores-materializers-write-what-a-view-reads@1ae076e20c17`).

## What Changes

- As Boom's judge takes a record into a copy of its store, it writes each batch that now waits on a person, and each batch that the record closed, as rows of four new tables. A page reads them with a query and no judge.
- The rows judge each batch for no person. A batch that a given person may not accept still shows, and that person's own refusal comes at the accept, in Boom's words.
- A record writes again only the batches that hold a claim that it names, and in each of those only what it changed.
- A record writes again only the versions that it changed. Today it writes again every version of each claim that it names. This pays for the batches' rows, so that a first visit takes no longer than it does today.
- A revision's batch names each version of the revision that is accepted already, in each answer and in the rows. Today it names one only where its claim is read for another reason.
- The module's list of tables names the new tables, so a page learns from the module that it loaded whether the rows are written.
- Boom's log, its events and its store versions stay as they are. Boom's commands and `boom page` still compute each answer and read none of the new tables. The module still gives `waiting` and `closed`.

## Capabilities

### New Capabilities

### Modified Capabilities

- `judge`: the materializer writes the batches that wait and the batches that an act closed as rows, judged for no person; what one record writes again is bounded; the module's tables say that it writes them.
- `record-store`: the batches' tables are part of the store's tables, built again from the log, and no command of Boom reads them.

## Impact

- `crates/judge/src/ledger.rs`: four tables, `waiting_batches`, `waiting_batch_versions`, `waiting_batch_notes` and `closed_batches`.
- `crates/judge/src/batch_rows.rs`, new: the rows that one record writes. `crates/judge/src/batch.rs` shares its words and its grouping with it. `crates/judge/src/tables.rs` calls it, and writes only the versions that a record changed.
- `examples/*.json`: each example's `tables` gains the new tables' rows. No event of an example changes.
- `crates/judge/tests/wasm/`, `crates/judge/test-wasm.sh`, and a timing of the fold in `crates/judge/measure/` that no check runs.
- Each copy of a store builds its tables again from its log once, on its first open with the new version, as a change of a table's shape does.
- boomdrive-cloud, not changed here: the page reads the rows once it takes a version of Boom that holds this change.
