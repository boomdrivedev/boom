# Spec Delta

## MODIFIED Requirements

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL refuse an entry of a rule set that it does not hold. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 9 for each entry, and each signed part holds `"rules":9` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** an entry of rule set 10 is committed to the store
- **THEN** it counts for nothing, and `boom log --json` says that a newer boom judges it

