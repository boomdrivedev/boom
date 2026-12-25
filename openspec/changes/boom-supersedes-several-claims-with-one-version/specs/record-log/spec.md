# Spec Delta

## ADDED Requirements

### Requirement: Rule set 11 brings the list of superseded claims

Rule set 11 SHALL bring three rules: a version names the claims that it supersedes in a list, each with a reason; an accept takes no version out of force that a narrative of it includes; and no version amends a claim that left force. An entry of rule set 11 with one superseded claim outside a list, and an entry of an earlier rule set with a list, SHALL each count for nothing. Boom SHALL judge each other entry of an earlier rule set as before.

#### Scenario: A list of rule set 10

- **WHEN** another program commits a `v8.Proposed` event of rule set 10 whose claim supersedes two accepted claims in a list
- **THEN** the entry counts for nothing, and `boom log --json` says that a list of superseded claims comes with rule set 11

#### Scenario: One claim outside a list of rule set 11

- **WHEN** another program commits a `v1.Proposed` event of rule set 11 whose `supersedes` is one object
- **THEN** the entry counts for nothing, and `boom log --json` says that rule set 11 names superseded claims in a list

#### Scenario: A narrative accepted under rule set 10

- **WHEN** a log holds a signed accept of rule set 10 that names a narrative and a version that supersedes a claim that the narrative includes
- **THEN** the accept counts, and the claim is `superseded`

#### Scenario: An amendment of rule set 10

- **WHEN** a log holds an agent's proposal of rule set 10 that amends a version of a claim that left force
- **THEN** the entry counts, and the version is `proposed`

## MODIFIED Requirements

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL refuse an entry of a rule set that it does not hold. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 11 for each entry, and each signed part holds `"rules":11` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** an entry of rule set 12 is committed to the store
- **THEN** it counts for nothing, and `boom log --json` says that a newer boom judges it
