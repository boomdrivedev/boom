## MODIFIED Requirements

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
