# Spec Delta

## ADDED Requirements

### Requirement: The judge holds each act on an intent to its state

`boom-judge` SHALL judge each entry of an intent against the intent's state in the store's tables, by the rules that the capability `intents` gives, and SHALL count for nothing an entry that breaks one, saying which. The judge SHALL write the tables `intents`, `intent_versions` and `claim_intents` from each counted entry, in both builds.

#### Scenario: An example's intents by the native judge

- **WHEN** boom's test brings the events of the example `intents` into a new store
- **THEN** the rows of `intents`, `intent_versions` and `claim_intents` are the example's rows of those tables

#### Scenario: An example's intents by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `intents` into SQLite in memory
- **THEN** the rows of `intents`, `intent_versions` and `claim_intents` are the example's rows of those tables

### Requirement: The judge computes each intent with its state and its claims

`boom-judge` SHALL compute from the store's tables alone each intent in the order of its first version, with its state, its words, the version that waits, each of its versions, and each claim version that names a version of it, with its kind and its status, in the one form that `boom intents` and `boom intent show` give.

#### Scenario: The intents of the example

- **WHEN** boom's test brings the events of the example `intents` into a new store and reads its intents
- **THEN** each intent has the state that its row of `intents` gives, and its claims are the claim versions that the rows of `claim_intents` name for it

### Requirement: The judge computes the intent acts after a position

`boom-judge` SHALL compute each counted entry of an intent after a given entry from the store's tables alone, the oldest first, each with its number, its act, its actor, its time, the intent version it names, its answer and the versions a split makes, and the number of the last entry that the tables hold.

#### Scenario: The acts of the example after entry 0

- **WHEN** boom's test brings the events of the example `intents` into a new store and reads the intent acts after entry 0
- **THEN** the acts are the example's counted entries of an intent, in their order, and the last entry is the example's last event
