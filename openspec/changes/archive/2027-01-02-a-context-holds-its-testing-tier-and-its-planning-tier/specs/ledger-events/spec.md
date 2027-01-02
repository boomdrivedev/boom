# Spec Delta

## ADDED Requirements

### Requirement: A context that gives a tier is a v8.Proposed

Boom SHALL write each `proposed` entry whose claim gives a testing tier or a planning tier as a `v8.Proposed`, whether it names its intents or a correlation id or neither. A tier in a `proposed` entry of another version SHALL count for nothing.

#### Scenario: A context with a tier

- **WHEN** an agent proposes a context with `--planning-tier auto`
- **THEN** the store holds one new event, named `v8.Proposed`, whose signed part holds to version 8's `proposed_entry`

#### Scenario: A context with a tier and its intents

- **WHEN** an agent proposes a context with `--testing-tier low` and `--intent orders-ship-in-a-day`
- **THEN** the store holds one new event, named `v8.Proposed`, whose claim holds both `testing_tier` and `intents`

#### Scenario: A context with no tier

- **WHEN** an agent proposes a context with no tier and no intent
- **THEN** the store holds one new event, named `v1.Proposed`

#### Scenario: Every context that boom writes

- **WHEN** boom's property test writes entries of contexts with each tier, one tier, both and neither
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: A tier in version 1

- **WHEN** another program commits a `v1.Proposed` event of a context whose claim holds `testing_tier`
- **THEN** the entry counts for nothing, and `boom log --json` says that a version that gives a tier is a `v8.Proposed`

#### Scenario: A context with a tier and a correlation id

- **WHEN** an agent proposes a context with `--testing-tier low` and with `BOOM_CORRELATION` set
- **THEN** the event is a `v8.Proposed` that holds both, and the context's version is `proposed`

#### Scenario: A tier where the store does not speak version 8

- **WHEN** a store speaks version 1 alone, and an agent proposes a context with `--testing-tier low` on it
- **THEN** boom refuses, naming `v8.Proposed`, and appends nothing

#### Scenario: A tier that is null

- **WHEN** the sync brings a `v8.Proposed` event of a context whose claim holds `testing_tier` as null, or as a word that is no testing tier
- **THEN** the entry counts for nothing

## MODIFIED Requirements

### Requirement: Boom judges a v8.Proposed by the rules of its kind

Boom SHALL judge a `v8.Proposed` of each kind that it holds as it judges a `v1.Proposed`, by the same rules. A `v8.Proposed` SHALL count for nothing where it is of the kind `example`, or names superseded claims, and boom SHALL name each part that it does not read.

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

- **WHEN** another program commits a `v8.Proposed` event of a context of rule set 16 that names a testing tier, and one of a context that names a planning tier
- **THEN** each entry counts, and `boom show` gives each version with the tier that it names, and null for the other

#### Scenario: A list of superseded claims

- **WHEN** another program commits a `v8.Proposed` event of an invariant whose `supersedes` names two claims
- **THEN** the entry counts for nothing, and `boom log --json` says that this boom reads no list of superseded claims

### Requirement: A version that names its intents is a v5.Proposed

Boom SHALL write a `proposed` entry of a relationship, or of a context that gives a tier, as a `v8.Proposed`, any other that names a correlation id as a `v7.Proposed`, any other whose claim names its intents as a `v5.Proposed`, and any other as a `v1.Proposed`. Boom SHALL judge a `v5.Proposed` as it judges a `v1.Proposed`, by the same rules. A `v5.Proposed` of the kind `relationship` SHALL count for nothing, and boom SHALL say that a relationship is a `v8.Proposed`.

#### Scenario: A version of version 5 that names no intent

- **WHEN** another program commits a `v5.Proposed` event of an invariant that names no intent, of rule set 10
- **THEN** the entry counts, and the invariant's version is `proposed`

#### Scenario: A relationship

- **WHEN** another program commits a `v5.Proposed` event of the kind `relationship`
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship is a `v8.Proposed`

#### Scenario: A version that names its intents and a correlation id

- **WHEN** an agent proposes an invariant with `--intent` and with `BOOM_CORRELATION` set
- **THEN** the event is a `v7.Proposed` that holds both, and the invariant's version is `proposed`

### Requirement: Each act is one event

Each entry SHALL be one event of the drive's store, named `v<N>.<Name>` for its act: version 2's `KeyAdded` and `KeyRemoved`; `Accepted` or `Rejected` of version 1 or 2; version 6's event of each act on an intent, `v7.IntentAnswered` for its answer; `v8.Proposed` for a relationship or a context's tier; `v5.Proposed` for another that names intents; and version 1's event of each other act, `Appended` for another tool's. An event that boom reads whose name is not its act's SHALL count for nothing.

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
