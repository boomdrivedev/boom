# Spec Delta

## ADDED Requirements

### Requirement: Each hook says that the tables are stale

Where the store's tables stopped before an event that boom does not read, `boom hook session-start` and `boom hook pre-tool-use` SHALL exit and answer as they do on any store, from the tables as they stand, and each answer SHALL say in its `systemMessage` and its `additionalContext` or reason that they are stale, naming the entry and its event.

#### Scenario: A session starts on a stopped store

- **WHEN** the store stopped at entry 3, and a session starts in a worktree of `sluice`
- **THEN** `boom hook session-start` exits 0, its `systemMessage` and its `additionalContext` name entry 3 and its event, and the text says how to read the rules as at any start

#### Scenario: The first edit in a context on a stopped store

- **WHEN** the store stopped at entry 3, and a session first edits a file of a context
- **THEN** `boom hook pre-tool-use` stops the edit with the rules of the context, and its reason names entry 3 and its event

## MODIFIED Requirements

### Requirement: Each hook shows the person one line

Session start, and each hook that gives claims, SHALL give `systemMessage` of one line. At session start, it SHALL be `Boom: <count> claims for <repository>, at entry <number>`. At the edit, it SHALL be `Boom: <n> rules for <context>`, with the count of its decisions and assumptions, if any. Where the tables stopped, either line SHALL end by saying so. Where session start cannot read the store, it SHALL be `Boom: no claims given: <cause>`. Any other hook that gives no claim SHALL give none.

#### Scenario: The line at session start

- **WHEN** a session starts in a worktree of `sluice`, where 39 claims stand at entry 221
- **THEN** `systemMessage` is `Boom: 39 claims for sluice, at entry 221`

#### Scenario: The line at the edit

- **WHEN** the first edit of a file in the context `sluice-host` gets 4 rules and 1 decision
- **THEN** `systemMessage` is `Boom: 4 rules and 1 decision for sluice-host`

#### Scenario: The line where session start cannot read the store

- **WHEN** a process that answers no read holds the drive's store for longer than the wait, and a session starts
- **THEN** `systemMessage` is one line that starts `Boom: no claims given:` and names the store
