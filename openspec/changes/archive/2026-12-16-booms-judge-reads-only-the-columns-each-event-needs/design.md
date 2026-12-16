# Design

## Context

Each event's materializer is one call of boom's judge, which reads the tables before the event through the `Db` that its host gives (`booms-judge-crate-holds-the-stores-tables-and-reads-them-through-its-host`) and gives the statements that change them. In `crates/judge/src/tables.rs` today:

- `materialize_entry` loads the judge's state with `load_state_for(db, &Scope::of([&entry]))`. A write's judge before it commits, `Store::append_at_base` in `crates/boom/src/store.rs`, loads the same scope.
- `Scope::of` puts into `names` every claim that the entry names: the claim it proposes, the claims it accepts, rejects, withdraws or notes on, and each claim that an edge (`source`, `changes`, `includes`, `narratives`, `cause`, `supersedes`), a context or a cover names.
- For each name, `load_state_for` reads the claim, the claims its versions supersede (`superseded_names`) and its notes. `load_claims` reads each claim's versions with `read_versions`, which selects `proposer` and `proposal` with every other column, `ORDER BY proposed_in`, and parses both as JSON. `read_all_paragraphs` then reads the body of every version of every claim held.
- Where the event changes the design book, `book_state` reads every narrative, context and outline in full (`view_state`) and every note.
- `write_claim` deletes and writes again every version of each claim that the event touches, from its proposal.

The research measured that read at 59,446 reads and 272 MB of the 429 MB that a fold of boom's 5,602 events hands the judge, each read sorted by a temporary B-tree, since `versions` is keyed by `name` and `version` alone.

What the judgment reads of a claim it does not judge is narrow. A version that an edge, a context, a cover or a supersession names is checked for its claim's kind, its existence, its status, its claim's standing and its `proposed_in`. An import's check reads each version's `imported`. Each of these is a column of `versions` or `claims`. The parts that only the `proposal` column holds, `history`, `supersedes`, `answers` and `view`, and the `proposer`, are read only of the versions that the act itself decides or answers, of the notes' claims and of the outlines.

## Goals / Non-Goals

**Goals:**

- A claim that an event only cites hands the judge no proposer, no proposal, no note, no supersession and no body.
- The book's read hands the judge in full only the outlines and the narratives and contexts that a note is on.
- The read of a claim's versions sorts nothing.
- Every table's rows, every judgment and every answer stay as they are, on every log.

**Non-Goals:**

- The bodies of a claim read in full are still read for each of its versions; reading only the body of the version that a note is on is a later change.
- Prepared statements kept in LiveStore's leader, batched reads, one fold for each event, and a store started from a snapshot (`booms-store-is-cut-every-1024-events-and-its-snapshot-built-where-reads-are-local`) are other levers of the research, outside this change.
- The views' reads, a page, the levels, the batches that wait or closed and a person's act, keep reading the claims they name in full: `Scope::names` keeps its meaning.
- No event, no schema version and no column changes.

## Decisions

### 1. A claim is read whole or short

`load_claims` reads a claim in one of two ways. Whole is today's read. Short selects every column of `versions` but `proposer` and `proposal`:

```sql
SELECT version, base, statement, scenarios, body, proposed_in, status, decided_by,
       decided_in, reason, repositories, contexts, imported
FROM versions WHERE name = ? AND term = ? ORDER BY proposed_in
```

A short version's `proposal` is made from those columns and its claim's `name` and `kind`: `version`, `base`, `statement`, `scenarios` and `body`, with every other part empty. Its `proposer` is an agent with no provenance. `judge::Claim` gains `whole: bool`, true for a claim read whole and for a claim that an entry's act makes, false for a claim read short.

`write_claim` writes only a whole claim. Given a short one, it gives a failure, which stops the fold, and writes no row. A short claim is never one that the event changes (decision 2), so a missed need shows in the tests as a failed fold, never as a row written with an empty proposal.

Alternatives:

- Read the four parts with SQLite's `json_extract` on every version. That keeps one form of a version, but every host's SQLite parses each proposal again inside each read, the proposer still crosses for the accept and the withdrawal, and the judge relies on SQLite's JSON functions in LiveStore's build too.
- New columns for `history`, `view` and the answers. They change the rows of `versions`, which the brief keeps, and every example's rows with them.
- `proposal` as an `Option`. Every view of the judge, the page, the levels, the batches and a person's act, would handle a case that only the fold makes.

### 2. The scope says which claims an event judges

`Scope` keeps `names`, the claims read whole, and gains `cited`, the claims read short. `Scope::of` puts into `names` the claim that a proposal proposes a version of, the claims that an accept, a reject or a withdrawal names, and the claim that a note is on. It puts into `cited` each claim that a proposal's `source`, `changes`, `includes`, `narratives`, `cause`, `supersedes` or contexts name, and each claim that an approval's or a change record's covers name. A note that an answer, a send back or a send names stays in `notes`, and its claim is read whole.

`load_state_for` reads, in order:

1. each claim of `names`, whole, with the claims that its versions supersede, whole, and its notes;
2. each note of `notes`, with its claim, whole, and that claim's notes;
3. each outline, whole, where the scope asks;
4. each claim of `cited`, short, with no note, no supersession and no body;
5. each claim with an imported version, short, where the scope asks.

`load_claims` passes over a claim that the state holds already, so a claim that one entry of a write judges and another cites is whole. `read_all_paragraphs` reads the bodies of whole claims alone; only a note's check reads paragraphs, and only of the version that the note is on.

Each part that the judgment reads past the columns falls in a whole claim. The accept reads its version's `proposer`, `history` and `supersedes`, and `apply_accept` the superseded claim, read whole in step 1. The withdrawal reads its version's `proposer`. The answers' check and a send read the notes' claims' `answers`, in steps 1 and 2. The outline's check reads each outline's `view`, in step 3. `write_touched` writes the claims of steps 1 and 2 alone.

Alternative: read whole every claim that an event names, and narrow only the book. That leaves in full each claim that an edge or a context names, read again for each event that names it.

### 3. The book reads in full only what it shows past the columns

The book reads of a narrative its version, its statement, its body's fingerprint, its bindings, its status and its open notes; of a context its repositories; of an outline its view and its narratives. Only the open notes and the outline need the `proposal`. `book_state` reads each outline, and each narrative and context that a note is on (`name IN (SELECT claim FROM notes)`), whole, then each other narrative and context short, and every note. It takes from the event's state only its whole claims, the claims that the event changed: a claim that the event only cited holds no answers and must not replace the book's own read of it. `view_state`, which the pages read, stays whole.

### 4. An index on versions by claim, in the order proposed

`TABLES` gives `versions` the index `versions_claim` on `name`, `term` and `proposed_in`. The read of a claim's versions, whole or short, then walks that index in order. The index is part of the table's definition, so its fingerprint changes. Each copy of a store builds its tables again from its log once, as a change of a table's shape does (`a-reader-ignores-properties-its-pinned-set-lacks`, record-store's "The views are the store's tables"). The rows do not change.

Alternative: key `versions` by `name`, `term` and `proposed_in`. That changes the table's key and what `INSERT OR REPLACE` replaces, for no more than an index gives.

### 5. The count lives in the test

The judge reads through `Db` alone, so a test counts what a fold hands the judge by wrapping the in-memory tables that `ledger::replay` folds onto: each call of `rows` is a read, and each row's bytes are its length as JSON, as the WebAssembly host hands it. The wrapper keeps the rows of each event, for a test to look for text in them. The fold is `ledger::materialize` for each event, its statements run before the next, as `ledger::replay` runs them. The judge crate gains no counter.

### 6. One property test holds the tables to the judge's replay

The rule that narrower reads change no table holds for every log, so one test generates the logs (`a-rule-over-every-input-is-one-property-test`). It mixes proposals that cite other claims, accepts and rejects by the versions' authors and by others, withdrawals, supersessions, narratives with notes and an outline, brings each log into a store, and holds the store's state to what `judge::replay_from` builds from the same entries. That replay never reads a table and holds every claim whole, the oracle that `tests::ledger::each_table_is_what_the_judge_replays` already uses for its cases. Each table must also be the one that `ledger::replay` makes from the log's events.

## Claims this design relies on

- `booms-judge-crate-holds-the-stores-tables-and-reads-them-through-its-host`: the judge reads the tables before each event through its host's read; this design narrows what it asks.
- `booms-webassembly-judge-speaks-json-text-to-a-javascript-host`: the read's JSON form stays; a short read is fewer columns in the same form.
- `views-computed-from-the-ledger` and `booms-ledger-is-the-drives-boom-store`: the tables stay what a replay of the log builds, which decision 6 holds.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: no rule set changes; each entry's judgment is the one it had.
- `a-reader-ignores-properties-its-pinned-set-lacks`: a new table definition builds the tables again from the log.
- `a-rule-over-every-input-is-one-property-test`: decision 6.
- `the-ui-stays-within-its-budget@eb8847ba4a74`: a first visit is reported with no bound, and this change shortens both of its folds.

The decision of this design is proposed to Boom as `booms-judge-reads-a-claim-that-an-event-only-cites-without-its-proposals`.

## Risks / Trade-offs

- [A judgment reads a part of a claim that the scope read short] → `write_claim` refuses a short claim; the property test holds every table to the judge's in-memory replay; both builds still hold each example ledger to its rows.
- [A new reader of the state in the fold assumes every claim whole] → `Claim::whole` says how each claim was read, and the doc comment of `Scope` says which claims are short.
- [Each copy builds its tables again once] → one fold of the log on the first open with the new definition, on the machine and, once boomdrive-cloud takes the module, on the page. The record-store requirement already holds that a change of shape rebuilds.
- [The index costs each write of a version] → a version is written a few times in its life; the read that it serves runs for each event that names its claim.
- [The gain is bounded] → whole reads stay for the claims that an event judges and for the book's noted narratives, and their bodies are still read; the test counts the reads and the bytes, so a later change measures against it.

## Migration Plan

None beyond the rebuild of each copy's tables on its first open. Reverting the change rebuilds them once more.
