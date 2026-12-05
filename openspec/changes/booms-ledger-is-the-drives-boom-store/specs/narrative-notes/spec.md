## RENAMED Requirements

- FROM: `### Requirement: Only a note or a withdrawal counts with no signature`
- TO: `### Requirement: Only a withdrawal counts with no signature`

## MODIFIED Requirements

### Requirement: A person writes a note on a paragraph

`boom note <name>@<version> --paragraph <n> "<words>"` SHALL append one entry with the act `noted`. The entry SHALL hold the name of the narrative, the version, the paragraph number, the fingerprint of the paragraph and the words. Its actor SHALL be the person, by name, and the person's key SHALL sign it: `--key`, else the key of Boom's settings. Boom SHALL take the person from `--person <name>`, or else the one person that the store registers.

#### Scenario: A note written

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and `boom note boom-end-to-end@<version> --paragraph 3 "Say what a drive is."` runs
- **THEN** boom exits 0, and the log gets one `noted` entry whose actor is `chuck`, signed by chuck's key, for paragraph 3 of that version

#### Scenario: Two persons and no --person

- **WHEN** the store registers ada and bo, and `boom note` runs with no `--person`
- **THEN** boom exits 2 and says that `--person` names the person, and boom appends nothing

#### Scenario: No key

- **WHEN** the store registers chuck only, Boom's settings name no key, and `boom note` runs with no `--key`
- **THEN** boom exits 2, says that a note is signed by the person's key and how to name it, and appends nothing

### Requirement: A note names what it meant

Boom SHALL refuse a note, and append nothing, if one of these is true:

- The person is not registered.
- The version is not a version of a narrative.
- The version has no paragraph with that number.
- The words are empty.
- The command gives `--provenance`.
- The command gives no `--key`, and Boom's settings name no key.

#### Scenario: A person not registered

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --person cy` runs, and the store does not register cy
- **THEN** boom exits 2 and says that cy is not registered, and boom appends nothing

#### Scenario: A note on an invariant

- **WHEN** `boom note status-read-from-events@<version> --paragraph 1 "<words>"` runs
- **THEN** boom exits 2 and says that a note is on a narrative, and boom appends nothing

#### Scenario: A paragraph the version does not have

- **WHEN** `boom note <name>@<version> --paragraph 40 "<words>"` runs on a version with 12 paragraphs
- **THEN** boom exits 2 and says that the version has 12 paragraphs, and boom appends nothing

#### Scenario: An agent's note

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --provenance run-1` runs
- **THEN** boom exits 2 and says that only a person writes a note, and boom appends nothing

#### Scenario: A note signed with --key

- **WHEN** the store registers chuck only, and `boom note <name>@<version> --paragraph 1 "<words>" --key <chuck's key>` runs
- **THEN** boom exits 0, and the log gets one `noted` entry of chuck, signed by that key

### Requirement: Only a withdrawal counts with no signature

The judge SHALL count an entry of a person with no signature only if its act is `withdrawn`, or `noted` of rule set 0 or 1. The store SHALL register the person before that entry. An entry of an agent with the act `noted` SHALL count for nothing.

#### Scenario: An unsigned accept

- **WHEN** another program commits to the store an `accepted` entry of chuck with no signature
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: A note from an agent

- **WHEN** another program commits to the store a `noted` entry whose actor is an agent
- **THEN** the entry counts for nothing, and `boom show` gives no note

#### Scenario: A signed withdrawal

- **WHEN** another program commits to the store a `withdrawn` entry of chuck, signed by chuck's key, that names a version chuck proposed
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: An unsigned note of rule set 2

- **WHEN** another program commits to the store a `noted` entry of chuck of rule set 2 with no signature
- **THEN** the entry counts for nothing, and `boom log --json` says that a note is signed
