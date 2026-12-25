# Spec Delta

## ADDED Requirements

### Requirement: The tables stop before an event that boom does not read

Where the log holds an event whose reading is stop, boom SHALL make no row from that event or from any event after it, in any table, the tree among them. The tables SHALL stay as the events before it made them. The log SHALL keep each event, and the store SHALL go on taking the events of its sync. Boom SHALL give no judgment of such an event.

#### Scenario: An answer in the words of version 6

- **WHEN** an agent's version of `checkout-in-under-a-minute` waits as entry 2, and the sync brings a `v6.IntentAnswered` event and then an agent's `v1.Proposed` event
- **THEN** every table is as it was at entry 2, `boom log --json` gives two entries, and the store's log holds four events

#### Scenario: An event that the pinned set lacks

- **WHEN** the sync brings a `v99.Example` event as entry 3, and then an agent's `v1.Proposed` event
- **THEN** every table is as it was at entry 2, and the store's log holds four events

#### Scenario: A boom that reads the event

- **WHEN** a build of boom that reads the event at which another build stopped opens the store
- **THEN** it fills the tables from the whole log, and the store is stopped no more

### Requirement: A skipped event leaves its leaf alone

From an event whose reading is skip, boom SHALL write its leaf in the tree and no other row, and SHALL go on to the next event. The process that materializes it SHALL say once on its standard error that it passed over the event, with its number and its name.

#### Scenario: A skippable event between two entries

- **WHEN** the tables are made of a log whose entry 3 is an event that the judge does not read and that its set marks skippable
- **THEN** the tree holds a leaf for entry 3, no other table holds a row of it, entry 4 is judged as it would be, and one line names entry 3 and its event

### Requirement: A read of a stopped store says that its tables are stale

A command that reads a store whose tables stopped SHALL answer from the tables as they stand, with the exit code that it would give, and SHALL say on its standard error that they are stale, naming the number and the name of the event that stopped them and that a newer boom reads it. With `--json`, each answer that gives the log's `head`, and each of `boom show`, `boom rules`, `boom intents`, `boom intent show` and `boom lineage`, SHALL give `stopped`, `null` or that event's `number` and `event`.

#### Scenario: A query of a stopped store

- **WHEN** a store stopped at entry 3, a `v6.IntentAnswered`, and `boom query --repository shop --json` runs
- **THEN** it exits 0 with the claims as they stood at entry 2, `head` gives the number 2, `stopped` gives `{"number": 3, "event": "v6.IntentAnswered"}`, and its standard error names entry 3 and `v6.IntentAnswered`

#### Scenario: A query of a store that is not stopped

- **WHEN** `boom query --repository shop --json` runs on a store whose every event boom reads
- **THEN** `stopped` is `null`, and its standard error says nothing of stale tables

#### Scenario: A read through a command that holds the store

- **WHEN** a command holds a stopped store alone, and another command of its version runs `boom query --json`
- **THEN** the second gives the same `stopped` and the same words as a command that opens the store itself

### Requirement: Each write to a stopped store is refused

Boom SHALL refuse each write to a store whose tables stopped, exit 3 and name the event that stopped them, before it asks for a person's key. The store SHALL NOT change.

#### Scenario: A proposal to a stopped store

- **WHEN** a store stopped at entry 3, and an agent runs `boom propose` on it
- **THEN** boom exits 3, naming entry 3, its event and that a newer boom reads it, and the log holds the same events as before

#### Scenario: An accept of a version in a stopped store

- **WHEN** a store stopped at entry 3, and ada runs `boom accept` of the version that waits
- **THEN** boom exits 3 with the same words, and starts no signing of ada's key

### Requirement: A reader's position never passes the stop

Each answer that gives a reader its next position, `boom sends --after` and `boom intent acts --after` among them, SHALL give the last entry that the tables hold, never a later entry of the log.

#### Scenario: The sends of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom sends --after 0 --json` runs
- **THEN** the position that it gives is 2

#### Scenario: The intent acts of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom intent acts --after 0 --json` runs
- **THEN** the position that it gives is 2

### Requirement: boom verify checks a stopped store up to its stop

On a store whose tables stopped, `boom verify` SHALL check the leaves and the tables of the entries before the stop as it checks a whole store, SHALL say that the entries from the stop on are not checked, naming the event, and SHALL exit 3.

#### Scenario: A stopped store that holds

- **WHEN** a log of four events stopped at entry 3, and `boom verify --json` runs
- **THEN** it exits 3, says that the tree holds up to entry 2, names no table built again, and gives `stopped` with entry 3 and its event

#### Scenario: An entry changed before the stop

- **WHEN** the signed part of entry 2 of that store is changed in the store's log, and `boom verify` runs
- **THEN** it exits 3 naming entry 2 as altered

## MODIFIED Requirements

### Requirement: The views are the store's tables

The store's views SHALL be its tables, each made by LiveStore's materializers from the store's events before one that stops them, each event that boom reads judged by boom's checks. A commit's events SHALL change the tables in the transaction that stores them. Where a table's shape changes, the tables SHALL be built again from the log, up to the same stop. No answer SHALL change when the tables are built again.

#### Scenario: Views deleted

- **WHEN** a store holds a proposed and an accepted version, its tables are deleted, and `boom show <name> --json` runs
- **THEN** the answer is the one given before the tables were deleted, and the tables are there again

#### Scenario: Views behind the log

- **WHEN** another program commits an entry to the store
- **THEN** the next command's answer counts that entry as the log's checks judge it

#### Scenario: One transaction

- **WHEN** writing a proposal's version to the tables fails
- **THEN** the command exits 3, and the proposal's event is not in the log either

#### Scenario: Views of an older form

- **WHEN** a store's tables were made by a boom whose tables had another shape, and `boom query --repository shop --json` runs
- **THEN** the tables are built again from the whole log, and the answer is the one a full replay gives

### Requirement: boom verify checks the log and rebuilds the views

`boom verify` SHALL compute each event's leaf and the tree from the log, up to an event that stops the tables, compare them with the store's tree, and replay the same events. It SHALL compare each table with the replay, build the tables again where one differs, and name each that differed. Where the tree does not hold, it SHALL report the store as altered, naming the first entry whose leaf differs, exit 3 and write nothing.

#### Scenario: Nothing differs

- **WHEN** `boom verify --json` runs on a store whose log, tree and tables agree
- **THEN** it exits 0 with a `boom-verify/2` object that says the tree holds, gives the tree head, and names no table built again

#### Scenario: A view edited by hand

- **WHEN** a standing version's statement in the `versions` table is changed by another program, and `boom verify --json` runs
- **THEN** it exits 0, names `versions` as built again, and `boom query` then gives the statement the person accepted

#### Scenario: An older entry changed

- **WHEN** the signed part of entry 2 of a three-entry store is changed in the store's log, and `boom verify` runs
- **THEN** it exits 3 naming entry 2 as altered, and the store is as it was
