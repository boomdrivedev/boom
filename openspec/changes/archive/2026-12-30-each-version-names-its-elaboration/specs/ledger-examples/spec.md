# Spec Delta

## ADDED Requirements

### Requirement: The examples hold versions with a correlation id

Boom's examples SHALL hold an example, `correlation-ids`, with two versions of one correlation id that two agents proposed, one of them with an intent, a version of another id, a relationship with an id, a version with none, a version whose id counts for nothing, a note on a version of an id, an elaboration's batch that waits and one that an act closed.

#### Scenario: The versions of the example

- **WHEN** boom's tests read the example `correlation-ids`
- **THEN** they find a counted `v7.Proposed` with an intent and an id, a second version of the same id by another agent, a version of another id, a counted `v8.Proposed` of a relationship with an id, a version with none, an entry of rule set 13 with an id that counts for nothing, and a batch of the shape `elaboration` in `waiting` and in `closed`

#### Scenario: An id that no example holds

- **WHEN** the check of what the examples hold reads every example with each `correlation` of a counted entry taken out
- **THEN** it fails, naming a version with a correlation id

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event that boom reads, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, an elaboration, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each event that boom reads, an entry of each rule set from 0 to 14, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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
