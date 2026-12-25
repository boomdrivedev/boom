# Spec Delta

## ADDED Requirements

### Requirement: The materializer writes each batch that waits as rows

After each event, `waiting_batches` SHALL hold one row for each batch that waits on a person, `waiting_batch_versions` one row for each version that its accept takes, and `waiting_batch_notes` one row for each note that its send back names. Read by `since`, `batch` and `shape`, with the versions by `position` and the notes by `entry`, the rows SHALL give each field of an example's `waiting`, in its order.

#### Scenario: A narrative with its claims

- **WHEN** boom's test folds the proposals of two claims and then of a narrative that includes both
- **THEN** `waiting_batches` holds one row, of the shape `narrative`, and `waiting_batch_versions` holds the narrative at position 0 and the two claims after it in the order that it includes them

#### Scenario: A narrative that is withdrawn

- **WHEN** the author then withdraws the narrative
- **THEN** `waiting_batches` holds a row of the shape `ruling` for each of the two claims, and none for the narrative

#### Scenario: The last version of a revision is decided

- **WHEN** a person accepted a cause, two versions that name it wait, and the person accepts one and then the other
- **THEN** after the first accept the batch's row counts one new version and one already accepted, and after the second no row of the three tables names the batch

#### Scenario: A claim of several repositories

- **WHEN** boom's test folds the proposal of an invariant that binds `shop` and `billing`
- **THEN** its row's `repositories` gives both, in the order that the judge gives them

### Requirement: The rows of a waiting batch are judged for no person

The materializer SHALL judge each waiting batch as the accept of no person, and give in `refused` the judge's words where no person's accept would count, else null. A batch that a given person may not accept SHALL keep its rows, with nothing in them of that person.

#### Scenario: The person's own proposal

- **WHEN** ada proposes an invariant, boom's test reads its row, and then asks the judge for the batches judged as ada's accept
- **THEN** the row stands with `refused` null, and the judge's batch gives the words that no one accepts their own proposal

#### Scenario: A batch that no one may accept

- **WHEN** a waiting narrative includes a version that a person then rejects
- **THEN** the narrative's row stands, and its `refused` gives the words that name the rejected version

#### Scenario: A version whose superseded claim moved on

- **WHEN** a waiting version supersedes the accepted version of another claim, and a person accepts a newer version of that other claim
- **THEN** the waiting version's row gives in `refused` that the version that it supersedes is no longer accepted

### Requirement: The materializer writes each batch that an act closed as rows

At each counted accept or reject of a person, the materializer SHALL write one row in `closed_batches` for each batch that the act closed, by the act's `number` and the batch's `position` in it, with each field of an example's `closed`. It SHALL read only the claims that the act names and the causes of their versions. No later event SHALL change such a row.

#### Scenario: A narrative accepted with its claims

- **WHEN** a person accepts a narrative that includes two proposed versions
- **THEN** `closed_batches` holds one row at the accept's number, of the shape `narrative`, with `act` `accepted`, the person, the act's time and `reason` null

#### Scenario: A round sent back and a round dropped

- **WHEN** a person sends back one ruling with a note and drops another
- **THEN** `closed_batches` holds one row for each at its reject's number, with `act` `rejected`

#### Scenario: A later act changes no closed row

- **WHEN** a person then accepts a version that supersedes one that an earlier accept closed
- **THEN** the earlier accept's rows are as they were

#### Scenario: A withdrawal and a newer draft

- **WHEN** an author withdraws a version, and a newer draft takes the place of another
- **THEN** `closed_batches` gains no row

### Requirement: A record writes again only the batches that hold a claim that it names

An event SHALL write rows only of the batches that hold, or hold a version that supersedes, a claim that it names or puts out of force, before or after it, and of the versions that such a batch sets free. In a batch that stands before and after it, it SHALL write the batch's row and the rows of those versions and their claims' notes alone. An event that changes no claim and writes no note SHALL write no row of a batch.

#### Scenario: One batch among others

- **WHEN** twenty batches wait, and boom's test folds a person's reject of a version that one of them holds, keeping each statement that the judge gives
- **THEN** each statement on a batch's table names that batch, or a version that it set free

#### Scenario: A cause with many versions

- **WHEN** boom's test folds one more version that names a cause, once where 20 accepted versions and one waiting version name the cause, and once where 200 and one do
- **THEN** both folds make as many reads, hand the judge as many rows and give as many statements, those of the log's tree aside

#### Scenario: An event that names no claim

- **WHEN** boom's test folds the registration of a repository and an entry of another tool's type
- **THEN** no statement names a table of the batches

### Requirement: The rows of the batches are what the judge answers

After every event of any log, the batches that the rows give SHALL be the batches that the judge computes from the tables: the batches that wait judged for no person, and the batches that each accept or reject closed, each in the same order. This SHALL hold in both builds.

#### Scenario: A log with each ending

- **WHEN** boom's test folds a log with an accept, a reject, a send back, a drop, a withdrawal, a newer draft of a waiting claim, a version that supersedes another claim, and a claim of several repositories
- **THEN** after each event the batches read from the rows are the judge's `waiting`, for no person, and its `closed`

#### Scenario: Generated logs

- **WHEN** boom's test folds the logs that its generator makes, with narratives, causes, notes, accepts, rejects, withdrawals and supersessions
- **THEN** after each event the batches read from the rows are the judge's

#### Scenario: The rows of the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory, reads the batches from the rows by SQL alone, and asks the module for `waiting`, for no person, and `closed`
- **THEN** the rows give the module's batches, in its order

### Requirement: A record writes again only the versions that it changed

An event SHALL write a version's rows in `edges`, `paths`, `bindings` and `claim_intents` only when it proposes the version. It SHALL write a row of `versions` only for a version that it proposes, or whose status, decision or reason it changes. Each table's rows SHALL be those that writing every version of the claim again gives.

#### Scenario: One more version of a claim

- **WHEN** boom's test folds a new version of a claim of twenty versions, and of a claim of two, each amending the accepted version with the same edges
- **THEN** both folds give as many statements, those of the log's tree aside

#### Scenario: Each table after a generated log

- **WHEN** boom's test folds the logs that its generator makes
- **THEN** each table is the one that the judge's replay in memory, which reads no table, gives

### Requirement: The module's tables say that it writes the batches

The tables that the WebAssembly module gives SHALL name `waiting_batches`, `waiting_batch_versions`, `waiting_batch_notes` and `closed_batches`, each with its columns and its primary key, exactly where the module's materializer writes the batches as rows. A host SHALL need no other sign, and an empty `waiting_batches` SHALL mean that no batch waits.

#### Scenario: The tables among the module's

- **WHEN** the judge's test reads the store's tables as the WebAssembly module gives them
- **THEN** they name the four tables, each with its columns and its key

#### Scenario: Nothing waits

- **WHEN** boom's test folds a proposal and a person's accept of it
- **THEN** `waiting_batches` holds no row, and `closed_batches` holds one
