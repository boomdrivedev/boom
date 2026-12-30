# Spec Delta

## ADDED Requirements

### Requirement: Rule set 14 brings the correlation id of a version

Boom SHALL count a `proposed` entry that names a `correlation` only from rule set 14. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that a correlation id comes with rule set 14. Boom SHALL judge each other entry of an earlier rule set by the rules that it was written under.

#### Scenario: A correlation id of rule set 13

- **WHEN** another program commits a `v8.Proposed` event of an invariant of rule set 13 that names a `correlation`
- **THEN** the entry counts for nothing, and `boom log --json` says that a correlation id comes with rule set 14

#### Scenario: A log written before the rule

- **WHEN** a log holds counted entries of rule sets 1 to 13, and this boom builds its tables again
- **THEN** each entry counts or not as it did, and each version is as it was

## MODIFIED Requirements

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL commit no entry of a rule set later than the newest that it knows, and SHALL never record one that its store's log holds as not counted: the store's tables stop before it. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 14 for each entry, and each signed part holds `"rules":14` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** the sync brings an entry of rule set 15 to a store of one entry
- **THEN** `boom log --json` gives entry 1 alone, its `stopped` gives `{"number": 2, "event": "v1.Proposed", "rules": 15}`, and its standard error says that a newer boom judges entry 2

### Requirement: A note carries no signature from rule set 11

Rule set 11 SHALL bring one rule: a person's note carries the person's name and no signature. Boom SHALL judge each note of an earlier rule set as before: a note of rule set 2 to 10 counts only with the person's signature.

#### Scenario: A log with notes of both forms

- **WHEN** a log holds ada's signed note of rule set 10 and ada's note of rule set 11 with no signature, and `boom verify` runs
- **THEN** both notes count, before the replay and after it

#### Scenario: A signed note of rule set 12

- **WHEN** a log holds ada's signed note of rule set 12
- **THEN** the entry counts for nothing, and `boom log --json` says that a note carries the person's name and no signature

#### Scenario: A note that boom writes

- **WHEN** ada writes a note with `boom note`
- **THEN** `boom log --json` gives the entry `rules` 14 and `signature` null, and its signed part holds neither `read_up_to` nor `signers_last_act`
