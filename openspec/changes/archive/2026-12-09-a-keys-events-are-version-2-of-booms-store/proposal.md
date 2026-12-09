# Proposal

## Why

boom's main changed a version of its store's schema that the cloud
speaks. `4cf89c04` and `5a7e9c81` put `KeyAdded` and `KeyRemoved`
into `schema/v1/`, so main's `schema/v1` is the tree `2597f181`.
boomdrive-cloud's `stores/boom/pin.json` on main marks version 1
spoken at the tree `831bc9d9`. A spoken version keeps its tree
(`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`),
so the cloud refuses each `v1.KeyAdded` and `v1.KeyRemoved` push. The
design's ruling puts the two events in a new version 2 and returns
version 1 to `831bc9d9`
(`a-keys-add-and-removal-are-events-of-version-2-of-booms-store@820637ff6d42`).
boom offers version 2 only once the cloud's pin on main marks it
spoken (`the-cloud-leads-each-stores-schema@a39b25c328db`,
`each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`).

## What Changes

- `schema/v2/` holds `KeyAdded.schema.json`, `KeyRemoved.schema.json`
  and a `shared.schema.json` of their definitions alone, as sluice's
  and flume's later versions hold only their new events.
  `schema/v1/` loses the two files and the two definitions, so
  `git rev-parse HEAD:schema/v1` is `831bc9d9` again.
- The Rust in `crates/judge/src/events/` is what `weir schema gen`
  writes from both versions: `v1.rs`, `v2.rs` and `mod.rs`.
- boom's judge writes a key's add as `v2.KeyAdded` and its removal as
  `v2.KeyRemoved`, holds each event to the file and the shared
  definitions of its own version, and reads both versions. Each other
  act stays an event of version 1.
- `ledger::SPOKEN` names version 1 alone. weir's commit checks each
  event against it, so `boom key add` and `boom key remove` are refused
  naming version 2, and the store does not change.
- `store::Speaks`, `SPOKEN` by default, is the versions that a command
  opens its store speaking, a field of `cli::Env` and of
  `store::Location`. boom's unit tests give their places a store that
  speaks versions 1 and 2, so the acts of a key stay proved, and one
  test proves the refusal of each act where the store speaks version 1
  alone.
- The examples `keys` and `refused` hold the key events as version 2:
  `keys` is written again from its scenario, since its later accepts
  name the tree's heads, and `refused`'s rows and acts are written
  again from its events.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-events`: a key's add and its removal are events of version 2;
  the schema is one folder for each version; boom offers the cloud only
  the versions that its pin on main marks spoken, version 1 alone.
- `persons-acts`: `boom key add` and `boom key remove` append their
  entries only to a store that speaks version 2.

## Out of scope

- Naming version 2 in `SPOKEN`. A later change of boom does it once
  boomdrive-cloud's pin of boom's store on main marks version 2 spoken.
- A gate task that holds each released version to its first release's
  folder (`a-released-schema-version-never-changes@c90fddc48e59`, which
  waits on a person).
- Boom v0.40.0, which carries the changed version 1. No host runs it,
  and no store holds a key's event, so no store changes.

## Impact

- `schema/v1/`, `schema/v2/` and `crates/judge/src/events/`.
- `crates/judge/src/entry.rs` and `crates/judge/src/ledger.rs`.
- `crates/boom/src/ledger.rs`, `store.rs` and `cli.rs`,
  `crates/boom/examples/scale.rs`, and the tests under
  `crates/boom/src/tests/`.
- `examples/keys.json` and `examples/refused.json`.
- `README.md` and `CLAUDE.md`, where they name `schema/v1/`.
