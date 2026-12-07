# Proposal

## Why

Boom's ledger is the drive's boom store (`booms-ledger-is-the-drives-boom-store`),
and every table of a work store is made by LiveStore's materializers on
the host, in the store's object and on the page
(`tables-are-livestores-wherever-they-are-read`). The cloud and the page
read Boom's events through the one schema that weir generates from
(`each-stores-events-have-one-schema-and-one-generator`). Today that
schema gives an entry's signed part as one string and says nothing of
what it holds, so no reader but boom can read an entry: no reader can
take its act, its claim, its actor or its links from the schema, and no
reader can tell whether the tables it makes are the ones boom makes.

## What Changes

- Boom's store schema describes the signed part of each event's entry:
  `schema/v1/shared.schema.json` gains one definition for each event,
  named for the event (`proposed_entry` for `v1.Proposed`), and the
  definitions of the parts the entries share, in the keywords weir
  reads. `signed` stays the string that a signature covers.
- The definitions describe every form that boom has written an entry
  in, rule sets 0 to 3, so they hold for each entry in a store today.
- Boom's tests hold boom's own writes and its own refusals to the
  definitions, and each event's example to its entry's definition.
- Boom publishes examples in `examples/` of its repository: each one a
  ledger's events in order, as the log holds them, the rows of each
  table after them, and the batches that wait on a person. Boom's tests
  replay each example and compare the tables and the batches; the
  examples together hold each event, each rule set, each table and
  each shape of batch.
- treefmt formats the examples with Biome, as it formats the schema.

## Capabilities

### New Capabilities

- `ledger-examples`: the example ledgers Boom publishes for every reader
  of its store: their place and form, what they hold together, and the
  test that replays each one.

### Modified Capabilities

- `ledger-events`: the store schema describes each entry's signed part
  in a definition named for its event, and boom's writes, refusals and
  examples hold to it.

## Impact

- `schema/v1/`: the entry definitions in `shared.schema.json`, and each
  event's description naming its entry's definition.
- `crates/boom/src/events/v1.rs`: what `weir schema gen` writes from the
  new definitions.
- `crates/boom/src/entry.rs` and `crates/boom/src/tests/`: a check of a
  signed part against its entry's definition, and the tests of the
  definitions and of the examples.
- `examples/`: new, one JSON file for each example.
- `crates/boom/moon.yml`: `boom:test` reads `examples/`.
- `treefmt.nix`: Biome claims `examples/*.json`.
- `README.md` and `CLAUDE.md`: what the schema describes and where the
  examples are.
- Readers: the cloud pins `examples/` beside `schema/` and runs its own
  materializers against them; that work is the cloud's, and no part of
  this change.
