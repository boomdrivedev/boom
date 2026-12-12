# Spec Delta

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the seventeen events, an entry of each rule set from 0 to 9, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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

## ADDED Requirements

### Requirement: The examples hold a drive's private list

Together, Boom's examples SHALL hold an owner's add of a name to the drive's private list that counts, an owner's removal that counts, and an add by a person who is not an owner, which counts for nothing. Each name that an example's events or rows hold SHALL be an invented one that holds the word `Example`.

#### Scenario: A private list among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a counted `private_name_added` entry, a counted `private_name_removed` entry and a `private_name_added` entry by a person who is not an owner that counts for nothing, and each name in their signed parts and in the rows of `private_names` holds the word `Example`

#### Scenario: A removal that no example holds

- **WHEN** the check of what the examples hold reads every example with each `v2.PrivateNameRemoved` event taken out
- **THEN** it fails, naming the event `v2.PrivateNameRemoved`

#### Scenario: A name that is not an example's

- **WHEN** the check of what the examples hold reads every example with one `private_name_added` entry's name changed to `Sample Client`
- **THEN** it fails, naming the entry whose name is not an example's
