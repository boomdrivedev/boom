## MODIFIED Requirements

### Requirement: A command asks boom host where it answers

Each command SHALL first ask `boom host` on the socket `host.sock` in the folder that `--store` names. The asks and answers SHALL be JSON lines, a `hello` first, each naming boom's version, empty where there is none, its revision and its build. Where `boom host` answers, the command SHALL read the store's tables and commit its events through it, unless the command is newer and has it take over.

#### Scenario: A read through boom host

- **WHEN** `boom host` runs and holds the store, and `boom query --repository shop --json` runs
- **THEN** the query answers from the store's tables through `boom host`, and does not open the store

#### Scenario: The hello

- **WHEN** a command of the version `0.44.0` asks a `hello` of `boom host`
- **THEN** the ask names `0.44.0`, the command's revision and its build, and the answer names the version, the revision and the build of `boom host`

#### Scenario: The hello of a prerelease

- **WHEN** a command of the version `0.45.3-pre.2` asks a `hello` of a `boom host` of the version `0.45.3-pre.2`
- **THEN** the ask and the answer each name `0.45.3-pre.2`

#### Scenario: A boom host of another version

- **WHEN** a `boom host` of the version `0.43.0` answers, and a boom of the version `0.44.0` runs `boom propose`
- **THEN** that `boom host` is asked to take over and ends, and the proposal is committed to the store

#### Scenario: A newer boom host

- **WHEN** a `boom host` of the version `0.44.0` answers, and a boom of the version `0.43.0` runs `boom propose`
- **THEN** `boom host` is not asked to end or to take over and runs on, and the proposal is committed through it

#### Scenario: A command of no version

- **WHEN** a `boom host` of the version `0.43.0`, or of no version, answers, and a boom of no version runs `boom propose`
- **THEN** `boom host` is not asked to end or to take over and runs on, and the proposal is committed through it

### Requirement: Only a write to a drive that host.toml names starts boom host

Where no `boom host` answers, a command that writes to a drive whose store syncs SHALL start `boom host`, and commit through it, unless the command is older than the newest version that has run as `boom host`. A read SHALL start none. A write to a drive that no account holds, or to the drive `local`, SHALL start none.

#### Scenario: A write to a drive of the cloud

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `<id>`, and `boom propose --drive <id>` runs
- **THEN** boom starts `boom host`, which holds the store of `<id>`, and the proposal is committed through it

#### Scenario: A write from a boom older than the newest boom host

- **WHEN** no `boom host` runs, `resident/newest` names `0.45.0`, an account's `host.toml` names the drive `<id>`, and a boom of the version `0.44.0`, or of no version, runs `boom propose --drive <id>`
- **THEN** it starts no `boom host`, says on its standard error that it starts none, naming `0.45.0` and `resident/newest`, and the proposal is committed to the store of `<id>` opened alone

#### Scenario: A read starts none

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `<id>`, and `boom query --drive <id> --repository shop` runs
- **THEN** no `boom host` runs after it

#### Scenario: A write to the drive local

- **WHEN** no `boom host` runs, and `boom propose` runs for the drive `local`
- **THEN** the proposal is committed with the store opened alone, and no `boom host` runs after it

#### Scenario: A write to a drive that no account holds

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `d-1` alone, and `boom propose --drive d-2` runs
- **THEN** the proposal is committed to the store of `d-2` opened alone, and no `boom host` runs after it

### Requirement: boom host ends when idle

`boom host` SHALL end once no ask has come for 10 minutes and none of its stores holds an event that waits to sync. It SHALL end when a command's ask to end or to take over passes, and when it is stopped. It SHALL shut each store before it exits.

#### Scenario: Idle

- **WHEN** `boom host` holds the store of the drive `local` and no ask comes for 10 minutes
- **THEN** it shuts the store and exits 0, the store is free, and the last line of its log is `ends: idle for 600s` after its time and `boom host: `

#### Scenario: Events that wait to sync

- **WHEN** `boom host` holds the store of a drive that `host.toml` names, with an event that the object has not taken, and no ask comes for 10 minutes
- **THEN** it runs on until the object takes the event, and then ends

## ADDED Requirements

### Requirement: Each store lies in the folder that --store names

boom SHALL open the store of each drive in `stores/boom_<drive>/` of the folder that `--store` names, whatever its backend, and a store that an earlier boom made there SHALL open where it lies, with each of its events.

#### Scenario: A store of a drive of the cloud

- **WHEN** an account's `host.toml` names the drive `d-1`, the folder's `stores/` holds no store of `d-1`, and `boom host` opens the store of `d-1`
- **THEN** the store's folder is `stores/boom_d-1/` of the folder that `--store` names, and its backend is the cloud's `/sync`

#### Scenario: A store that an earlier boom made

- **WHEN** `stores/boom_d-1/` of the folder holds a store of 3 entries, and `boom log --drive d-1 --json` runs
- **THEN** it gives the 3 entries, and the folder holds no other store of `d-1`

### Requirement: boom host keeps the newest version that has run

`boom host` SHALL raise the record of the newest version that has run as `boom host`, `resident/newest` in the folder that `--store` names, to its own version when it starts, and never lower it. A `boom host` older than the record, or of no version where a record is there, SHALL start none: it SHALL write why to its log, say it, naming the newer version and the record's file, and exit 3.

#### Scenario: The record rises

- **WHEN** a `boom host` of the version `0.44.0` runs and ends, and then one of the version `0.45.0` starts in the same folder
- **THEN** `resident/newest` names `0.45.0`

#### Scenario: An older boom host starts none

- **WHEN** `resident/newest` names `0.45.0`, and a `boom host` of the version `0.44.0` starts
- **THEN** it exits 3, says that `0.44.0` is older than `0.45.0` and names `resident/newest`, binds no socket, and the record still names `0.45.0`

#### Scenario: A boom host of no version

- **WHEN** `resident/newest` names `0.45.0`, and a `boom host` of no version starts
- **THEN** it exits 3, says that it gives no version and is older than `0.45.0`, and binds no socket

#### Scenario: A boom host of no version where no record is there

- **WHEN** the folder holds no `resident/newest`, and a `boom host` of no version starts
- **THEN** it runs, and the folder holds no `resident/newest`

#### Scenario: A record that a person removes

- **WHEN** `resident/newest` names `0.45.0`, a person removes it, and a `boom host` of the version `0.44.0` starts
- **THEN** it runs, and `resident/newest` names `0.44.0`

### Requirement: A newer command has boom host take over, and an older one uses it as it is

Where `boom host` answers with a version older than the command's, and the command is not older than the newest version that has run, the command SHALL ask it one time to take over, and go on as where none answers once it has ended. A command older than `boom host`, or of no version, SHALL use it as it is, and ask it nothing that ends it.

#### Scenario: A bolt's prerelease

- **WHEN** a `boom host` of the version `0.45.2` answers, and a boom of the version `0.45.3-pre.2` runs `boom propose`
- **THEN** that `boom host` is asked to take over and ends, and the proposal is committed to the store

#### Scenario: A boom host of no version

- **WHEN** the folder holds no `resident/newest`, a `boom host` of no version answers, and a boom of the version `0.44.0` runs `boom propose`
- **THEN** that `boom host` is asked to take over and ends, and the proposal is committed to the store

#### Scenario: A boom host of the same version and another revision

- **WHEN** a `boom host` of the version `0.44.0` and another revision answers, and a boom of the version `0.44.0` runs `boom propose`
- **THEN** `boom host` is not asked to end or to take over and runs on, and the proposal is committed through it

### Requirement: boom host refuses an ask to end from an older command

`boom host` SHALL refuse an ask to end from a command older than the newest version that has run as it, or of no version, and an ask to take over from a command that is not newer than that version, answering why, and SHALL run on. An ask that names no version SHALL be judged by the version that the `hello` of its connection named.

#### Scenario: An older command asks boom host to end

- **WHEN** a `boom host` of the version `0.45.0` runs, and a command of the version `0.44.0` asks it to end
- **THEN** the answer refuses, naming `0.44.0` and `0.45.0`, and `boom host` runs on

#### Scenario: A command of no version asks boom host to end

- **WHEN** a `boom host` of the version `0.45.0`, or of no version, runs, and a command of no version asks it to end
- **THEN** the answer refuses, saying that a command of no version ends no `boom host`, and `boom host` runs on

#### Scenario: An ask to end that names no version

- **WHEN** a `boom host` of the version `0.45.0` runs, and a command whose `hello` named `0.44.0` asks it to end with an ask that names no version
- **THEN** the answer refuses, naming `0.44.0` and `0.45.0`, and `boom host` runs on

#### Scenario: A take-over by a command of the same version

- **WHEN** a `boom host` of the version `0.45.0` runs, and a command of the version `0.45.0` asks it to take over
- **THEN** the answer refuses, saying that `0.45.0` is not newer than `0.45.0`, and `boom host` runs on

#### Scenario: An older boom's verify

- **WHEN** a `boom host` of the version `0.45.0` holds the store, and `boom verify` of the version `0.44.0` runs
- **THEN** it exits 3 with the words of `boom host`'s refusal, and `boom host` runs on

### Requirement: boom host writes why it ends

Before it exits, `boom host` SHALL write one line to its log naming why it ends: idle for its limit, a take-over with the version that takes over, a command's ask to end with its version and process id, a signal, or an error with its words. A `boom host` that starts where the last run left no such line SHALL write that the last run ended with no line, with its version, its process id and its start.

#### Scenario: A take-over

- **WHEN** a `boom host` of the version `0.44.0` runs, and a command of the version `0.45.0` has it take over
- **THEN** the last line of its log is `ends: 0.45.0 takes over` after its time and `boom host: `

#### Scenario: A command's ask to end

- **WHEN** a `boom host` of the version `0.45.0` runs, and `boom verify` of the version `0.45.0` asks it to end
- **THEN** the last line of its log is `ends: asked to end by 0.45.0, pid <pid>` after its time and `boom host: `, `<pid>` the process id of `boom verify`

#### Scenario: A signal

- **WHEN** `boom host` runs and is sent `SIGTERM`
- **THEN** it exits 0, and the last line of its log is `ends: signal SIGTERM` after its time and `boom host: `

#### Scenario: A run that left no line

- **WHEN** a `boom host` of the version `0.45.0` is killed with `SIGKILL`, and a command starts another in the same folder
- **THEN** the log of the second says that the last run, of `0.45.0`, with the first one's process id and its start, ended with no line
