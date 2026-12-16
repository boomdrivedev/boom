# Spec Delta

## ADDED Requirements

### Requirement: The judge reads in full only the claims an event judges

For each event, the materializer and a write's judge before it commits SHALL read each version, with its `proposer` and its `proposal`, of each claim that the event's act proposes, accepts, rejects, withdraws or notes on, of each claim that those versions supersede, of each claim that a note it names is on, and of each outline it reads. Each other claim that the event names SHALL come from its versions' other columns alone, with none of its notes, supersessions or bodies read.

#### Scenario: A proposal that cites a claim

- **WHEN** boom's test folds, through a read that keeps what it hands the judge, a log in which fifty proposals each cite with `--source` a claim of twenty versions, whose proposers and proposals hold a marker that no other column of `versions` holds
- **THEN** no row that a read of those fifty events hands the judge holds the marker

#### Scenario: A cited claim costs two reads

- **WHEN** boom's test folds a proposal that cites one claim, and the same proposal that cites none, each onto the same tables
- **THEN** the first fold makes the reads of the second and two more: the cited claim's row and its versions

#### Scenario: The reads and the bytes of a fold

- **WHEN** boom's test folds those fifty proposals once onto a cited claim of one version and once onto a cited claim of twenty, each version's proposer and proposal together over 1,000 bytes
- **THEN** both folds make as many reads, and the second hands the judge fewer than 300 more bytes, each row counted as its JSON, for each event and each further version

#### Scenario: An author's accept of a version of a cited claim

- **WHEN** boom's test folds that log, then a person's proposal of a new version of the cited claim, then that person's accept of it
- **THEN** the accept counts for nothing, since no one accepts their own proposal, and the claim's rows in `versions` are those of the twenty versions and the proposal, each with its proposer and its proposal

#### Scenario: A generated log folds to what the judge replays

- **WHEN** boom's test generates logs of proposals that cite other claims, accepts and rejects by the versions' authors and by others, withdrawals, supersessions, narratives with notes and an outline, and brings each into a store
- **THEN** the store's tables hold the state that the judge's replay of the log in memory builds, which reads no table, and each table is the one that a replay of the log's events makes

### Requirement: The book's read takes in full only the claims it needs

Where an event changes the design book, the judge SHALL read each outline, and each narrative and context that a note is on, with its versions' proposers and proposals, and each other narrative and context from its versions' other columns alone. The book that it writes SHALL be the book that a read of every claim in full gives.

#### Scenario: A note on a narrative among others

- **WHEN** boom's test folds a note on one narrative of a log that holds twenty other narratives, which no note is on and whose proposers and proposals hold a marker that no other column of `versions` holds
- **THEN** no row that a read of the note's event hands the judge holds the marker, and the table `book` holds the rows of the book that the judge computes from every narrative, context and outline read in full

### Requirement: The table versions is indexed by claim in the order proposed

The store's table `versions` SHALL have an index on `name`, `term` and `proposed_in`, and the judge's read of a claim's versions in the order proposed SHALL search that index and sort nothing. The index SHALL change no row of any table.

#### Scenario: The plan of the read of a claim's versions

- **WHEN** boom's test asks SQLite for the plan of the judge's read of a claim's versions, by name and term in the order proposed, on the store's tables
- **THEN** the plan searches `versions` with the index on `name`, `term` and `proposed_in`, and uses no temporary B-tree

#### Scenario: The index among the module's tables

- **WHEN** the judge's test reads the store's tables as the WebAssembly module gives them
- **THEN** the table `versions` gives the statement that creates its index on `name`, `term` and `proposed_in`
