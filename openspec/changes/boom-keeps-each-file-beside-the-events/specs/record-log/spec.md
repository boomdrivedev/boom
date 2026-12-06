## MODIFIED Requirements

### Requirement: Rule set 3 names images on a narrative alone

Rule set 3 SHALL bring one rule: "only a narrative's version names images". An entry of rule set 3 that proposes a version of another kind with images SHALL count for nothing. An entry of rule set 2 or earlier whose version names images SHALL count for nothing, since no version named images under those rule sets.

#### Scenario: A decision that names images

- **WHEN** another program commits to the store a proposal of a decision of rule set 3 whose version names an image that its event lists
- **THEN** the entry counts for nothing, and `boom log --json` says that only a narrative names images

#### Scenario: A narrative that names images under rule set 2

- **WHEN** another program commits to the store a proposal of a narrative of rule set 2 whose version names an image that its event lists
- **THEN** the entry counts for nothing, and `boom log --json` says that a version names images from rule set 3

#### Scenario: A narrative of rule set 2 with no images

- **WHEN** the log holds a proposal of a narrative of rule set 2 whose version names no image
- **THEN** the entry counts
