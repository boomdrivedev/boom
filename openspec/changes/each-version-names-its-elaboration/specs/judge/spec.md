# Spec Delta

## ADDED Requirements

### Requirement: A page gives the correlation id of its version

The judge's page of a version of any claim SHALL give `correlation`, the version's correlation id, or null. The WebAssembly module SHALL give it too.

#### Scenario: The page of a version with an id and of one with none

- **WHEN** boom's test reads the judge's page of a version of the id `run-a` and of a version with none
- **THEN** the first gives `correlation` `run-a`, and the second gives null

#### Scenario: The module's page

- **WHEN** the WebAssembly test replays the example `correlation-ids` and asks the module for each page that the example holds
- **THEN** the module gives each page with the example's `correlation`

### Requirement: The versions of one correlation id wait as one batch

Where two proposed versions or more carry one correlation id, the judge SHALL give them as one batch of the shape `elaboration`: each of them in the order proposed, and after a narrative each proposed version that it includes. No version of it SHALL head another batch or make a revision. Where one proposed version alone carries an id, it SHALL wait as a version with none does, but a narrative that includes no other proposed version SHALL be a ruling.

#### Scenario: A narrative and two rules of one elaboration

- **WHEN** a narrative, an invariant that it includes and a decision that it does not include carry one id and wait
- **THEN** the judge gives one batch of the shape `elaboration`, whose accept takes the three, and no batch of the narrative or of the decision

#### Scenario: Two elaborations and a claim of none

- **WHEN** two versions of the id `run-a`, two of `run-b` and one with no id wait
- **THEN** the judge gives two batches of the shape `elaboration` and one ruling, the oldest first

#### Scenario: The second version comes

- **WHEN** one version of an id waits as a ruling, and an agent proposes another with that id
- **THEN** the judge gives one batch of the shape `elaboration` with both, and the ruling no more

#### Scenario: One version is left

- **WHEN** a person accepts one of the two versions of an id alone
- **THEN** the other waits as a ruling

#### Scenario: A narrative alone

- **WHEN** one narrative of an id waits, and it includes accepted claims alone
- **THEN** it waits as a ruling

#### Scenario: A version that another narrative includes

- **WHEN** two versions of an id wait, and a waiting narrative with no id includes one of them
- **THEN** the version stands in the elaboration's batch and in the narrative's

### Requirement: An elaboration's batch has a head and its id

An elaboration's batch SHALL have as its head its oldest proposed narrative that carries the id, else its oldest proposed version of the id, and as its title the head's statement. Each batch that waits SHALL give `correlation`, the correlation id of its head's version, or null. The rows of an elaboration's batch SHALL have the id as their `batch`, and `waiting_batches` and `closed_batches` SHALL have the column `correlation`.

#### Scenario: The head is the narrative

- **WHEN** an invariant and then a narrative of the id `run-a` wait
- **THEN** the batch gives the narrative as `claim`, its statement as `title`, `correlation` `run-a`, and counts that say 1 narrative and 1 invariant

#### Scenario: A ruling of an elaboration

- **WHEN** one version of the id `run-a` waits, and one with no id
- **THEN** each is a ruling, the first with `correlation` `run-a` and the second with null

#### Scenario: The rows of an elaboration's batch

- **WHEN** boom's test folds two proposals of the id `run-a` and reads the rows by `since`, `batch` and `shape`
- **THEN** one row of the shape `elaboration` stands with `batch` `run-a`, with a row for each of its two versions, and the ruling's row that the first made is gone

## MODIFIED Requirements

### Requirement: The judge gives a note in one form

The judge SHALL give a note as JSON: `note`, `claim`, `version`, `paragraph`, `fingerprint`; `selected`, with `words`, `before` and `after`, or null; `person`, `words`, `at` and `entry`, the entry that holds it; `elaboration`, or null; `correlation`, or null; `status`, `open` or `answered`; and `answer`, the `version` that answers it and its `words`, or null. `boom show --json` and `boom query --elaboration --json` SHALL give each note in this form.

#### Scenario: An open note as JSON

- **WHEN** ada writes a note on paragraph 0 of `status-read-from-events@<v>` with `--selected "status"`, and boom's test reads the judge's note
- **THEN** it gives `claim` `status-read-from-events`, `version` `<v>`, `paragraph` 0, `selected` with `words` `status`, `person` `ada`, `status` `open` and `answer` null, and `boom show status-read-from-events --json` gives the same note

#### Scenario: An answered note as JSON

- **WHEN** a version `<v2>` of the claim answers the note with the words "Named the record.", and boom's test reads the judge's note
- **THEN** it gives `status` `answered` and `answer` with `version` `<v2>` and `words` "Named the record."

### Requirement: The judge computes the batches that wait on a person

`boom-judge` SHALL compute each batch that waits on a person from the store's tables alone: an elaboration, a narrative with each proposed version that it includes, a revision with its cause, and each other proposed version alone, a ruling. It SHALL judge each batch as the accept of the person that its caller names, and give the oldest first. The WebAssembly module SHALL give them as a JSON array, each in the form of an example's `waiting`.

#### Scenario: An example's batches by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the batches that wait, judged as the accept of the example's `accepter`
- **THEN** the batches are the example's `waiting`, in its order

#### Scenario: An example's batches by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the batches that wait, judged as the accept of the example's `accepter`
- **THEN** the module gives the example's `waiting`, in its order

#### Scenario: A batch that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first batch that waits gives `counts` that the judge does not give
- **THEN** the comparison fails, naming the example, `waiting` and the batch

### Requirement: The judge computes the batches that each accept or reject closed

`boom-judge` SHALL compute from the store's tables alone each batch that a person's counted accept or reject closed. It SHALL group the versions that one act decided as it groups those that wait: an elaboration, a narrative with each version that it includes, a revision with its cause, and each other version alone, a ruling. It SHALL give them by the act's number, the oldest first, and those of one act in the order of the batches that wait.

#### Scenario: A narrative accepted with its claims

- **WHEN** boom's test proposes a narrative that includes two proposed versions, a person accepts the narrative, and the test reads the batches that each accept or reject closed
- **THEN** the judge gives one batch, of the shape `narrative`, headed by the narrative, at the number of the accept

#### Scenario: A revision accepted with its cause

- **WHEN** boom's test proposes a cause and two new versions that name it, a person accepts the cause, and the test reads the closed batches
- **THEN** the judge gives one batch, of the shape `revision`, headed by the cause, at the number of the accept

#### Scenario: Two rulings rejected in one entry

- **WHEN** a person rejects two proposed versions in one entry, and boom's test reads the closed batches
- **THEN** the judge gives two batches of the shape `ruling`, each at the number of the reject, the version proposed first before the other

#### Scenario: Acts that close no batch

- **WHEN** an author withdraws a version, a newer draft supersedes a draft, an accept by a key that the store does not register counts for nothing, and boom's test reads the closed batches
- **THEN** the judge gives no batch for any of them

#### Scenario: An example's closed batches by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the batches that each accept or reject closed
- **THEN** the batches are the example's `closed`, in its order

#### Scenario: An example's closed batches by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the batches that each accept or reject closed
- **THEN** the module gives the example's `closed`, in its order

#### Scenario: A closed batch that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first closed batch gives a `person` that the judge does not give
- **THEN** the comparison fails, naming the example, `closed` and the batch

#### Scenario: An elaboration accepted whole

- **WHEN** three versions of one correlation id wait, a person accepts them in one entry, and boom's test reads the closed batches
- **THEN** the judge gives one batch, of the shape `elaboration`, with the id as `correlation`, at the number of the accept

### Requirement: A closed batch gives its act, its person and its time

Each closed batch SHALL give, in a JSON array of the WebAssembly module too, its `shape`; its head's `claim`, `version`, `kind` and `correlation`, an id or null; its `title`, the head's statement; `act`, `accepted` or `rejected`; `number`, the number of the act's entry; `person`, who signed the act; `at`, the time that the entry holds, in seconds since the Unix epoch; and `reason`, the reason of a reject, null for an accept.

#### Scenario: A rejected ruling as JSON

- **WHEN** a person rejects a proposed version with a reason, and boom's test reads the closed batches as JSON
- **THEN** the batch gives `shape` `ruling`, the version's `claim`, `version` and `kind`, its statement as `title`, `act` `rejected`, the reject's `number`, the person as `person`, the `at` of the reject's signed part and the reject's `reason`

#### Scenario: An accepted ruling as JSON

- **WHEN** a person accepts a proposed version, and boom's test reads the closed batches as JSON
- **THEN** the batch gives `act` `accepted`, the accept's `number`, the person as `person`, the `at` of the accept's signed part and `reason` null

### Requirement: One act answers several batches

`boom-judge` SHALL write one signed part for a person's act on several waiting batches, each given by its head's claim and version, with its shape where two have one head, or an elaboration by its correlation id. It SHALL name each proposed version that they take one time, in the order given, and a send back each note that its reject leaves open. An act on one batch SHALL have the same bytes, asked for alone or in a list of one.

#### Scenario: Two batches accepted at once

- **WHEN** two rulings wait, and boom's test asks the judge for ada's accept of both, signs it one time and commits it
- **THEN** one entry names both versions in the order asked, and both are `accepted`

#### Scenario: Two batches sent back with a note each

- **WHEN** ada wrote a note on each of two rulings that wait, and boom's test asks the judge for ada's send back of both
- **THEN** one signed part says `send_back` and names both versions and both notes

#### Scenario: One batch in either form

- **WHEN** boom's test asks the judge for the accept of one ruling by `claim` and `version`, and again by `batches` with that one batch
- **THEN** both give the same bytes, which name the version by `name` and `version`

#### Scenario: An elaboration's batch by its id

- **WHEN** two versions of the id `run-a` and a ruling wait, and boom's test asks the judge for ada's accept of the batch of `run-a` and of the ruling
- **THEN** one signed part names the two versions, in the order that the batch gives them, and then the ruling's

### Requirement: The module takes one act on several batches

The module's `act` SHALL take an act on several batches as JSON text of `act`, `batches`, `person`, `at`, `fixed` and an optional `reason`. `batches` SHALL be an array that gives, in place of `claim` and `version`, the `claim`, the `version` and an optional `shape` of each batch's head, or the `correlation` alone of an elaboration's batch. An act on one batch SHALL take `correlation` in the same way. It SHALL give `signed` and `signed_data` as for an act on one batch.

#### Scenario: Two batches in one act from the module

- **WHEN** the WebAssembly test replays the example `several-batches` and asks the module for the accept and the send back of its two batches that wait
- **THEN** each gives one signed part that names the versions of both, and the send back names the note on each

#### Scenario: An act on several batches that one refuses

- **WHEN** the WebAssembly test gives the module's `act`, after the example `narratives`, an accept of a ruling that waits with a closed batch, and one of the ruling with the batch that Boom refuses
- **THEN** each call throws, and its message starts with the batch that refuses the act, and says why

#### Scenario: An elaboration's batch from the module

- **WHEN** the WebAssembly test replays the example `correlation-ids` and asks the module for the accept of the batch of an id that two versions wait under
- **THEN** `signed` names both versions, and an id with no such batch throws, and the message names the id

### Requirement: A record writes again only the batches that hold a claim that it names

An event SHALL write rows only of the batches that hold, or hold a version that supersedes, a claim that it names or puts out of force, before or after it, and of the versions that such a batch takes from another batch or sets free. In a batch that stands before and after it, it SHALL write the batch's row and the rows of those versions and their claims' notes alone. An event that changes no claim and writes no note SHALL write no row of a batch.

#### Scenario: One batch among others

- **WHEN** twenty batches wait, and boom's test folds a person's reject of a version that one of them holds, keeping each statement that the judge gives
- **THEN** each statement on a batch's table names that batch, or a version that it set free

#### Scenario: A cause with many versions

- **WHEN** boom's test folds one more version that names a cause, once where 20 accepted versions and one waiting version name the cause, and once where 200 and one do
- **THEN** both folds make as many reads, hand the judge as many rows and give as many statements, those of the log's tree aside

#### Scenario: An event that names no claim

- **WHEN** boom's test folds the registration of a repository and an entry of another tool's type
- **THEN** no statement names a table of the batches

#### Scenario: An elaboration with many versions

- **WHEN** boom's test folds one more version of a correlation id, once where 20 accepted versions and two that wait carry the id, and once where 200 and two do
- **THEN** both folds make as many reads, hand the judge as many rows and give as many statements, those of the log's tree aside
