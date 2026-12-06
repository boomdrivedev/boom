## ADDED Requirements

### Requirement: An event carries the bodies that its entry names first

An event's argument `blobs` SHALL hold the body of each version that its entry names and that no event before it carries: the body's fingerprint, the SHA-256 of its bytes, and its bytes in base64. A body SHALL be carried once in the store.

#### Scenario: One body, two versions

- **WHEN** two versions of a claim are proposed with the same body file
- **THEN** the event of the first proposal carries the body's blob, and the event of the second carries no blob

### Requirement: An event that carries more than its bodies counts for nothing

An entry SHALL count for nothing where its event carries a blob that is not the body of its version, a body of more than 262 144 bytes, or a blob whose bytes do not hash to its fingerprint, or where neither its event nor an event before it carries its body.

#### Scenario: A blob that does not hash

- **WHEN** the store's log holds a `v1.Proposed` event whose blob's bytes do not hash to the fingerprint it gives
- **THEN** the entry counts for nothing, and `boom log --json` names the fingerprint

#### Scenario: A file carried as a blob

- **WHEN** another program commits a `v1.Proposed` event with `files` whose `blobs` carries a file of its origin
- **THEN** the entry counts for nothing, and `boom log --json` says that the blob is not the body of its version

#### Scenario: A body larger than 256 KiB in an event

- **WHEN** another program commits a `v1.Proposed` event with `files` whose body is 262 145 bytes
- **THEN** the entry counts for nothing, and `boom log --json` names the body's size and 262 144 bytes

### Requirement: An event lists the files that its entry names first

An event's argument `files` SHALL list each file that its entry names and that no event before it names, a file of an origin, a narrative's image or a file of a change record, each once, as its fingerprint and its size in bytes. Boom SHALL write `files` on each event, empty where the entry names no file first.

#### Scenario: A file listed and not carried

- **WHEN** an agent proposes a claim with a body and `--origin mockup.svg`
- **THEN** the event of the proposal carries the body alone in `blobs`, and its `files` lists the fingerprint and size of `mockup.svg`

### Requirement: An event whose files differ from its entry's counts for nothing

An entry SHALL count for nothing where its event's `files` lists a fingerprint twice, lists a file that the entry does not name or that an event before it names, or leaves out a file that the entry names first.

#### Scenario: A file that the event leaves out

- **WHEN** another program commits a `v1.Proposed` event whose entry names a file of its origin that no event before it names, and whose `files` is empty
- **THEN** the entry counts for nothing, and `boom log --json` names the file's fingerprint

#### Scenario: A file that the entry does not name

- **WHEN** another program commits a `v1.Proposed` event whose `files` lists a fingerprint that its entry does not name
- **THEN** the entry counts for nothing, and `boom log --json` names the fingerprint

### Requirement: An event of an older boom carries each blob

An event with no argument `files` SHALL be one that an older boom wrote. Its `blobs` SHALL carry each blob that its entry names and that no event before it carries, a body or a file, and boom SHALL judge it so: the entry SHALL count for nothing where it names a blob that neither its event nor an event before it carries. Boom SHALL read each file that such an event carries as a file that the store keeps.

#### Scenario: An older boom's event with a file

- **WHEN** another program commits a `v1.Proposed` event with no `files`, whose `blobs` carries its body and the file of its origin, and then `boom show --artifact <fingerprint>` runs for that file
- **THEN** the entry counts, and boom writes the bytes of the file

#### Scenario: An older boom's event that leaves out a blob

- **WHEN** another program commits a `v1.Proposed` event with no `files`, whose entry names a file of its origin that no event carries
- **THEN** the entry counts for nothing, and `boom log --json` names the file's fingerprint

### Requirement: A machine keeps each file beside the store

Boom SHALL keep each file that an entry names, by its fingerprint, in its database of files in the store's folder, `stores/boom_<drive>/files.sqlite`, before it commits the event, alone or through `boom host`. Boom SHALL refuse to commit an event whose `files` lists a file that the database does not keep, and the store SHALL NOT change. Boom SHALL check a file's bytes against its fingerprint where it reads them, and SHALL report a file whose bytes do not hash as unreadable.

#### Scenario: A file kept beside the store

- **WHEN** an agent proposes a claim with `--origin mockup.svg`, and then `boom show --artifact <fingerprint>` runs
- **THEN** `files.sqlite` in the store's folder keeps the bytes of `mockup.svg` under its fingerprint, and boom writes them

#### Scenario: An event whose file the machine does not keep, through boom host

- **WHEN** boom is to commit through `boom host` an event whose `files` lists a file that `files.sqlite` does not keep
- **THEN** `boom host` refuses it, names the file's fingerprint, and the store does not change

#### Scenario: An event whose file the machine does not keep, alone

- **WHEN** a command that holds the store alone is to commit an event whose `files` lists a file that `files.sqlite` does not keep
- **THEN** boom refuses it, names the file's fingerprint, and the store does not change

## REMOVED Requirements

### Requirement: An event carries each blob that its entry names first

**Reason**: No event carries a file: an event carries the bodies that its entry names first and lists its files, which the machine keeps beside the store.

**Migration**: "An event carries the bodies that its entry names first" and "An event lists the files that its entry names first" hold each event that boom writes, and "An event of an older boom carries each blob" holds each event that an older boom wrote.

### Requirement: An event fits one push of the sync

**Reason**: No event carries a file, so a body of 256 KiB or less keeps each event far smaller than one push of the sync, and boom no longer refuses an event by its size.

**Migration**: None. An image of 1 MiB or less, and a version with several, is proposed as any other.
