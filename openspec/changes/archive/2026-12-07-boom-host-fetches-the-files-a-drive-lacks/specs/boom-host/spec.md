# Spec Delta

## ADDED Requirements

### Requirement: boom host fetches each file that a drive lacks

Where a store that `boom host` holds syncs with the cloud, and the store's table `files` lists a file that `files.sqlite` does not keep, `boom host` SHALL, with no command, ask the cloud for a download of the file, on a sync token of the drive's store, with at most 64 files in one ask, and get each file that the cloud holds by its download's URL. A drive whose store has no backend SHALL fetch nothing.

#### Scenario: A file that another machine made

- **WHEN** a `host.toml` names the drive `<id>` at a cloud that answers, `boom host` holds its store, and the store holds an event, made on another machine, that lists an image that `files.sqlite` does not keep and the cloud holds
- **THEN** `boom host` gets the image's bytes by its download's URL and keeps them in `files.sqlite`, with no command

#### Scenario: A file that the machine keeps

- **WHEN** a `host.toml` names the drive `<id>`, and each file that its store lists is one that `files.sqlite` keeps
- **THEN** `boom host` makes no ask for downloads

#### Scenario: A file fetched once

- **WHEN** `boom host` has kept a file that it fetched for the drive `<id>`, and a later event of the store lists the same file
- **THEN** `boom host` makes no ask for that file again

#### Scenario: More files than one ask for downloads

- **WHEN** a `host.toml` names the drive `<id>`, and its store lists 65 files that `files.sqlite` does not keep and the cloud holds
- **THEN** `boom host` asks for the downloads of 64 files and then of 1, and keeps each of the 65

#### Scenario: A drive with no cloud fetches nothing

- **WHEN** `boom host` holds the store of the drive `local`, whose table `files` lists a file that `files.sqlite` does not keep
- **THEN** `boom host` makes no call to the cloud

### Requirement: boom host keeps a fetched file only once its bytes match

`boom host` SHALL keep a fetched file in `files.sqlite` only where its bytes are the size that the store lists and their SHA-256 is its fingerprint. It SHALL stop reading a download once it passes that size, and SHALL keep nothing of a file whose bytes do not match.

#### Scenario: Bytes that do not hash to the fingerprint

- **WHEN** a download's URL answers bytes of the file's size whose SHA-256 is not the file's fingerprint
- **THEN** `files.sqlite` keeps nothing under the fingerprint, and nothing under the bytes' own SHA-256

#### Scenario: More bytes than the file's size

- **WHEN** a download's URL answers 10 MiB for a file whose listed size is 5 bytes
- **THEN** `files.sqlite` keeps nothing under the fingerprint

### Requirement: A fetch that leaves a file lacking waits a minute

Where a drive's fetch ends with a file that it did not keep, because the cloud does not hold it, an ask or a get failed, or its bytes did not match, `boom host` SHALL ask the cloud for no download for that drive for a minute, and SHALL ask again after it.

#### Scenario: A file that the cloud does not hold

- **WHEN** the store of the drive `<id>` lists a file that `files.sqlite` does not keep, and the cloud answers it as not held
- **THEN** `boom host` gets nothing for it, makes no ask for downloads of the drive for a minute, and asks again after it

#### Scenario: A cloud that refuses every fetch

- **WHEN** a `host.toml` names the drive `<id>` at an origin that refuses every connection, and its store lists a file that `files.sqlite` does not keep
- **THEN** `boom host` asks for the file's download again a minute after each failure, and no sooner

### Requirement: A fetch spends no command's time

`boom host` SHALL run each fetch apart from the commands that ask it: while a fetch of a drive waits on the cloud, `boom host` SHALL answer each read and commit of that drive as where no fetch runs.

#### Scenario: A read while a fetch waits

- **WHEN** a fetch of the drive `<id>` waits on a download's URL that never answers, and `boom query --drive <id> --repository shop` runs
- **THEN** the query answers while the fetch still waits

### Requirement: A refused token holds the fetches of its drive for an hour

Where the cloud refuses the ask for a sync token of a drive's store, for a send or for a fetch, `boom host` SHALL ask the cloud for no download for that drive for an hour, and SHALL ask again after the hour.

#### Scenario: A refused token holds the fetches

- **WHEN** the cloud refuses the ask for a sync token of the drive `<id>`'s store, and the store lists a file that `files.sqlite` does not keep, over the next hour
- **THEN** `boom host` makes no ask for downloads of that drive in that hour, and asks again after the hour
