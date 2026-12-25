# Spec Delta

## ADDED Requirements

### Requirement: Version 8 is the cloud's folder whole

`schema/v8/` SHALL be the folder of version 8 of boom's store that Boomdrive Cloud holds, byte for byte. A test SHALL hold each of its files to the SHA-256 of its bytes there, and SHALL fail where a file differs, is missing or is added. No build of boom SHALL open a store speaking version 8 while no stable set of `boomdrivedev/schemas` holds it.

#### Scenario: The folder of version 8 held

- **WHEN** boom's tests run
- **THEN** each file of `schema/v8/` has the SHA-256 of its bytes in the cloud, and the folder holds no other file

### Requirement: Boom judges a v8.Proposed by the rules of its kind

Boom SHALL judge a `v8.Proposed` of each kind that it holds as it judges a `v1.Proposed`, by the same rules. A `v8.Proposed` of the kind `example`, one that names a `correlation`, and one of a context that names a risk tier or a planning level SHALL count for nothing, and boom SHALL name what it does not read.

#### Scenario: A decision of version 8

- **WHEN** another program commits a `v8.Proposed` event of a decision with a body, of rule set 10
- **THEN** the entry counts, and the decision's version is `proposed`

#### Scenario: An example of version 8

- **WHEN** another program commits a `v8.Proposed` event of the kind `example`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom holds no example

#### Scenario: A correlation id

- **WHEN** another program commits a `v8.Proposed` event of an invariant that names a `correlation`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom reads no correlation id

#### Scenario: A context's risk tier and planning level

- **WHEN** another program commits a `v8.Proposed` event of a context that names a risk tier, and one of a context that names a planning level
- **THEN** each entry counts for nothing, and `boom log --json` says that this boom reads no risk tier, and no planning level

## MODIFIED Requirements

### Requirement: The schema names each event and its permission

Boom's store schema SHALL be closed JSON Schema, draft 2020-12, one folder for each version: `schema/v1/`, `schema/v2/`, `schema/v5/`, `schema/v6/`, `schema/v7/` and `schema/v8/`. Each folder SHALL hold a file `<Name>.schema.json` for each of its events, whose root names its permission in `x-permission`, and one `shared.schema.json` of their shared definitions: eleven events in version 1, four in version 2, `Proposed` in version 5, five in version 6, two in version 7 and two in version 8.

#### Scenario: The schema read by weir

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, and gives `v2.Accepted` and `v2.Rejected` the permission `boomdrive.record.accept`, and each other event the permission `boomdrive.host.report`

#### Scenario: The events of each version

- **WHEN** boom's tests read each version's folder
- **THEN** `schema/v1/` holds eleven events, `schema/v2/` holds `KeyAdded`, `KeyRemoved`, `Accepted` and `Rejected`, `schema/v5/` holds `Proposed`, `schema/v6/` holds `IntentProposed`, `IntentAnswered`, `IntentMarkedDone`, `IntentReopened` and `IntentCanceled`, `schema/v7/` holds `IntentAnswered` and `RepositorySet`, `schema/v8/` holds `Proposed` and `RepositorySet`, and each example of each event reads through its Rust and writes back as it was

### Requirement: Boom speaks versions 1, 5, 6 and 7

Boom SHALL open each store speaking only versions 1, 5, 6 and 7, each a version of boom's store that `boomdrivedev/schemas` publishes marked stable, which production speaks, and whose folder boom holds as published. Versions 2 and 8 SHALL stay in the schema and its Rust, and unoffered. Boom SHALL refuse to commit an event of a version that the store does not speak, naming the version, and the store SHALL NOT change.

#### Scenario: Boom offers versions 1, 5, 6 and 7

- **WHEN** boom's tests read the versions of the schema, and the versions that a command and `boom host` open a store speaking
- **THEN** the schema holds versions 1, 2, 5, 6, 7 and 8, and a store opens speaking versions 1, 5, 6 and 7

#### Scenario: A key's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5, 6 and 7, as every build of boom opens it, and ada runs `boom key add` or `boom key remove` for bo
- **THEN** boom refuses, naming version 2, and appends nothing, and bo holds the same keys as before

#### Scenario: A member's act where the store does not speak version 2

- **WHEN** the store speaks versions 1, 5, 6 and 7, and another program commits bo's accept of a ruling as a `v2.Accepted` event
- **THEN** the commit is refused, naming version 2, and the store holds the same events as before

#### Scenario: An intent's act where the store speaks version 1 alone

- **WHEN** a store speaks version 1 alone, and an agent runs `boom intent propose` on it
- **THEN** boom refuses, naming version 6, and appends nothing

#### Scenario: A relationship where the store does not speak version 8

- **WHEN** the store speaks versions 1, 5, 6 and 7, as every build of boom opens it, and an agent proposes a relationship between two accepted contexts
- **THEN** boom refuses, naming version 8, and appends nothing, and the store holds the same events as before

### Requirement: Boom reads no answer of version 6

Boom SHALL read no `v6.IntentAnswered`, whose answer is `yes`, `drop` or `split`, and no `v7.RepositorySet` or `v8.RepositorySet`, whose settings it writes and reads as a `v1.RepositorySet`. Each such event SHALL count for nothing, and boom SHALL say that it does not read it.

#### Scenario: An answer of version 6

- **WHEN** an agent's version of `checkout-in-under-a-minute` waits, and another program commits a `v6.IntentAnswered` event that answers it `yes`
- **THEN** the entry counts for nothing, `boom log --json` says that boom does not read `v6.IntentAnswered`, and the version and the intent stay `proposed`

#### Scenario: A repository's settings of version 8

- **WHEN** another program commits a `v8.RepositorySet` event for `shop`
- **THEN** the entry counts for nothing, `boom log --json` says that boom does not read `v8.RepositorySet`, and the settings of `shop` stay as they were

### Requirement: A version that names its intents is a v5.Proposed

Boom SHALL write a `proposed` entry of a relationship as a `v8.Proposed`, any other whose claim names its intents as a `v5.Proposed`, and any other as a `v1.Proposed`. Boom SHALL judge a `v5.Proposed` as it judges a `v1.Proposed`, by the same rules. A `v5.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that a relationship is a `v8.Proposed`.

#### Scenario: A version of version 5 that names no intent

- **WHEN** another program commits a `v5.Proposed` event of an invariant that names no intent, of rule set 10
- **THEN** the entry counts, and the invariant's version is `proposed`

#### Scenario: A relationship

- **WHEN** another program commits a `v5.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship is a `v8.Proposed`

### Requirement: Boom names each event by the Rust that weir writes

Boom's judge and boom's store SHALL take the name of each event from the Rust that weir writes from `schema/`, and their code SHALL spell no name of an event. The judge SHALL class each event of that Rust as one that it reads or one that carries nothing for it. A test SHALL hold the two classes, together, to the Rust's list of names, each name once, so that an event that a new version adds fails the test until the judge classes it.

#### Scenario: The judge's classes held to the Rust's names

- **WHEN** boom's judge's tests run
- **THEN** the events that the judge reads and the events that carry nothing for it are, together, the Rust's list of names, each once: the twenty-two events that the judge reads, and `v6.IntentAnswered`, `v7.RepositorySet` and `v8.RepositorySet`, which carry nothing for it

#### Scenario: The store's events held to the Rust's names

- **WHEN** boom's tests read the events that boom's store materializes, and the names of the events that boom commits through `boom host`
- **THEN** each of the two is the Rust's list of names, and boom gives no event to commit for the name `v1.Example`, which is none of the schema's

### Requirement: The judge holds each event to the Rust's files of its version

Boom's judge SHALL hold each event to the file of its version that the Rust that weir writes holds, with that version's shared definitions, and SHALL keep no list of the schema's files or versions of its own. A test SHALL hold the versions whose files the judge reads to the Rust's list of versions.

#### Scenario: The judge's versions held to the Rust's versions

- **WHEN** boom's judge's tests run
- **THEN** the versions whose files the judge holds each event to are the Rust's list of versions, 1, 2, 5, 6, 7 and 8

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define the signed part of each event's entry in the `shared.schema.json` of the event's version, named for its event in snake case with `_entry`: `proposed_entry` for `v1.Proposed`, `key_added_entry` for `v2.KeyAdded`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `v1/shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read each version's folder of `schema/`
- **THEN** each event's file names in its description the definition named for its event, and the `shared.schema.json` of its version defines it

### Requirement: Each whole number of the schema gives a maximum

Each `integer` of each file of each version's folder of `schema/` SHALL give the `maximum` 9007199254740991, 2^53 − 1, the largest integer that JavaScript holds exactly, in its own version, with no new version. An event that gives a whole number past its maximum SHALL count for nothing where boom reads it, and boom SHALL name the place and the keyword `maximum`.

#### Scenario: Each whole number's maximum

- **WHEN** boom's tests read each file of each version's folder of `schema/`
- **THEN** each `integer` gives the `maximum` 9007199254740991

#### Scenario: A file's size past the maximum

- **WHEN** another program commits to the store a `v1.Withdrawn` event that lists a file of 9007199254740992 bytes
- **THEN** the entry counts for nothing, and `boom log --json` names `/files/0/size` and the keyword `maximum`

### Requirement: Each act is one event

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: version 2's `KeyAdded` and `KeyRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent, and `v7.IntentAnswered` for its answer; `v8.Proposed` for a relationship; `v5.Proposed` for another version that names its intents; and version 1's event of each other act, `Appended` for another tool's entry. An event whose name is not its act's SHALL count for nothing.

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

#### Scenario: A relationship's event

- **WHEN** the store speaks version 8, and an agent proposes a relationship between two accepted contexts
- **THEN** the store holds one new event, named `v8.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts
