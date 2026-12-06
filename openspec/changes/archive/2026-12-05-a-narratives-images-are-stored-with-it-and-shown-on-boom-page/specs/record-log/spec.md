## ADDED Requirements

### Requirement: Rule set 3 names images on a narrative alone

Rule set 3 SHALL bring one rule: "only a narrative's version names images". An entry of rule set 3 that proposes a version of another kind with images SHALL count for nothing. An entry of rule set 2 or earlier whose version names images SHALL count for nothing, since no version named images under those rule sets.

#### Scenario: A decision that names images

- **WHEN** another program commits to the store a proposal of a decision of rule set 3 whose version names an image that its event carries
- **THEN** the entry counts for nothing, and `boom log --json` says that only a narrative names images

#### Scenario: A narrative that names images under rule set 2

- **WHEN** another program commits to the store a proposal of a narrative of rule set 2 whose version names an image that its event carries
- **THEN** the entry counts for nothing, and `boom log --json` says that a version names images from rule set 3

#### Scenario: A narrative of rule set 2 with no images

- **WHEN** the log holds a proposal of a narrative of rule set 2 whose version names no image
- **THEN** the entry counts

## MODIFIED Requirements

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL refuse an entry of a rule set that it does not hold. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 3 for each entry, and each signed part holds `"rules":3` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** an entry of rule set 4 is committed to the store
- **THEN** it counts for nothing, and `boom log --json` says that a newer boom judges it
