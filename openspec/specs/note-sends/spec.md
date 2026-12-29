# note-sends Specification

## Purpose
A person's notes written outside a round, sent on in one act: the notes
not yet sent, the send that names them all with the person's name and
no key and changes no claim, the judge's rules of a send, and the read
of the sends after a reader's own position
(`the-person-sends-the-notes-written-outside-a-round-in-one-act`,
`a-reader-keeps-its-own-position`).

## Requirements

### Requirement: A note not yet sent

A person's note SHALL be not yet sent while it is open, no counted send or send back names it, and the version that it is on is not proposed, so that no round waits on it. Boom SHALL give a person's notes not yet sent in the order written.

#### Scenario: A note on an accepted version

- **WHEN** chuck writes a note on paragraph 0 of `status-read-from-events@<v1>`, which a person accepted, and `boom send --json` runs
- **THEN** `notes` gives that note

#### Scenario: A note on a version that waits

- **WHEN** chuck writes a note on `boom-end-to-end@<v>`, which is proposed, and `boom send` runs
- **THEN** boom says that no note waits to be sent, and appends nothing

#### Scenario: A note on a version accepted after it

- **WHEN** chuck writes a note on `money-has-currency@<v>` while it is proposed, a person then accepts `<v>`, and `boom send --json` runs
- **THEN** `notes` gives that note

#### Scenario: A note that a send back named

- **WHEN** chuck sent back `boom-end-to-end@<v>` with its one open note, and `boom send` runs
- **THEN** boom says that no note waits to be sent, and appends nothing

#### Scenario: A note that a version answers

- **WHEN** chuck's note on `status-read-from-events@<v1>`, which a person accepted, is answered by `<v2>`, which is proposed, and `boom send` runs
- **THEN** boom says that no note waits to be sent, and appends nothing

#### Scenario: A note on a dropped version

- **WHEN** chuck writes a note on `amounts-in-cents@<v>`, drops `<v>`, and `boom send --json` runs
- **THEN** `notes` gives that note

#### Scenario: Another person's note

- **WHEN** ada writes a note on an accepted version, and `boom send --person chuck` runs
- **THEN** boom says that no note of chuck waits to be sent, and appends nothing

### Requirement: boom send sends every note not yet sent

`boom send` SHALL append one `sent` entry whose actor is the person, by name, with no signature, that names each of the person's notes not yet sent, in the order written. Boom SHALL take the person from `--person <name>`, or else the one person that the store registers. Its answer SHALL give the entry's number under `sent` and each note under `notes`, with its name, claim, version, paragraph, selected words, words and elaboration.

#### Scenario: Two notes sent

- **WHEN** the store registers chuck only, chuck wrote notes on two accepted versions, and `boom send --json` runs
- **THEN** boom exits 0, no key signs, the log gets one `sent` entry of chuck with no signature that names the two notes, and the answer gives `sent` its number and the two notes under `notes`

#### Scenario: The notes said

- **WHEN** chuck sends two notes with `boom send`
- **THEN** standard output says that the send takes 2 notes, then gives each note with its claim, version, paragraph and words, each on its line

#### Scenario: Nothing to send

- **WHEN** chuck has no note not yet sent, and `boom send --json` runs
- **THEN** boom exits 0, says that no note waits to be sent, gives `sent` null and `notes` empty, and appends nothing

#### Scenario: A send again

- **WHEN** `boom send` sent chuck's two notes, and `boom send` runs again
- **THEN** boom exits 0, says that no note waits to be sent, and appends nothing

### Requirement: boom send refuses a person it cannot name

Boom SHALL refuse `boom send`, and append nothing, where `--person` names a person that the store does not register, where the store registers several persons and no `--person` is given, and where the command gives `--key`, which a send does not take.

#### Scenario: A person not registered

- **WHEN** `boom send --person cy` runs, and the store does not register cy
- **THEN** boom exits 2 and says that cy is not registered, and appends nothing

#### Scenario: Two persons and no --person

- **WHEN** the store registers ada and bo, and `boom send` runs with no `--person`
- **THEN** boom exits 2 and says that `--person` names the person who sends, and appends nothing

#### Scenario: A key given

- **WHEN** `boom send --key <chuck's key>` runs
- **THEN** boom exits 2, names `--key` as an argument that `boom send` does not take, and appends nothing

### Requirement: A send changes no claim

A counted send SHALL change no version's status, no claim's standing and no note's answer. Each note that it names SHALL stay open until a version of its claim answers it.

#### Scenario: The claims after a send

- **WHEN** chuck sends a note on `status-read-from-events@<v1>`, which stands, and `boom show status-read-from-events --json` runs
- **THEN** `<v1>` is `accepted` and stands, and the note is `open`

### Requirement: A send counts with the person's name and no signature

From rule set 6, an entry with the act `sent` SHALL count only where its actor is a person that the store registered before it, and it carries no signature. An entry with the act `sent` of an agent, with a signature, or under an earlier rule set SHALL count for nothing.

#### Scenario: A send of an agent

- **WHEN** another program commits to the store a `sent` entry of rule set 6 whose actor is an agent
- **THEN** the entry counts for nothing, and `boom log --json` says that only a person sends notes

#### Scenario: A signed send

- **WHEN** another program commits to the store a `sent` entry of chuck of rule set 6, signed by chuck's key
- **THEN** the entry counts for nothing, and `boom log --json` says that a send carries the person's name and no signature

#### Scenario: A send of rule set 5

- **WHEN** another program commits to the store a `sent` entry of chuck of rule set 5 with no signature
- **THEN** the entry counts for nothing, and `boom log --json` says that a send comes with rule set 6

### Requirement: The judge holds a send to the person's notes not yet sent

A `sent` entry SHALL count for nothing where it names no note, names one note twice, or names a note that the log lacks, that another person wrote, that a version answers, that a counted send or send back named before it, or that is on a proposed version.

#### Scenario: A note of another person

- **WHEN** another program commits a `sent` entry of chuck that names a note that ada wrote
- **THEN** the entry counts for nothing, and `boom log --json` says that a send names only its person's notes

#### Scenario: A note sent before

- **WHEN** chuck's send names a note, and another program commits a second `sent` entry of chuck that names the same note
- **THEN** the second entry counts for nothing, and `boom log --json` says that the note was sent in the first

#### Scenario: A note on a version that waits

- **WHEN** another program commits a `sent` entry of chuck that names a note on a proposed version
- **THEN** the entry counts for nothing, and `boom log --json` says that a round waits on that version

#### Scenario: A send of no note

- **WHEN** another program commits a `sent` entry of chuck that names no note
- **THEN** the entry counts for nothing

### Requirement: boom sends gives the sends after a reader's position

`boom sends --after <entry>` SHALL give each counted send after that entry, the oldest first, each with its entry's number, its person, its time and each note that it names as `boom send` gives it, and `head`, the number of the last settled entry that the tables hold, which the reader saves as its position. It SHALL give no send after `head`. `--after` SHALL default to 0. It SHALL append nothing.

#### Scenario: The sends after a position

- **WHEN** chuck's first send is entry 12, the second is entry 15, the log ends at entry 16, and `boom sends --after 12 --json` runs
- **THEN** boom exits 0, `sends` gives the send of entry 15 with its notes, `head` is 16, and the log is as it was

#### Scenario: A reader at the head

- **WHEN** `boom sends --after 16 --json` runs, and the log ends at entry 16
- **THEN** boom exits 0, `sends` is empty and `head` is 16

#### Scenario: A send that counts for nothing

- **WHEN** a `sent` entry after the position counts for nothing, and `boom sends --after <position> --json` runs
- **THEN** `sends` does not give it

### Requirement: boom sends refuses a position it cannot read

Boom SHALL refuse `boom sends`, and append nothing, where `--after` is not a whole number, or is after the last entry that the tables hold.

#### Scenario: A position that is not a number

- **WHEN** `boom sends --after twelve` runs
- **THEN** boom exits 2 and says that `--after` is the number of an entry

#### Scenario: A position after the log

- **WHEN** `boom sends --after 40 --json` runs, and the log ends at entry 16
- **THEN** boom exits 2 and says that the log ends at entry 16

#### Scenario: A position after the tables of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom sends --after 3` runs
- **THEN** boom exits 2, and says that the tables end at entry 2, and not that the log ends there
