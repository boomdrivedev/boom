## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the thirteen events, an entry of each rule set from 0 to 8, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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

## ADDED Requirements

### Requirement: The examples hold a person who holds several keys

Together, Boom's examples SHALL hold a person's act that counts, signed by a key that an owner added to that person, and a person's act signed by a key after an owner removed it, which counts for nothing.

#### Scenario: Several keys among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a person's act that counts, signed by a key that a counted `key_added` entry before it added, and a person's act after a counted `key_removed` entry, signed by the key that it removed, that counts for nothing

#### Scenario: An added key's act that no example holds

- **WHEN** the check of what the examples hold reads every example with each event signed by a key that a `key_added` entry added taken out
- **THEN** it fails, naming a person's act signed by a key that an owner added

#### Scenario: A removed key's act that no example holds

- **WHEN** the check of what the examples hold reads every example with each event signed by a key after its `key_removed` entry taken out
- **THEN** it fails, naming a person's act signed by a removed key
