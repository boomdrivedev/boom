# Spec Delta

## ADDED Requirements

### Requirement: The examples hold an accept that retires several claims

Together, Boom's examples SHALL hold a version that supersedes claims of two kinds or more and waits, an accept that counts and takes several claims out of force, an accept that counts for nothing since one of the claims that its version supersedes moved on, and a version that supersedes one claim in the form of an older rule set.

#### Scenario: Supersessions among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a batch that waits whose `leaves_force` names an invariant and a decision, a counted accept after which three claims of one version's list are `superseded`, an uncounted accept whose judgment names the claim that moved on, and a counted `v1.Proposed` whose `supersedes` is one object

#### Scenario: A list that no example holds

- **WHEN** the check of what the examples hold reads every example with each `leaves_force` emptied
- **THEN** it fails, naming a batch that takes claims out of force

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the twenty-six events, an entry of each rule set from 0 to 11, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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
