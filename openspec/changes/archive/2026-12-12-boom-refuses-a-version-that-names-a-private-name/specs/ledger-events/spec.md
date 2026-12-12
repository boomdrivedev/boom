# Spec Delta

## MODIFIED Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: `v2.KeyAdded`, `v2.KeyRemoved`, `v2.PrivateNameAdded` and `v2.PrivateNameRemoved`; `v1.Accepted` or `v2.Accepted` for an accept, and `v1.Rejected` or `v2.Rejected` for a reject; and `v1.<Name>` for `Registered`, `Proposed`, `RepositorySet`, `Withdrawn`, `Noted`, `Sent`, `Approved`, `Recorded`, and `Appended`, another tool's entry. An event whose name is not its act's SHALL count for nothing.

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

#### Scenario: A private name's events

- **WHEN** the store speaks versions 1 and 2, and ada, an owner, adds a name to the drive's private list with `boom private-names add`, and then removes it with `boom private-names remove`
- **THEN** the store holds two new events, named `v2.PrivateNameAdded` and `v2.PrivateNameRemoved`, and `boom log --json` gives them as a `private_name_added` and a `private_name_removed` entry that count

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, one folder for each version: `schema/v1/` and `schema/v2/`. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of their shared definitions. `schema/v2/` SHALL hold `KeyAdded`, `KeyRemoved`, `PrivateNameAdded`, `PrivateNameRemoved`, `Accepted` and `Rejected`, and `schema/v1/` its eleven events, `Accepted` and `Rejected` among them.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder
- **THEN** `schema/v1/` holds eleven events, `schema/v2/` holds `KeyAdded`, `KeyRemoved`, `PrivateNameAdded`, `PrivateNameRemoved`, `Accepted` and `Rejected`, and each example of each event reads through its Rust and writes back as it was

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/` and `schema/v2/`
- **THEN** each of the seventeen events' files names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

## ADDED Requirements

### Requirement: A private name's entry names the name

The signed part of a `private_name_added` or a `private_name_removed` entry SHALL hold, beside the fields of each signed act, `name`, the name as the owner gave it. Its actor SHALL be a person, and it SHALL carry that person's signature. Its definition SHALL give `name` a length of 1 to 200 characters.

#### Scenario: A private name's add read back

- **WHEN** the store speaks versions 1 and 2, ada adds `Example Client` to the drive's private list, and boom's test reads the store's event
- **THEN** the `private_name_added` entry's signed part names `"actor":{"person":"ada"}` and `"name":"Example Client"`, and its signature verifies by ada's key

#### Scenario: A private name's removal with a field that it does not hold

- **WHEN** another program commits a `v2.PrivateNameRemoved` event whose signed part holds a field `reason`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `private_name_removed_entry`

