# Spec Delta

## MODIFIED Requirements

### Requirement: boom intent acts gives the acts after a reader's position

`boom intent acts --after <entry>` SHALL give each counted entry of an intent after that entry, the oldest first, each with its number, its act, its person or its agent's provenance, its time, the intent version that it names, and its answer and the versions a split makes, and `head`, the number of the last entry that the tables hold, which the reader saves as its position. `--after` SHALL default to 0. With `--json`, the format SHALL be `boom-intent-acts/1`. It SHALL append nothing.

#### Scenario: The acts after a position

- **WHEN** an agent's proposal is entry 4, ada's accept is entry 6, ada's mark done is entry 9, the log ends at entry 10, and `boom intent acts --after 6 --json` runs
- **THEN** boom exits 0, `acts` gives the mark done of entry 9 alone, `head` is 10, and the log is as it was

#### Scenario: A reader at the head

- **WHEN** `boom intent acts --after 10 --json` runs, and the log ends at entry 10
- **THEN** boom exits 0, `acts` is empty, and `head` is 10

#### Scenario: An act that counts for nothing

- **WHEN** an intent's entry after the position counts for nothing, and `boom intent acts --after <position> --json` runs
- **THEN** `acts` does not give it

### Requirement: boom intent acts refuses a position it cannot read

Boom SHALL refuse `boom intent acts`, and append nothing, where `--after` is not a whole number, or is after the last entry that the tables hold.

#### Scenario: A position that is not a number

- **WHEN** `boom intent acts --after six` runs
- **THEN** boom exits 2, and says that `--after` is the number of an entry

#### Scenario: A position after the log

- **WHEN** `boom intent acts --after 40 --json` runs, and the log ends at entry 10
- **THEN** boom exits 2, and says that the log ends at entry 10

#### Scenario: A position after the tables of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom intent acts --after 3` runs
- **THEN** boom exits 2, and says that the tables end at entry 2, and not that the log ends there

### Requirement: boom intents lists the intents with their state and claims

`boom intents` SHALL list each intent apart from the claims, in the order of its first version, each with its state, its words, the version that waits and its claims: each claim version that names a version of it, with its kind, its status and the intent version it names. `--state` SHALL keep only the intents in the states it names. With `--json`, the format SHALL be `boom-intents/1`, with `stopped`. It SHALL append nothing.

#### Scenario: Two intents and a claim

- **WHEN** `orders-ship-in-a-day` is `in_progress`, an agent proposed `checkout-in-under-a-minute`, an invariant names `orders-ship-in-a-day@<v1>`, and `boom intents --json` runs
- **THEN** boom exits 0, and `intents` gives `orders-ship-in-a-day` with `state` `in_progress`, its words and the invariant's version under `claims`, then `checkout-in-under-a-minute` with `state` `proposed`, no words and its version under `waiting`

#### Scenario: The intents of one state

- **WHEN** `boom intents --state in_progress --json` runs on that store
- **THEN** `intents` gives `orders-ship-in-a-day` alone

#### Scenario: A store with no intent

- **WHEN** `boom intents --json` runs on a store that holds no intent
- **THEN** boom exits 0, and `intents` is empty

### Requirement: boom intent show gives one intent

`boom intent show <name>` SHALL give the intent's state, each of its versions with its base, subject, body, the version it was split from, proposer, entry, status and answer, each act on it with its entry, act, person, version and answer, and its claims as `boom intents` gives them. With `--json`, the format SHALL be `boom-intent/1`, with `stopped`. Boom SHALL refuse a name that no intent holds.

#### Scenario: An intent shown

- **WHEN** an agent proposed `checkout-in-under-a-minute` with a body, ada accepted it, and `boom intent show checkout-in-under-a-minute --json` runs
- **THEN** boom exits 0, the format is `boom-intent/1`, `state` is `in_progress`, `versions` gives the version with its body's text, `accepted` and the answer `accept`, and `acts` gives the proposal, then ada's accept

#### Scenario: A name that no intent holds

- **WHEN** `boom intent show no-such-intent` runs
- **THEN** boom exits 2, says that no intent holds the name, and appends nothing
