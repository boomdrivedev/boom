# book-rows Specification

## Purpose
The pages of a store's design book as rows, which Boom's judge writes as it takes each event, so that a reader that runs no judge opens any page with queries alone: each level with the claims that bind it, and the paragraphs, the included claims, the notes, the relationship and the tiers of each version of every claim.

## Requirements

### Requirement: The rows give each level of the store

After each event, `levels` SHALL hold one row for each level that the judge gives: `system`, each repository, and each context under each repository of its shown version, its accepted version or else its newest. The row SHALL give the level's `repository`, `context` and `context_version`, each null where the level has none. Read by `repository` and then `context`, the rows SHALL be in the judge's order. Before the first event it SHALL hold no row.

#### Scenario: Three levels

- **WHEN** boom's test folds a log that registers `shop` and accepts the context `billing` with the glob `shop:src/billing/**`
- **THEN** `levels` holds `system`, `shop` and `shop/billing`, in that order, and the last gives `billing` and its accepted version

#### Scenario: A repository that only a version names

- **WHEN** no owner registered `books`, and an agent proposes an invariant that binds it
- **THEN** `levels` holds `books`, and still holds it once the author withdraws the version

#### Scenario: A newer version of an accepted context

- **WHEN** an agent proposes a next version of the accepted context `billing`, and a person then accepts it
- **THEN** the row of `shop/billing` gives the older version after the proposal, and the next version after the accept

#### Scenario: A context that leaves a repository

- **WHEN** the context `ledger` has globs of `shop` and `till`, and a person accepts its next version, with globs of `till` alone
- **THEN** `levels` holds `till/ledger` and no `shop/ledger`, and still holds `shop`

### Requirement: The rows give each level that a version binds

After each event, `level_claims` SHALL hold one row for each level that each version of an invariant, a decision, an assumption or a term binds, whatever the version's status. The levels SHALL be those at which the judge places the version. It SHALL hold no row of a claim of another kind.

#### Scenario: A version of a repository and a context

- **WHEN** boom's test folds the proposal of an invariant that binds `shop` and the context `billing` of `shop`
- **THEN** `level_claims` holds the version at `shop` and at `shop/billing`, and not at `system`

#### Scenario: An accept writes no row

- **WHEN** a person then accepts the version
- **THEN** no statement of the event names `level_claims`, and the version's status in `versions` places it among the accepted ones

#### Scenario: A context whose repositories change

- **WHEN** two invariants bind the context `ledger` of `shop` and `till`, and a person accepts its next version, with globs of `till` alone
- **THEN** `level_claims` holds each invariant at `till/ledger`, and neither at `shop/ledger`

#### Scenario: A context of no repository

- **WHEN** an invariant binds a context whose shown version has no glob
- **THEN** `level_claims` holds the invariant at `system`

#### Scenario: A repository named system

- **WHEN** an owner registers a repository with the name `system`, and an agent proposes an invariant that binds it
- **THEN** each event's statements run, `levels` holds one row `system`, whose `repository` is null, and `level_claims` holds the invariant at `system`

### Requirement: The rows give each paragraph of each version

After each event, `page_paragraphs` SHALL hold one row for each paragraph of each version of every claim, by its `number`: its statement as paragraph 0, then each paragraph of its body. The row SHALL give the `kind`, the `fingerprint` and the `html` that the judge's page of the version gives. No later event SHALL change such a row.

#### Scenario: A narrative and an invariant

- **WHEN** boom's test folds the proposals of an invariant with no body and of a narrative whose body is a heading, a paragraph of text and a list of two items
- **THEN** `page_paragraphs` holds paragraph 0 of the invariant, and paragraphs 0 to 4 of the narrative, of the kinds `statement`, `heading`, `text`, `item` and `item`

#### Scenario: A body with many paragraphs

- **WHEN** boom's test folds the proposal of a decision whose body has 250 paragraphs
- **THEN** `page_paragraphs` holds 251 rows of the version, and the event gives three statements that name the table

#### Scenario: A body that is not text

- **WHEN** boom's test folds a counted proposal whose body's bytes are not UTF-8
- **THEN** `page_paragraphs` holds paragraph 0 of the version alone, and the next event is folded

### Requirement: A row's HTML names an image by its fingerprint

The `html` of a row SHALL give each image that the version names the source `blob:sha256-<hex>`, with the image's fingerprint, and no address of a host. An image that the version does not name SHALL be its words.

#### Scenario: An image of the version

- **WHEN** a narrative names the image `<hex>`, and its paragraph 2 is `![The parts](blob:sha256-<hex>)`
- **THEN** the row of paragraph 2 holds `<img src="blob:sha256-<hex>" alt="The parts">`

#### Scenario: An image that the version does not name

- **WHEN** a paragraph holds an image at `https://example.com/parts.svg`
- **THEN** its row holds the image's words and no address of `example.com`

### Requirement: The rows give the claims that a narrative includes

After each event, `page_claims` SHALL hold one row for each claim that each version of a narrative includes, by its `position` among the includes. The row SHALL give the claim as `included`, the version as `included_version`, and as `paragraph` the number of the first paragraph of the body that names the claim, or null where none does. No later event SHALL change such a row.

#### Scenario: A claim at its paragraph and one that none names

- **WHEN** boom's test folds a narrative that includes two claims, of which paragraphs 2 and 4 name the first and no paragraph names the second
- **THEN** `page_claims` gives the first with `paragraph` 2 and the second with `paragraph` null

#### Scenario: An included claim that is accepted

- **WHEN** a person then accepts the first claim alone
- **THEN** no statement of the event names `page_claims`, and the claim's status in `versions` is `accepted`

### Requirement: The rows give each note with whether it is open

After each event, `page_notes` SHALL hold one row for each counted note: its `claim`, its `version`, its `paragraph`, `entry`, the entry that holds it, `open`, 1 while no version answers it and else 0, and `shown`, the note in the judge's one form as JSON.

#### Scenario: A note, its answer and the answer's end

- **WHEN** boom's test folds a note on a claim, a version that answers it, and the withdrawal of that version
- **THEN** the note's row gives `open` 1, then 0 with the answer in `shown`, then 1 with `answer` null

#### Scenario: An answer that a person rejects

- **WHEN** two versions of a claim answer one note, and a person rejects the first of them
- **THEN** the note's row gives `open` 0, and its `shown` names the second version as the answer

#### Scenario: A send

- **WHEN** a person sends the note
- **THEN** no statement of the event names `page_notes`

#### Scenario: A note on a term that moves to a context

- **WHEN** a version that moves a term from `shop` to the context `billing` answers a note on the term of `shop`
- **THEN** the note's row gives `open` 0, and its `shown` names that version as the answer

### Requirement: The rows give how the contexts of a relationship relate

After each event, `page_relationships` SHALL hold one row for each version of each relationship, whatever the version's status, by its `claim` and `version`. The row SHALL give `relationship`, how the two contexts relate as the version's entry holds it, as JSON, and `line`, the judge's one line of it. No later event SHALL change such a row.

#### Scenario: A relationship that waits

- **WHEN** boom's test folds the proposal of a relationship in which `checkout` conforms to `catalog`
- **THEN** `page_relationships` holds the version with the `line` `catalog -> checkout: conformist`, `map_relationships` holds no row, and `level_claims` holds no row of the version

#### Scenario: A relationship that is accepted

- **WHEN** a person then accepts the version
- **THEN** no statement of the event names a table of the seven

### Requirement: The rows give the tiers of each version of a context

After each event, `page_tiers` SHALL hold one row for each version of each context, whatever the version's status, by its `claim` and `version`. The row SHALL give `testing_tier` and `planning_tier`, each null where the version gives none, and `lighter`, the list of the judge's page of the version as JSON. It SHALL hold no row of a claim of another kind.

#### Scenario: Two versions that wait

- **WHEN** the accepted version of `payments` gives the testing tier `critical`, and boom's test folds two versions that amend it, one with `low` and one with `standard`
- **THEN** the row of each gives its own tier, and a `lighter` from `critical` to that tier

#### Scenario: The end of one's wait

- **WHEN** a person then drops the version with `low`
- **THEN** the event writes the row of that version alone among the seven tables, its `lighter` empty, and the row of the version with `standard` stays as it was

#### Scenario: The accept of the other

- **WHEN** a person then accepts the version with `standard`
- **THEN** its row gives `standard` and an empty `lighter`

### Requirement: Each page opens from the rows alone

After every event of any log, SQL alone over the store's tables SHALL give the judge's levels, and the judge's page of each version of every claim, in the judge's order and with the image address `blob:sha256-`, but for the `words` of a paragraph and the `paragraph_words` of a note. This SHALL hold in both builds, for a store with no repository named `system`, the id of the whole system's level.

#### Scenario: A log with each change of a page

- **WHEN** boom's test folds a log with a registration, contexts whose repositories change, claims that bind each level, a narrative and its next version, an outline, notes, answers, an accept, a send back, a withdrawal, a supersession, a term of one word in two repositories, a term that moves to a context, a relationship with a note and its next version, and a context with a tier and two versions that give its paths a lighter one
- **THEN** after each event the levels and each page read from the rows are the judge's

#### Scenario: Generated logs

- **WHEN** boom's test folds the logs that its generators make
- **THEN** after each event the levels read from the rows, and the page of each version of each claim that the event names, are the judge's, and at the end the page of every version is

#### Scenario: The rows of the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory, reads the levels and the pages from the rows by SQL alone, and asks the module for its levels and its page of each version
- **THEN** the rows give the module's

### Requirement: An event writes only the rows that it changes

An event SHALL write or delete a row of the seven tables only where the row is new, differs or goes. An event that proposes no version, writes no note, registers no repository, and changes neither a context's shown version, nor a `lighter` of a context's version, nor a note's answer SHALL write no row of them, but for the log's first event, which writes the row `system`.

#### Scenario: One version among others

- **WHEN** boom's test folds one more version of an invariant, once in a store of 5 claims and once in a store of 50, each claim with a note
- **THEN** both folds give as many statements that name a table of the seven, and each names that invariant

#### Scenario: Events that change no page

- **WHEN** boom's test folds an accept of a decision, an entry of another tool's type and a person's added key
- **THEN** no statement names a table of the seven

#### Scenario: A context's version with the same repositories

- **WHEN** a person accepts a next version of a context that forty claims bind, with other globs of the same repository
- **THEN** the event writes the context's row of `levels`, and no row of `level_claims`

### Requirement: An event writes only the rows of the book that it changes

An event SHALL write the row of a narrative in `book` only where what the book shows of the narrative changes, and SHALL read no row of `book` and no other narrative for it. After every event, `book` SHALL hold the rows of the book that the judge computes from every narrative, context and outline.

#### Scenario: A note on one narrative among twenty

- **WHEN** a book holds twenty narratives, and boom's test folds a note on one of them
- **THEN** the event reads no row of `book` and writes one, that of the narrative, with one open note more

#### Scenario: A note on a claim that is no narrative

- **WHEN** boom's test folds a note on an invariant
- **THEN** no statement writes a row of `book`, and no read takes one

#### Scenario: A narrative that enters the middle

- **WHEN** boom's test folds the proposal of a narrative whose place is the eleventh of twenty-one
- **THEN** the event writes the row of that narrative alone

#### Scenario: A narrative that leaves

- **WHEN** the author withdraws that narrative, which the outline does not hold
- **THEN** `book` holds the twenty other narratives, each row as it was

#### Scenario: A draft of an accepted narrative

- **WHEN** boom's test folds the proposal of a draft that amends an accepted narrative
- **THEN** no statement writes a row of `book`, which shows the accepted version

### Requirement: The table book holds one row for each narrative by its name

The table `book` SHALL hold a row for the outline that the design book shows and one for each narrative of the book, by its name, with its part, chapter and section, the place that the outline gives it and the heading that it lists it under, each or null, its shown version, that version's title and status, and its open notes.

#### Scenario: The rows of an outline's narratives

- **WHEN** boom's test folds four narratives and an outline that holds three of them
- **THEN** the row of each of the three gives its place in the outline, and the row of the fourth gives null

### Requirement: The headings of the book are rows

The table `book_headings` SHALL hold each heading of the template of Part I, with an empty `repository`, and of each repository that the shown outline names a template for, with its `position`, `title`, `description` and `sections`. An event SHALL write them only where they change. Where the shown outline has no layout, the table SHALL hold no row.

#### Scenario: The headings of two templates

- **WHEN** a store holds an outline that names a template of two headings for the drive and one of three for `till`, and then its next version with no body
- **THEN** the table holds the five headings after the first version, and none after the second

### Requirement: A context and the outline write rows of narratives that they do not name

An event that changes the repositories of a context's shown version SHALL move the rows of the context's section, in one statement. An event that changes the outline that the book shows SHALL write the place and the heading of each narrative that it puts elsewhere, and SHALL add or delete the row of a narrative that it takes in or leaves out where each version of that narrative is closed.

#### Scenario: The next version of an outline

- **WHEN** an outline that no person accepted holds three narratives, and boom's test folds a next version of it that keeps the first in its place, leaves out one that was withdrawn and takes in another that was withdrawn
- **THEN** the event writes no row of the first, the row of the one left out goes, and the one taken in has a row with its place

### Requirement: The rows of the book give its order by SQL

A reader of the table `book` SHALL get the rows in the book's order by an `ORDER BY` alone, which the judge gives as `view::BOOK_ORDER` and reads the table with: the outline's row, Part I, then Part II with its chapters, and in each the narratives of no section, then the sections. Chapters and sections SHALL come by the first place that the outline gives them, then by name, and the narratives of each by their headings, as `book_headings` places them.

#### Scenario: The book read back from its rows

- **WHEN** boom's test folds a log with narratives of each level and an outline that holds some of them
- **THEN** after each event the book that the judge reads from the rows of `book` is the book that it computes from every narrative, context and outline

### Requirement: The module's tables say that it writes the pages

The tables that the WebAssembly module gives SHALL name `levels`, `level_claims`, `page_paragraphs`, `page_claims`, `page_notes`, `page_relationships` and `page_tiers`, each with its columns and its primary key, exactly where the module's materializer writes them. A host SHALL need no other sign.

#### Scenario: The tables among the module's

- **WHEN** the judge's test reads the store's tables as the WebAssembly module gives them
- **THEN** they name the seven tables, each with its columns and its key, and `level_claims` and `page_notes` each with an index on `claim`
