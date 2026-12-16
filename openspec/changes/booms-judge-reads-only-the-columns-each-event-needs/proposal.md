# Proposal

## Why

On a first visit the page folds boom's store twice, and boom's judge is half of each fold. Of the 429 MB of row text that its reads hand the judge, 272 MB is one read: each version of a claim, with its `proposer` and its `proposal` in full, read again for each event that names the claim, and sorted each time by a temporary B-tree (`design/research/2026-12-16-first-visit-profile.md` of boomdrive-cloud, section 4 and change 5). Most of those versions belong to claims that the event only cites, whose proposals the judge never reads. The judge's own time follows the text it parses, about 8 ms a megabyte, in each of the page's two folds (`the-ui-stays-within-its-budget`, which reports a first visit).

## What Changes

- For each event, the judge reads in full, with each version's `proposer` and `proposal`, only the claims that the event judges: the claims that its act proposes, accepts, rejects, withdraws or notes on, the claims that those versions supersede, the claims that the notes it names are on, and the outlines. Each other claim that it names, by an edge, a context, a cover or an import, comes from its versions' other columns alone, with no note, no supersession and no body read for it. The materializers and a write's judge before it commits read alike.
- Where an event changes the design book, the judge reads each outline, and each narrative and context that a note is on, in full, and each other narrative and context from its versions' other columns alone.
- The table `versions` gains an index on `name`, `term` and `proposed_in`, so the read of a claim's versions in the order proposed sorts nothing. Each copy of a store builds its tables again from its log once, as a change of a table's shape does.
- A test of boom folds a log through a read that counts what it hands the judge: the reads, and the bytes of each row as JSON. It holds that a claim an event only cites hands the judge no proposer and no proposal, and costs the event two reads.
- Events, their schema, the tables' rows and every answer stay as they are.

## Capabilities

### New Capabilities

### Modified Capabilities

- `judge`: the judge reads in full only the claims an event judges, and the book's claims that need it; the table `versions` is indexed by claim in the order proposed; a test counts the reads and the bytes of a fold.

## Impact

- `crates/judge/src/tables.rs`: `Scope` keeps the claims an event judges apart from those it only cites; `load_state_for`, `load_claims` and `read_versions` read a cited claim's versions without `proposer` and `proposal`; the book's read in `book_state`; `write_claim` writes only a claim read in full.
- `crates/judge/src/judge.rs`: `Claim` says whether its versions were read in full.
- `crates/judge/src/ledger.rs`: the index on `versions`.
- `crates/boom/src/tests/`: the fold's count of reads and bytes, and the plan of the read of a claim's versions.
- boomdrive-cloud: the judge module it pins next gives the new table definition, and each copy on a page builds its boom tables again from its log once.
