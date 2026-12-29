# Spec Delta

## ADDED Requirements

### Requirement: The examples hold a term of a context

Together, Boom's examples SHALL hold an accepted term that binds a context, one word with a term of a repository and a term of a context, an accepted move of a term from a repository to a context with the version that it took out of force, a move that waits, a term that binds two contexts, which counts for nothing, and a context of the map whose row counts a term.

#### Scenario: What the examples hold of terms of contexts

- **WHEN** boom's tests read every example
- **THEN** they find each of these

#### Scenario: A term of a context that no example holds

- **WHEN** the check of what the examples hold reads every example with each accepted term of a context taken out
- **THEN** it fails, naming a term that binds a context

#### Scenario: The module on a term of a context

- **WHEN** the WebAssembly module replays that example
- **THEN** its tables, its batches that wait, its pages and its levels are the example's

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event that boom reads, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each event that boom reads, an entry of each rule set from 0 to 13, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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
