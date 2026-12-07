# Verify

The change `booms-judge-builds-as-webassembly`, on
`change/booms-judge-builds-as-webassembly` at `3a5ff9d`.

**Outcome: the whole checks pass, OpenSpec's checks pass, and the work
meets each requirement and scenario, so the change is archived.**

## The whole checks

They ran once, as `CLAUDE.md` names them, with both layers in one run:
`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`.
The run exited 0: `Tasks: 31 completed`, none from the cache.

Each task passed: `boom:format`, `boom:lint`, `boom:typecheck`,
`boom:test`, `judge:format`, `judge:lint`, `judge:typecheck`,
`judge:test`, `claude-code:format`, `claude-code:lint`,
`claude-code:typecheck`, `claude-code:test`, `nix:lint`,
`nix:typecheck`, `nix:test`, `site:install`, `site:format`, `site:lint`,
`site:typecheck`, `site:test`, `site:build`, `models:typecheck`,
`root:format`, `root:toolchain`, `root:terms`, `root:specs` (30 passed,
0 failed), `root:changes`, `root:changes-cases`, `root:versions`,
`root:release` and `root:marketplace`.

- `boom:test`: `850 passed; 0 failed; 1 ignored` in the library's tests
  and `18 passed; 0 failed` in `end_to_end`. The one test it ignores is
  `tests::examples::write_examples`, the examples' writer, which a
  person runs by hand.
- `judge:test`: `52 passed; 0 failed` in the crate's tests, then the
  module built in release and `9 pass, 0 fail, 1 snapshots, 245
  expect() calls` in bun.
- `judge:lint`: clippy for the machine and for `wasm32-unknown-unknown`,
  Biome, then `check-dependencies.sh`: `boom-judge takes none of
  rusqlite libsqlite3-sys tokio mio socket2 hyper reqwest, for the
  machine or wasm32-unknown-unknown, and boom takes rusqlite and tokio`.
- `root:toolchain`: `rust 1.99.1 has the target wasm32-unknown-unknown`
  and `wasm-bindgen is 0.2.127`.

The branch holds `origin/main` (`b2c7ec6`) and
`origin/bolt/booms-judge-runs-on-the-machine-and-in-the-page`
(`a2a81f4`).

## OpenSpec

- `openspec instructions apply --change booms-judge-builds-as-webassembly --json`
  gives the state `all_done`: 9 of 9 tasks done, 0 remaining.
- `openspec validate booms-judge-builds-as-webassembly --strict`:
  `Change 'booms-judge-builds-as-webassembly' is valid`.

## Requirements and scenarios

Each scenario is proved by the task or the test named here, and each one
passed in the run above.

### judge

| Requirement | Scenario | Proved by | Met by the work |
|---|---|---|---|
| The judge is one crate with no SQLite, runtime or network | The crate's dependencies | `judge:lint`, `crates/judge/check-dependencies.sh` | yes: it reads `cargo tree -p boom-judge -e normal --prefix none` for the machine and for `--target wasm32-unknown-unknown` and finds none of the seven packages, and the same read of `boom` finds `rusqlite` and `tokio`, so a read that finds nothing fails |
| The crate builds for the machine and as WebAssembly from one source | Both builds type-check | `judge:typecheck` | yes: `cargo check -p boom-judge --all-targets --all-features`, then `cargo check -p boom-judge --target wasm32-unknown-unknown`, with the Rust that `rust-toolchain.toml` pins |
| | The module's exports | `judge:test`, "gives each table with its columns, its key and its statements, and exports the materializer and the read of rows" | yes: `crates/judge/src/wasm.rs` exports `tables`, `materialize` and `rows` through wasm-bindgen over `host.rs`, which calls the same `ledger::materialize` and `ledger::rows_of` that boom calls. The test holds each table's columns, its primary key, whose columns it holds, and its first `create` statement |
| The module reads and gives JSON text | A statement that the host runs | `judge:test`, "gives the statements of an example's first event, which bun's SQLite runs" | yes: each statement is exactly `sql` and `bindValues`, and `bun:sqlite` runs it |
| | Text that is no event | `judge:test`, "refuses text that is no event, saying why" | yes: one table of eight cases (not JSON, not an object, and each of the six fields missing), each thrown `Error` compared with an inline snapshot |
| Each build makes the example ledgers' tables | An example replayed by the native judge | `boom:test`, `tests::examples::an_example_replayed` | yes: the events go into a new store as the sync brings them, and each table's rows are the example's. Across the change, boom's tests change only paths and types, not what they assert |
| | An example replayed by the WebAssembly judge | `judge:test`, "makes the rows of each table of the example …", one test for each of `claims`, `lineage`, `narratives`, `older-forms` and `refused` | yes: the module's tables are created in `bun:sqlite` in memory, each event is given to `materialize` with a read of those tables, its statements run before the next, and `rows` of each table is compared with the example's through `difference` |
| | A row that the WebAssembly judge does not make | `judge:test`, "names the example, the table and the row where a row is not the judge's" | yes: a `claims` row of the example `claims` given the `standing` `000000000000`; `difference` names `claims`, the table `claims` and that row |
| The toolchain pins the WebAssembly target and its bindings | The toolchain checked | `root:toolchain`, `check-toolchain.sh` | yes: it fails where `rustup target list --installed` lacks `wasm32-unknown-unknown`, or where `wasm-bindgen --version` is not the release that `Cargo.lock` locks, and says both where they hold. `devenv.nix` pins `pkgs.wasm-bindgen-cli_0_2_127`, and the crate pins `wasm-bindgen = "=0.2.127"` |

## The claims the work names

The code names the accepted decision
`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`, and three
claims that this change proposed and that wait on a person:
`booms-judge-crate-takes-no-sqlite-runtime-or-network`,
`booms-webassembly-judge-speaks-json-text-to-a-javascript-host` and
`booms-webassembly-judge-is-held-to-the-examples-by-bun`. Each is in the
store.
