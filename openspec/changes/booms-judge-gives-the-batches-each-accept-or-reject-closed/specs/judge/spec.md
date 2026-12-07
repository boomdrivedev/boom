# Spec Delta

## MODIFIED Requirements

### Requirement: The crate builds for the machine and as WebAssembly from one source

`boom-judge` SHALL build for the machine and for `wasm32-unknown-unknown` from the same source, with the Rust that the tree pins. The WebAssembly build SHALL be a module for a JavaScript host. It SHALL export the store's tables, the materializer, the read of a table's rows, the batches that wait on a person and the batches that each accept or reject closed, each running the code that the native build runs, and each reading the tables through a function that the host gives.

#### Scenario: Both builds type-check

- **WHEN** `judge:typecheck` runs
- **THEN** it checks `boom-judge` for the machine and for `wasm32-unknown-unknown`, and both checks pass

#### Scenario: The module's exports

- **WHEN** `judge:test` builds the WebAssembly module and a JavaScript host loads it
- **THEN** the module gives each table of the store with its columns, its primary key and the statements that create it, and it exports the materializer, the read of a table's rows, the batches that wait and the batches that each accept or reject closed

## ADDED Requirements

### Requirement: The judge computes the batches that each accept or reject closed

`boom-judge` SHALL compute from the store's tables alone each batch that a person's counted accept or reject closed. It SHALL group the versions that one act decided as it groups the versions that wait: a narrative with each version that it includes, a revision with its cause, and each other version alone, a ruling. It SHALL give the batches by the act's number, the oldest first, and the batches of one act in the order that it gives the batches that wait.

#### Scenario: A narrative accepted with its claims

- **WHEN** boom's test proposes a narrative that includes two proposed versions, a person accepts the narrative, and the test reads the batches that each accept or reject closed
- **THEN** the judge gives one batch, of the shape `narrative`, headed by the narrative, at the number of the accept

#### Scenario: A revision accepted with its cause

- **WHEN** boom's test proposes a cause and two new versions that name it, a person accepts the cause, and the test reads the closed batches
- **THEN** the judge gives one batch, of the shape `revision`, headed by the cause, at the number of the accept

#### Scenario: Two rulings rejected in one entry

- **WHEN** a person rejects two proposed versions in one entry, and boom's test reads the closed batches
- **THEN** the judge gives two batches of the shape `ruling`, each at the number of the reject, the version proposed first before the other

#### Scenario: Acts that close no batch

- **WHEN** an author withdraws a version, a newer draft supersedes a draft, an accept by a key that the store does not register counts for nothing, and boom's test reads the closed batches
- **THEN** the judge gives no batch for any of them

#### Scenario: An example's closed batches by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the batches that each accept or reject closed
- **THEN** the batches are the example's `closed`, in its order

#### Scenario: An example's closed batches by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the batches that each accept or reject closed
- **THEN** the module gives the example's `closed`, in its order

#### Scenario: A closed batch that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first closed batch gives a `person` that the judge does not give
- **THEN** the comparison fails, naming the example, `closed` and the batch

### Requirement: A closed batch gives its act, its person and its time

Each batch that an act closed SHALL give its `shape`; its head's `claim`, `version` and `kind`; its `title`, the statement of its head; `act`, `accepted` or `rejected`; `number`, the number of the act's entry; `person`, the person who signed the act; `at`, the time that the act's entry holds, in seconds since the Unix epoch; and `reason`, the reason of a reject, null for an accept. The WebAssembly module SHALL give the batches as a JSON array of that form.

#### Scenario: A rejected ruling as JSON

- **WHEN** a person rejects a proposed version with a reason, and boom's test reads the closed batches as JSON
- **THEN** the batch gives `shape` `ruling`, the version's `claim`, `version` and `kind`, its statement as `title`, `act` `rejected`, the reject's `number`, the person as `person`, the `at` of the reject's signed part and the reject's `reason`

#### Scenario: An accepted ruling as JSON

- **WHEN** a person accepts a proposed version, and boom's test reads the closed batches as JSON
- **THEN** the batch gives `act` `accepted`, the accept's `number`, the person as `person`, the `at` of the accept's signed part and `reason` null
