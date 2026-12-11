## MODIFIED Requirements

### Requirement: Each hook shows the person one line

Each hook that gives the agent claims SHALL also give `systemMessage` of one line. At session start, the line SHALL be `Boom: <count> claims for <repository>, at entry <number>`. At the edit, the line SHALL be `Boom: <n> rules for <context>`, with the count of decisions and assumptions where the context has them. Where session start cannot read the store, the line SHALL be `Boom: no claims given: <cause>`. Any other hook that gives no claim SHALL give no `systemMessage`.

#### Scenario: The line at session start

- **WHEN** a session starts in a worktree of `sluice`, where 39 claims stand at entry 221
- **THEN** `systemMessage` is `Boom: 39 claims for sluice, at entry 221`

#### Scenario: The line at the edit

- **WHEN** the first edit of a file in the context `sluice-host` gets 4 rules and 1 decision
- **THEN** `systemMessage` is `Boom: 4 rules and 1 decision for sluice-host`

#### Scenario: The line where session start cannot read the store

- **WHEN** a process that answers no read holds the drive's store for longer than the wait, and a session starts
- **THEN** `systemMessage` is one line that starts `Boom: no claims given:` and names the store

### Requirement: A hook names what it cannot read

Where `BOOM_REPOSITORY` names a repository that the store does not register, `boom hook session-start` SHALL exit 2 and name it on standard error. Where boom cannot read the store, `boom hook pre-tool-use` SHALL exit 3 and name the cause on standard error. `boom hook session-start` SHALL then exit 0, and give the cause and `boom query` in `additionalContext`.

#### Scenario: A name not registered

- **WHEN** a session starts with `BOOM_REPOSITORY=nowhere`, and the store registers no `nowhere`
- **THEN** `boom hook session-start` exits 2, and its standard error names `nowhere`

#### Scenario: A store that cannot be read

- **WHEN** the drive's store does not open, as where its tables are not a database, and an edit runs
- **THEN** `boom hook pre-tool-use` exits 3 and names the store, so Claude Code shows the error and lets the edit run

#### Scenario: A session starts on a store that cannot be read

- **WHEN** the drive's store does not open, as where its tables are not a database, and a session starts
- **THEN** `boom hook session-start` exits 0, its `systemMessage` names the store, and its `additionalContext` gives the cause and names `boom query`

## ADDED Requirements

### Requirement: Session start gives the rules while another process holds the store

Where another boom command of its version holds the drive's store alone, `boom hook session-start` SHALL read the store through that command, and give what it gives where no process holds the store. Where a process that answers no read holds the store for longer than the wait, it SHALL exit 0 as where it cannot read the store.

#### Scenario: A session starts while a command holds the store

- **WHEN** another boom command holds the drive's store alone, and a session starts in a worktree of `sluice`
- **THEN** the hook exits 0, its `systemMessage` is `Boom: <count> claims for sluice, at entry <number>`, and its text gives each rule of `sluice`

#### Scenario: A session starts while the store is held past the wait

- **WHEN** a process that answers no read holds the drive's store for longer than the wait, and a session starts in a worktree of `sluice`
- **THEN** the hook exits 0, and its `additionalContext` gives the cause and names `boom query`
