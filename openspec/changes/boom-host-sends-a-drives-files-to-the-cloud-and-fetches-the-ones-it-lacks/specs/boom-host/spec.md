## ADDED Requirements

### Requirement: boom host sends a commit's files before it commits

Where a `host.toml` of the host names the drive, `boom host` SHALL, before it commits a command's events, ask the cloud for an upload of each file that the events list, on a sync token of the drive's boom store, with at most 64 files in one ask. It SHALL put each file that the cloud does not hold by its upload's URL, with the upload's headers and the bytes that `files.sqlite` keeps, and then commit the events.

#### Scenario: A file that the cloud does not hold

- **WHEN** a `host.toml` names the drive `<id>` at a cloud that answers, and `boom propose --drive <id>` proposes a narrative with an image that the cloud does not hold
- **THEN** the cloud gets the image's bytes at its upload's URL, with its size and its SHA-256 in the upload's headers, the event is committed after the put, and boom exits 0

#### Scenario: A file that the cloud holds

- **WHEN** a `host.toml` names the drive `<id>`, and a commit through `boom host` lists a file that the cloud answers as held
- **THEN** `boom host` puts nothing, and commits the events

#### Scenario: More files than one ask

- **WHEN** a `host.toml` names the drive `<id>`, and a commit through `boom host` lists 65 files
- **THEN** `boom host` asks for the uploads of 64 files and then of 1, and puts each that the cloud does not hold

#### Scenario: A drive with no cloud

- **WHEN** `boom host` runs, and a commit through it lists a file for the drive `local`
- **THEN** `boom host` makes no call to the cloud, and commits the events

### Requirement: A commit goes on where its files cannot be sent

Where an ask or a put fails, or the sends of one commit pass 15 seconds, `boom host` SHALL stop them, commit the events, and answer the command as where each file was sent. Where the last send for the drive failed less than a minute before, it SHALL send nothing before the commit.

#### Scenario: A cloud that refuses every connection

- **WHEN** a `host.toml` names the drive `<id>` at an origin that refuses every connection, and `boom propose --drive <id>` proposes a narrative with an image
- **THEN** boom exits 0, and the store holds the proposal, which waits to sync

#### Scenario: A cloud that does not answer

- **WHEN** a `host.toml` names the drive `<id>` at a cloud that never answers an ask for uploads, and a commit through `boom host` lists a file
- **THEN** `boom host` commits the events 15 seconds after the ask, and answers the command

#### Scenario: A commit soon after a failed send

- **WHEN** a send for the drive `<id>` failed, and a commit through `boom host` that lists a file comes less than a minute later
- **THEN** `boom host` makes no call to the cloud before it commits the events

### Requirement: boom host sends the files of each event that waits to push

While an event of a store that syncs waits to push and lists a file that the cloud has neither answered as held nor taken from `boom host` since it started, `boom host` SHALL send the file with no command, and try again each minute until the cloud holds it.

#### Scenario: A send that failed at the commit

- **WHEN** the cloud failed the ask for uploads at a commit through `boom host`, and answers from then on, while the event waits to push
- **THEN** `boom host` puts the event's file within a minute, with no command

#### Scenario: An event that waited while boom host was down

- **WHEN** the store of the drive `<id>` holds an event that waits to push and lists a file that the cloud does not hold, and `boom host` starts and opens the store
- **THEN** `boom host` puts the file, with no commit

#### Scenario: A file sent once

- **WHEN** `boom host` has put a file of an event that waits to push, and the event still waits a minute later
- **THEN** `boom host` makes no ask for that file again

### Requirement: A refused token holds the sends of its drive for an hour

Where the cloud refuses the ask for a sync token for the sends of a drive, `boom host` SHALL ask the cloud nothing for that drive's sends for an hour, as the store's sync asks for no token for an hour after a refusal. Each commit in that hour SHALL go on with no send.

#### Scenario: A refused token

- **WHEN** the cloud refuses the ask for a sync token of the drive `<id>`'s store, and commits through `boom host` that list files come over the next hour
- **THEN** `boom host` makes no call to the cloud for that drive's sends in that hour, commits each command's events, and asks again after the hour
