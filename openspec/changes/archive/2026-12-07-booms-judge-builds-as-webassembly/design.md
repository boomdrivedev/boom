# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `booms-judge-is-one-crate-that-the-page-runs-as-webassembly`: one judge,
  Boom's own Rust, makes Boom's tables. The machine runs it natively, and
  the page and the cloud run it as WebAssembly. The page's materializer
  calls it for each event and gives it the rows that it reads. No other
  language holds a copy of the judge.
- `boom-publishes-example-ledgers-that-its-tests-replay`: `examples/`
  holds example ledgers, each with its events, the rows of each table
  after them and the batches that wait, and boom's tests replay each one.
- `tables-are-livestores-wherever-they-are-read` and
  `booms-ledger-is-the-drives-boom-store`: each table of the drive's boom
  store is a LiveStore table that a materializer makes from the events,
  and the list of what waits on a person is computed from them.
- `proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`,
  `views-computed-from-the-ledger` and
  `boom-gives-only-an-accept-command-that-the-judge-takes`: the batches
  are computed from the views and kept nowhere, and the judge's own
  check of an accept judges each one.
- `a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`
  and `a-build-takes-its-version-from-its-tree`: the flake builds from its
  own tree at the tree's version.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`,
  `each-part-is-a-moon-project`, `one-task-per-check`,
  `tools-at-their-pinned-versions`, `each-tracked-file-has-a-formatter`
  and `wrong-input-is-one-table-of-cases-for-each-input` bind the crate,
  its tasks, its tools and its tests.

The cloud's side rests on
`the-clouds-shell-builds-booms-judge-from-booms-flake-at-the-pins-revision`,
which the cloud proposes and which binds `boomdrive-cloud`: the cloud's
shell builds the flake's package of the WebAssembly build at the revision
of its pin of boom's store, and takes Boom's examples from the same
revision.

Today, boom's LiveStore schema (`ledger::schema`) gives each event to
`ledger::materialize(event, db)`. That function grows the hash tree
(`grow_tree`), then calls `store::materialize_entry`, which reads the
event (`entry::Event::read`, held to `schema/v1/` by jsonschema), parses
its entry, loads the judge's `State` for the entry's scope from the
tables, judges it (`judge::step`, with `sign::verify`), and writes the
rows that the entry touches. Every read goes through the trait `db::Db`,
which takes SQL and its binds and gives rows. Every write is a
`livestore_schema::SqlStatement` that `db::Writes` gathers. So the
materializer is already a function of the event and of the reads of
the tables before it. It opens no file, no database and no socket. The
modules around it hold SQLite (rusqlite for `boom import ledger`, the
search table in memory and `files.sqlite`), tokio and LiveStore's sync,
which do not build for `wasm32-unknown-unknown`.

`batch::waiting(db, accepter)` computes the batches the same way. It
reads the names of the claims with a proposed version from the table
`waiting` (`store::proposed_names`), loads their `State` and the `State`
of each claim that they include, name as their cause or supersede
(`store::load_state_for`), and builds each batch from that `State`. It
judges each batch with `judge::check_accepted`, as the accept of the
person that boom knows. Only `Batch::command` and `accept_command`, which
write the command that accepts a batch with the machine's key, reach
boom's `settings::Signing`.

A probe crate with the judge's dependencies (jsonschema, ssh-key with
ed25519 and p256, globset, pulldown-cmark, sha2, base64,
serde_json_canonicalizer, livestore-schema) builds for
`wasm32-unknown-unknown` with the pinned Rust once getrandom 0.2 takes
its `js` feature and getrandom 0.3 takes its `wasm_js` feature. It needs
no `RUSTFLAGS`. ssh-key's p256 brings in getrandom 0.2, and jsonschema
brings in getrandom 0.3.

The flake gives `boom` and `boom-claude-plugin` for aarch64-darwin,
aarch64-linux and x86_64-linux. `nix/packages/boom.nix` builds boom with
`buildRustPackage`, from the flake's tree, with Cargo.lock's git packages
by their hashes. The flake's nixpkgs gives `wasm-bindgen-cli_0_2_127`.
`nix:typecheck` and `nix:test` evaluate the flake against no store, so
they compute each derivation and build none.

## Goals / Non-Goals

**Goals:**

- One source for the judge, the materializer and the batches that wait,
  built for the machine and for `wasm32-unknown-unknown`.
- A WebAssembly module whose interface a LiveStore materializer in
  TypeScript calls directly, in the page and in the cloud's object, and
  which gives the page the batches that wait.
- The examples hold both builds to the same rows of every table and the
  same batches.
- One recipe for the module: the flake's package and the module's test
  build it with one script.
- No answer of a boom command changes, and boom's suite passes with no
  change to what it asserts.

**Non-Goals:**

- The page's materializer that loads the module, its view of the
  batches, the cloud's boom store object and the cloud's shell that
  builds the package. Each is a change of the cloud's repository.
- The accept of several batches together, which `boom page` and
  `boom accept --waiting` compute for a person's pick
  (`Waiting::together`). The crate holds it with the batches, and the
  module does not export it.
- The command that accepts a batch. It names the machine's key, so it
  stays in boom, and the module gives each batch without it, as an
  example gives it.
- A release of the module apart from boom's. The flake gives the
  package at each revision, and a release's tag gives it at the
  release's version.
- A check that builds the package. The gate builds nothing, and the
  nix project's checks evaluate the flake against no store.
- A TypeScript definition of the store's tables. The module gives the
  tables, and the page's change decides how its LiveStore schema takes
  them.

## Decisions

### 1. The crate holds the tables and the materializer, and reads through its host

`boom-judge` holds the judge, the reading of entries, the signature
check, the store's tables (`TABLES`, with each table's columns, primary
key and DDL) and the materializer. The materializer reads the tables
before an event through a `Db` that its host gives, and gives the
statements that change them. Natively, boom's `Db` is LiveStore's
`MaterializeContext` (`db::Query`) or a rusqlite connection. In the
WebAssembly build, the `Db` is a function that the JavaScript host
gives.

This is how the page's materializer "gives it the rows that it reads"
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`): each
read that the judge needs is one call of the host's function, inside
the host's materializer.

Options:

- The judge alone in the crate, and a TypeScript materializer that loads
  the judge's `State` from rows and writes rows from it. Not taken: the
  loading and the writing are about 1,500 lines of table rules, and two
  copies of table rules drift, as two copies of flume's did.
- The judge given a snapshot of every row that it can read, for each
  event. Not taken: the host cannot know which rows the judge reads, and
  a whole snapshot for each event grows with the log.
- The crate holds the tables and the materializer, and reads through its
  host (chosen).

Boom proposes this decision as
`booms-judge-crate-holds-the-stores-tables-and-reads-them-through-its-host`.

### 2. What moves, and how boom keeps its paths

These move whole from `crates/boom/src/` to `crates/judge/src/`:
`judge.rs`, `entry.rs`, `claim.rs`, `tree.rs`, `narrative.rs`, `view.rs`,
`context.rs` and `events/`. Each keeps its unit tests.

These move in part. The part that only checks or computes moves. The
part that opens a file, a database, a process or a socket, or that names
the machine's key, stays in boom:

| boom's module | Moves to `boom-judge` | Stays in boom |
|---|---|---|
| `sign.rs` | `TYPES`, `NAMESPACE`, `check_key_type`, `signing_key`, `verify`, `key_line` | `Key`, `SshKeygen`, `Keys`, `Signer`, the reading of a public key file |
| `repository.rs` | `check_name`, `words`, `remote_form` | `LAUNCHER`, `root`, `remotes`, `find` |
| `db.rs` | `Db`, `Row`, `FromValue`, `Bind`, `Writes`, `binds!`, `SqlStatement`, `SqlValue` | `Sqlite`, which reads a rusqlite connection, owned or borrowed, as a `Db`, `run`, `Query` over `MaterializeContext` |
| `ledger.rs` | `TABLES`, `table_names`, `state_hash`, `Logged`, `materialize`, `grow_tree`, `rows_of`, `names` | `schema` with its raw events, `raw`, `in_memory`, `replay` |
| `store.rs` | `materialize_entry` and each function and type that it reaches: the loaders of `State` (`load_state_for`, `load_state` and the loaders that they call), `Scope`, the `write_*` functions, the book's state and the read counters (`rows_read`, `versions_read`, `entries_read`); and `proposed_names`, which the batches read | opening and holding the store, writes, `boom verify`, and the reads that only commands make |
| `batch.rs` | each item but the two that write a command: `Shape`, `Named`, `Takes`, `Batch` with `json` and `counts`, `Waiting`, `Together`, `waiting`, `batches`, `refusal`, `refusal_on`, `of_narrative`, `of_cause`, `closed_words` and `closed_refusal` | `accept_command`, and `command(batch, signing)` in place of the method `Batch::command` |
| `lib.rs` | `Failure`, `hex`, `grouped`, `sha256_hex` | the rest |

The crate's module for the moved part of `store.rs` is `tables`, and for
the moved part of `batch.rs` it is `batch`. `store.rs`'s
`accepted_globs`, a read of the tables that `context.rs` calls, moves
with `context.rs` into the crate's module `context`.

boom's `lib.rs` re-exports the moved modules at their paths
(`pub use boom_judge::{claim, context, entry, events, judge, narrative,
tree, view};`), and each module that moves in part re-exports the
crate's items beside its own. So `boom::judge::step`,
`boom::store::load_state` and `boom::batch::waiting` keep their paths,
and boom's code and its tests compile with few edits.

boom cannot add a method to the crate's `Batch`, so boom's `batch.rs`
gives `command(batch, signing)`, the command that accepts one batch with
the key that `signing` names, where Boom does not refuse it. Its callers
in `cli.rs` and `page/waiting.rs` call it in place of `batch.command`.

`Failure` and `Db` are the crate's, and boom re-exports them. The
orphan rule forbids boom to implement `From<rusqlite::Error>` for
`Failure`, or `Db` for `rusqlite::Connection`. So boom's `db.rs` gives
one function that turns a rusqlite error into `Failure::NotRun`, and each
rusqlite call of boom maps its error with it, and `Sqlite`, a connection
that boom holds or that LiveStore lends, read as a `Db`, which
dereferences to the connection.

A claim's kind is an argument of boom's command line, through clap's
`ValueEnum`. The crate derives it under its feature `clap`, which boom
turns on, so the WebAssembly build takes no clap.

The dependencies that both crates take move to
`[workspace.dependencies]` in the root `Cargo.toml`, each at the version
that boom takes. Each crate names them with `workspace = true`, so the
two crates never take two versions of one dependency.

boom's test of the generated Rust (`tests::events`) reads
`crates/judge/src/events/`, and its message names
`weir schema gen schema --rust crates/judge/src/events`. The
requirement that the Rust is what weir writes stays as it is.

Options: a crate that re-exports nothing, with each path in boom edited.
Not taken: it changes about 100 files for no change of behavior.

### 3. The crate computes the batches that wait, from the tables

The batches move into the crate with the judge's check that judges
them. `boom_judge::batch::waiting(db, accepter)` reads the tables
through the host's `Db`, as the materializer does, and gives each batch,
the oldest first, judged as the accept of `accepter`. The machine reads
them on its store's connection, and the module on the host's read
function. `Batch::json` gives a batch in the one JSON form of
`boom accept --waiting --json`, less its `command`, which is the form of
an example's `waiting`.

Options:

- The page computes the batches in TypeScript from the tables. Not
  taken: it copies the batching and the judge's check of an accept into
  a second language, which
  `booms-judge-is-one-crate-that-the-page-runs-as-webassembly` forbids,
  and the page could give a command that the judge refuses
  (`boom-gives-only-an-accept-command-that-the-judge-takes`).
- A table of batches that the materializer writes for each event. Not
  taken: a batch's refusal depends on the person who accepts it, the
  views are computed and kept nowhere (`views-computed-from-the-ledger`),
  and each event would compute every batch again.
- The crate computes the batches from the tables at each read, as boom
  computes them today (chosen).

Boom proposes this decision as
`booms-judge-crate-computes-the-batches-that-wait-on-a-person`.

### 4. The WebAssembly module speaks JSON text to a JavaScript host

`crates/judge/src/host.rs` gives the judge's interface for a host that
speaks JSON text, on every target. `crates/judge/src/wasm.rs`, compiled
only where `target_arch` is `wasm32`, exports it through wasm-bindgen:

```js
tables(): string
// [{ "name": "claims",
//    "columns": [{ "name": "name", "type": "text", "nullable": false }, ...],
//    "primaryKey": ["name", "term"],
//    "create": ["CREATE TABLE ...", "CREATE INDEX ..."] }, ...]

materialize(event: string, read: (sql: string, binds: string) => string): string
// event: {"number":1,"parent":0,"name":"v1.Registered","client":"...","session":"...","args":{...}}
// read gives the rows as JSON text: [[value, value, ...], ...]
// returns [{"sql": "INSERT ...", "bindValues": [...]}, ...]

rows(table: string, read: (sql: string, binds: string) => string): string
// each row of the table, in the order of its primary key, as an object of its columns

waiting(accepter: string, read: (sql: string, binds: string) => string): string
// each batch that waits, the oldest first, judged as the accept of `accepter`:
// [{ "shape": "ruling", "claim": "...", "version": "...", "kind": "...",
//    "title": "...", "counts": "...", "proposer": {...}, "repositories": [...],
//    "refused": null, "versions": [...], "accepted": [...], "closed": [...] }, ...]
```

Each function runs the code that the native build runs:
`ledger::TABLES`, `ledger::materialize`, `ledger::rows_of` and
`batch::waiting`. `waiting` takes the empty `accepter` as no person, as
boom judges an accept where it knows no person. The `Db` over `read`
serializes the binds with serde, calls the function, and parses its
rows. An exception of `read`, or rows that are not JSON, gives
`Failure::NotRun` with the host's words, and each export throws it as a
JavaScript `Error`. `materialize` throws where the event's text is not
JSON or holds no `number`, `parent`, `name`, `client`, `session` or
`args`. An event that it reads but whose entry boom refuses counts for
nothing, as natively, and gives the statements of its judgment.

boom's test `tests::examples` reads the batches of each replayed example
through `boom_judge::host::waiting`, so the native test and the module's
test hold one function to the examples.

The module is built with `wasm-bindgen --target web`. That output runs
in a browser, in a worker of the cloud and in bun, given the module's
bytes through `initSync`.

Options:

- A raw C interface over linear memory, with an imported read function.
  A Rust test then runs the module in wasmtime. Not taken: each
  JavaScript host writes its own glue for memory and strings, and
  wasmtime is a large dependency for one test.
- wasm-bindgen with JavaScript values through serde-wasm-bindgen. Not
  taken: it maps an `i64` to a `BigInt` or a number by configuration,
  and the host's rows and LiveStore's binds are JSON values anyway.
- wasm-bindgen with JSON text (chosen): one dependency besides js-sys,
  and the same values as the native `Db` reads.

The crate takes `wasm-bindgen = "=0.2.127"` and the js-sys that
matches, for the `wasm32` target alone, with getrandom 0.2 (`js`) and
getrandom 0.3 (`wasm_js`). Its `crate-type` is `["rlib", "cdylib"]`.

Boom proposes this decision as
`booms-webassembly-judge-speaks-json-text-to-a-javascript-host`.

### 5. bun holds the WebAssembly build to the examples

`crates/judge/test-wasm.sh` builds the module with the crate's script
(decision 6) into `<target>/wasm/boom-judge`, where `<target>` is the
target directory that `cargo metadata` names. It then runs
`bun test crates/judge/tests/wasm` with `BOOM_JUDGE_WASM` set to that
folder.

`crates/judge/tests/wasm/examples.test.mjs` loads the module with
`initSync` and replays each example of `examples/`. For each example it
opens `bun:sqlite` in memory, runs each table's `create` statements,
and gives each event to `materialize` with a `read` over that database.
It runs each returned statement before the next event. Then it reads
`rows(table)` of each table, and `waiting(accepter, read)` with the
example's `accepter`. One function, `difference(name, example, made)`,
compares them with the example: each table's rows, naming the example,
the table and the first row that differs, then the batches, naming the
example, `waiting` and the first batch that differs.

Two tests give `difference` an altered example. In the first, a
`claims` row names a `standing` that the judge does not make, and the
answer names the example, `claims` and the row. In the second, the
first batch of the example `claims` gives `counts` that the judge does
not give, and the answer names the example, `waiting` and the batch. A
third test reads a table of cases of text that is no event, one case
for each kind of refusal (not JSON, and each missing field), and
compares each thrown message with an inline snapshot
(`wrong-input-is-one-table-of-cases-for-each-input`).

The native build is held by boom's tests
`tests::examples::an_example_replayed` and
`tests::examples::the_batches_of_an_example_replayed`, which bring each
example's events into a new store. That store's materializers call
`boom_judge::ledger::materialize`. So the two tests hold the two builds
of one source to one set of rows and batches.

Options:

- wasm-bindgen-test inside the module. Not taken: the module holds no
  SQLite to run its own statements against, and the crate takes none.
- Playwright in Chromium, as boom's page script is tested
  (`a-script-of-booms-page-is-proved-in-chromium-by-a-playwright-test-that-cargo-test-runs`).
  Not taken: no page is under test, and Chromium adds a browser to a
  test of a module.
- bun with `bun:sqlite` (chosen): `devenv.nix` pins bun already, its
  SQLite is built in, and it runs the `--target web` output.

Boom proposes this decision as
`booms-webassembly-judge-is-held-to-the-examples-by-bun`.

### 6. One script builds the module, and the flake gives it as a package

`crates/judge/build-wasm.sh <folder>` is the module's one recipe:

1. `cargo build --release --locked -p boom-judge --target wasm32-unknown-unknown`.
2. `wasm-bindgen --target web --out-dir <folder>` over
   `<target>/wasm32-unknown-unknown/release/boom_judge.wasm`, where
   `<target>` is the target directory that `cargo metadata` names.

The folder then holds `boom_judge.js`, `boom_judge_bg.wasm` and their
TypeScript declarations. `test-wasm.sh` builds the module that it tests
with this script, and the flake's package builds with it too. So the
module that the cloud runs is the one that Boom's test replays.

The flake gives `packages.<system>.boom-judge-wasm` for each of its
three systems, from `nix/packages/boom-judge-wasm.nix`:

- `stdenv.mkDerivation`, with `pname = "boom-judge-wasm"`, the tree's
  version (the flake's `version`, Cargo.toml's `[workspace.package]`)
  and the flake's tree as `src`.
- `cargoDeps` from `importCargoLock` over `Cargo.lock`, with the git
  packages' hashes, and `cargoSetupHook`, so cargo builds offline from
  the vendored crates.
- `nativeBuildInputs`: the Rust that `.prototools` names, from
  rust-overlay's `minimal` with `targets = [ "wasm32-unknown-unknown" ]`;
  `cargoSetupHook`; `jq`; and `pkgs.wasm-bindgen-cli_0_2_127`, with a
  comment that names the crate's pin.
- `buildPhase` runs `sh crates/judge/build-wasm.sh module`, and
  `installPhase` copies `module` to `$out`. `doCheck` is false, since
  the tests run in the devenv shell.
- `passthru.wasmBindgen` is the wasm-bindgen CLI that it builds with, so
  a case reads its version.

The git packages' hashes move from `boom.nix` into
`nix/packages/cargo-hashes.nix`, which both packages import. So a
revision of LiveStore's or weir's crates moves its hashes in one place.

`nix/tests/lib.nix` lists `boom-judge-wasm` among each system's
packages, so `nix:typecheck` evaluates it for each system.
`nix/tests/packages.nix` adds three cases for each system: its version
is the `boom` package's; its `buildPhase` runs
`crates/judge/build-wasm.sh`; and `passthru.wasmBindgen.version` is the
version that `Cargo.lock` locks for the package `wasm-bindgen`, read with
`builtins.fromTOML`.

Options:

- Boom commits the built module beside `schema/` and `examples/`. Not
  taken: a built file in git, which Boom's checks keep equal to a new
  build.
- The cloud's `devenv.nix` holds a recipe of its own for the module.
  Not taken: Boom's recipe in two repositories, and the cloud's module
  is not the one that Boom's test replays.
- A flake recipe of its own, apart from the test's commands. Not taken:
  two recipes of one module drift.
- The flake's package and the test build with one script of the crate
  (chosen).

Boom proposes this decision as
`booms-flake-gives-booms-webassembly-judge-as-a-package`.

### 7. The moon project `judge`

`.moon/workspace.yml` lists `judge: 'crates/judge'`, and the workspace's
`members` lists `crates/judge`. `crates/judge/moon.yml` declares
`language: 'rust'` and `layer: 'library'`, with these tasks, each with
`runFromWorkspaceRoot`:

| task | runs | tags |
|---|---|---|
| `format` | `cargo fmt --check -p boom-judge && biome format crates/judge/tests/wasm` | check-fast, check-static |
| `lint` | `cargo clippy -p boom-judge --all-targets --all-features -- -D warnings`, the same for `--target wasm32-unknown-unknown`, `biome lint crates/judge/tests/wasm`, then `sh crates/judge/check-dependencies.sh` | check-fast, check-static |
| `typecheck` | `cargo check -p boom-judge --all-targets --all-features`, then `cargo check -p boom-judge --target wasm32-unknown-unknown` | check-fast, check-static |
| `test` | a script: `cargo test -p boom-judge && sh crates/judge/test-wasm.sh` | check-fast |
| `test-files` | `cargo test -p boom-judge`, uncached, not in CI | none |

Each task's inputs are `/crates/judge/**/*`, `/schema/**/*`,
`/Cargo.toml`, `/Cargo.lock`, `/devenv.nix`, `/devenv.lock`,
`/.prototools` and `/rust-toolchain.toml`. The format and lint tasks add
`/biome.json`, and the test adds `/examples/**/*`.

`crates/boom/moon.yml` gains `dependsOn: ['judge']`, and boom's lint,
typecheck and test tasks add `/crates/judge/**/*` to their inputs. So a
change to the crate runs boom's checks too, and the gate runs both for
the projects that a candidate affects. The nix project's `typecheck`
already reads `/crates/**/*`, and its `test` reads `/Cargo.lock`, so a
change to the crate or to the lock runs the flake's checks.

`check-dependencies.sh` runs `cargo tree -p boom-judge -e normal
--prefix none` for the machine and for `--target wasm32-unknown-unknown`.
It fails, naming each package, where it finds `rusqlite`,
`libsqlite3-sys`, `tokio`, `mio`, `socket2`, `hyper` or `reqwest`. It
runs the same read over `boom` and fails where that read finds no
`rusqlite` or no `tokio`, so a check that reads nothing never passes.
Boom proposes the rule as the invariant
`booms-judge-crate-takes-no-sqlite-runtime-or-network`.

Option: a ban in cargo-deny's configuration. Not taken: boom itself
takes rusqlite and tokio, and a ban by wrapper crate names every crate
that may take them, which grows with LiveStore's crates.

### 8. The toolchain pins

- `rust-toolchain.toml` gains `targets = ["wasm32-unknown-unknown"]`.
  The task `boom:proto:install` runs `rustup toolchain install` on
  entering the shell, outside the gate's sandbox. That command installs
  the target with the components, so the gate's typecheck finds it.
- `devenv.nix` adds `pkgs.wasm-bindgen-cli_0_2_127` to `packages`, with
  a comment that names the crate's pin. The flake's package names the
  same release from the flake's nixpkgs.
- `check-toolchain.sh` (`root:toolchain`) checks that
  `rustup target list --installed` holds `wasm32-unknown-unknown`, and
  that `wasm-bindgen --version` says the version that `Cargo.lock` locks
  for the package `wasm-bindgen`. It says both when they hold. `nix:test`
  holds the flake's wasm-bindgen to the same version.

### 9. Formatting

`treefmt.nix` moves the events' exclude to `crates/judge/src/events/**`,
and the formatter `biome` includes `crates/judge/*.mjs`. `biome.json`
includes `crates/judge/tests/wasm/**`. rustfmt formats the crate's Rust,
shellcheck and shfmt format its three scripts, and nixfmt and deadnix
format the flake's two new files. No new file type comes in.

## Risks / Trade-offs

- [The move touches about 12,000 lines] → The modules move whole where
  they can, boom re-exports them at their paths, and boom's whole suite,
  unchanged in what it asserts, shows that no answer changed.
- [bun binds a JavaScript number as a real where a native bind is an
  integer] → The table columns' affinity stores an integral real as an
  integer. The comparison of every table of every example finds any row
  where it does not.
- [The wasm-bindgen crate and its CLIs drift apart] → Cargo.toml pins the
  crate with `=`, `root:toolchain` fails where devenv's CLI differs, and
  `nix:test` fails where the flake's CLI differs.
- [No check builds the flake's package] → Its build runs the script that
  `judge:test` runs, from the lock and the hashes that boom's package
  builds from, and `nix:typecheck` evaluates its derivation for each
  system. The cloud's first shell of a revision builds it.
- [The gate's host lacks the target] → `boom:proto:install` installs it
  on entering the shell, as it installs clippy and rustfmt, and
  `root:toolchain` names a host where it is missing.
- [`judge:test` builds the module in release] → The test takes longer.
  It holds the build that a page loads, not a debug build.
- [jsonschema's regex engines make the module large] → The page loads
  the module once with the store, and the size is not a behavior that
  this change fixes.
- [The page computes the batches at each read of what waits] → Each
  read loads the `State` of the claims with a proposed version and the
  claims that they name, as `boom page` does on the machine.

## Migration Plan

Nothing migrates. A store's tables keep their shape, so `state_hash`
names the same file and no store builds its tables again. The flake
gains a package and changes none that it gives. To roll back, revert
the change.
