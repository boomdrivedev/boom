## MODIFIED Requirements

### Requirement: The examples hold each event, rule set, table and shape of batch

Together, Boom's examples SHALL hold each event of boom's store schema, an entry of each rule set from 0 to the newest, an entry that counts for nothing, a row of each table of the store, a batch of each shape, a narrative, a revision and a ruling, with a batch whose accept Boom refuses, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent.

#### Scenario: What the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find each of the fifteen events, an entry of each rule set from 0 to 8, an entry that counts for nothing, a row of each table, a batch of each shape, with a refused batch, a closed batch of each shape, with a batch that an accept closed and a batch that a reject closed, a send back that names a note and a drop, and a send and a note not yet sent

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

### Requirement: An example's acts end the round on each batch that waits

An example's `acts` SHALL give, for each batch of its `waiting` in order, the accept of its `accepter` where the batch's `refused` is null, then the send back, with the reason `Not now.` where the batch gives no note, then the drop with the reason `Not now.`, each read up to the example's last event at the time of its last entry: `asked`, the act as the module's `act` takes it, `signed` and `signed_data` as the judge gives them, and `authors`, the judge's authors of `signed`.

#### Scenario: The acts of an example replayed

- **WHEN** boom's test replays an example and asks the judge for the acts that end the round on each of its batches that wait, and for the authors of each
- **THEN** each act's `asked`, `signed`, `signed_data` and `authors` are the example's `acts`, in its order

#### Scenario: The acts of a refused batch

- **WHEN** boom's tests read the example `narratives`, whose batch of `pricing` gives a `refused` that is not null
- **THEN** its `acts` gives the send back and the drop of that batch, and no accept of it

#### Scenario: An example with no batch that waits

- **WHEN** boom's tests read the example `lineage`, whose `waiting` is empty
- **THEN** its `acts` is empty

## ADDED Requirements

### Requirement: The examples hold a member's acts as the cloud writes them

Boom's example `cloud-acts` SHALL hold a member's accept, send back that names a note and drop, as `v2.Accepted` and `v2.Rejected` events signed by the member's passkey, which count; an accept as `v2.Accepted` by the version's own author, which counts for nothing; and a batch that waits on its `accepter`'s own proposal, whose acts give `by_author` true.

#### Scenario: A member's acts among the examples

- **WHEN** boom's tests read the example `cloud-acts`
- **THEN** they find a `v2.Accepted` event and two `v2.Rejected` events, one that says `send_back` and names a note and one that says `drop`, each signed by a passkey and counted, and a `v2.Accepted` event of the version's author that counts for nothing

#### Scenario: The acts of an author's own batch

- **WHEN** boom's tests read the example `cloud-acts`, whose `accepter` proposed a ruling that waits
- **THEN** its `acts` gives the send back and the drop of that ruling's batch, and no accept of it, and each gives `authors` with `by_author` true
