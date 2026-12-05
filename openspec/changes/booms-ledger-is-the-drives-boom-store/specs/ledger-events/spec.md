## Purpose

The events of boom's store for a drive: one event for each act, what an
event holds so that a signature still verifies, the blobs it carries,
the schema that names each event's permission, and the Rust that weir
writes from that schema.

## ADDED Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store. The event's name SHALL be `v1.<Name>` for the entry's act: `Registered`, `Proposed`, `Accepted`, `RepositorySet`, `Rejected`, `Withdrawn`, `Noted`, `Approved`, `Recorded`, and `Appended` for an entry of a type that another tool owns. An event whose name is not the one of the act that its signed part names SHALL count for nothing.

#### Scenario: A proposal's event

- **WHEN** an agent proposes `money-has-currency`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: An event that names another act

- **WHEN** the store's log holds an event named `v1.Accepted` whose signed part names the act `proposed`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

### Requirement: An event holds the signed part as written

An event's arguments SHALL hold `signed`, the entry's signed part as one string, exactly as boom wrote it, and `signature`, the entry's signature or null. Boom SHALL verify a signature over the bytes of `signed` as the event holds them. No argument SHALL hold the entry's number, the number of the event before it, or a hash of another event.

#### Scenario: The signed part read back byte for byte

- **WHEN** a person accepts a version, and `boom log --json` runs
- **THEN** the entry's `signed` is the string that the person's key signed, byte for byte, and its signature verifies over it

#### Scenario: No place in the log

- **WHEN** boom commits an entry
- **THEN** no argument of its event holds a number of the log or a hash of another event

### Requirement: An event carries each blob that its entry names first

An event's argument `blobs` SHALL hold each blob that its entry names and that no event before it carries: the blob's fingerprint, the SHA-256 of its bytes, and its bytes in base64. Each blob SHALL be carried once in the store. An entry that names a blob that neither its event nor an event before it carries, or whose blob's bytes do not hash to its fingerprint, SHALL count for nothing.

#### Scenario: One body, two versions

- **WHEN** two versions of a claim are proposed with the same body file
- **THEN** the event of the first proposal carries the body's blob, and the event of the second carries no blob

#### Scenario: A blob that does not hash

- **WHEN** the store's log holds a `v1.Proposed` event whose blob's bytes do not hash to the fingerprint it gives
- **THEN** the entry counts for nothing, and `boom log --json` names the fingerprint

### Requirement: Each event is checked against its schema

Boom SHALL check each event against its version of boom's store schema before it commits the event, and before it judges an event that it reads. An event that does not hold to its schema SHALL be refused at a commit, and SHALL count for nothing where boom reads it.

#### Scenario: An argument the schema does not hold

- **WHEN** the store's log holds a `v1.Withdrawn` event with an argument that its schema does not name
- **THEN** the entry counts for nothing, and `boom log --json` says that the event does not hold to its schema

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, in `schema/v1/` of the repository: one file `<Name>.schema.json` for each event, whose root names its permission in `x-permission`, and one `shared.schema.json` of the definitions that its events share. Each event SHALL name the permission `boomdrive.host.report`.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives one event for each act, each with the permission `boomdrive.host.report`

### Requirement: The Rust is what weir writes from the schema

The Rust of boom's events SHALL be what `weir schema gen` writes from `schema/`, at the revision of weir that boom's workspace names. A test SHALL fail where the Rust in the tree differs from what weir writes.

#### Scenario: The Rust held to the schema

- **WHEN** boom's tests run
- **THEN** the test of the generated Rust passes, and it fails where a file of `schema/v1/` changes and the Rust does not
