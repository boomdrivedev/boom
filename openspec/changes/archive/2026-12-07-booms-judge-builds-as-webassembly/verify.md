# Verify

The change `booms-judge-builds-as-webassembly`, on
`change/booms-judge-builds-as-webassembly` at `9150f4f`.

**Outcome: the whole checks pass, OpenSpec's checks pass, and the work
meets each requirement and scenario, so the change is archived.**

## The whole checks

They ran once, as `CLAUDE.md` names them, with both layers in one run:
`devenv shell -- sluice exec main -- moon run :#check-static :#check-fast`.
The run exited 0: `Tasks: 31 completed (16 cached)`.

Fifteen tasks ran: `boom:format`, `boom:lint`, `boom:typecheck`,
`boom:test`, `judge:format`, `judge:lint`, `judge:typecheck`,
`claude-code:test`, `nix:lint`, `nix:typecheck`, `root:format`,
`root:terms`, `root:toolchain`, `root:changes` and `site:install`.
moon gave the other sixteen from its cache, each a pass at the same
inputs: `judge:test`, `nix:test`, `claude-code:format`,
`claude-code:lint`, `claude-code:typecheck`, `site:format`, `site:lint`,
`site:typecheck`, `site:test`, `site:build`, `models:typecheck`,
`root:specs` (`30 passed, 0 failed`), `root:changes-cases`,
`root:versions`, `root:release` and `root:marketplace`.

- `boom:test`: `850 passed; 0 failed; 1 ignored` in the library's tests
  and `18 passed; 0 failed` in `end_to_end`. The one test it ignores is
  `tests::examples::write_examples`, the examples' writer, which a
  person runs by hand.
- `judge:test`: `53 passed; 0 failed` in the crate's tests, then the
  module built by `build-wasm.sh` and `10 pass, 0 fail, 1 snapshots,
  248 expect() calls` in bun.
- `judge:lint`: clippy for the machine and for `wasm32-unknown-unknown`,
  Biome, then `check-dependencies.sh`: `boom-judge takes none of
  rusqlite libsqlite3-sys tokio mio socket2 hyper reqwest, for the
  machine or wasm32-unknown-unknown, and boom takes rusqlite and tokio`.
- `judge:typecheck`: `cargo check` for the machine and for
  `wasm32-unknown-unknown`, both finished.
- `root:toolchain`: `rust 1.99.1 has the target wasm32-unknown-unknown`
  and `wasm-bindgen is 0.2.127`.
- `nix:typecheck`: `every case holds`. `nix:test`: `every case holds`.
- `root:terms`: `no store, so no term of boom is accepted, and nothing
  is checked`. The task found no store under sluice, so it checked no
  term.

The branch holds `origin/main` (`b2c7ec6`) and
`origin/bolt/booms-judge-runs-on-the-machine-and-in-the-page`
(`a2a81f4`).

## The flake's package, built

No check builds the flake's package, so it was built once beside them:
`nix build .#boom-judge-wasm --no-link --print-out-paths -L`, run
directly, since under `sluice exec` nix could not open its fetcher
cache (`~/.cache/nix/fetcher-cache-v4.sqlite`) and fetched nothing. The
build exited 0. Its `buildPhase` ran `crates/judge/build-wasm.sh`, cargo
built `boom-judge` offline from the vendored crates (`Finished release
profile [optimized]`), and
`/nix/store/bz17fs0im2c5395gzaqmzj6rnhsmhzbq-boom-judge-wasm-0.0.0` holds
`boom_judge.js`, `boom_judge_bg.wasm` and their TypeScript declarations.

## OpenSpec

- `openspec instructions apply --change booms-judge-builds-as-webassembly --json`
  gives the state `all_done`: 16 of 16 tasks done, 0 remaining.
- `openspec validate booms-judge-builds-as-webassembly --strict`:
  `Change 'booms-judge-builds-as-webassembly' is valid`.

## Requirements and scenarios

Each scenario is proved by the task or the test named here, and each one
passed in the run above.

### judge

| Requirement | Scenario | Proved by | Met by the work |
|---|---|---|---|
| The judge is one crate with no SQLite, runtime or network | The crate's dependencies | `judge:lint`, `crates/judge/check-dependencies.sh` | yes: it reads `cargo tree -p boom-judge -e normal --prefix none` for the machine and for `--target wasm32-unknown-unknown` and finds none of the seven packages, and the same read of `boom` finds `rusqlite` and `tokio`. The batches moved into the crate's module `batch`, and `tables::proposed_names` with them, so the crate holds each part that the requirement names |
| The crate builds for the machine and as WebAssembly from one source | Both builds type-check | `judge:typecheck` | yes: `cargo check -p boom-judge --all-targets --all-features`, then `cargo check -p boom-judge --target wasm32-unknown-unknown`, with the Rust that `rust-toolchain.toml` pins |
| | The module's exports | `judge:test`, "gives each table with its columns, its key and its statements, and exports the materializer, the read of rows and the batches that wait" | yes: `crates/judge/src/wasm.rs` exports `tables`, `materialize`, `rows` and `waiting` through wasm-bindgen over `host.rs`, which calls the same `ledger::materialize`, `ledger::rows_of` and `batch::waiting` that boom calls. Each export that reads the tables takes the host's `read`. The test holds each table's columns, its primary key, whose columns it holds, its first `create` statement, and that `materialize`, `rows` and `waiting` are functions |
| The module reads and gives JSON text | A statement that the host runs | `judge:test`, "gives the statements of an example's first event, which bun's SQLite runs" | yes: each statement is exactly `sql` and `bindValues`, and `bun:sqlite` runs it |
| | Text that is no event | `judge:test`, "refuses text that is no event, saying why" | yes: one table of eight cases (not JSON, not an object, and each of the six fields missing), each thrown `Error` compared with an inline snapshot |
| The judge computes the batches that wait on a person | An example's batches by the native judge | `boom:test`, `tests::examples::the_batches_of_an_example_replayed` | yes: each example's events go into a new store, and `boom_judge::host::waiting` with the example's `accepter` gives the example's `waiting` in its order. The native and the WebAssembly builds read the batches through that one function |
| | An example's batches by the WebAssembly judge | `judge:test`, "makes the rows of each table and the batches that wait of the example …", one test for each of `claims`, `lineage`, `narratives`, `older-forms` and `refused` | yes: after the tables, `waiting(accepter, read)` is compared with the example's `waiting` through `difference`, batch by batch in order |
| | A batch that the WebAssembly judge does not make | `judge:test`, "names the example, waiting and the batch where a batch is not the judge's" | yes: the example `claims` with the `counts` of its first batch set to `2 assumptions`; `difference` answers `claims: waiting differs at its batch 0: ` and names that batch |
| Each build makes the example ledgers' tables | An example replayed by the native judge | `boom:test`, `tests::examples::an_example_replayed` | yes: the events go into a new store as the sync brings them, and each table's rows are the example's |
| | An example replayed by the WebAssembly judge | `judge:test`, the same five tests as the batches | yes: the module's tables are created in `bun:sqlite` in memory, each event is given to `materialize` with a read of those tables, its statements run before the next, and `rows` of each table is compared with the example's through `difference` |
| | A row that the WebAssembly judge does not make | `judge:test`, "names the example, the table and the row where a row is not the judge's" | yes: a `claims` row of the example `claims` given the `standing` `000000000000`; `difference` names `claims`, the table `claims` and that row |
| The flake gives the WebAssembly module as a package | Every system's module evaluates | `nix:typecheck` | yes: `nix/tests/lib.nix` lists `boom-judge-wasm` among each system's packages, and `nix/tests/typecheck.nix` evaluates each to a derivation for each of the three systems |
| | The module at boom's version, by the crate's script | `nix:test`, `nix/tests/packages.nix` | yes: three cases for each system, that the version is the `boom` package's, that `buildPhase` holds `crates/judge/build-wasm.sh`, and that `passthru.wasmBindgen.version` is the version that `Cargo.lock` locks for `wasm-bindgen`, each failure naming the system and both values. `nix/packages/boom-judge-wasm.nix` builds with `sh crates/judge/build-wasm.sh module`, the script that `test-wasm.sh` builds the tested module with, and `cargo-hashes.nix` holds the git packages' hashes for it and for `boom` |
| The toolchain pins the WebAssembly target and its bindings | The toolchain checked | `root:toolchain`, `check-toolchain.sh` | yes: it fails where `rustup target list --installed` lacks `wasm32-unknown-unknown`, or where `wasm-bindgen --version` is not the release that `Cargo.lock` locks, and says both where they hold. `devenv.nix` and the flake's package pin `pkgs.wasm-bindgen-cli_0_2_127`, and the crate pins `wasm-bindgen = "=0.2.127"` |

## The claims the work names

The code names the accepted decision
`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`, and five
claims that this change proposed and that wait on a person:
`booms-judge-crate-takes-no-sqlite-runtime-or-network`,
`booms-webassembly-judge-speaks-json-text-to-a-javascript-host`,
`booms-webassembly-judge-is-held-to-the-examples-by-bun`,
`booms-judge-crate-computes-the-batches-that-wait-on-a-person` and
`booms-flake-gives-booms-webassembly-judge-as-a-package`. Each is in the
store.
