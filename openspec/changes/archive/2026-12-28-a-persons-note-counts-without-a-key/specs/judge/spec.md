## ADDED Requirements

### Requirement: The judge prepares a person's note

`boom-judge` SHALL write, from the store's tables alone, the signed part of a person's note on a paragraph of a version, from the claim, the version, the paragraph, the words, the person, the time and, where given, the selected words, under the newest rule set, with the note's name. It SHALL give no bytes to sign. `boom note` and `boom page` SHALL append the signed part that it writes, with no signature, and that entry SHALL count.

#### Scenario: A note on a paragraph

- **WHEN** boom's test asks the judge for ada's note `Say what a drive is.` on paragraph 3 of a narrative's version at the time `1763424000`, and commits an entry that holds the signed part as written, with no signature
- **THEN** the signed part names the act `noted`, that time, the newest rule set, the actor ada, the claim, the version, the paragraph, its fingerprint and the words, and neither `read_up_to` nor `signers_last_act`, and the entry counts

#### Scenario: A note on an older draft

- **WHEN** `<v2>` amends the draft `<v1>`, and boom's test asks the judge for ada's note on the statement of `<v1>`
- **THEN** the judge gives the signed part, which names `<v1>`

#### Scenario: The command's note is the judge's

- **WHEN** boom's test asks the judge for ada's note on a paragraph at the clock's time, and `boom note` then writes the same note
- **THEN** the entry appended holds the signed part that the judge gave

### Requirement: The judge refuses a note that would count for nothing

The judge SHALL refuse, saying why, a note of a person that the store does not register, on a version that the tables do not hold or a paragraph that the version does not have, with empty words, or with selected words that the paragraph does not hold one time. Where an event stopped the tables, it SHALL give no signed part, saying that they are stale and naming the event.

#### Scenario: Each refusal of a note

- **WHEN** boom's test asks the judge for a note of each case of its table: an unregistered person, a version not held, a paragraph past the last, words of spaces alone, and selected words that the paragraph lacks and that it holds two times
- **THEN** the judge refuses each, and its words say why

#### Scenario: A note from stopped tables

- **WHEN** an event stopped the tables, and boom's test asks the judge for a note
- **THEN** the judge gives no signed part, and names the event

### Requirement: The module prepares a person's note as JSON text

The WebAssembly module SHALL export `note`, which takes the note asked as JSON text, `claim`, `version`, `paragraph`, `words`, `person`, `at`, an optional `selected` and an optional `stopped`, as `act` takes it, and the host's read function. It SHALL give JSON text of `note`, the note's name, and `signed`, the signed part. It SHALL throw an `Error` that says why where it does not read the text, where the note repeats one that the log holds, or where the judge refuses it.

#### Scenario: A note of an example from the module

- **WHEN** the WebAssembly test replays the events of the example `sends` before its first `noted` event, and asks the module's `note` for that event's note, with its claim, version, paragraph, words, selected words, person and time
- **THEN** `signed` is the event's signed part, byte for byte

#### Scenario: Each refusal of a note by the module

- **WHEN** the WebAssembly test gives the module's `note`, after the example `sends`, each case of its table: text that is not JSON, the lack of each field, a field of another form, a time that is not a whole number, an unregistered person, a version not held, a paragraph not held, empty words, a note that the log holds and a `stopped`
- **THEN** each call throws, and its message is the case's snapshot, which says why
