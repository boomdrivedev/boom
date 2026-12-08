# Spec Delta

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, and a send back that names a note and a drop.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the ten events, an entry of each rule set from 0 to 4, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, and a send back that names a note and a drop

#### Scenario: A table that no example fills

- **WHEN** the check of what the examples hold reads every example with the rows of the table `notes` taken out
- **THEN** it fails, naming the table `notes`

#### Scenario: A shape that no example closes

- **WHEN** the check of what the examples hold reads every example with each closed batch of the shape `revision` taken out
- **THEN** it fails, naming a closed batch of the shape `revision`

#### Scenario: A round that no example sends back

- **WHEN** the check of what the examples hold reads every example with each reject that says `send_back` taken out
- **THEN** it fails, naming a send back that names a note
