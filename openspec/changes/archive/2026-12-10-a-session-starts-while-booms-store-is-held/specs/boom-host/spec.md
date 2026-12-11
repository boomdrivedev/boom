## MODIFIED Requirements

### Requirement: A command opens the store alone where no boom host answers

Where no `boom host` answers, a command SHALL open the drive's store itself, with no backend, for its own length, and shut it before it exits. Where another process holds the store, a command SHALL ask it if it is `boom host`. A read SHALL then ask it on `reads.sock`, and read through it where it answers with boom's version. Otherwise a command SHALL wait for the store, and after 30 seconds exit 3 and name the store.

#### Scenario: A read with no boom host

- **WHEN** no `boom host` runs, and `boom show <name> --json` runs
- **THEN** it answers from the store's tables, starts no process, opens no connection, and the store is free when it exits

#### Scenario: A store held past the limit

- **WHEN** another process holds the store for more than 30 seconds, it is not `boom host`, and `boom propose` runs
- **THEN** boom exits 3, names the store, and commits nothing

#### Scenario: A read while a command holds the store

- **WHEN** another boom command holds the store alone, and `boom show <name> --json` runs
- **THEN** it exits 0 and answers from the store's tables through that command, while that command still holds the store

## ADDED Requirements

### Requirement: A command that holds the store alone answers its reads

While a command holds a drive's store alone, it SHALL answer on `reads.sock` in the store's folder as `boom host` answers: a `hello` with boom's version, and each `read` from the store's tables. It SHALL refuse every other ask. It SHALL remove the socket before it lets the store go. A command SHALL NOT read through a holder of another version, and SHALL ask it nothing more.

#### Scenario: A holder refuses a commit

- **WHEN** a command holds the store alone, and a `commit` is asked on its `reads.sock`
- **THEN** the answer is refused, and the store's log holds the same events

#### Scenario: The socket goes with the store

- **WHEN** a command that held the store alone lets the store go
- **THEN** the store's folder holds no `reads.sock`

#### Scenario: A holder of another version

- **WHEN** the process that holds the store answers on `reads.sock` with a `hello` of another version, and `boom show <name> --json` runs
- **THEN** boom asks that process nothing more, waits for the store, and answers once the store is free
