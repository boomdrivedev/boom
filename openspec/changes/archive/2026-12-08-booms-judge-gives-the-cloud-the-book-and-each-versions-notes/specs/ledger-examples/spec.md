## MODIFIED Requirements

### Requirement: Boom publishes its examples beside its schema

Boom SHALL publish its examples in `examples/` of its repository, one file `<name>.json` for each example, its name in kebab case. Each file SHALL hold one JSON object with `description`, the example in one sentence; `accepter`, the person whose accept its batches are judged as; and `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends` and `book`.

#### Scenario: The examples' folder

- **WHEN** boom's tests read `examples/`
- **THEN** it holds one example at least, each entry is a file `<name>.json` whose name is kebab case, and each file holds `description`, `accepter`, `events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends` and `book`

### Requirement: An example's pages are the pages of its narratives

An example's `pages` SHALL give the page of each version of a narrative that its tables hold, and of each version of another claim that a note is on, the version that the log proposed first before the others, each in the form in which boom's judge gives a page, with the image address `blob:sha256-`, so that each image's address on a page is the one that its body names. An example with no narrative and no note SHALL give no page.

#### Scenario: The pages of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the judge's page of each version of a narrative that the store holds, and of each version of another claim that a note is on, with the image address `blob:sha256-`, is the example's `pages`, in its order

#### Scenario: The page of an invariant that a note is on

- **WHEN** boom's tests read the example `sends`
- **THEN** its `pages` gives the page of the version of `status-read-from-events` that its note is on, with the note at paragraph 0

### Requirement: The examples hold a note on any claim

Together, Boom's examples SHALL hold a note on a claim that is not a narrative, a note on a statement, a note that holds selected words, a version of a claim that is not a narrative that answers a note, a batch that waits with a note that its send back names, and a page that gives a note of another version.

#### Scenario: The notes that the examples hold

- **WHEN** boom's tests read every example
- **THEN** they find a note on an invariant's statement that holds selected words, the invariant's next version, which answers it, a batch that waits with a note in its `notes`, and a page with a note in its `others`

#### Scenario: A note on a claim that no example writes

- **WHEN** the check of what the examples hold reads every example with each note on a claim that is not a narrative taken out
- **THEN** it fails, naming a note on a claim that is not a narrative

#### Scenario: Selected words that no example holds

- **WHEN** the check of what the examples hold reads every example with each note that holds selected words taken out
- **THEN** it fails, naming a note that holds selected words

#### Scenario: A waiting batch's note that no example holds

- **WHEN** the check of what the examples hold reads every example with the `notes` of each batch that waits emptied
- **THEN** it fails, naming a batch that waits with a note

#### Scenario: A note of another version that no page holds

- **WHEN** the check of what the examples hold reads every example with the `others` of each page emptied
- **THEN** it fails, naming a page with a note of another version

## ADDED Requirements

### Requirement: An example's book is the design book of its tables

An example's `book` SHALL give the design book that its tables hold after its events, in the form in which boom's judge gives a book. An example whose tables hold no outline SHALL give `outline` null.

#### Scenario: The book of an example replayed

- **WHEN** boom's test replays an example
- **THEN** the judge's design book, with no outline named, is the example's `book`

#### Scenario: An example with no outline

- **WHEN** boom's tests read the example `claims`, whose tables hold no outline
- **THEN** its `book` gives `outline` null
