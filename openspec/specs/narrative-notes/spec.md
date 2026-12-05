# narrative-notes Specification

## Purpose
A note of a person on one paragraph of a version of a narrative: an
entry of the log that names the person and that the person's key
signs, open until a later version of the narrative answers it. The
note is the signal that goes back to the author of the narrative
(`events-are-appended-never-changed`, `status-read-from-events`,
`a-link-remembers-the-version-it-meant`).

## Requirements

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

### Requirement: A note's name

The name of a note SHALL be the first 12 hexadecimal characters of a SHA-256. The SHA-256 SHALL be of the narrative's name, the version, the paragraph number, the words and the person. For the same note again, boom SHALL give the same name and append nothing.

#### Scenario: The same note twice

- **WHEN** chuck writes the same words on the same paragraph of the same version two times
- **THEN** both runs give the same name, and the log holds one `noted` entry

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

### Requirement: A note is open until a version answers it

A note SHALL be open until a version of its narrative answers it, while no person rejects that version and no author withdraws it. `--answers <note>=<words>` SHALL answer a note in a new version, as part of its content. Boom SHALL refuse a new version of a narrative that leaves a note of that narrative open, and SHALL name each open note. Boom SHALL refuse an answer to a note that does not exist, is of another narrative or is not open.

#### Scenario: An amendment answers the note

- **WHEN** a note on `<v1>` is open, and an agent proposes `--amends <v1> --answers <note>="Section 10 now says it."`
- **THEN** boom exits 0, and `boom show <name>` gives the note as answered by the new version, with its words

#### Scenario: An amendment that leaves a note open

- **WHEN** a note on `<v1>` is open, and an agent proposes an amendment of `<v1>` with no `--answers`
- **THEN** boom exits 2 and names the open note with its paragraph and its words, and boom appends nothing

#### Scenario: The answer rejected

- **WHEN** a person rejects the version that answered a note
- **THEN** `boom show <name>` gives the note as open again

#### Scenario: A note of another narrative

- **WHEN** an agent proposes an amendment of one narrative that answers a note of another narrative
- **THEN** boom exits 2 and names the note and its narrative, and boom appends nothing

### Requirement: A note reaches the elaboration of its version

The elaboration of a note SHALL be the elaboration that the version it is on names in its origin, or none where that version names none. Boom SHALL read it from the version and SHALL store it in no entry. `boom show <name>` and `boom show <name>@<version>` SHALL give each note with its elaboration: its repository, its name and its reference, or none.

#### Scenario: A note on a version of an elaboration

- **WHEN** a version of a narrative names `--origin elaboration:boom/the-design-book`, a person writes a note on it, and `boom show <name> --json` runs
- **THEN** the note has `elaboration` with `repository` `boom`, `name` `the-design-book` and `reference` `elaboration:boom/the-design-book`, and the words give `elaboration: elaboration:boom/the-design-book` under the note

#### Scenario: A note on a version of no elaboration

- **WHEN** a version of a narrative names no elaboration, a person writes a note on it, and `boom show <name> --json` runs
- **THEN** the note has `elaboration` null

#### Scenario: Each note keeps the elaboration of its version

- **WHEN** a note is on `<v1>`, which names `elaboration:boom/one`, and a later version `<v2>`, which names `elaboration:boom/two`, has a note of its own
- **THEN** `boom show <name> --json` gives the first note with `boom/one` and the second with `boom/two`

### Requirement: A query gives the open notes of an elaboration

`boom query --elaboration <repository>/<name>` SHALL give each open note on a version whose origin names that elaboration, in the order written. Each SHALL have its narrative, its version, its paragraph, its person, its words and its elaboration. It SHALL give no answered note, and no note of another elaboration. Boom SHALL refuse `--elaboration` with `--repository`, `--path` or `--if-declared`. Boom SHALL refuse an elaboration in another form. It SHALL append nothing.

#### Scenario: The open notes of an elaboration

- **WHEN** two narratives name `elaboration:boom/the-design-book`, one has an open note and one a note that a later version answers, a third narrative of `elaboration:boom/other` has an open note, and `boom query --elaboration boom/the-design-book --json` runs
- **THEN** boom exits 0 and gives `notes` with the one open note of the first narrative, with its narrative, version, paragraph, person, words and `elaboration`, and gives `claims` empty

#### Scenario: An elaboration with no open note

- **WHEN** `boom query --elaboration boom/nothing-yet` runs, and no version names that elaboration
- **THEN** boom exits 0 and gives `notes` empty

#### Scenario: An elaboration and a repository

- **WHEN** `boom query --elaboration boom/the-design-book --repository boom` runs
- **THEN** boom exits 2 and says that `boom query` takes `--elaboration` or `--repository`, and not both

#### Scenario: An elaboration out of its form

- **WHEN** `boom query --elaboration the-design-book` runs
- **THEN** boom exits 2 and says that an elaboration is `<repository>/<name>`
