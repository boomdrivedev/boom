## MODIFIED Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: `v2.KeyAdded` and `v2.KeyRemoved` for a key's add and removal, `v1.Accepted` or `v2.Accepted` for an accept, `v1.Rejected` or `v2.Rejected` for a reject, and `v1.<Name>` for each other act: `Registered`, `Proposed`, `RepositorySet`, `Withdrawn`, `Noted`, `Sent`, `Approved`, `Recorded`, and `Appended` for another tool's entry. An event whose name is not one of its act's SHALL count for nothing.

#### Scenario: A proposal's event

- **WHEN** an agent proposes `money-has-currency`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: An event that names another act

- **WHEN** the store's log holds an event named `v1.Accepted` whose signed part names the act `proposed`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

#### Scenario: A version 2 accept that names another act

- **WHEN** the store speaks versions 1 and 2, and another program commits an event named `v2.Accepted` whose signed part names the act `rejected`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

#### Scenario: A send's event

- **WHEN** chuck sends a note with `boom send`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Sent`, and `boom log --json` gives it as a `sent` entry that counts

#### Scenario: A key's events

- **WHEN** the store speaks versions 1 and 2, and ada adds bo's passkey's key to bo with `boom key add`, and then removes bo's security key with `boom key remove`
- **THEN** the store holds two new events, named `v2.KeyAdded` and `v2.KeyRemoved`, and `boom log --json` gives them as a `key_added` and a `key_removed` entry that count

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, one folder for each version: `schema/v1/` and `schema/v2/`. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of the definitions that they share. `schema/v2/` SHALL hold `KeyAdded`, `KeyRemoved`, `Accepted` and `Rejected`, and `schema/v1/` its eleven events, `Accepted` and `Rejected` among them.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder
- **THEN** `schema/v1/` holds eleven events, `schema/v2/` holds `KeyAdded`, `KeyRemoved`, `Accepted` and `Rejected`, and each example of each event reads through its Rust and writes back as it was

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/` and `schema/v2/`
- **THEN** each of the fifteen events' files names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

### Requirement: Boom offers only the versions that the cloud's pin marks spoken

Boom SHALL open each store speaking only the versions that boomdrive-cloud's pin of boom's store on main marks spoken: version 1 alone. Version 2 SHALL stay in the schema and its Rust, and unoffered until that pin marks it spoken. Boom SHALL refuse to commit an event of a version that the store does not speak, naming the version, and the store SHALL NOT change.

#### Scenario: Boom offers version 1 alone

- **WHEN** boom's tests read the versions of the schema, and the versions that a command and `boom host` open a store speaking
- **THEN** the schema holds versions 1 and 2, and a store opens speaking version 1 alone

#### Scenario: A key's act where the store speaks version 1 alone

- **WHEN** the store speaks version 1 alone, as every build of boom opens it, and ada runs `boom key add` or `boom key remove` for bo
- **THEN** boom refuses, naming version 2, and appends nothing, and bo holds the same keys as before

#### Scenario: A member's act where the store speaks version 1 alone

- **WHEN** the store speaks version 1 alone, and another program commits bo's accept of a ruling as a `v2.Accepted` event
- **THEN** the commit is refused, naming version 2, and the store holds the same events as before

## ADDED Requirements

### Requirement: A member's act in version 2 is the act of version 1

`v2.Accepted` and `v2.Rejected` SHALL hold the signed parts that version 2's `accepted_entry` and `rejected_entry` describe, the fields of version 1's. Boom SHALL judge and materialize each as it does `v1.Accepted` and `v1.Rejected`, by the same rules.

#### Scenario: A member's accept as the cloud writes it

- **WHEN** the store speaks versions 1 and 2, and another program commits bo's accept of a ruling, signed by bo's passkey, as a `v2.Accepted` event
- **THEN** `boom log --json` gives it as an `accepted` entry that counts, and the ruling's version is `accepted`

#### Scenario: A member's send back as the cloud writes it

- **WHEN** the store speaks versions 1 and 2, bo wrote a note on a narrative that waits, and another program commits bo's send back of its batch, signed by bo's passkey, as a `v2.Rejected` event
- **THEN** the entry counts, the narrative's version is `rejected`, and the note is sent

#### Scenario: A member's accept of their own proposal

- **WHEN** the store speaks versions 1 and 2, ada proposed a ruling with her key, and another program commits ada's accept of it as a `v2.Accepted` event
- **THEN** the entry counts for nothing, `boom log --json` says that the version waits on another person, and the ruling stays `proposed`

#### Scenario: A version 2 reject with a field that it does not hold

- **WHEN** another program commits a `v2.Rejected` event whose signed part holds a field `by`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `rejected_entry`

### Requirement: Boom writes a person's act as version 1

Boom SHALL write each person's accept and reject as `v1.Accepted` and `v1.Rejected`, which their host reports under `boomdrive.host.report`, whatever versions the store speaks. Boom SHALL never write `v2.Accepted` or `v2.Rejected`: the cloud writes them, under the member's `boomdrive.record.accept`.

#### Scenario: An accept on a machine where the store speaks version 2

- **WHEN** the store speaks versions 1 and 2, and chuck accepts a ruling with `boom accept --key <chuck's key>`
- **THEN** the store holds one new event, named `v1.Accepted`, and the ruling's version is `accepted`

#### Scenario: A send back on a machine where the store speaks version 2

- **WHEN** the store speaks versions 1 and 2, chuck wrote a note on a narrative that waits, and chuck runs `boom reject --send-back` on its batch with chuck's key
- **THEN** the store holds one new event, named `v1.Rejected`, whose signed part says `send_back`
