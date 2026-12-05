## MODIFIED Requirements

### Requirement: boom hook answers an event of Claude Code

`boom hook session-start` and `boom hook pre-tool-use` SHALL each read one event of Claude Code as JSON on standard input. Each SHALL write one JSON object of the hook output of Claude Code on standard output, or nothing. Each SHALL take `--store`. Each SHALL refuse `--json`. Each SHALL read the store as `boom terms check` reads it, and SHALL commit nothing to the store.

#### Scenario: The store does not change

- **WHEN** `boom hook session-start` and `boom hook pre-tool-use` run on a store whose tables are of an older shape
- **THEN** each answers from the store's tables, built again from the log, and the store's log holds the same events after each run

#### Scenario: JSON refused

- **WHEN** `boom hook session-start --json` runs
- **THEN** boom exits 2, and says that a hook always answers in the JSON of Claude Code

### Requirement: A hook names what it cannot read

Where `BOOM_REPOSITORY` names a repository that the store does not register, `boom hook session-start` SHALL exit 2 and name it on standard error. Where boom cannot read the store, each hook SHALL exit 3 and name the cause on standard error.

#### Scenario: A name not registered

- **WHEN** a session starts with `BOOM_REPOSITORY=nowhere`, and the store registers no `nowhere`
- **THEN** `boom hook session-start` exits 2, and its standard error names `nowhere`

#### Scenario: A store that cannot be read

- **WHEN** the drive's store does not open, as where its tables are not a database, and an edit runs
- **THEN** `boom hook pre-tool-use` exits 3 and names the store, so Claude Code shows the error and lets the edit run
