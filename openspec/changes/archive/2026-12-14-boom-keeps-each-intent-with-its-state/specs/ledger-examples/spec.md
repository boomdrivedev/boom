# Spec Delta

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the twenty-three events, an entry of each rule set from 0 to 10, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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

### Requirement: The examples hold each state of an intent

Together, Boom's examples SHALL hold an intent in each state, `proposed`, `in_progress`, `done`, `canceled`, `dropped` and `split`, a person's own first version, an agent's version that a newer version supersedes, a reopen, a claim's version that names two intents, and an act on an intent that counts for nothing.

#### Scenario: Intents among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a row of `intents` in each of the six states, a `v6.IntentReopened` event that counts, an `intent_versions` row with the status `superseded`, a `claim_intents` row at position 1, and an entry of an intent that counts for nothing

#### Scenario: A state that no example holds

- **WHEN** the check of what the examples hold reads every example with each row of `intents` in the state `split` taken out
- **THEN** it fails, naming the state `split`

#### Scenario: An intent's event that no example holds

- **WHEN** the check of what the examples hold reads every example with each `v6.IntentCanceled` event taken out
- **THEN** it fails, naming the event `v6.IntentCanceled`
