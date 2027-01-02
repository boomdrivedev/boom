# Spec Delta

## ADDED Requirements

### Requirement: The examples hold a context's tiers

Together, Boom's examples SHALL hold an accepted context that gives both tiers, a context that gives one, a context that gives neither, a version of a context that waits and gives a path a lighter tier, with its page, and a proposal that gives a tier and counts for nothing.

#### Scenario: Tiers among the examples

- **WHEN** boom's tests read every example
- **THEN** they find an accepted context with both tiers, a context with one, a context with neither, a page whose `lighter` is not empty, and an uncounted `v8.Proposed` whose claim gives a tier

#### Scenario: A lighter tier that no example holds

- **WHEN** the check of what the examples hold reads every example with each page's `lighter` emptied
- **THEN** it fails, naming a page that gives a lighter tier

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event that boom reads, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, an elaboration, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each event that boom reads, an entry of each rule set from 0 to 16, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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
