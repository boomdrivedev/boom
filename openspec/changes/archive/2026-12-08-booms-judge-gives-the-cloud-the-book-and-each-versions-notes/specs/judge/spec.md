## ADDED Requirements

### Requirement: The judge gives the design book

`boom-judge` SHALL give the design book from the store's tables alone: the book of the view `book` as the table `book` keeps it where no outline is named, or where the named outline is the book's; else the book of the named outline, computed from the tables. Where the tables hold no outline of that name, the judge SHALL give no book. `boom show <outline>` and `boom page` SHALL give the judge's book.

#### Scenario: An example's book by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the judge's design book with no outline named
- **THEN** the book is the example's `book`

#### Scenario: The book of another outline

- **WHEN** boom's test proposes two narratives of the whole system and two outlines of the view `book`, `a-book` holding `the-drives-log` then `boom-end-to-end`, and `b-book` holding them in the other order, and reads the judge's book of `b-book`
- **THEN** the book's outline is `b-book`, Part I gives `boom-end-to-end` before `the-drives-log`, and the book with no outline named has the outline `a-book`

#### Scenario: An outline that the tables do not hold

- **WHEN** boom's test asks the judge for the book of the outline `no-such-outline`, which no claim of the store is
- **THEN** the judge gives no book

### Requirement: The book as JSON

The judge SHALL give a book as JSON: `outline`, its `name`, `version`, `status`, `title` and `body`, or null; `system`, with `narratives` and `sections`; and `repositories`, each with `repository`, `narratives` and `sections`. Each section SHALL give `context` and `narratives`, and each narrative `narrative`, `version`, `title`, `status`, `open_notes` and `held`. This SHALL be the form in which `boom show <outline> --json` gives `book`.

#### Scenario: The book shown as the judge gives it

- **WHEN** `boom show boomdrive-design-book --json` runs on the store of "Three levels"
- **THEN** its `book` is the judge's book of `boomdrive-design-book` as JSON, `system` gives `the-drives-log` and `repositories` gives the chapters `boom` and `sluice`

#### Scenario: A narrative's open notes in the book

- **WHEN** ada writes two notes on a narrative of the book and no version answers them, and boom's test reads the judge's design book as JSON
- **THEN** the narrative gives `open_notes` 2

### Requirement: The WebAssembly module gives the design book

The WebAssembly module SHALL export the design book, read through the host's function: the book of the outline that its caller names, or of the view `book` where the name is empty, as JSON text in the form of an example's `book`, and `null` where the judge gives no book.

#### Scenario: An example's book by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the book with an empty name
- **THEN** the module gives the example's `book`

#### Scenario: A book that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose `book` gives a narrative an `open_notes` that the judge does not give
- **THEN** the comparison fails, naming the example and `book`

#### Scenario: No book as JSON

- **WHEN** the WebAssembly test asks the module for the book of `no-such-outline` after the example `narratives`
- **THEN** the module gives `null`

### Requirement: The judge gives a note in one form

The judge SHALL give a note as JSON: `note`, `claim`, `version`, `paragraph`, `fingerprint`; `selected`, with `words`, `before` and `after`, or null; `person`, `words`, `at` and `entry`, the entry that holds it; `elaboration`, or null; `status`, `open` or `answered`; and `answer`, the `version` that answers it and its `words`, or null. `boom show --json` and `boom query --elaboration --json` SHALL give each note in this form.

#### Scenario: An open note as JSON

- **WHEN** chuck writes a note on paragraph 0 of `status-read-from-events@<v>` with `--selected "status"`, and boom's test reads the judge's note
- **THEN** it gives `claim` `status-read-from-events`, `version` `<v>`, `paragraph` 0, `selected` with `words` `status`, `person` `chuck`, `status` `open` and `answer` null, and `boom show status-read-from-events --json` gives the same note

#### Scenario: An answered note as JSON

- **WHEN** a version `<v2>` of the claim answers the note with the words "Named the record.", and boom's test reads the judge's note
- **THEN** it gives `status` `answered` and `answer` with `version` `<v2>` and `words` "Named the record."

### Requirement: A page gives the notes on each paragraph

Each paragraph of a page SHALL give `notes`: each note on the page's version whose paragraph is that paragraph, in the order written, each in the judge's form of a note. A note on paragraph 0 SHALL be on the statement's paragraph. The WebAssembly module SHALL give the notes with the page.

#### Scenario: A note at its paragraph

- **WHEN** chuck writes a note on paragraph 3 of a narrative's version, and boom's test reads the judge's page of that version
- **THEN** paragraph 3 gives the note in its `notes`, with `person` `chuck`, its words and `status` `open`, and no other paragraph gives it

#### Scenario: A note on an invariant's statement

- **WHEN** chuck writes a note on paragraph 0 of an invariant's version with `--selected "status"`, and boom's test reads the judge's page of that version
- **THEN** paragraph 0 gives the note, with `selected` `words` `status`

#### Scenario: Two notes on one paragraph

- **WHEN** chuck and then ada write a note on paragraph 2 of a decision's version, and boom's test reads the judge's page
- **THEN** paragraph 2 gives chuck's note, then ada's

#### Scenario: A version with no note

- **WHEN** boom's test reads the judge's page of a version that no note is on, of a claim with no note
- **THEN** each paragraph gives `notes` empty, and the page gives `others` empty

### Requirement: A page gives the notes of the claim's other versions

A page SHALL give `others`: each note on another version of its claim, in the order written, each in the judge's form of a note with `paragraph_words`, the words of its paragraph in the version that it is on. The WebAssembly module SHALL give them with the page.

#### Scenario: A note answered by the next version

- **WHEN** ada writes a note on paragraph 2 of a narrative's `<v1>`, `<v2>` answers it, and boom's test reads the judge's page of `<v2>`
- **THEN** `others` gives the note, with `version` `<v1>`, the words of paragraph 2 of `<v1>` as `paragraph_words`, `status` `answered` and `answer` with `version` `<v2>`, and no paragraph of `<v2>` gives it

#### Scenario: The note on its own version's page

- **WHEN** boom's test reads the judge's page of `<v1>`
- **THEN** paragraph 2 gives the note, and `others` does not

### Requirement: A waiting batch gives its open notes

Each batch that waits SHALL give `notes`: each note on its claims that no version answers once each version that the batch takes counts as rejected, in the order written, each in the judge's form of a note. These SHALL be the notes that a send back of the batch names. The WebAssembly module SHALL give them with each batch, in the form of an example's `waiting`.

#### Scenario: A narrative batch with two open notes

- **WHEN** ada writes notes on paragraphs 2 and 3 of a narrative's accepted `<v1>`, its `<v2>`, which answers both, waits, and boom's test reads the batches that wait
- **THEN** the batch of `<v2>` gives both notes, the note on paragraph 2 first, each with `answer` of `<v2>`

#### Scenario: A note that an accepted version answers

- **WHEN** a note on `<v1>` is answered by `<v2>`, which a person accepted, `<v3>` waits, and boom's test reads the batches that wait
- **THEN** the batch of `<v3>` gives `notes` empty

#### Scenario: A note on the version that waits

- **WHEN** chuck writes a note on paragraph 0 of a proposed invariant's version that waits alone, and boom's test reads the batches that wait
- **THEN** the ruling's batch gives the note, with `status` `open`

#### Scenario: A batch with no note

- **WHEN** a proposed version that no note is on waits, of a claim with no note, and boom's test reads the batches that wait
- **THEN** its batch gives `notes` empty
