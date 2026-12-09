## MODIFIED Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for the entry's act. A key's add and its removal SHALL be `v2.KeyAdded` and `v2.KeyRemoved`. Each other act SHALL be `v1.<Name>`: `Registered`, `Proposed`, `Accepted`, `RepositorySet`, `Rejected`, `Withdrawn`, `Noted`, `Sent`, `Approved`, `Recorded`, and `Appended` for an entry of a type that another tool owns. An event whose name is not its act's SHALL count for nothing.

#### Scenario: A proposal's event

- **WHEN** an agent proposes `money-has-currency`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: An event that names another act

- **WHEN** the store's log holds an event named `v1.Accepted` whose signed part names the act `proposed`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

#### Scenario: A send's event

- **WHEN** chuck sends a note with `boom send`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Sent`, and `boom log --json` gives it as a `sent` entry that counts

#### Scenario: A key's events

- **WHEN** the store speaks versions 1 and 2, and ada adds bo's passkey's key to bo with `boom key add`, and then removes bo's security key with `boom key remove`
- **THEN** the store holds two new events, named `v2.KeyAdded` and `v2.KeyRemoved`, and `boom log --json` gives them as a `key_added` and a `key_removed` entry that count

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, one folder for each version: `schema/v1/` and `schema/v2/`. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names the permission `boomdrive.host.report` in `x-permission`, and one `shared.schema.json` of the definitions that they share. `schema/v2/` SHALL hold `KeyAdded` and `KeyRemoved`, and `schema/v1/` each other event.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives one event for each act, each with the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder
- **THEN** `schema/v1/` holds eleven events, `schema/v2/` holds `KeyAdded` and `KeyRemoved`, and each example of each event reads through its Rust and writes back as it was

### Requirement: The Rust is what weir writes from the schema

The Rust of boom's events SHALL be what `weir schema gen` writes from `schema/`, each version of it, at the revision of weir that boom's workspace names. A test SHALL fail where the Rust in the tree differs from what weir writes.

#### Scenario: The Rust held to the schema

- **WHEN** boom's tests run
- **THEN** the test of the generated Rust passes, and it fails where a file of `schema/` changes and the Rust does not

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/` and `schema/v2/`
- **THEN** each of the thirteen events' files names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

### Requirement: Each whole number of the schema gives a maximum

Each `integer` of each file of `schema/v1/` and `schema/v2/` SHALL give the `maximum` 9007199254740991, 2^53 − 1, the largest integer that JavaScript holds exactly, in version 1 itself, with no new version. An event that gives a whole number past its maximum SHALL count for nothing where boom reads it, and boom SHALL name the place and the keyword `maximum`.

#### Scenario: Each whole number's maximum

- **WHEN** boom's tests read each file of `schema/v1/` and of `schema/v2/`
- **THEN** each `integer` gives the `maximum` 9007199254740991

#### Scenario: A file's size past the maximum

- **WHEN** another program commits to the store a `v1.Withdrawn` event that lists a file of 9007199254740992 bytes
- **THEN** the entry counts for nothing, and `boom log --json` names `/files/0/size` and the keyword `maximum`

### Requirement: A key's entry names the person and the key

The signed part of a `key_added` or a `key_removed` entry SHALL hold, beside the fields of each signed act, `person`, the name of the person whose key it adds or removes, and `key`, the key as an OpenSSH public key line with no comment. Its actor SHALL be a person, and it SHALL carry that person's signature.

#### Scenario: A key's add read back

- **WHEN** ada adds bo's passkey's key to bo, and `boom log --json` runs
- **THEN** the `key_added` entry's signed part names `"actor":{"person":"ada"}`, `"person":"bo"` and the passkey's key as an OpenSSH line with no comment, and its signature verifies by ada's key

#### Scenario: A key's removal with a field that it does not hold

- **WHEN** another program commits a `v2.KeyRemoved` event whose signed part holds a field `reason`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `key_removed_entry`

## ADDED Requirements

### Requirement: Boom offers only the versions that the cloud's pin marks spoken

Boom SHALL open each store speaking only the versions that boomdrive-cloud's pin of boom's store on main marks spoken: version 1 alone. Version 2 SHALL stay in the schema and its Rust, and unoffered until that pin marks it spoken. Boom SHALL refuse to commit an event of a version that the store does not speak, naming the version, and the store SHALL NOT change.

#### Scenario: Boom offers version 1 alone

- **WHEN** boom's tests read the versions of the schema, and the versions that a command and `boom host` open a store speaking
- **THEN** the schema holds versions 1 and 2, and a store opens speaking version 1 alone

#### Scenario: A key's act where the store speaks version 1 alone

- **WHEN** the store speaks version 1 alone, as every build of boom opens it, and ada runs `boom key add` or `boom key remove` for bo
- **THEN** boom refuses, naming version 2, and appends nothing, and bo holds the same keys as before
