# Spec Delta

## ADDED Requirements

### Requirement: Rule set 16 brings the list of superseded claims

Rule set 16 SHALL bring three rules: a version names the claims that it supersedes in a list, each with a reason; an accept takes no version out of force that a narrative of it includes; and no version amends a claim that left force. An entry of rule set 16 with one superseded claim outside a list, and an entry of an earlier rule set with a list, SHALL each count for nothing. Boom SHALL judge each other entry of an earlier rule set as before.

#### Scenario: A list of rule set 15

- **WHEN** another program commits a `v8.Proposed` event of rule set 15 whose claim supersedes two accepted claims in a list
- **THEN** the entry counts for nothing, and `boom log --json` says that a list of superseded claims comes with rule set 16

#### Scenario: One claim outside a list of rule set 16

- **WHEN** another program commits a `v1.Proposed` event of rule set 16 whose `supersedes` is one object
- **THEN** the entry counts for nothing, and `boom log --json` says that rule set 16 names superseded claims in a list

#### Scenario: A narrative accepted under rule set 15

- **WHEN** a log holds a signed accept of rule set 15 that names a narrative and a version that supersedes a claim that the narrative includes
- **THEN** the accept counts, and the claim is `superseded`

#### Scenario: An amendment of rule set 15

- **WHEN** a log holds an agent's proposal of rule set 15 that amends a version of a claim that left force
- **THEN** the entry counts, and the version is `proposed`
