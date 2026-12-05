# boom-host Specification

## Purpose
boom's resident, `boom host`: the one process on a host that leads
boom's store for each drive that a command asks of it and syncs it with
the drive's object, how a command reaches it or opens a store alone, and
when it starts and ends.

## Requirements

### Requirement: boom host leads boom's stores

`boom host` SHALL open the boom store of each drive that an ask names, through `weir-resident`, and hold it while it runs. Where a `host.toml` of the host names the drive, the store SHALL sync with the drive's object; otherwise it SHALL have no backend. One `boom host` SHALL run for each folder that `--store` names: a second SHALL exit 3 and say that one runs.

#### Scenario: A second boom host

- **WHEN** `boom host --store <folder>` runs, and a second `boom host --store <folder>` starts
- **THEN** the second exits 3 and says that a `boom host` runs for that folder, and the first runs on

#### Scenario: A drive that host.toml names

- **WHEN** `boom host` opens the store of a drive that a `host.toml` of the host names
- **THEN** the store's backend is the cloud's `/sync` at that file's `cloud_origin`

#### Scenario: The drive local

- **WHEN** `boom host` opens the store of the drive `local`
- **THEN** the store has no backend and opens no connection

### Requirement: A command asks boom host where it answers

Each command SHALL first ask `boom host` on the socket `host.sock` in the folder that `--store` names. The asks and answers SHALL be JSON lines, a `hello` with boom's version first. Where `boom host` answers, the command SHALL read the store's tables and commit its events through it. Where its version is not the command's, the command SHALL ask it to end, and go on as where none answers.

#### Scenario: A read through boom host

- **WHEN** `boom host` runs and holds the store, and `boom query --repository shop --json` runs
- **THEN** the query answers from the store's tables through `boom host`, and does not open the store

#### Scenario: A boom host of another version

- **WHEN** a `boom host` of another version answers, and `boom propose` runs
- **THEN** that `boom host` ends, and the proposal is committed to the store

### Requirement: A commit through boom host holds at the base it read

`boom host` SHALL commit a command's events only where the store's last event is still the one that the command read before it judged them. Otherwise it SHALL answer that the store moved, and commit nothing. The command SHALL then read and judge again, up to 32 times, and exit 3 after the last.

#### Scenario: Two proposals at once

- **WHEN** `boom host` runs, and two processes each propose a different claim at the same moment
- **THEN** both exit 0, and the log holds both entries, one after the other, each counted

### Requirement: A command opens the store alone where no boom host answers

Where no `boom host` answers, a command SHALL open the drive's store itself, with no backend, for its own length, and shut it before it exits. Where another process holds the store, it SHALL ask that process if it is `boom host`, or else wait for the store. After 30 seconds it SHALL exit 3 and name the store.

#### Scenario: A read with no boom host

- **WHEN** no `boom host` runs, and `boom show <name> --json` runs
- **THEN** it answers from the store's tables, starts no process, opens no connection, and the store is free when it exits

#### Scenario: A store held past the limit

- **WHEN** another process holds the store for more than 30 seconds, it is not `boom host`, and `boom propose` runs
- **THEN** boom exits 3, names the store, and commits nothing

### Requirement: Only a write to a drive that host.toml names starts boom host

Where no `boom host` answers, a command that writes to a drive that a `host.toml` of the host names SHALL start `boom host`, and commit through it. A read SHALL start none. A write to another drive SHALL start none.

#### Scenario: A write to a drive of the cloud

- **WHEN** no `boom host` runs, a `host.toml` names the drive `<id>`, and `boom propose --drive <id>` runs
- **THEN** boom starts `boom host`, which holds the store of `<id>`, and the proposal is committed through it

#### Scenario: A read starts none

- **WHEN** no `boom host` runs, a `host.toml` names the drive `<id>`, and `boom query --drive <id> --repository shop` runs
- **THEN** no `boom host` runs after it

#### Scenario: A write to the drive local

- **WHEN** no `boom host` runs, and `boom propose` runs for the drive `local`
- **THEN** the proposal is committed with the store opened alone, and no `boom host` runs after it

### Requirement: boom host ends when idle

`boom host` SHALL end once no ask has come for 10 minutes and none of its stores holds an event that waits to sync. It SHALL end when a command asks it to end, and when it is stopped. It SHALL shut each store before it exits.

#### Scenario: Idle

- **WHEN** `boom host` holds the store of the drive `local` and no ask comes for 10 minutes
- **THEN** it shuts the store and exits 0, and the store is free

#### Scenario: Events that wait to sync

- **WHEN** `boom host` holds the store of a drive that `host.toml` names, with an event that the object has not taken, and no ask comes for 10 minutes
- **THEN** it runs on until the object takes the event, and then ends
