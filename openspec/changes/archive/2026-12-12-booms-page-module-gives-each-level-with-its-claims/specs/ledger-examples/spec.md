## MODIFIED Requirements

### Requirement: Boom publishes its examples beside its schema

Boom SHALL publish its examples in `examples/` of its repository, one file `<name>.json` for each example, its name in kebab case. Each file SHALL hold one JSON object with `description`, the example in one sentence; `accepter`, the person whose accept its batches are judged as; and `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends`, `book`, `levels` and `acts`.

#### Scenario: The examples' folder

- **WHEN** boom's tests read `examples/`
- **THEN** it holds one example at least, each entry is a file `<name>.json` whose name is kebab case, and each file holds `description`, `accepter`, `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends`, `book`, `levels` and `acts`

## ADDED Requirements

### Requirement: An example's levels are the levels of its tables

An example's `levels` SHALL give the levels of its tables after its events, each with the claims that bind it, in the form in which boom's judge gives the levels. An example whose tables hold no repository and no context SHALL give the whole system alone.

#### Scenario: The levels of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the judge's levels are the example's `levels`

#### Scenario: Levels that boom does not make

- **WHEN** boom's test compares a replay with a copy of the example `claims-by-level` whose `levels` gives a claim at a level that the judge does not place it at
- **THEN** the comparison fails, naming the example and `levels`

#### Scenario: An example with no repository

- **WHEN** boom's tests read the example `passkeys`, whose tables hold no repository and no context
- **THEN** its `levels` gives one level, `system`

### Requirement: The examples hold each placing of a claim

Together, the levels of Boom's examples SHALL hold the whole system, a repository and a context, each with a claim; a context of two repositories; a claim of each kind that a level gives, invariant, decision, assumption and term; a claim at two levels; a proposed version; a claim that a narrative includes; and a claim with an open note.

#### Scenario: What the examples' levels hold

- **WHEN** boom's tests read every example
- **THEN** their levels hold the whole system, a repository and a context, each with a claim, a context of two repositories, an invariant, a decision, an assumption and a term, a claim at two levels, a proposed version, a claim that a narrative includes and a claim with an open note

#### Scenario: A context's level that no example holds

- **WHEN** the check of what the examples hold reads every example with each level of a context taken out of its `levels`
- **THEN** it fails, naming a context with a claim

#### Scenario: A claim at two levels that no example holds

- **WHEN** the check of what the examples hold reads every example with each claim kept at the first level that gives it alone
- **THEN** it fails, naming a claim at two levels
