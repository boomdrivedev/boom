## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, and a send back that names a note and a drop.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the ten events, an entry of each rule set from 0 to 5, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, and a send back that names a note and a drop

#### Scenario: A table that no example fills

- **WHEN** the check of what the examples hold reads every example with the rows of the table `notes` taken out
- **THEN** it fails, naming the table `notes`

#### Scenario: A shape that no example closes

- **WHEN** the check of what the examples hold reads every example with each closed batch of the shape `revision` taken out
- **THEN** it fails, naming a closed batch of the shape `revision`

#### Scenario: A round that no example sends back

- **WHEN** the check of what the examples hold reads every example with each reject that says `send_back` taken out
- **THEN** it fails, naming a send back that names a note

## ADDED Requirements

### Requirement: The examples hold a note on any claim

Together, Boom's examples SHALL hold a note on a claim that is not a narrative, a note on a statement, a note that holds selected words, and a version of a claim that is not a narrative that answers a note.

#### Scenario: The notes that the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find a note on an invariant's statement that holds selected words, and the invariant's next version, which answers it

#### Scenario: A note on a claim that no example writes

- **WHEN** the check of what the examples hold reads every example with each note on a claim that is not a narrative taken out
- **THEN** it fails, naming a note on a claim that is not a narrative

#### Scenario: Selected words that no example holds

- **WHEN** the check of what the examples hold reads every example with each note that holds selected words taken out
- **THEN** it fails, naming a note that holds selected words
