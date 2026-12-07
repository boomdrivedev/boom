## ADDED Requirements

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define in `schema/v1/shared.schema.json` the signed part of each event's entry, named for its event: `registered_entry`, `proposed_entry`, `accepted_entry`, `repository_set_entry`, `rejected_entry`, `withdrawn_entry`, `noted_entry`, `approved_entry`, `recorded_entry` and `appended_entry`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/`
- **THEN** each of the ten events' files names in its description the definition named for its event, and `shared.schema.json` defines each of the ten

### Requirement: An entry's definition takes each form that boom wrote

Each entry's definition SHALL take each signed part that boom writes or has written for its event, under each rule set from 0 to the newest, with each field that it may hold, and SHALL require each field that boom's read of the signed part requires. Where the keywords that weir reads cannot give a field's form, such as one of two fields, the field's description SHALL give it.

#### Scenario: Every entry that boom writes

- **WHEN** boom's property test writes entries of each act, with each field that may be left out both written and left out
- **THEN** each entry's signed part holds to the definition of its event's entry

#### Scenario: An accept of rule set 0

- **WHEN** the signed part of an accept written under rule set 0, with no `rules` and its version named by `name` and `version`, is held to `accepted_entry`
- **THEN** it holds to it

#### Scenario: Each event's example

- **WHEN** boom's tests read the example of each event's file
- **THEN** the example's `signed` holds to the definition of its event's entry

### Requirement: A signed part that boom refuses for its form fails its definition

Where boom counts an entry for nothing because its signed part breaks its form, a field that the act does not name, a field that it lacks, a field of another type, a `format` that is not `boom-entry/1` or an act that is not its event's, the signed part SHALL fail the definition of its event's entry too.

#### Scenario: A field that the entry does not name

- **WHEN** the store's log holds a `v1.Withdrawn` event whose signed part holds a field `colour`
- **THEN** the entry counts for nothing, and its signed part fails `withdrawn_entry` at its root by the keyword `additionalProperties`

#### Scenario: Each refusal of a signed part's form

- **WHEN** boom's table of cases runs, one case for each kind of signed part that boom refuses for its form
- **THEN** boom counts each case's entry for nothing, and each case's signed part fails its entry's definition, the place and the keyword compared as a snapshot
