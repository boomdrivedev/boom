## Why

Batch 78 found that the cloud's store objects and Boom build different
leaves for the same event, so the cloud's tree head and Boom's never
match. Boom's leaf names the client id `writer` and leaves out the
session id. The cloud's leaf holds both ids.

The design ruled on 2026-12-05 in
`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@ca58f012e366`,
which binds the whole system and amends Boom's draft: the content of
the cloud's leaf, the client id and the session id, in the form of
Boom's leaf, one RFC 8785 object. That claim alone fixes the leaf's
form, and every copy of a store computes the leaf as it gives it
(`each-stores-log-is-proved-by-a-hash-tree`).

## What Changes

- A leaf's data is the RFC 8785 object of six members: `args`, the
  SHA-256 of the event's arguments in that form, `client`, `name`,
  `number`, `parent` and `session`.
- `client` is the client id that LiveStore records with the event, and
  replaces `writer`. `session` is the session id that LiveStore records
  with it.
- Boom computes the claim's example leaf,
  `16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138`,
  from its event.
- No store of the old leaf is released: the drive's store is not on
  main yet, so no store holds a tree to build again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `record-log`: the requirement "A leaf is the hash of its event's
  place, name, writer and arguments" names the client id `client` and
  adds the session id, and gains the claim's example as a scenario.

## Impact

- `crates/boom/src/tree.rs`: the leaf's data, and the claim's example
  as a test.
- `crates/boom/src/ledger.rs`: an event as the log holds it keeps its
  client id and its session id, from LiveStore's event.
- `crates/boom/src/store.rs`: `boom verify` reads the session id of
  each event from the event log.
- `crates/boom/src/ledger_file.rs`: the move's replay names the client
  and the session `import`.
- `crates/boom/src/tests/`: the tests of the tree, the ledger, the
  sync and the move compute the new leaf.
- No change to the log's events, the act hash or a signature.
