# Spec Delta

## ADDED Requirements

### Requirement: Rule set 11 brings the relationship between two contexts

Boom SHALL count a `proposed` entry of the kind `relationship` only from rule set 11. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that a relationship comes with rule set 11. Each other entry of rule set 10 or earlier SHALL be judged as before.

#### Scenario: A relationship of rule set 10

- **WHEN** another program commits a `v8.Proposed` event of the kind `relationship` of rule set 10
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship comes with rule set 11

## MODIFIED Requirements

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL refuse an entry of a rule set that it does not hold. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 11 for each entry, and each signed part holds `"rules":11` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** an entry of rule set 12 is committed to the store
- **THEN** it counts for nothing, and `boom log --json` says that a newer boom judges it
