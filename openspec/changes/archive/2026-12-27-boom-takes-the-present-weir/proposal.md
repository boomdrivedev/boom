# Proposal

## Why

`boom host` holds its one lock over every drive while it sends a commit's files to the cloud, so one slow send holds up each read and each write of every drive for up to 15 seconds (`a-call-that-can-wait-never-holds-a-queue`). Boom also stands behind Weir's main, whose check of each event refuses a secret and a path in every field that its tool does not name, and Boom has to say what its fields hold.

## What Changes

- Boom stands on the revision of Weir's main that builds each checker of an event's form once and knows fields of written words, with the LiveStore that this Weir names.
- `boom host` sends a commit's files with no lock held, and looks again whether the store moved or stopped right before it writes.
- A path that a person or an agent writes in a claim, a note, a reason or a body stays word for word.
- **BREAKING** Boom refuses a secret's form in what is written new, in the signed part and in each new body. It refuses before a person's key signs, and names the field, or the claim and the line, never the words. An event that a store holds stays, is read and syncs.
- `boom import ledger` checks each entry against the store's rules before it writes its first batch, and names each entry that it refuses.
- `boom verify` builds the tables again by taking their file away and opening the store, once the log holds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: a commit looks at the store again right before it writes, and a file's send holds up no other ask.
- `record-store`: `boom verify` takes the tables away only once the log holds, and a stop in the middle loses nothing.
- `ledger-events`: what each field of an event may hold, and when Boom refuses a secret's form.
- `ledger-move`: each entry is checked before the first batch.

## Impact

- Dependencies: every crate of Weir in `Cargo.toml` and `crates/boom/Cargo.toml`, the new crate `weir-words`, `Cargo.lock` and `nix/packages/git-crates.nix`.
- Code: `crates/judge/src/events/` (written by weir), `crates/judge/src/entry.rs` and `tables.rs`; `crates/boom/src/host.rs`, `store.rs`, `ledger.rs`, `ledger_file.rs`, `cli.rs`, `page.rs` and their tests.
- No event, table, schema or form on `host.sock` changes, so no store moves and an older boom reads what this one writes.
- The code waits for Weir's main to hold that revision. `bolt/weir-next` brings it.
