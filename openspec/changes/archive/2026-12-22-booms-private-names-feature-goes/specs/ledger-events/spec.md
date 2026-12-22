# Spec Delta

## ADDED Requirements

### Requirement: Each act is one event

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: version 2's `KeyAdded` and `KeyRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent, and `v7.IntentAnswered` for its answer; `v5.Proposed` for a version that names its intents; and version 1's event of each other act, `Appended` for another tool's entry. An event whose name is not its act's SHALL count for nothing.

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

#### Scenario: An intent's events

- **WHEN** an agent proposes an intent, and ada accepts it, marks it done, reopens it and cancels it
- **THEN** the store holds five new events, named `v6.IntentProposed`, `v7.IntentAnswered`, `v6.IntentMarkedDone`, `v6.IntentReopened` and `v6.IntentCanceled`, and `boom log --json` gives them as `intent_proposed`, `intent_answered`, `intent_marked_done`, `intent_reopened` and `intent_canceled` entries that count

#### Scenario: A version that names its intents

- **WHEN** an agent proposes an invariant with `--intent orders-ship-in-a-day@<version>`
- **THEN** the store holds one new event, named `v5.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: A version that names its intents in version 1

- **WHEN** another program commits a `v1.Proposed` event whose claim names `intents`
- **THEN** the entry counts for nothing, and `boom log --json` says that a version that names its intents is a `v5.Proposed`

## MODIFIED Requirements

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, one folder for each version: `schema/v1/`, `schema/v2/`, `schema/v5/`, `schema/v6/` and `schema/v7/`. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of their shared definitions: eleven events in version 1, four in version 2, `Proposed` in version 5, five in version 6 and two in version 7.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder
- **THEN** `schema/v1/` holds eleven events, `schema/v2/` holds `KeyAdded`, `KeyRemoved`, `Accepted` and `Rejected`, `schema/v5/` holds `Proposed`, `schema/v6/` holds `IntentProposed`, `IntentAnswered`, `IntentMarkedDone`, `IntentReopened` and `IntentCanceled`, `schema/v7/` holds `IntentAnswered` and `RepositorySet`, and each example of each event reads through its Rust and writes back as it was

### Requirement: Boom speaks versions 1, 5, 6 and 7

Boom SHALL open each store speaking only versions 1, 5, 6 and 7, each a version of boom's store that `boomdrivedev/schemas` publishes marked stable, which production speaks, and whose folder boom holds as published. Version 2 SHALL stay in the schema and its Rust, and unoffered. Boom SHALL refuse to commit an event of a version that the store does not speak, naming the version, and the store SHALL NOT change.

#### Scenario: Boom offers versions 1, 5, 6 and 7

- **WHEN** boom's tests read the versions of the schema, and the versions that a command and `boom host` open a store speaking
- **THEN** the schema holds versions 1, 2, 5, 6 and 7, and a store opens speaking versions 1, 5, 6 and 7

#### Scenario: A key's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5, 6 and 7, as every build of boom opens it, and ada runs `boom key add` or `boom key remove` for bo
- **THEN** boom refuses, naming version 2, and appends nothing, and bo holds the same keys as before

#### Scenario: A member's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5, 6 and 7, and another program commits bo's accept of a ruling as a `v2.Accepted` event
- **THEN** the commit is refused, naming version 2, and the store holds the same events as before

#### Scenario: An intent's act where the store speaks version 1 alone

- **WHEN** a store speaks version 1 alone, and an agent runs `boom intent propose` on it
- **THEN** boom refuses, naming version 6, and appends nothing

## REMOVED Requirements

### Requirement: One event for each act
**Reason**: It names the events of a private name and holds a scenario of them, and no store and no published schema set holds either event.
**Migration**: "Each act is one event" holds the rest of it, each other scenario as it was.

### Requirement: A private name's entry names the name
**Reason**: The person wants no such feature in Boom, and no tool of the family holds a list of private names or checks a text against one (`no-tool-of-the-family-holds-a-list-of-private-names@6c53b5d9736b`).
**Migration**: None. No store and no published schema set holds either event.

## RENAMED Requirements

- FROM: `### Requirement: Boom speaks the published versions that it holds whole`
- TO: `### Requirement: Boom speaks versions 1, 5, 6 and 7`
