# Spec Delta

## ADDED Requirements

### Requirement: boom verify takes the tables away only once the log holds

`boom verify` SHALL build tables again only where one differs from the replay, only after the tree and the head of each signed act hold, and while it holds the store alone. It SHALL write nothing to the log. Where `boom verify` stops after it took the tables away, the next command that opens the store SHALL build them from the log.

#### Scenario: A stop in the middle

- **WHEN** `boom verify` ends after it took the tables away and before it built them, and `boom query --json` runs
- **THEN** it exits 0 with the claims as they stood, and the log holds the same events, byte for byte

#### Scenario: Tables lost and an entry changed

- **WHEN** a table differs, the signed part of an older entry is changed in the store's log, and `boom verify` runs
- **THEN** it exits 3 naming the entry, and the tables are as they were

#### Scenario: The log after the tables are built again

- **WHEN** a table was edited by another program, and `boom verify` builds the tables again
- **THEN** the log holds the same events, byte for byte, and each table equals the replay
