# Proposal

## Why

A waiting batch's drawer in the cloud signs a member's Accept, Send
back or Drop with the member's passkey, and the signed act must reach
the drive's Boom store. Version 1 gives `v1.Accepted` and `v1.Rejected`
the permission `boomdrive.host.report`, which only a host holds. The
ruling is that a typed method of the cloud checks
`boomdrive.record.accept`, refuses the version's author, and the store
writes the act under the member's own permission, in Boom's next schema
version
(`a-members-act-on-a-batch-is-written-by-a-typed-method-under-their-own-permission@123a2e146251`,
`a-boom-record-is-accepted-only-by-a-member-who-may-accept-it@2a28d0ed81ce`).
Version 1 keeps the tree that the cloud speaks
(`a-released-schema-version-never-changes@c90fddc48e59`), and no
release carries version 2 yet, so version 2 takes the two events now.

## What Changes

- `schema/v2/` gains `Accepted.schema.json` and `Rejected.schema.json`,
  each naming the permission `boomdrive.record.accept`, and its
  `shared.schema.json` gains `named`, `accepted_entry` and
  `rejected_entry`, the same signed parts as version 1's. `schema/v1/`
  does not change.
- `crates/judge/src/events/v2.rs` is what `weir schema gen` writes from
  the new version 2.
- One act, two events: boom's judge reads an `accepted` entry from
  `v1.Accepted` or `v2.Accepted`, and a `rejected` entry from
  `v1.Rejected` or `v2.Rejected`, and judges both the same way. boom
  writes a person's act on a machine as version 1, as before, which
  its host reports; the cloud writes a member's act as version 2. boom
  materializes both.
- `ledger::SPOKEN` stays version 1 alone. A commit of `v2.Accepted` or
  `v2.Rejected` to a store that speaks version 1 alone is refused,
  naming version 2.
- Boom's judge gives, for the signed part of a person's accept or
  reject, the person who acts, each version that it names with its
  author, and whether the person is the author of any of them. The
  WebAssembly module exports it as `authors`, so the cloud's typed
  method refuses an act by the version's author with no copy of the
  judge.
- Each act of an example's `acts` gives its `authors`, which both
  builds give. A new example, `cloud-acts`, holds a member's accept,
  send back and drop as the cloud writes them, as `v2.Accepted` and
  `v2.Rejected`, and the acts of a person on a version that they
  proposed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-events`: version 2 holds `Accepted` and `Rejected` under
  `boomdrive.record.accept`; an `accepted` or `rejected` entry is an
  event of either version; boom writes version 1 and reads both.
- `judge`: the judge gives the author of each version that a person's
  act names, and the module exports it as `authors`.
- `ledger-examples`: the examples hold the fifteen events, a member's
  acts as the cloud writes them, and each act's `authors`.

## Out of scope

- Naming version 2 in `SPOKEN`. A later change of boom does it once
  boomdrive-cloud's pin of boom's store on main marks version 2 spoken
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`).
- The cloud's typed method, its permission check, its pin of version 2
  and its definition of `boomdrive.record.accept`: boomdrive-cloud's
  work.
- A rule of the judge that refuses a reject by the version's author.
  The judge refuses an accept by its author already, and this change
  gives the cloud the author of each act alone.

## Impact

- `schema/v2/` and `crates/judge/src/events/v2.rs`.
- `crates/judge/src/entry.rs`, `ledger.rs`, `act.rs`, `host.rs`,
  `wasm.rs` and `crates/judge/tests/wasm/examples.test.mjs`.
- `crates/boom/src/ledger.rs`, and the tests under
  `crates/boom/src/tests/`.
- `examples/`: each example's `acts`, and the new `cloud-acts.json`.
- `README.md` and `CLAUDE.md`, where they say what version 2 holds and
  what the module gives.
