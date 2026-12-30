# Spec Delta

## ADDED Requirements

### Requirement: Boom judges a v7.Proposed as a v1.Proposed

Boom SHALL judge a `v7.Proposed` as it judges a `v1.Proposed`, by the same rules, with a `correlation` or without one. A `v7.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that a relationship is a `v8.Proposed`.

#### Scenario: A decision of version 7

- **WHEN** another program commits a `v7.Proposed` event of a decision with a body and a `correlation`, of rule set 14
- **THEN** the entry counts, and the decision's version is `proposed`, with that correlation id

#### Scenario: A version of version 7 with no correlation id

- **WHEN** another program commits a `v7.Proposed` event of an invariant that names no `correlation`
- **THEN** the entry counts, and the version has no correlation id

#### Scenario: A relationship of version 7

- **WHEN** another program commits a `v7.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship is a `v8.Proposed`

### Requirement: Only versions 7 and 8 hold a correlation id

A `v1.Proposed` or a `v5.Proposed` that names a `correlation` SHALL count for nothing, and boom SHALL say that a version with a correlation id is a `v7.Proposed` or a `v8.Proposed`. An entry whose `correlation` is not 1 to 128 characters SHALL count for nothing.

#### Scenario: A correlation id in version 1 and in version 5

- **WHEN** another program commits a `v1.Proposed` and a `v5.Proposed`, each of an invariant that names a `correlation`
- **THEN** each entry counts for nothing, and `boom log --json` names the events that hold one

#### Scenario: An id out of its length

- **WHEN** the sync brings a `v7.Proposed` whose `correlation` is empty, and one whose `correlation` has 129 characters
- **THEN** each entry counts for nothing, and `boom log --json` says that a correlation id has 1 to 128 characters

#### Scenario: A relationship with a correlation id

- **WHEN** an agent proposes a relationship with `BOOM_CORRELATION` set
- **THEN** the event is a `v8.Proposed` that holds the id, and the relationship's version is `proposed`

## MODIFIED Requirements

### Requirement: A version that names its intents is a v5.Proposed

Boom SHALL write a `proposed` entry of a relationship as a `v8.Proposed`, any other that names a correlation id as a `v7.Proposed`, any other whose claim names its intents as a `v5.Proposed`, and any other as a `v1.Proposed`. Boom SHALL judge a `v5.Proposed` as it judges a `v1.Proposed`, by the same rules. A `v5.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that a relationship is a `v8.Proposed`.

#### Scenario: A version of version 5 that names no intent

- **WHEN** another program commits a `v5.Proposed` event of an invariant that names no intent, of rule set 10
- **THEN** the entry counts, and the invariant's version is `proposed`

#### Scenario: A relationship

- **WHEN** another program commits a `v5.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship is a `v8.Proposed`

#### Scenario: A version that names its intents and a correlation id

- **WHEN** an agent proposes an invariant with `--intent` and with `BOOM_CORRELATION` set
- **THEN** the event is a `v7.Proposed` that holds both, and the invariant's version is `proposed`

### Requirement: Each event is read, skipped or stops the tables

Boom's judge SHALL give each event's name one of three readings: read, where the judge reads the event; skip, where it does not and the pinned set marks the event skippable; and stop, for each other name, one that the pinned set lacks among them. A test SHALL name each event of the pinned set that stops, so that an event that a later set adds fails the test until someone decides its reading.

#### Scenario: The events that stop boom's tables

- **WHEN** boom's judge's tests give each name of the generated Rust its reading
- **THEN** `v3.Recorded`, `v6.IntentAnswered`, `v7.RepositorySet`, `v8.Deprecated` and `v8.RepositorySet` stop, none is skipped, and each other name is read

#### Scenario: An event that a set marks skippable

- **WHEN** the judge gives a reading to a name that it does not read, with that name among those that the set marks skippable
- **THEN** the reading is skip

#### Scenario: An event that the pinned set lacks

- **WHEN** the judge gives `v99.Example` its reading
- **THEN** the reading is stop

### Requirement: Boom judges a v8.Proposed by the rules of its kind

Boom SHALL judge a `v8.Proposed` of each kind that it holds as it judges a `v1.Proposed`, by the same rules. A `v8.Proposed` SHALL count for nothing where it is of the kind `example`, names a context's testing tier or planning tier, or names superseded claims, and boom SHALL name each part that it does not read.

#### Scenario: A decision of version 8

- **WHEN** another program commits a `v8.Proposed` event of a decision with a body, of rule set 10
- **THEN** the entry counts, and the decision's version is `proposed`

#### Scenario: An example of version 8

- **WHEN** another program commits a `v8.Proposed` event of the kind `example`
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom holds no example

#### Scenario: A correlation id

- **WHEN** another program commits a `v8.Proposed` event of an invariant that names a `correlation`, of rule set 14
- **THEN** the entry counts, and `boom show` gives the version with that correlation id

#### Scenario: A context's testing tier and planning tier

- **WHEN** another program commits a `v8.Proposed` event of a context that names a testing tier, and one of a context that names a planning tier
- **THEN** each entry counts for nothing, and `boom log --json` says that this boom reads no testing tier, and no planning tier

#### Scenario: A list of superseded claims

- **WHEN** another program commits a `v8.Proposed` event of an invariant whose `supersedes` names two claims
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom reads no list of superseded claims
