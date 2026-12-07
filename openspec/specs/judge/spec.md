# judge Specification

## Purpose
Boom's judge as one crate, which judges each entry of a drive's boom store and makes the store's tables, with no SQLite, runtime or network, built for the machine and as WebAssembly from the same source so that every place that reads the tables makes them with one judge.

## Requirements

### Requirement: The judge is one crate with no SQLite, runtime or network

Boom's judge, its reading of entries, its signature check, the store's tables and the materializer that gives the statements of each event SHALL be one crate, `boom-judge`. For the machine and for `wasm32-unknown-unknown`, no dependency of the crate SHALL be a SQLite binding, an async runtime or a network client.

#### Scenario: The crate's dependencies

- **WHEN** `judge:lint` reads the normal dependencies of `boom-judge` for the machine and for `wasm32-unknown-unknown`
- **THEN** it finds none of `rusqlite`, `libsqlite3-sys`, `tokio`, `mio`, `socket2`, `hyper` and `reqwest`, and the same read of `boom` finds `rusqlite` and `tokio`

### Requirement: The crate builds for the machine and as WebAssembly from one source

`boom-judge` SHALL build for the machine and for `wasm32-unknown-unknown` from the same source, with the Rust that the tree pins. The WebAssembly build SHALL be a module for a JavaScript host. It SHALL export the store's tables, the materializer and the read of a table's rows, each running the code that the native build runs, and each reading the tables through a function that the host gives.

#### Scenario: Both builds type-check

- **WHEN** `judge:typecheck` runs
- **THEN** it checks `boom-judge` for the machine and for `wasm32-unknown-unknown`, and both checks pass

#### Scenario: The module's exports

- **WHEN** `judge:test` builds the WebAssembly module and a JavaScript host loads it
- **THEN** the module gives each table of the store with its columns, its primary key and the statements that create it, and it exports the materializer and the read of a table's rows

### Requirement: The module reads and gives JSON text

The WebAssembly module SHALL take an event as JSON text of the event as the log holds it: `number`, `parent`, `name`, `client`, `session` and `args`. It SHALL give the host's read function a statement's SQL and its binds as JSON text, and take the rows as a JSON array, each row an array of its columns' values. It SHALL give the statements as a JSON array of `{ sql, bindValues }`. Where the text is no event, it SHALL throw and say why.

#### Scenario: A statement that the host runs

- **WHEN** the WebAssembly test gives the module's materializer the first event of an example
- **THEN** it gives a JSON array of statements, each with its `sql` and its `bindValues`, which the host's SQLite runs

#### Scenario: Text that is no event

- **WHEN** the WebAssembly test gives the module's materializer each case of its table of text that is no event, one case for each kind of refusal: text that is not JSON, and an event that lacks each of its fields
- **THEN** each call throws, and its message is the case's snapshot, which says why the text is no event

### Requirement: Each build makes the example ledgers' tables

Each example of `examples/` SHALL give the example's rows of each table in both builds of `boom-judge`. Natively, the build SHALL run through boom's store. As WebAssembly, it SHALL run in a JavaScript host whose tables are SQLite in memory. The host gives the module each event in the order of the log, and runs each event's statements before the next event.

#### Scenario: An example replayed by the native judge

- **WHEN** boom's test brings each example's events into a new store as the sync brings another copy's events
- **THEN** the rows of each table of the store are the example's rows of that table

#### Scenario: An example replayed by the WebAssembly judge

- **WHEN** the WebAssembly test creates the module's tables in SQLite in memory, gives each event of an example to the module's materializer with a function that reads those tables, and runs the statements that it gives
- **THEN** the module's read of each table gives the example's rows of that table

#### Scenario: A row that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose table `claims` gives a row with a `standing` that the judge does not make
- **THEN** the comparison fails, naming the example, the table `claims` and the row

### Requirement: The toolchain pins the WebAssembly target and its bindings

The Rust that the tree pins SHALL be installed with the target `wasm32-unknown-unknown`. The wasm-bindgen CLI SHALL be the release that `devenv.nix` pins, which is the version of the crate wasm-bindgen that `Cargo.lock` locks. `root:toolchain` SHALL fail where either does not hold.

#### Scenario: The toolchain checked

- **WHEN** `root:toolchain` runs in boom's shell
- **THEN** it says that the pinned Rust has the target `wasm32-unknown-unknown` and that wasm-bindgen is the version that `Cargo.lock` locks
