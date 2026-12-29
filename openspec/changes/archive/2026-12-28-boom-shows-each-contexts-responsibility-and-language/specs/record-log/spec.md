# Spec Delta

## ADDED Requirements

### Requirement: Rule set 13 brings a term that binds a context

Boom SHALL count a `proposed` entry of a term that binds a context only from rule set 13. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that a term of a context comes with rule set 13. Boom SHALL judge each other entry of rule set 12 by the rules that it was written under.

#### Scenario: A term of a context of rule set 12

- **WHEN** another program commits a `v1.Proposed` event of rule set 12 that holds a term bound to a context
- **THEN** the entry counts for nothing, and `boom log --json` says that a term of a context comes with rule set 13

#### Scenario: A relationship of rule set 12

- **WHEN** a log holds a counted relationship of rule set 12, and this boom builds its tables again
- **THEN** the relationship is as it was

## MODIFIED Requirements

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL commit no entry of a rule set later than the newest that it knows, and SHALL never record one that its store's log holds as not counted: the store's tables stop before it. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 13 for each entry, and each signed part holds `"rules":13` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** the sync brings an entry of rule set 14 to a store of one entry
- **THEN** `boom log --json` gives entry 1 alone, its `stopped` gives `{"number": 2, "event": "v1.Proposed", "rules": 14}`, and its standard error says that a newer boom judges entry 2
