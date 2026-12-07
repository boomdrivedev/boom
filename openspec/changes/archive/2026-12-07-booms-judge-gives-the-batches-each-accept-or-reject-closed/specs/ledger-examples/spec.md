# Spec Delta

## MODIFIED Requirements

### Requirement: Boom publishes its examples beside its schema

Boom SHALL publish its examples in `examples/` of its repository, one file `<name>.json` for each example, its name in kebab case. Each file SHALL hold one JSON object with `description`, the example in one sentence; `accepter`, the person whose accept its batches are judged as; and `events`, `tables`, `waiting` and `closed`.

#### Scenario: The examples' folder

- **WHEN** boom's tests read `examples/`
- **THEN** it holds one example at least, each entry is a file `<name>.json` whose name is kebab case, and each file holds `description`, `accepter`, `events`, `tables`, `waiting` and `closed`

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, and a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the ten events, an entry of each rule set from 0 to 3, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, and a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed

#### Scenario: A table that no example fills

- **WHEN** the check of what the examples hold reads every example with the rows of the table `notes` taken out
- **THEN** it fails, naming the table `notes`

#### Scenario: A shape that no example closes

- **WHEN** the check of what the examples hold reads every example with each closed batch of the shape `revision` taken out
- **THEN** it fails, naming a closed batch of the shape `revision`

## ADDED Requirements

### Requirement: An example's closed batches are the batches that its accepts and rejects closed

An example's `closed` SHALL list each batch that a person's accept or reject among its events closed, the oldest first, each in the form in which boom's judge gives a closed batch.

#### Scenario: The closed batches of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the batches that each accept or reject closed are the example's `closed`, in its order
