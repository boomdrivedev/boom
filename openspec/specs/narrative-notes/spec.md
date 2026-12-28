# narrative-notes Specification

## Purpose
A note of a person on one paragraph of a version of any claim, its
statement or a paragraph of its body: an entry of the log with the
person's name and no key, open until a later version of the claim
answers it. The send back that the person signs names it, so one touch
of their key covers each note of the round. The note is the signal that
goes back to the author of the claim
(`a-note-takes-no-touch-and-the-end-of-a-round-takes-one`,
`events-are-appended-never-changed`, `status-read-from-events`,
`a-link-remembers-the-version-it-meant`).

## Requirements

### Requirement: A person writes a note on a paragraph

`boom note <name>@<version> --paragraph <n> "<words>"` SHALL append one entry with the act `noted`. The entry SHALL hold the name of the claim, the version, the paragraph number, the fingerprint of the paragraph and the words. Its actor SHALL be the person, by name, and the person's key SHALL sign it: `--key`, else the key of Boom's settings. The person SHALL be the one who holds the key that signs, and Boom SHALL refuse `--person`, saying that the key says it.

#### Scenario: A note written

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and `boom note boom-end-to-end@<version> --paragraph 3 "Say what a drive is."` runs
- **THEN** boom exits 0, and the log gets one `noted` entry whose actor is `chuck`, signed by chuck's key, for paragraph 3 of that version

#### Scenario: A note on an invariant's statement

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and `boom note status-read-from-events@<version> --paragraph 0 "Say which record."` runs
- **THEN** boom exits 0, and the log gets one `noted` entry of chuck for paragraph 0 of that version, whose fingerprint is the first 12 hexadecimal characters of the SHA-256 of the invariant's statement

#### Scenario: A note on a paragraph of a decision's body

- **WHEN** a decision's version has a body of four paragraphs, and chuck runs `boom note <decision>@<version> --paragraph 2 "Name the other option."`
- **THEN** boom exits 0, and the log gets one `noted` entry of chuck for paragraph 2 of that version, with the fingerprint that `boom show <decision>@<version> --json` gives paragraph 2

#### Scenario: Two persons

- **WHEN** the store registers ada and bo, and `boom note` runs with `--key <bo's key>`
- **THEN** boom exits 0, and the log gets one `noted` entry whose actor is `bo`, signed by bo's key

#### Scenario: A key that no person holds

- **WHEN** the store registers ada and bo, and `boom note` runs with a key that the store registers to no one
- **THEN** boom exits 2 and says that the key is not registered in this store, and boom appends nothing

#### Scenario: No key

- **WHEN** the store registers chuck only, Boom's settings name no key, and `boom note` runs with no `--key`
- **THEN** boom exits 2, says that a note is signed by the person's key and how to name it, and appends nothing

### Requirement: A note names what it meant

Boom SHALL refuse a note, and append nothing, if one of these is true:

- The store registers the key to no person.
- The command gives `--person`.
- The store holds no such version.
- The version has no paragraph with that number.
- The words are empty.
- The command gives `--provenance`.
- The command gives no `--key`, and Boom's settings name no key.

#### Scenario: A person named

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --person chuck` runs with chuck's key
- **THEN** boom exits 2 and says in one line that the key that signs a note says who writes it, no key signs, and boom appends nothing

#### Scenario: A version that the store does not hold

- **WHEN** `boom note status-read-from-events@000000000000 --paragraph 0 "<words>"` runs, and the store holds no such version
- **THEN** boom exits 2 and says that the store holds no version `status-read-from-events@000000000000`, and boom appends nothing

#### Scenario: A paragraph the version does not have

- **WHEN** `boom note <name>@<version> --paragraph 40 "<words>"` runs on a version with 12 paragraphs
- **THEN** boom exits 2 and says that the version has its statement, paragraph 0, and 12 paragraphs, and boom appends nothing

#### Scenario: A note on an invariant

- **WHEN** `boom note status-read-from-events@<version> --paragraph 1 "<words>"` runs, and the invariant's version has no body
- **THEN** boom exits 2 and says that the version has its statement, paragraph 0, alone, and boom appends nothing

#### Scenario: An agent's note

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --provenance run-1` runs
- **THEN** boom exits 2 and says that only a person writes a note, and boom appends nothing

#### Scenario: A note signed with --key

- **WHEN** the store registers chuck only, and `boom note <name>@<version> --paragraph 1 "<words>" --key <chuck's key>` runs
- **THEN** boom exits 0, and the log gets one `noted` entry of chuck, signed by that key

### Requirement: A note's name

The name of a note SHALL be the first 12 hexadecimal characters of a SHA-256. The SHA-256 SHALL be of the claim's name, the version, the paragraph number, the words and the person, and, for a note that holds selected words, of those words with the words before and after them. For the same note again, boom SHALL give the same name and append nothing.

#### Scenario: The same note twice

- **WHEN** chuck writes the same words on the same paragraph of the same version two times
- **THEN** both runs give the same name, and the log holds one `noted` entry

#### Scenario: A note with no selected words keeps its name

- **WHEN** a note of rule set 4 is on paragraph 3 of a narrative's version, and boom of rule set 5 reads the log
- **THEN** the note has the name that boom of rule set 4 gave it

#### Scenario: The same words on other selected words

- **WHEN** chuck writes the same words on paragraph 2 of one version two times, with `--selected "never changed"` and with `--selected "every claim"`
- **THEN** the two runs give two names, and the log holds two `noted` entries

### Requirement: Only a withdrawal and a send count with no signature

The judge SHALL count an entry of a person with no signature only if its act is `withdrawn`, `sent` of rule set 6 or later, or `noted` of rule set 0 or 1. The store SHALL register the person before that entry. An entry of an agent with the act `noted` SHALL count for nothing.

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

#### Scenario: An unsigned send of rule set 6

- **WHEN** another program commits to the store a `sent` entry of chuck of rule set 6 with no signature that names chuck's one note not yet sent
- **THEN** the entry counts, and `boom send` then says that no note waits to be sent

### Requirement: A note is open until a version answers it

A note SHALL be open until a version of its claim answers it, while no person rejects that version and no author withdraws it. `--answers <note>=<words>` SHALL answer a note in a new version, as part of its content. Boom SHALL refuse a new version of a claim that leaves a note of that claim open, and SHALL name each open note. Boom SHALL refuse an answer to a note that does not exist, is of another claim or is not open.

#### Scenario: An amendment answers the note

- **WHEN** a note on `<v1>` is open, and an agent proposes `--amends <v1> --answers <note>="Section 10 now says it."`
- **THEN** boom exits 0, and `boom show <name>` gives the note as answered by the new version, with its words

#### Scenario: An amendment of an invariant answers its note

- **WHEN** a note on paragraph 0 of `status-read-from-events@<v1>` is open, and an agent proposes `--amends <v1> --answers <note>="It names the record now."`
- **THEN** boom exits 0, and `boom show status-read-from-events` gives the note as answered by the new version, with its words

#### Scenario: An amendment that leaves a note open

- **WHEN** a note on `<v1>` is open, and an agent proposes an amendment of `<v1>` with no `--answers`
- **THEN** boom exits 2 and names the open note with its paragraph and its words, and boom appends nothing

#### Scenario: An amendment of a decision that leaves a note open

- **WHEN** a note on paragraph 2 of a decision's `<v1>` is open, and an agent proposes an amendment of `<v1>` with no `--answers`
- **THEN** boom exits 2 and names the open note with its paragraph and its words, and boom appends nothing

#### Scenario: The answer rejected

- **WHEN** a person rejects the version that answered a note
- **THEN** `boom show <name>` gives the note as open again

#### Scenario: A note of another narrative

- **WHEN** an agent proposes an amendment of an invariant that answers a note of a narrative
- **THEN** boom exits 2 and names the note and its claim, and boom appends nothing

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

`boom query --elaboration <repository>/<name>` SHALL give each open note on a version whose origin names that elaboration, in the order written, each with its claim, version, paragraph, selected words, person, words and elaboration. It SHALL give no answered note, and no note of another elaboration. Boom SHALL refuse `--elaboration` with `--repository`, `--path` or `--if-declared`, and an elaboration in another form. It SHALL append nothing.

#### Scenario: The open notes of an elaboration

- **WHEN** two narratives name `elaboration:boom/the-design-book`, one has an open note and one a note that a later version answers, a third narrative of `elaboration:boom/other` has an open note, and `boom query --elaboration boom/the-design-book --json` runs
- **THEN** boom exits 0 and gives `notes` with the one open note of the first narrative, with its `claim`, version, paragraph, person, words and `elaboration`, and gives `claims` empty

#### Scenario: An open note on an invariant of an elaboration

- **WHEN** an invariant's version names `elaboration:boom/the-design-book`, chuck writes a note on its statement with `--selected "status"`, and `boom query --elaboration boom/the-design-book --json` runs
- **THEN** `notes` gives the note with `claim` the invariant's name, `paragraph` 0 and `selected` with its words, before and after

#### Scenario: An elaboration with no open note

- **WHEN** `boom query --elaboration boom/nothing-yet` runs, and no version names that elaboration
- **THEN** boom exits 0 and gives `notes` empty

#### Scenario: An elaboration and a repository

- **WHEN** `boom query --elaboration boom/the-design-book --repository boom` runs
- **THEN** boom exits 2 and says that `boom query` takes `--elaboration` or `--repository`, and not both

#### Scenario: An elaboration out of its form

- **WHEN** `boom query --elaboration the-design-book` runs
- **THEN** boom exits 2 and says that an elaboration is `<repository>/<name>`

### Requirement: A note holds the words selected in its paragraph

`boom note --selected "<words>"` SHALL write a note that holds `selected`: the words, and the words of the paragraph before and after them, as many whole words as fit in 32 characters each. A paragraph's words SHALL be its text and its code as a person reads them, and the statement's words the statement, each run of white space one space. Boom SHALL refuse selected words that the paragraph's words do not hold, or hold more than one time, and append nothing.

#### Scenario: Words selected in a paragraph

- **WHEN** paragraph 2 of a version's body is `Boom keeps every claim in the log, and the log is *never* changed.`, and chuck runs `boom note <name>@<version> --paragraph 2 --selected "never changed" "Say who could change it."`
- **THEN** boom exits 0, and the `noted` entry holds `selected` with `words` `never changed`, `before` `in the log, and the log is ` and `after` `.`

#### Scenario: Words selected in a statement

- **WHEN** chuck runs `boom note status-read-from-events@<version> --paragraph 0 --selected "status" "Which status?"`, and the statement holds `status` one time
- **THEN** boom exits 0, and the `noted` entry holds `selected` with `words` `status` and the words of the statement before and after it

#### Scenario: Words the paragraph does not hold

- **WHEN** chuck runs `boom note <name>@<version> --paragraph 2 --selected "always changed" "<words>"`, and paragraph 2 does not hold `always changed`
- **THEN** boom exits 2 and says that paragraph 2 does not hold `always changed`, and boom appends nothing

#### Scenario: Words the paragraph holds twice

- **WHEN** chuck runs `boom note <name>@<version> --paragraph 2 --selected "the log" "<words>"`, and paragraph 2 holds `the log` two times
- **THEN** boom exits 2, says that paragraph 2 holds `the log` 2 times and to select more words, and boom appends nothing

### Requirement: A note on any claim comes with rule set 5

The judge SHALL count a note of rule set 5 or later on a version of any claim, and on paragraph 0 where it names the fingerprint of the statement's bytes. Under rule set 4 and before, a note on a claim that is not a narrative, on paragraph 0, or with selected words SHALL count for nothing.

#### Scenario: A note of rule set 4 on an invariant

- **WHEN** another program commits to the store a `noted` entry of chuck of rule set 4, signed by chuck's key, on paragraph 0 of an invariant's version
- **THEN** the entry counts for nothing, and `boom log --json` says that a note of rule set 4 is on a paragraph of a narrative's body

#### Scenario: A note on a statement of another fingerprint

- **WHEN** another program commits to the store a signed `noted` entry of rule set 5 on paragraph 0 of an invariant's version, with a fingerprint that is not its statement's
- **THEN** the entry counts for nothing, and `boom log --json` gives the fingerprint of the statement

### Requirement: The judge finds a note's selected words in its paragraph

The judge SHALL count a note that holds selected words only where its words before, its selected words and its words after, joined, are in the paragraph's words, each of the three with each run of white space as one space, and where the words before and the words after each hold 32 characters or fewer.

#### Scenario: Selected words that the paragraph does not hold

- **WHEN** another program commits to the store a signed `noted` entry of rule set 5 whose selected words paragraph 2 does not hold
- **THEN** the entry counts for nothing, and `boom log --json` says that paragraph 2 does not hold the selected words

#### Scenario: Words before of more than 32 characters

- **WHEN** another program commits to the store a signed `noted` entry of rule set 5 whose words before its selected words hold 33 characters
- **THEN** the entry counts for nothing, and `boom log --json` says that the words before selected words hold 32 characters or fewer

### Requirement: A version of any claim answers notes from rule set 5

From rule set 5, a version of any claim SHALL answer the open notes of its claim with `--answers`, and the judge SHALL refuse a new version of any claim that leaves a note of that claim open. Under rule set 4 and before, the judge SHALL count a version that answers notes only for a narrative, and SHALL hold only a new version of a narrative to answer its open notes.

#### Scenario: A version of rule set 4 of an invariant that answers a note

- **WHEN** another program commits to the store a `proposed` entry of rule set 4 of an invariant's version that answers a note
- **THEN** the entry counts for nothing, and `boom log --json` says that only a narrative answers notes under rule set 4

#### Scenario: A version of rule set 4 of an invariant with a note open

- **WHEN** a note of rule set 5 on `status-read-from-events@<v1>` is open, and another program commits to the store a `proposed` entry of rule set 4 of an amendment of `<v1>` that answers no note
- **THEN** the entry counts, and the note stays open

### Requirement: boom show gives the notes on a version of any claim

`boom show <name>` and `boom show <name>@<version>` SHALL give each note on a version of any claim with its name, person, paragraph, selected words, words, elaboration, and `open` or its answer. With `--json`, each note SHALL name its claim as `claim`, and give its selected words as `selected`, with `words`, `before` and `after`, or null.

#### Scenario: An open note on an invariant shown

- **WHEN** chuck writes a note on paragraph 0 of `status-read-from-events@<version>` with `--selected "status"`, and `boom show status-read-from-events --json` runs
- **THEN** `notes` gives the note with its name, `claim` `status-read-from-events`, `chuck`, paragraph 0, `selected` with `words` `status`, its words and `open`

#### Scenario: A note with no selected words shown

- **WHEN** chuck writes a note on paragraph 3 of a narrative's version with no `--selected`, and `boom show <name>@<version> --json` runs
- **THEN** the note gives `selected` null
