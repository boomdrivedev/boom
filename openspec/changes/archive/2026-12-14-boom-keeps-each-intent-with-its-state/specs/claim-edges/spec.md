# Spec Delta

## ADDED Requirements

### Requirement: A version names the intent versions it came from

`boom propose` and `boom supersede` SHALL take `--intent`, `<name>` or `<name>@<version>` of an intent of the store, any number of times. A name SHALL store the intent's words, or its newest version where no version of it is `accepted`. The version's entry SHALL hold them as `intents`, each intent one time, in the order given. Boom SHALL refuse an intent version that the log does not hold, and append nothing.

#### Scenario: A claim from an intent

- **WHEN** the store holds the intent `orders-ship-in-a-day` with its words `<v1>`, and an agent runs `boom propose invariant each-order-ships-in-a-day "<statement>" --intent orders-ship-in-a-day --provenance run-1`
- **THEN** boom exits 0, and the entry of the proposal holds `intents` `["orders-ship-in-a-day@<v1>"]`

#### Scenario: One intent given two times

- **WHEN** an agent proposes a claim with `--intent orders-ship-in-a-day@<v1>` two times
- **THEN** the entry of the proposal holds `orders-ship-in-a-day@<v1>` one time

#### Scenario: Two versions of one intent

- **WHEN** an agent proposes a claim with `--intent orders-ship-in-a-day@<v1> --intent orders-ship-in-a-day@<v2>`
- **THEN** boom exits 2, says that a version names each intent one time, and appends nothing

#### Scenario: An intent that the log does not hold

- **WHEN** an agent proposes a claim with `--intent no-such-intent`
- **THEN** boom exits 2, says that no intent holds the name, and appends nothing

#### Scenario: A supersession from an intent

- **WHEN** an agent runs `boom supersede` of an accepted decision with `--intent orders-ship-in-a-day`
- **THEN** boom exits 0, and the entry of the new version holds `intents` with the intent's words

### Requirement: A version's intents are part of its content

The intents that a version names SHALL be part of its content, so that its fingerprint covers them. A version that names no intent SHALL keep the fingerprint of its content as boom gave it before intents came.

#### Scenario: One more intent

- **WHEN** an agent proposes a claim again with the same words and one more `--intent`
- **THEN** boom gives a second version, with a different fingerprint

#### Scenario: A version from before intents

- **WHEN** a store holds versions that boom proposed before intents came, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

### Requirement: boom show gives the intents of a version

`boom show <name>@<version>` SHALL give each intent version that the version names, in its order, with the intent's subject and its state now. With `--json`, the answer SHALL give `intents`, a list of those intent versions, each with its subject and its state.

#### Scenario: A version's intents shown

- **WHEN** an invariant names `orders-ship-in-a-day@<v1>`, ada then marks the intent done, and `boom show <invariant>@<version> --json` runs
- **THEN** `intents` gives `orders-ship-in-a-day@<v1>` with its subject and the state `done`
