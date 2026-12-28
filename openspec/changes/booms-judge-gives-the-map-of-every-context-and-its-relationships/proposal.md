# Proposal

## Why

The design book on the drive page gains a second view, the Map: each context one time, across the repositories whose paths it holds, and each accepted relationship as a line that names its pattern (`the-context-map-is-a-second-view-of-the-book@006448f86ee1`). A selected line opens the relationship, the claims that hold it, the terms that cross it and the narratives that cross it (`an-edge-of-the-map-opens-the-relationship-and-the-claims-behind-it@3fe7bb95ce9d`). Boom now holds relationships as claims, and gives no map of them. A context's section in the book shows its neighbours one step out (`a-context-shows-its-place-on-the-map-from-the-pages@eeac187fa1d0`). The page may only query rows that Boom's materializer wrote (`a-stores-materializers-write-what-a-view-reads@1ae076e20c17`), so the judge must write the map as rows.

## What Changes

- As Boom's judge takes a record into a copy of its store, it writes the map of the accepted claims as rows of six new tables. A page reads them with a query and no judge.
- Each repository is one row, with the counts of the accepted claims that bind it, so a store with no context still gives its repositories to draw.
- Each accepted context is one row, with its version, its statement, each repository whose paths it holds, and the counts of the accepted invariants, decisions, assumptions and terms that bind it.
- Each accepted relationship is one row, with its pattern, its two contexts, whether it has a direction, the roles of each side, its statement and its one line. A direction goes from the upstream context to the downstream one. A partnership and a shared kernel join two equals, and have none.
- A context's neighbours one step out are a query on those rows. The rows of a store have one order, by name, whatever order its claims came in.
- The claims behind each relationship are the claims that it names as its sources, each with its kind, its statement and whether an accepted narrative includes it.
- The terms that cross each relationship are rows, each with its meaning and the context that defines it.
- The accepted narratives that cross each context, and those that cross each relationship, are rows.
- The module's list of tables names the new tables, so a page learns from the module that it loaded that the map is written.
- A new example, `context-map`, holds a map with each of these parts, and each example's tables gain the new tables.
- Boom's log, its events, its rule sets and its store versions stay as they are. No command of Boom and no page of `boom page` changes.

## Capabilities

### New Capabilities

- `context-map`: the map of a store's accepted contexts and relationships as rows: each repository, each context with its repositories and its counts, each relationship with its pattern and its direction, and the claims, the terms and the narratives of each.

### Modified Capabilities

- `record-store`: the map's tables are part of the store's tables, built again from the log, and no command of Boom reads them.
- `ledger-examples`: the examples hold a map with each of its parts.

## Impact

- `crates/judge/src/ledger.rs`: six tables, `map_repositories`, `map_contexts`, `map_relationships`, `map_claims`, `map_terms` and `map_narratives`.
- `crates/judge/src/view.rs`: the judge's own map of a state, which the tests hold the rows to.
- `crates/judge/src/map_rows.rs`, new: the rows that one record writes. `crates/judge/src/tables.rs` calls it.
- `crates/boom/src/tests/`: a new `context_map.rs`, and `support.rs`, `ledger.rs`, `examples.rs`, `verify.rs` and `store.rs`.
- `examples/`: a new `context-map.json`, and the tables of every other example, written again from its events.
- `README.md` and `CLAUDE.md`.
- Each copy of a store builds its tables again from its log one time, on its first open with the new version, as a change of a table's shape does.
- The page that draws the Map, and its layout, are not in this repository. It reads the rows once it takes a version of Boom that holds this change.
