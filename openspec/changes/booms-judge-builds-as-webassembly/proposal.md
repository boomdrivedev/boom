# Proposal

## Why

Boom's tables are made by one judge, Boom's own Rust, which the machine
runs natively and the page and the cloud run as WebAssembly
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`). Today the
judge, its reading of entries, its signature check and the materializer
that makes the tables are modules of the crate `boom`, beside SQLite,
tokio and the store's sync. So only boom's binary can run them, and no
build of them runs where a page or a cloud object runs.

## What Changes

- A new crate, `boom-judge` in `crates/judge`, holds the judge, the
  reading of entries, each event held to boom's store schema, the
  signature check, the store's tables and the materializer. For each
  event, the materializer reads the tables before it and gives the
  statements that change them. The crate holds no SQLite, no runtime and
  no network.
- The crate `boom` takes all of these from `boom-judge`. Its store's
  LiveStore materializers call the crate's materializer, and its
  commands read the tables as before. No command's answer changes.
- `boom-judge` builds for the machine and for `wasm32-unknown-unknown`
  from the same source. The WebAssembly build exports the store's tables,
  the materializer and the read of a table's rows through wasm-bindgen,
  for a JavaScript host. Each export takes the host's function that
  gives the rows of a read.
- A test replays each example ledger of `examples/` through the
  WebAssembly build, with tables in bun's SQLite in memory, and holds
  each table to the example's rows. Boom's own test already holds the
  native build to the same rows.
- `rust-toolchain.toml` names the target `wasm32-unknown-unknown`.
  `devenv.nix` pins the wasm-bindgen CLI at the version of the crate
  wasm-bindgen that `Cargo.lock` locks. `root:toolchain` checks both.
- `boom-judge` is the moon project `judge`, with a format, a lint, a
  typecheck and a test task. Its lint fails where the crate's
  dependencies take in SQLite, a runtime or a network client.

## Capabilities

### New Capabilities

- `judge`: Boom's judge as one crate with no SQLite, runtime or network,
  built for the machine and as WebAssembly from the same source, each
  build making the example ledgers' tables.

### Modified Capabilities

None. The store's tables, the examples and every command's answers stay
as `record-store`, `ledger-examples` and the command specs say.

## Impact

- Code: `judge.rs`, `entry.rs`, `claim.rs`, `tree.rs`, `narrative.rs`,
  `view.rs`, `context.rs` and `events/` move from `crates/boom/src/` to
  `crates/judge/src/`. Parts of `sign.rs`, `repository.rs`, `db.rs`,
  `ledger.rs`, `store.rs` and `lib.rs` move with them. The parts that
  open a file, a database, a process or a socket stay in `boom`.
- Dependencies: `boom-judge` takes serde, serde_json, sha2, base64,
  ssh-key, jsonschema, globset, pulldown-cmark, serde_json_canonicalizer
  and livestore-schema at the versions boom takes. For the WebAssembly
  target it also takes wasm-bindgen, js-sys and the JavaScript backends
  of getrandom.
- Tools and configuration: `Cargo.toml`'s members,
  `.moon/workspace.yml`, `crates/judge/moon.yml`, `crates/boom/moon.yml`
  (boom depends on judge), `rust-toolchain.toml`, `devenv.nix`,
  `check-toolchain.sh`, `treefmt.nix` and `biome.json`.
