## MODIFIED Requirements

### Requirement: boom host leads boom's stores

`boom host` SHALL open the boom store of each drive that an ask names, through `weir-resident`, and hold it while it runs. Where an account's `host.toml` names the drive, the store SHALL sync with the drive's object. The store of a drive that no account holds, whatever its id, one that the host's own `host.toml` lists among them, and that of the drive `local` SHALL have no backend. One `boom host` SHALL run for each folder that `--store` names: a second SHALL exit 3 and say that one runs.

#### Scenario: A second boom host

- **WHEN** `boom host --store <folder>` runs, and a second `boom host --store <folder>` starts
- **THEN** the second exits 3 and says that a `boom host` runs for that folder, and the first runs on

#### Scenario: A drive that host.toml names

- **WHEN** `boom host` opens the store of a drive that an account's `host.toml` names
- **THEN** the store's backend is the cloud's `/sync` at that file's `cloud_origin`

#### Scenario: A drive that no account holds

- **WHEN** an account's `host.toml` names the drive `d-1` alone, and `boom host` opens the store of the drive `d-2`
- **THEN** the store of `d-2` has no backend and opens no connection, and its folder is `stores/boom_d-2/`

#### Scenario: A drive of the host's own host.toml

- **WHEN** the host's own `host.toml`, at the top of flume's configuration folder, names the drive `d-2` and a `cloud_origin`, no account's `host.toml` names `d-2`, and `boom host` opens its store
- **THEN** the store of `d-2` has no backend and opens no connection

#### Scenario: The drive local

- **WHEN** `boom host` opens the store of the drive `local`
- **THEN** the store has no backend and opens no connection

### Requirement: Only a write to a drive that host.toml names starts boom host

Where no `boom host` answers, a command that writes to a drive whose store syncs SHALL start `boom host`, and commit through it. A read SHALL start none. A write to a drive that no account holds, or to the drive `local`, SHALL start none.

#### Scenario: A write to a drive of the cloud

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `<id>`, and `boom propose --drive <id>` runs
- **THEN** boom starts `boom host`, which holds the store of `<id>`, and the proposal is committed through it

#### Scenario: A read starts none

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `<id>`, and `boom query --drive <id> --repository shop` runs
- **THEN** no `boom host` runs after it

#### Scenario: A write to the drive local

- **WHEN** no `boom host` runs, and `boom propose` runs for the drive `local`
- **THEN** the proposal is committed with the store opened alone, and no `boom host` runs after it

#### Scenario: A write to a drive that no account holds

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `d-1` alone, and `boom propose --drive d-2` runs
- **THEN** the proposal is committed to the store of `d-2` opened alone, and no `boom host` runs after it

### Requirement: boom host sends a commit's files before it commits

Where the drive's store syncs, `boom host` SHALL, before it commits a command's events, ask the cloud for an upload of each file that the events list, on a sync token of the drive's boom store, with at most 64 files in one ask. It SHALL put each file that the cloud does not hold by its upload's URL, with the upload's headers and the bytes that `files.sqlite` keeps, and then commit the events.

#### Scenario: A file that the cloud does not hold

- **WHEN** an account's `host.toml` names the drive `<id>` at a cloud that answers, and `boom propose --drive <id>` proposes a narrative with an image that the cloud does not hold
- **THEN** the cloud gets the image's bytes at its upload's URL, with its size and its SHA-256 in the upload's headers, the event is committed after the put, and boom exits 0

#### Scenario: A file that the cloud holds

- **WHEN** an account's `host.toml` names the drive `<id>`, and a commit through `boom host` lists a file that the cloud answers as held
- **THEN** `boom host` puts nothing, and commits the events

#### Scenario: More files than one ask

- **WHEN** an account's `host.toml` names the drive `<id>`, and a commit through `boom host` lists 65 files
- **THEN** `boom host` asks for the uploads of 64 files and then of 1, and puts each that the cloud does not hold

#### Scenario: A drive with no cloud

- **WHEN** `boom host` runs, and a commit through it lists a file for the drive `local`
- **THEN** `boom host` makes no call to the cloud, and commits the events

## ADDED Requirements

### Requirement: The files of a drive that no account holds stay on the machine

For a drive that no account holds, whatever its id, `boom host` SHALL send no file of the drive and fetch none, and SHALL make no call to the cloud for it. It SHALL commit the drive's events with no wait on the cloud, each file that they list kept in the drive's own `files.sqlite`.

#### Scenario: A commit to a drive that no account holds

- **WHEN** an account's `host.toml` names the drive `d-1` alone at a cloud that answers, and a commit through `boom host` lists a file for the drive `d-2`
- **THEN** `boom host` makes no call to the cloud, commits the events, and `stores/boom_d-2/files.sqlite` keeps the file

#### Scenario: A drive that no account holds fetches nothing

- **WHEN** an account's `host.toml` names the drive `d-1` alone at a cloud that holds a file, and `boom host` holds the store of the drive `d-2`, whose table `files` lists that file and whose `files.sqlite` does not keep it
- **THEN** `boom host` makes no call to the cloud, and `stores/boom_d-2/files.sqlite` keeps nothing under the file's fingerprint

#### Scenario: A commit to a drive of the host's own host.toml

- **WHEN** the host's own `host.toml` names the drive `d-2` and the origin of a cloud that answers, no account's `host.toml` names `d-2`, and a commit through `boom host` lists a file for `d-2`
- **THEN** `boom host` makes no call to the cloud, and commits the events
