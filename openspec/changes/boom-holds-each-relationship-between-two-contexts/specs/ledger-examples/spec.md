# Spec Delta

## ADDED Requirements

### Requirement: The examples hold a relationship of each form

Together, Boom's examples SHALL hold an accepted relationship of two equals, an accepted one with an upstream and a downstream side, two upstream roles and a term that crosses, one that waits with a note on it, one whose context is out of date, two of the same two contexts with a term each, one that counts for nothing since its term crosses already, and a `v8.RepositorySet`, which counts for nothing. Both builds of the judge SHALL make each example's tables and pages from its events.

#### Scenario: Relationships among the examples

- **WHEN** boom's tests read every example
- **THEN** they find each of these

#### Scenario: A form that no example holds

- **WHEN** the check of what the examples hold reads every example with each relationship of two equals taken out
- **THEN** it fails, naming a relationship of two equals

#### Scenario: The relationships by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `relationships`
- **THEN** the module makes the example's tables, and gives its `waiting` and its `pages`, with the `line` of the relationship that a note is on

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each event of the schema, an entry of each rule set from 0 to 11, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

#### Scenario: A table that no example fills

- **WHEN** the check of what the examples hold reads every example with the rows of the table `notes` taken out
- **THEN** it fails, naming the table `notes`

#### Scenario: A shape that no example closes

- **WHEN** the check of what the examples hold reads every example with each closed batch of the shape `revision` taken out
- **THEN** it fails, naming a closed batch of the shape `revision`

#### Scenario: A round that no example sends back

- **WHEN** the check of what the examples hold reads every example with each reject that says `send_back` taken out
- **THEN** it fails, naming a send back that names a note

#### Scenario: A note not yet sent that no example holds

- **WHEN** the check of what the examples hold reads every example with each `unsent` emptied
- **THEN** it fails, naming a note not yet sent

#### Scenario: An event that no example holds

- **WHEN** the check of what the examples hold reads every example with each `v2.Rejected` event taken out
- **THEN** it fails, naming the event `v2.Rejected`
