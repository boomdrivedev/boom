## MODIFIED Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store. The event's name SHALL be `v1.<Name>` for the entry's act: `Registered`, `Proposed`, `Accepted`, `RepositorySet`, `Rejected`, `Withdrawn`, `Noted`, `Sent`, `Approved`, `Recorded`, and `Appended` for an entry of a type that another tool owns. An event whose name is not the one of the act that its signed part names SHALL count for nothing.

#### Scenario: A proposal's event

- **WHEN** an agent proposes `money-has-currency`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: An event that names another act

- **WHEN** the store's log holds an event named `v1.Accepted` whose signed part names the act `proposed`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

#### Scenario: A send's event

- **WHEN** chuck sends a note with `boom send`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Sent`, and `boom log --json` gives it as a `sent` entry that counts

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define in `schema/v1/shared.schema.json` the signed part of each event's entry, named for its event: `registered_entry`, `proposed_entry`, `accepted_entry`, `repository_set_entry`, `rejected_entry`, `withdrawn_entry`, `noted_entry`, `sent_entry`, `approved_entry`, `recorded_entry` and `appended_entry`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/`
- **THEN** each of the eleven events' files names in its description the definition named for its event, and `shared.schema.json` defines each of the eleven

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

#### Scenario: A send back of rule set 4

- **WHEN** the signed part of a reject of rule set 4 that says `round` `send_back` and names two notes under `notes` is held to `rejected_entry`
- **THEN** it holds to it

#### Scenario: A round that is not one

- **WHEN** the signed part of a reject of rule set 4 that says `round` `later` is held to `rejected_entry`
- **THEN** it fails at `round` by the keyword `enum`

#### Scenario: A note of rule set 5 on a statement with selected words

- **WHEN** the signed part of a note of rule set 5 on paragraph 0 that holds `selected` with `words`, `before` and `after` is held to `noted_entry`
- **THEN** it holds to it

#### Scenario: Selected words with no words

- **WHEN** the signed part of a note of rule set 5 whose `selected` gives `words` empty is held to `noted_entry`
- **THEN** it fails at `selected/words` by the keyword `minLength`

#### Scenario: Words before of more than 32 characters

- **WHEN** the signed part of a note of rule set 5 whose `selected` gives `before` of 33 characters is held to `noted_entry`
- **THEN** it fails at `selected/before` by the keyword `maxLength`

#### Scenario: A send of rule set 6

- **WHEN** the signed part of a send of rule set 6 of chuck that names two notes under `notes` is held to `sent_entry`
- **THEN** it holds to it

#### Scenario: A send that names a note of another form

- **WHEN** the signed part of a send of rule set 6 whose `notes` gives `note-1` is held to `sent_entry`
- **THEN** it fails at `notes/0` by the keyword `pattern`
