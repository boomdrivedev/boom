# Proposal

## Why

The rail shows the batches that wait on the person, and among the
recently done each batch that the person's accept or reject closed
(`claim-status-on-the-rail`). Only Boom's judge groups versions into
batches, and the page runs that judge as WebAssembly
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`). Today the
judge gives only the batches that wait, so the page has no batch that an
act closed, and it must not group them in a second language.

## What Changes

- `boom-judge` computes, from the store's tables alone, each batch that a
  person's counted accept or reject closed, the oldest first. It groups
  the versions that one act decided into batches as it groups the
  versions that wait: a narrative with the versions that it includes, a
  revision with its cause, and each other version alone, a ruling.
- Each closed batch gives its shape, its head claim, version and kind,
  its title, the act (`accepted` or `rejected`), the act's number, the
  person who signed it, the act's time and the reason of a reject.
- The WebAssembly module exports `closed(read)`, which gives the closed
  batches as JSON text through the host's read, beside `waiting`.
- Each example of `examples/` gives `closed`, the batches that each
  accept or reject of its events closed. A new example,
  `accepts-and-rejects`, closes a batch of each shape, with one reject
  of two rulings, a withdrawal and a newer draft, which close no batch.
  boom's test holds the native build to each example's `closed`, and
  bun holds the WebAssembly build to it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `judge`: the judge also computes the batches that each accept or
  reject closed, and the WebAssembly module exports them.
- `ledger-examples`: each example also gives `closed`, and together the
  examples hold a closed batch of each shape and of each act.

## Impact

- Code: `crates/judge/src/batch.rs` (the closed batches and their JSON),
  `crates/judge/src/tables.rs` (the reads of the acts and the versions
  that they decided), `crates/judge/src/host.rs` and
  `crates/judge/src/wasm.rs` (the export `closed`).
- Tests: `crates/boom/src/tests/batches.rs`,
  `crates/boom/src/tests/examples.rs` and
  `crates/judge/tests/wasm/examples.test.mjs`.
- Examples: each file of `examples/` gains `closed`, and
  `examples/accepts-and-rejects.json` is new. No event, table or batch
  that waits changes in an example that stands.
- Pages: `README.md` and `CLAUDE.md`.
- No command's answer changes, and the store's schema and tables stay
  as they are.
