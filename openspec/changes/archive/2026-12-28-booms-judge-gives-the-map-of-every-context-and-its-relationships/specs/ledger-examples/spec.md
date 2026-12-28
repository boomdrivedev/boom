# Spec Delta

## ADDED Requirements

### Requirement: The examples hold each part of the map

Together, the tables of Boom's examples SHALL hold a repository with a count of each kind, a context of the map with two repositories and one with a count of invariants, of decisions and of assumptions, a relationship with an upstream side and one of two equals, a claim behind a relationship that a narrative includes and one that none includes, a term that crosses, and a narrative that crosses a context and one that crosses a relationship.

#### Scenario: What the examples' maps hold

- **WHEN** boom's tests read every example
- **THEN** they find each of these

#### Scenario: A part of the map that no example holds

- **WHEN** the check of what the examples hold reads every example with each row of `map_relationships` whose `equals` is 1 taken out
- **THEN** it fails, naming a relationship of the map between two equals

#### Scenario: The map of an example replayed

- **WHEN** boom's test replays the example `context-map`
- **THEN** the rows of the six tables of the map are the example's
