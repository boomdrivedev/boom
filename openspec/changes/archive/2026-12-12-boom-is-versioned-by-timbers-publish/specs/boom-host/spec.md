## MODIFIED Requirements

### Requirement: A command asks boom host where it answers

Each command SHALL first ask `boom host` on the socket `host.sock` in the folder that `--store` names. The asks and answers SHALL be JSON lines, a `hello` first, each naming boom's version, empty where there is none, its revision and its build. Where `boom host` answers, the command SHALL read the store's tables and commit its events through it. Where the command's version is newer than that of `boom host`, it SHALL ask it to end, and go on as where none answers.

#### Scenario: A read through boom host

- **WHEN** `boom host` runs and holds the store, and `boom query --repository shop --json` runs
- **THEN** the query answers from the store's tables through `boom host`, and does not open the store

#### Scenario: The hello

- **WHEN** a command of the version `0.44.0` asks a `hello` of `boom host`
- **THEN** the ask names `0.44.0`, the command's revision and its build, and the answer names the version, the revision and the build of `boom host`

#### Scenario: A boom host of another version

- **WHEN** a `boom host` of the version `0.43.0` answers, and a boom of the version `0.44.0` runs `boom propose`
- **THEN** that `boom host` is asked to end and ends, and the proposal is committed to the store

#### Scenario: A newer boom host

- **WHEN** a `boom host` of the version `0.44.0` answers, and a boom of the version `0.43.0` runs `boom propose`
- **THEN** `boom host` is not asked to end and runs on, and the proposal is committed through it

#### Scenario: A command of no version

- **WHEN** a `boom host` of the version `0.43.0`, or of no version, answers, and a boom of no version runs `boom propose`
- **THEN** `boom host` is not asked to end and runs on, and the proposal is committed through it

### Requirement: A command opens the store alone where no boom host answers

Where no `boom host` answers, a command SHALL open the drive's store itself, with no backend, for its own length, and shut it before it exits. Where another process holds the store, a command SHALL ask it if it is `boom host`. A read SHALL then ask it on `reads.sock`, and read through it where it answers with the command's own version and revision. Otherwise a command SHALL wait for the store, and after 30 seconds exit 3 and name the store.

#### Scenario: A read with no boom host

- **WHEN** no `boom host` runs, and `boom show <name> --json` runs
- **THEN** it answers from the store's tables, starts no process, opens no connection, and the store is free when it exits

#### Scenario: A store held past the limit

- **WHEN** another process holds the store for more than 30 seconds, it is not `boom host`, and `boom propose` runs
- **THEN** boom exits 3, names the store, and commits nothing

#### Scenario: A read while a command holds the store

- **WHEN** another boom command holds the store alone, and `boom show <name> --json` runs
- **THEN** it exits 0 and answers from the store's tables through that command, while that command still holds the store

### Requirement: A command that holds the store alone answers its reads

While a command holds a drive's store alone, it SHALL answer on `reads.sock` in the store's folder as `boom host` answers: a `hello` with boom's version, its revision and its build, and each `read` from the store's tables. It SHALL refuse every other ask. It SHALL remove the socket before it lets the store go. A command SHALL NOT read through a holder of another version or another revision, and SHALL ask it nothing more.

#### Scenario: A holder refuses a commit

- **WHEN** a command holds the store alone, and a `commit` is asked on its `reads.sock`
- **THEN** the answer is refused, and the store's log holds the same events

#### Scenario: The socket goes with the store

- **WHEN** a command that held the store alone lets the store go
- **THEN** the store's folder holds no `reads.sock`

#### Scenario: A holder of another version

- **WHEN** the process that holds the store answers on `reads.sock` with a `hello` of another version, and `boom show <name> --json` runs
- **THEN** boom asks that process nothing more, waits for the store, and answers once the store is free

#### Scenario: A holder of another revision

- **WHEN** the process that holds the store answers on `reads.sock` with a `hello` of the command's version and another revision, and `boom show <name> --json` runs
- **THEN** boom asks that process nothing more, waits for the store, and answers once the store is free

### Requirement: A command holds no connection to boom host while a person's key signs

Before a person's key signs an act, a command SHALL close its connection to `boom host`, or to the command that holds the store alone. Once the key has signed, the command SHALL open the store again as a write opens it, and commit the act at the base that it then reads. A command that holds the store alone SHALL hold it while the key signs.

#### Scenario: A command of another version ends boom host while the key signs

- **WHEN** `boom accept` reads through `boom host`, and a command of a newer version asks `boom host` to end while the person's key signs
- **THEN** `boom host` ends while the key signs, the accept exits 0, and its entry counts

#### Scenario: boom host ends idle while the key signs

- **WHEN** `boom accept` reads through `boom host`, and the person's key signs after the idle time of `boom host` has passed
- **THEN** `boom host` ends while the key signs, the accept exits 0, and its entry counts

#### Scenario: A note and a reject while boom host ends

- **WHEN** `boom note` or `boom reject` reads through `boom host`, and `boom host` ends while the person's key signs
- **THEN** the act exits 0, and its entry counts
