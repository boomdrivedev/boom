# Spec Delta

## ADDED Requirements

### Requirement: An example's tables stop before an event that boom does not read

Boom's examples SHALL hold an example `stopped`, whose events hold one that boom does not read with an entry before it and an entry after it. Its tables, its batches and each other part SHALL be those of the events before the stop. No other example SHALL hold an event that boom does not read.

#### Scenario: The example that stops

- **WHEN** boom's test and the WebAssembly test each replay the example `stopped`
- **THEN** each gives the example's rows of each table, its `tree` ends at the entry before the event that boom does not read, and `judgments` has no row for that event or a later one

#### Scenario: No other example stops

- **WHEN** boom's tests read each example but `stopped`
- **THEN** boom reads each of its events

## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event that boom reads, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each event that boom reads, an entry of each rule set from 0 to 10, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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

### Requirement: The examples hold each state of an intent

Together, Boom's examples SHALL hold an intent in each state, `proposed`, `in_progress`, `done`, `canceled`, `rejected` and `split`, a person's own first version, an agent's version that a newer version supersedes, a reopen, a claim's version that names two intents, and an act on an intent that counts for nothing.

#### Scenario: Intents among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a row of `intents` in each of the six states, a `v6.IntentReopened` event that counts, an `intent_versions` row with the status `superseded`, a `claim_intents` row at position 1, and an entry of an intent that counts for nothing

#### Scenario: A state that no example holds

- **WHEN** the check of what the examples hold reads every example with each row of `intents` in the state `split` taken out
- **THEN** it fails, naming the state `split`

#### Scenario: An intent's event that no example holds

- **WHEN** the check of what the examples hold reads every example with each `v6.IntentCanceled` event taken out
- **THEN** it fails, naming the event `v6.IntentCanceled`

### Requirement: An example's acts end the round on each batch that waits

An example's `acts` SHALL give, for each batch of its `waiting` in order, the accept of its `accepter` where the batch's `refused` is null, then the send back, with the reason `Not now.` where the batch gives no note, then the drop with the reason `Not now.`, each read up to the last entry that the example's tables hold, at the time of that entry: `asked`, the act as the module's `act` takes it, `signed` and `signed_data` as the judge gives them, and `authors`, the judge's authors of `signed`.

#### Scenario: The acts of an example replayed

- **WHEN** boom's test replays an example and asks the judge for the acts that end the round on each of its batches that wait, and for the authors of each
- **THEN** each act's `asked`, `signed`, `signed_data` and `authors` are the example's `acts`, in its order

#### Scenario: The acts of a refused batch

- **WHEN** boom's tests read the example `narratives`, whose batch of `pricing` gives a `refused` that is not null
- **THEN** its `acts` gives the send back and the drop of that batch, and no accept of it

#### Scenario: An example with no batch that waits

- **WHEN** boom's tests read the example `lineage`, whose `waiting` is empty
- **THEN** its `acts` is empty
