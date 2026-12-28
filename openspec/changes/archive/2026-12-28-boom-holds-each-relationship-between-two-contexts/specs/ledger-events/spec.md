# Spec Delta

## ADDED Requirements

### Requirement: Boom judges a v8.Proposed by the rules of its kind

Boom SHALL judge a `v8.Proposed` of each kind that it holds as it judges a `v1.Proposed`, by the same rules. A `v8.Proposed` SHALL count for nothing where it is of the kind `example`, names a `correlation`, names a context's testing tier or planning tier, or names superseded claims, and boom SHALL name each part that it does not read.

#### Scenario: A decision of version 8

- **WHEN** another program commits a `v8.Proposed` event of a decision with a body, of rule set 10
- **THEN** the entry counts, and the decision's version is `proposed`

#### Scenario: An example of version 8

- **WHEN** another program commits a `v8.Proposed` event of the kind `example`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom holds no example

#### Scenario: A correlation id

- **WHEN** another program commits a `v8.Proposed` event of an invariant that names a `correlation`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom reads no correlation id

#### Scenario: A context's testing tier and planning tier

- **WHEN** another program commits a `v8.Proposed` event of a context that names a testing tier, and one of a context that names a planning tier
- **THEN** each entry counts for nothing, and `boom log --json` says that this boom reads no testing tier, and no planning tier

#### Scenario: A list of superseded claims

- **WHEN** another program commits a `v8.Proposed` event of an invariant whose `supersedes` names two claims
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom reads no list of superseded claims

## MODIFIED Requirements

### Requirement: A version that names its intents is a v5.Proposed

Boom SHALL write a `proposed` entry of a relationship as a `v8.Proposed`, any other whose claim names its intents as a `v5.Proposed`, and any other as a `v1.Proposed`. Boom SHALL judge a `v5.Proposed` as it judges a `v1.Proposed`, by the same rules. A `v5.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that a relationship is a `v8.Proposed`.

#### Scenario: A version of version 5 that names no intent

- **WHEN** another program commits a `v5.Proposed` event of an invariant that names no intent, of rule set 10
- **THEN** the entry counts, and the invariant's version is `proposed`

#### Scenario: A relationship

- **WHEN** another program commits a `v5.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship is a `v8.Proposed`

### Requirement: Each event is read, skipped or stops the tables

Boom's judge SHALL give each event's name one of three readings: read, where the judge reads the event; skip, where it does not and the pinned set marks the event skippable; and stop, for each other name, one that the pinned set lacks among them. A test SHALL name each event of the pinned set that stops, so that an event that a later set adds fails the test until someone decides its reading.

#### Scenario: The events that stop boom's tables

- **WHEN** boom's judge's tests give each name of the generated Rust its reading
- **THEN** `v3.Recorded`, `v6.IntentAnswered`, `v7.Proposed`, `v7.RepositorySet`, `v8.Deprecated` and `v8.RepositorySet` stop, none is skipped, and each other name is read

#### Scenario: An event that a set marks skippable

- **WHEN** the judge gives a reading to a name that it does not read, with that name among those that the set marks skippable
- **THEN** the reading is skip

#### Scenario: An event that the pinned set lacks

- **WHEN** the judge gives `v99.Example` its reading
- **THEN** the reading is stop

### Requirement: The judge holds each event to the Rust's files of its version

Boom's judge SHALL hold each event to the file of its version that the Rust that weir writes holds, with that version's shared definitions, and SHALL keep no list of the schema's files or versions of its own. A test SHALL hold the versions whose files the judge reads to the Rust's list of versions.

#### Scenario: The judge's versions held to the Rust's versions

- **WHEN** boom's judge's tests run
- **THEN** the versions whose files the judge holds each event to are the Rust's list of versions, 1, 2, 3, 5, 6, 7 and 8

### Requirement: Each act is one event

Each entry SHALL be one event of the drive's boom store, named `v<N>.<Name>` for its act: version 2's `KeyAdded` and `KeyRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent, and `v7.IntentAnswered` for its answer; `v8.Proposed` for a relationship; `v5.Proposed` for another that names its intents; and version 1's event of each other act, `Appended` for another tool's entry. An event that boom reads whose name is not its act's SHALL count for nothing.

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

- **WHEN** an agent proposes a relationship between two accepted contexts
- **THEN** the store holds one new event, named `v8.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts
