# Proposal

## Why

A member's page shows any page of the drive's design book: a narrative, a level with its claims, or a claim. Today two workers beside that page call Boom's judge at each read, since Boom keeps neither the levels nor a version's paragraphs as rows. `a-stores-materializers-write-what-a-view-reads@1ae076e20c17` forbids that: a read at view time runs again at each open and grows with the store. Boom must keep each level, each paragraph and each note ready as it is written.

## What Changes

- As Boom's judge takes a record into a copy of its store, it writes the pages of the book as rows of five new tables. A page opens with queries alone, and no judge.
- `levels` holds each level: the whole system, each repository, and each context under each of its repositories.
- `level_claims` holds each level that a version of an invariant, a decision, an assumption or a term binds.
- `page_paragraphs` holds each paragraph of each version of every claim, with its kind, its fingerprint and its HTML.
- `page_claims` holds each claim that a narrative's version includes, with the paragraph that names it first.
- `page_notes` holds each note in its one form, with whether it is open.
- An event writes only the rows of the table `book` that it changes. Today it writes the whole table again.
- The module's list of tables names the five, so a page learns from the module that it loaded that the rows are written.
- Boom gives a generator of a made-up log of any length, each person's act signed with a key made for it, and one command that prints, with and without the five tables, the size of a store, the time to build it anew and what a reader's first copy carries.
- Boom's log, its events, its rule sets and its store versions stay as they are. No answer of a command and no page of `boom page` changes.

## Capabilities

### New Capabilities

- `book-rows`: the pages of the design book as rows that a reader queries with no judge: the levels, the claims of each level, the paragraphs, the included claims and the notes of each version, and the book's order written in part.

### Modified Capabilities

- `record-store`: the five tables are part of the store's tables, built again from the log, and no command of Boom reads them.
- `ledger-examples`: a generator makes a log of any length beside the examples.

## Impact

- `crates/judge/src/ledger.rs`: the five tables.
- `crates/judge/src/book_rows.rs`, new: the rows that one event writes. `crates/judge/src/tables.rs` calls it, and writes the changed rows of `book`. `crates/judge/src/view.rs` and `page.rs` share with it where a version binds and where a paragraph names a claim.
- `crates/boom/examples/scale.rs`, `crates/boom/Cargo.toml` and `crates/boom/moon.yml`: the generator and the measure.
- `crates/boom/src/tests/` and `crates/judge/tests/wasm/`, and the tables of each file of `examples/`, written again from its events.
- `README.md` and `CLAUDE.md`.
- Each copy of a store builds its tables again from its log one time, on its first open with the new version, and grows (design, "Size").
- The page that reads the rows is not in this repository. It keeps its workers until it takes a version of Boom that holds this change.
