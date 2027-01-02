# Spec Delta

## ADDED Requirements

### Requirement: The examples hold an accept that retires several claims

Together, Boom's examples SHALL hold a version that supersedes claims of two kinds or more and waits, an accept that counts and takes several claims out of force, an accept that counts for nothing since one of the claims that its version supersedes moved on, and a version that supersedes one claim in the form of an older rule set.

#### Scenario: Supersessions among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a batch that waits whose `leaves_force` names an invariant and a decision, a counted accept after which three claims of one version's list are `superseded`, an uncounted accept whose judgment names the claim that moved on, and a counted `v1.Proposed` whose `supersedes` is one object

#### Scenario: A list that no example holds

- **WHEN** the check of what the examples hold reads every example with each `leaves_force` emptied
- **THEN** it fails, naming a batch that takes claims out of force
