# Spec Delta

## ADDED Requirements

### Requirement: Boom offers each event of its pinned set

Boom SHALL open each store offering each event that the pinned set holds for boom's store, by the list that weir generates, and SHALL keep no list of its own of the versions or the events that it offers. Boom SHALL refuse to commit an event that the store does not offer, naming the event, and the store SHALL NOT change.

#### Scenario: The events that a store offers

- **WHEN** boom's tests read the events that a command and `boom host` open a store offering
- **THEN** each is the generated Rust's list of names, those of version 2 among them

#### Scenario: A key's add as every build of boom opens a store

- **WHEN** ada runs `boom key add bo <bo's passkey's public key> --key <ada's key>` on a store as every build of boom opens it
- **THEN** the store holds one new event, named `v2.KeyAdded`, and its entry counts

#### Scenario: An event that no version of the set holds

- **WHEN** boom is asked to commit an event named `v1.Example`
- **THEN** it refuses, naming `v1.Example`, and the store does not change

#### Scenario: An intent's act where the store offers version 1 alone

- **WHEN** a store offers the events of version 1 alone, and an agent runs `boom intent propose` on it
- **THEN** boom refuses, naming `v6.IntentProposed`, and appends nothing

### Requirement: Boom commits only an event that a host reports and boom reads

Boom SHALL refuse to commit, alone or through `boom host`, an event whose file names a permission other than `boomdrive.host.report`, naming the event and the permission, and an event that boom does not read, naming the event. The store SHALL NOT change. Boom SHALL take the permission from the pinned set's file.

#### Scenario: A member's accept given to boom host

- **WHEN** another program asks `boom host` to commit bo's accept of a ruling as a `v2.Accepted` event
- **THEN** `boom host` refuses, naming `v2.Accepted` and `boomdrive.record.accept`, and the store holds the same events as before

#### Scenario: An event that boom does not read

- **WHEN** a command holds the store alone, and is to commit a `v6.IntentAnswered` event
- **THEN** boom refuses, naming `v6.IntentAnswered`, and the store holds the same events as before

### Requirement: Each event is read, skipped or stops the tables

Boom's judge SHALL give each event's name one of three readings: read, where the judge reads the event; skip, where it does not and the pinned set marks the event skippable; and stop, for each other name, one that the pinned set lacks among them. A test SHALL name each event of the pinned set that stops, so that an event that a later set adds fails the test until someone decides its reading.

#### Scenario: The events that stop boom's tables

- **WHEN** boom's judge's tests give each name of the generated Rust its reading
- **THEN** `v3.Recorded`, `v6.IntentAnswered` and `v7.RepositorySet` stop, none is skipped, and each other name is read

#### Scenario: An event that a set marks skippable

- **WHEN** the judge gives a reading to a name that it does not read, with that name among those that the set marks skippable
- **THEN** the reading is skip

#### Scenario: An event that the pinned set lacks

- **WHEN** the judge gives `v99.Example` its reading
- **THEN** the reading is stop

## MODIFIED Requirements

### Requirement: The schema names each event and its permission

The schema of boom's store SHALL be `stores/boom/` of the pinned set: closed JSON Schema, draft 2020-12, one folder for each version. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of their shared definitions.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads the pinned set's `stores/boom/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder of the pinned set
- **THEN** each event's file is a name of the generated Rust, each name of the Rust has its file, and each example of each event reads through its Rust and writes back as it was

### Requirement: The Rust is what weir writes from the schema

The Rust of boom's events SHALL be what `weir schema gen` writes from `stores/boom/` of the pinned set, each version of it, at the revision of weir that boom's workspace names. A test SHALL fail where the Rust in the tree differs from what weir writes.

#### Scenario: The Rust held to the schema

- **WHEN** boom's tests run
- **THEN** the test of the generated Rust passes, and it fails where the pinned set changes and the Rust does not

### Requirement: The schema describes each entry's signed part

The pinned set's schema of boom's store SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads the pinned set's `stores/boom/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read the file of each event that boom reads
- **THEN** each names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

### Requirement: Each whole number of the schema gives a maximum

Each `integer` of each file of the pinned set's `stores/boom/` SHALL give the `maximum` 9007199254740991, 2^53 − 1, the largest integer that JavaScript holds exactly. An event that gives a whole number past its maximum SHALL count for nothing where boom reads it, and boom SHALL name the place and the keyword `maximum`.

#### Scenario: Each whole number's maximum

- **WHEN** boom's tests read each file of each version of the pinned set's `stores/boom/`
- **THEN** each `integer` gives the `maximum` 9007199254740991

#### Scenario: A file's size past the maximum

- **WHEN** another program commits to the store a `v1.Withdrawn` event that lists a file of 9007199254740992 bytes
- **THEN** the entry counts for nothing, and `boom log --json` names `/files/0/size` and the keyword `maximum`

### Requirement: Boom names each event by the Rust that weir writes

Boom's judge and boom's store SHALL take the name of each event from the Rust that weir writes from the pinned set, and their code SHALL spell no name of an event. A test SHALL hold the events that the judge reads, those that it skips and those that stop its tables, together, to the Rust's list of names, each name once.

#### Scenario: The judge's classes held to the Rust's names

- **WHEN** boom's judge's tests run
- **THEN** the events that the judge reads, skips and stops at are, together, the Rust's list of names, each once

#### Scenario: The store's events held to the Rust's names

- **WHEN** boom's tests read the names of the events that boom gives to a commit
- **THEN** they are the names of the Rust that the judge reads, and boom gives no event to commit for the name `v1.Example`, which is none of the schema's

### Requirement: The judge holds each event to the Rust's files of its version

Boom's judge SHALL hold each event to the file of its version that the Rust that weir writes holds, with that version's shared definitions, and SHALL keep no list of the schema's files or versions of its own. A test SHALL hold the versions whose files the judge reads to the Rust's list of versions.

#### Scenario: The judge's versions held to the Rust's versions

- **WHEN** boom's judge's tests run
- **THEN** the versions whose files the judge holds each event to are the Rust's list of versions, 1, 2, 3, 5, 6 and 7

### Requirement: Each act is one event

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: version 2's `KeyAdded` and `KeyRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent, and `v7.IntentAnswered` for its answer; `v5.Proposed` for a version that names its intents; and version 1's event of each other act, `Appended` for another tool's entry. An event that boom reads whose name is not its act's SHALL count for nothing.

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

## REMOVED Requirements

### Requirement: Boom speaks versions 1, 5, 6 and 7

**Reason**: Boom offers each event of the pinned set, by the list that weir generates, so no list of versions is kept by hand.
**Migration**: "Boom offers each event of its pinned set" and "Boom commits only an event that a host reports and boom reads".

### Requirement: Versions 5, 6 and 7 are the published folders whole

**Reason**: Boom keeps no schema folder of its own, so there is no copy to hold to the published bytes.
**Migration**: "Boom's tree pins one published schema set" of the spec schema-pin.

### Requirement: Boom reads no answer of version 6

**Reason**: Boom records no event that it cannot read as not counted.
**Migration**: "Each event is read, skipped or stops the tables", and "The tables stop before an event that boom does not read" of the spec record-store.
