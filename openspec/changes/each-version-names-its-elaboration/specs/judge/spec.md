# Spec Delta

## ADDED Requirements

### Requirement: A page gives the correlation id of its version

The judge's page of a version of any claim SHALL give `correlation`, the version's correlation id, or null. The WebAssembly module SHALL give it too.

#### Scenario: The page of a version with an id and of one with none

- **WHEN** boom's test reads the judge's page of a version of the id `run-a` and of a version with none
- **THEN** the first gives `correlation` `run-a`, and the second gives null

#### Scenario: The module's page

- **WHEN** the WebAssembly test replays the example `correlation-ids` and asks the module for each page that the example holds
- **THEN** the module gives each page with the example's `correlation`

## MODIFIED Requirements

### Requirement: The judge gives a note in one form

The judge SHALL give a note as JSON: `note`, `claim`, `version`, `paragraph`, `fingerprint`; `selected`, with `words`, `before` and `after`, or null; `person`, `words`, `at` and `entry`, the entry that holds it; `elaboration`, or null; `correlation`, or null; `status`, `open` or `answered`; and `answer`, the `version` that answers it and its `words`, or null. `boom show --json` and `boom query --elaboration --json` SHALL give each note in this form.

#### Scenario: An open note as JSON

- **WHEN** chuck writes a note on paragraph 0 of `status-read-from-events@<v>` with `--selected "status"`, and boom's test reads the judge's note
- **THEN** it gives `claim` `status-read-from-events`, `version` `<v>`, `paragraph` 0, `selected` with `words` `status`, `person` `chuck`, `status` `open` and `answer` null, and `boom show status-read-from-events --json` gives the same note

#### Scenario: An answered note as JSON

- **WHEN** a version `<v2>` of the claim answers the note with the words "Named the record.", and boom's test reads the judge's note
- **THEN** it gives `status` `answered` and `answer` with `version` `<v2>` and `words` "Named the record."
