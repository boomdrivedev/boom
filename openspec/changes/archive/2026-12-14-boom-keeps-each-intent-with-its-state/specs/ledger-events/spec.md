# Spec Delta

## MODIFIED Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: version 2's `KeyAdded`, `KeyRemoved`, `PrivateNameAdded` and `PrivateNameRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent; `v5.Proposed` for a version that names its intents; and version 1's event of each other act, `Appended` for another tool's entry. An event whose name is not its act's SHALL count for nothing.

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

#### Scenario: An intent's events

- **WHEN** an agent proposes an intent, and ada says yes to it, marks it done, reopens it and cancels it
- **THEN** the store holds five new events, named `v6.IntentProposed`, `v6.IntentAnswered`, `v6.IntentMarkedDone`, `v6.IntentReopened` and `v6.IntentCanceled`, and `boom log --json` gives them as `intent_proposed`, `intent_answered`, `intent_marked_done`, `intent_reopened` and `intent_canceled` entries that count

#### Scenario: A version that names its intents

- **WHEN** an agent proposes an invariant with `--intent orders-ship-in-a-day@<version>`
- **THEN** the store holds one new event, named `v5.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: A version that names its intents in version 1

- **WHEN** another program commits a `v1.Proposed` event whose claim names `intents`
- **THEN** the entry counts for nothing, and `boom log --json` says that a version that names its intents is a `v5.Proposed`

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, one folder for each version: `schema/v1/`, `schema/v2/`, `schema/v5/` and `schema/v6/`. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of their shared definitions: eleven events in version 1, six in version 2, `Proposed` in version 5 and five in version 6.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder
- **THEN** `schema/v1/` holds eleven events, `schema/v2/` holds `KeyAdded`, `KeyRemoved`, `PrivateNameAdded`, `PrivateNameRemoved`, `Accepted` and `Rejected`, `schema/v5/` holds `Proposed`, `schema/v6/` holds `IntentProposed`, `IntentAnswered`, `IntentMarkedDone`, `IntentReopened` and `IntentCanceled`, and each example of each event reads through its Rust and writes back as it was

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/`, `schema/v2/`, `schema/v5/` and `schema/v6/`
- **THEN** each of the twenty-three events' files names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

### Requirement: Each whole number of the schema gives a maximum

Each `integer` of each file of each version's folder of `schema/` SHALL give the `maximum` 9007199254740991, 2^53 − 1, the largest integer that JavaScript holds exactly, in its own version, with no new version. An event that gives a whole number past its maximum SHALL count for nothing where boom reads it, and boom SHALL name the place and the keyword `maximum`.

#### Scenario: Each whole number's maximum

- **WHEN** boom's tests read each file of `schema/v1/`, `schema/v2/`, `schema/v5/` and `schema/v6/`
- **THEN** each `integer` gives the `maximum` 9007199254740991

#### Scenario: A file's size past the maximum

- **WHEN** another program commits to the store a `v1.Withdrawn` event that lists a file of 9007199254740992 bytes
- **THEN** the entry counts for nothing, and `boom log --json` names `/files/0/size` and the keyword `maximum`

## ADDED Requirements

### Requirement: Boom speaks the published versions that it holds whole

Boom SHALL open each store speaking only versions 1, 5 and 6: the versions of boom's store that `boomdrivedev/schemas` publishes marked stable, which production speaks, and whose folder boom holds as published. Version 2 SHALL stay in the schema and its Rust, and unoffered, since boom's folder holds events that the published version 2 does not. Boom SHALL refuse to commit an event of a version that the store does not speak, naming the version, and the store SHALL NOT change.

#### Scenario: Boom offers versions 1, 5 and 6

- **WHEN** boom's tests read the versions of the schema, and the versions that a command and `boom host` open a store speaking
- **THEN** the schema holds versions 1, 2, 5 and 6, and a store opens speaking versions 1, 5 and 6

#### Scenario: A key's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5 and 6, as every build of boom opens it, and ada runs `boom key add` or `boom key remove` for bo
- **THEN** boom refuses, naming version 2, and appends nothing, and bo holds the same keys as before

#### Scenario: A member's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5 and 6, and another program commits bo's accept of a ruling as a `v2.Accepted` event
- **THEN** the commit is refused, naming version 2, and the store holds the same events as before

#### Scenario: An intent's act where the store speaks version 1 alone

- **WHEN** a store speaks version 1 alone, and an agent runs `boom intent propose` on it
- **THEN** boom refuses, naming version 6, and appends nothing

### Requirement: Versions 5 and 6 are the published folders whole

`schema/v5/` and `schema/v6/` SHALL be the folders `stores/boom/v5/` and `stores/boom/v6/` of `boomdrivedev/schemas`, byte for byte, at the commit whose `marks.json` marks them stable. A test SHALL hold each of their files to the SHA-256 of its published bytes, and SHALL fail where a file differs, is missing or is added.

#### Scenario: The published folders held

- **WHEN** boom's tests run
- **THEN** the test of the published folders passes, and each file of `schema/v5/` and `schema/v6/` has the SHA-256 of its published bytes

#### Scenario: A byte changed

- **WHEN** one byte of `schema/v6/shared.schema.json` changes
- **THEN** the test of the published folders fails, naming the file

### Requirement: An intent's act is an event of version 6

Each entry of an intent SHALL be the event of version 6 of its act: `intent_proposed` a `v6.IntentProposed`, `intent_answered` a `v6.IntentAnswered`, `intent_marked_done` a `v6.IntentMarkedDone`, `intent_reopened` a `v6.IntentReopened`, and `intent_canceled` a `v6.IntentCanceled`. Its signed part SHALL hold to the definition of its event's entry in `schema/v6/shared.schema.json`.

#### Scenario: Every intent entry that boom writes

- **WHEN** boom's property test writes entries of each act on an intent, with each field that may be left out both written and left out
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: A mark done with a field that it does not hold

- **WHEN** another program commits a `v6.IntentMarkedDone` event whose signed part holds a field `reason`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `intent_marked_done_entry`

### Requirement: A version that names its intents is a v5.Proposed

Boom SHALL write a `proposed` entry whose claim names its intents as a `v5.Proposed`, and one whose claim names none as a `v1.Proposed`. Boom SHALL judge a `v5.Proposed` as it judges a `v1.Proposed`, by the same rules. A `v5.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that it holds no relationship.

#### Scenario: A version of version 5 that names no intent

- **WHEN** another program commits a `v5.Proposed` event of an invariant that names no intent, of rule set 10
- **THEN** the entry counts, and the invariant's version is `proposed`

#### Scenario: A relationship

- **WHEN** another program commits a `v5.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom holds no relationship

## REMOVED Requirements

### Requirement: Boom offers only the versions that the cloud's pin marks spoken

**Reason**: boomdrive-cloud defines boom's store and publishes each version in `boomdrivedev/schemas`, which marks versions 1, 2, 3, 5 and 6 stable, and production speaks them; boomdrive-cloud keeps no pin of boom's store on main. Boom speaks the published versions that it holds whole: 1, 5 and 6.

**Migration**: "Boom speaks the published versions that it holds whole" gives the versions that a store speaks. A key's act and a private name's act stay refused, naming version 2, as before.
