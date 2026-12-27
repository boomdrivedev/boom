# Spec Delta

## ADDED Requirements

### Requirement: boom host leads a stopped store

Where the tables of a store that `boom host` leads stopped, it SHALL go on with the store's sync, SHALL give with each read the event that stopped them, and SHALL refuse each commit, naming that event. It SHALL write one line to its standard error when a store stops, which names the drive, the entry and the event.

#### Scenario: A read of a stopped store through boom host

- **WHEN** `boom host` leads a store that stopped at entry 3, and `boom query --json` runs
- **THEN** the answer gives `stopped` with entry 3 and its event, as a command that opens the store itself gives it

#### Scenario: A commit to a stopped store through boom host

- **WHEN** `boom host` leads a store that stopped at entry 3, and a program asks it to commit a `v1.Proposed` event
- **THEN** `boom host` refuses, naming entry 3 and its event, and the log holds the same events as before

#### Scenario: One line for one stop

- **WHEN** a store stopped at entry 3, and the sync brings three events more
- **THEN** `boom host` has written one line of the stop, which names the drive, entry 3 and its event, and the log holds the three events
