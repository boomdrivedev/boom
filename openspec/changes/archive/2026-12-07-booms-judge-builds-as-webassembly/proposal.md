# Proposal

## Why

Boom's tables are made by one judge, Boom's own Rust, which the machine
runs natively and the page and the cloud run as WebAssembly
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`). The page
shows the batches that wait on the person, and only Boom's judge works
them out, so the page keeps no second copy of them. Today the judge, its
reading of entries, its signature check, the materializer that makes the
tables and the batches that wait are modules of the crate `boom`, beside
SQLite, tokio and the store's sync. So only boom's binary can run them,
no build of them runs where a page or a cloud object runs, and the cloud
has no recipe from Boom to build one.

## What Changes

- A new crate, `boom-judge` in `crates/judge`, holds the judge, the
  reading of entries, each event held to boom's store schema, the
  signature check, the store's tables, the materializer and the batches
  that wait on a person. For each event, the materializer reads the
  tables before it and gives the statements that change them. The
  batches are computed from the tables, each judged as the accept of the
  person that the caller names. The crate holds no SQLite, no runtime
  and no network.
- The crate `boom` takes all of these from `boom-judge`. Its store's
  LiveStore materializers call the crate's materializer, its commands
  and its page take the batches from the crate, and its commands read
  the tables as before. No command's answer changes. The command that
  accepts a batch names the machine's key, so it stays in `boom`.
- `boom-judge` builds for the machine and for `wasm32-unknown-unknown`
  from the same source. The WebAssembly build exports the store's tables,
  the materializer, the read of a table's rows and the batches that wait
  through wasm-bindgen, for a JavaScript host. Each export that reads
  the tables takes the host's function that gives the rows of a read.
- A test replays each example ledger of `examples/` through the
  WebAssembly build, with tables in bun's SQLite in memory, and holds
  each table to the example's rows and the batches to the example's
  `waiting`. Boom's own test already holds the native build to the same
  rows and batches.
- One script of the crate builds the WebAssembly module and its
  bindings. The test builds the module that it tests with that script,
  and boom's flake gives the module as the package `boom-judge-wasm`,
  built with the same script, at the tree's version, for each system
  that the flake gives.
- `rust-toolchain.toml` names the target `wasm32-unknown-unknown`.
  `devenv.nix` and the flake's package pin the wasm-bindgen CLI at the
  version of the crate wasm-bindgen that `Cargo.lock` locks.
  `root:toolchain` and `nix:test` check the pins.
- `boom-judge` is the moon project `judge`, with a format, a lint, a
  typecheck and a test task. Its lint fails where the crate's
  dependencies take in SQLite, a runtime or a network client.

## Capabilities

### New Capabilities

- `judge`: Boom's judge as one crate with no SQLite, runtime or network,
  built for the machine and as WebAssembly from the same source, each
  build making the example ledgers' tables and batches, and the
  WebAssembly build given by boom's flake as a package.

### Modified Capabilities

None. The store's tables, the examples, the batches and every command's
answers stay as `record-store`, `ledger-examples`, `persons-acts` and
the command specs say, and the flake gives a release's boom and its
plugin as `release-version` says.

## Impact

- Code: `judge.rs`, `entry.rs`, `claim.rs`, `tree.rs`, `narrative.rs`,
  `view.rs`, `context.rs` and `events/` move from `crates/boom/src/` to
  `crates/judge/src/`. Parts of `sign.rs`, `repository.rs`, `db.rs`,
  `ledger.rs`, `store.rs`, `batch.rs` and `lib.rs` move with them. The
  parts that open a file, a database, a process or a socket, or that
  name the machine's key, stay in `boom`.
- Dependencies: `boom-judge` takes serde, serde_json, sha2, base64,
  ssh-key, jsonschema, globset, pulldown-cmark, serde_json_canonicalizer
  and livestore-schema at the versions boom takes. For the WebAssembly
  target it also takes wasm-bindgen, js-sys and the JavaScript backends
  of getrandom.
- The flake: a new package, `boom-judge-wasm`, which the cloud's shell
  builds at the revision of its pin of boom
  (`the-clouds-shell-builds-booms-judge-from-booms-flake-at-the-pins-revision`).
- Tools and configuration: `Cargo.toml`'s members,
  `.moon/workspace.yml`, `crates/judge/moon.yml`, `crates/boom/moon.yml`
  (boom depends on judge), `rust-toolchain.toml`, `devenv.nix`,
  `check-toolchain.sh`, `treefmt.nix`, `biome.json`, `flake.nix` and
  `nix/`.
