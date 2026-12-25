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
