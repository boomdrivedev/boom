# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `booms-judge-is-one-crate-that-the-page-runs-as-webassembly`: one judge,
  Boom's own Rust, makes Boom's tables. The machine runs it natively, and
  the page and the cloud run it as WebAssembly. The page's materializer
  calls it for each event and gives it the rows that it reads.
- `boom-publishes-example-ledgers-that-its-tests-replay`: `examples/`
  holds example ledgers, each with its events and the rows of each table
  after them, and boom's tests replay each one.
- `tables-are-livestores-wherever-they-are-read` and
  `booms-ledger-is-the-drives-boom-store`: each table of the drive's boom
  store is a LiveStore table that a materializer makes from the events.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`,
  `each-part-is-a-moon-project`, `one-task-per-check`,
  `tools-at-their-pinned-versions`, `each-tracked-file-has-a-formatter`
  and `wrong-input-is-one-table-of-cases-for-each-input` bind the crate,
  its tasks, its tools and its tests.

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

A probe crate with the judge's dependencies (jsonschema, ssh-key with
ed25519 and p256, globset, pulldown-cmark, sha2, base64,
serde_json_canonicalizer, livestore-schema) builds for
`wasm32-unknown-unknown` with the pinned Rust once getrandom 0.2 takes
its `js` feature and getrandom 0.3 takes its `wasm_js` feature. It needs
no `RUSTFLAGS`. ssh-key's p256 brings in getrandom 0.2, and jsonschema
brings in getrandom 0.3.

## Goals / Non-Goals

**Goals:**

- One source for the judge and the materializer, built for the machine
  and for `wasm32-unknown-unknown`.
- A WebAssembly module whose interface a LiveStore materializer in
  TypeScript calls directly, in the page and in the cloud's object.
- The examples hold both builds to the same rows of every table.
- No answer of a boom command changes, and boom's suite passes with no
  change to what it asserts.

**Non-Goals:**

- The page's materializer that loads the module, and the cloud's boom
  store object. Each is a change of its own repository or of boom's page.
- A release of the module, or a flake output for it.
- The batches that wait on a person in the WebAssembly build. The
  examples' `waiting` stays held by boom's native test alone.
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
part that opens a file, a database, a process or a socket stays in boom:

| boom's module | Moves to `boom-judge` | Stays in boom |
|---|---|---|
| `sign.rs` | `TYPES`, `NAMESPACE`, `check_key_type`, `signing_key`, `verify`, `key_line` | `Key`, `SshKeygen`, `Keys`, `Signer`, the reading of a public key file |
| `repository.rs` | `check_name`, `words`, `remote_form` | `LAUNCHER`, `root`, `remotes`, `find` |
| `db.rs` | `Db`, `Row`, `FromValue`, `Bind`, `Writes`, `binds!`, `SqlStatement`, `SqlValue` | `Sqlite`, which reads a rusqlite connection, owned or borrowed, as a `Db`, `run`, `Query` over `MaterializeContext` |
| `ledger.rs` | `TABLES`, `table_names`, `state_hash`, `Logged`, `materialize`, `grow_tree`, `rows_of`, `names` | `schema` with its raw events, `raw`, `in_memory`, `replay` |
| `store.rs` | `materialize_entry` and each function and type that it reaches: the loaders of `State` (`load_state_for`, `load_state` and the loaders that they call), `Scope`, the `write_*` functions, the book's state and the read counters (`rows_read`, `versions_read`, `entries_read`) | opening and holding the store, writes, `boom verify`, and the reads that only commands make |
| `lib.rs` | `Failure`, `hex`, `grouped`, `sha256_hex` | the rest |

The crate's module for the moved part of `store.rs` is `tables`.
`store.rs`'s `accepted_globs`, a read of the tables that `context.rs`
calls, moves with `context.rs` into the crate's module `context`.

boom's `lib.rs` re-exports the moved modules at their paths
(`pub use boom_judge::{claim, context, entry, events, judge, narrative,
tree, view};`), and each module that moves in part re-exports the
crate's items beside its own. So `boom::judge::step` and
`boom::store::load_state` keep their paths, and boom's code and its
tests compile with few edits.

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

### 3. The WebAssembly module speaks JSON text to a JavaScript host

`crates/judge/src/wasm.rs`, compiled only where `target_arch` is
`wasm32`, exports three functions through wasm-bindgen:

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
```

Each function runs the code that the native build runs:
`ledger::TABLES`, `ledger::materialize` and `ledger::rows_of`. The `Db`
over `read` serializes the binds with serde, calls the function, and
parses its rows. An exception of `read`, or rows that are not JSON,
gives `Failure::NotRun` with the host's words. `materialize` throws a
JavaScript `Error` where the event's text is not JSON or holds no
`number`, `parent`, `name`, `client`, `session` or `args`. An event that
it reads but whose entry boom refuses counts for nothing, as natively,
and gives the statements of its judgment.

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

### 4. bun holds the WebAssembly build to the examples

`crates/judge/test-wasm.sh` builds the module and tests it:

1. `cargo build --release -p boom-judge --target wasm32-unknown-unknown`.
2. `wasm-bindgen --target web --out-dir <target>/wasm/boom-judge` over
   the built `.wasm`, where `<target>` is the target directory that
   `cargo metadata` names.
3. `bun test crates/judge/tests/wasm` with `BOOM_JUDGE_WASM` set to that
   folder.

`crates/judge/tests/wasm/examples.test.mjs` loads the module with
`initSync` and replays each example of `examples/`. For each example it
opens `bun:sqlite` in memory, runs each table's `create` statements,
and gives each event to `materialize` with a `read` over that database.
It runs each returned statement before the next event. Then it compares
`rows(table)` with the example's rows of each table, through one
function `difference(name, example, made)`, which names the example,
the table and the first row that differs. A second test gives
`difference` an example whose `claims` row names a `standing` that the
judge does not make, and expects the example, `claims` and the row in
its answer. A third test reads a table of cases of text that is no
event, one case for each kind of refusal (not JSON, and each missing
field), and compares each thrown message with an inline snapshot
(`wrong-input-is-one-table-of-cases-for-each-input`).

The native build is held by boom's test `tests::examples::an_example_replayed`,
which brings each example's events into a new store. That store's
materializers call `boom_judge::ledger::materialize`. So the two tests
hold the two builds of one source to one set of rows.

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

### 5. The moon project `judge`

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
the projects that a candidate affects.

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

### 6. The toolchain pins

- `rust-toolchain.toml` gains `targets = ["wasm32-unknown-unknown"]`.
  The task `boom:proto:install` runs `rustup toolchain install` on
  entering the shell, outside the gate's sandbox. That command installs
  the target with the components, so the gate's typecheck finds it.
- `devenv.nix` adds `pkgs.wasm-bindgen-cli_0_2_127` to `packages`, with
  a comment that names the crate's pin.
- `check-toolchain.sh` (`root:toolchain`) checks that
  `rustup target list --installed` holds `wasm32-unknown-unknown`, and
  that `wasm-bindgen --version` says the version that `Cargo.lock` locks
  for the package `wasm-bindgen`. It says both when they hold.

### 7. Formatting

`treefmt.nix` moves the events' exclude to `crates/judge/src/events/**`,
and the formatter `biome` includes `crates/judge/*.mjs`. `biome.json`
includes `crates/judge/tests/wasm/**`. rustfmt formats the crate's Rust,
and shellcheck and shfmt format its two scripts. No new file type comes
in.

## Risks / Trade-offs

- [The move touches about 12,000 lines] → The modules move whole where
  they can, boom re-exports them at their paths, and boom's whole suite,
  unchanged in what it asserts, shows that no answer changed.
- [bun binds a JavaScript number as a real where a native bind is an
  integer] → The table columns' affinity stores an integral real as an
  integer. The comparison of every table of every example finds any row
  where it does not.
- [The wasm-bindgen crate and its CLI drift apart] → Cargo.toml pins the
  crate with `=`, and `root:toolchain` fails where the CLI differs.
- [The gate's host lacks the target] → `boom:proto:install` installs it
  on entering the shell, as it installs clippy and rustfmt, and
  `root:toolchain` names a host where it is missing.
- [`judge:test` builds the module in release] → The test takes longer.
  It holds the build that a page loads, not a debug build.
- [jsonschema's regex engines make the module large] → The page loads
  the module once with the store, and the size is not a behavior that
  this change fixes.

## Migration Plan

Nothing migrates. A store's tables keep their shape, so `state_hash`
names the same file and no store builds its tables again. To roll
back, revert the change.
