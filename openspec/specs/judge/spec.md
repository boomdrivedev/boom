# judge Specification

## Purpose
Boom's judge as one crate, which judges each entry of a drive's boom store, makes the store's tables and computes the batches that wait on a person, with no SQLite, runtime or network, built for the machine and as WebAssembly from the same source so that every place that reads the tables makes them with one judge.

## Requirements

### Requirement: The judge is one crate with no SQLite, runtime or network

Boom's judge, its reading of entries, its signature check, the store's tables, the materializer that gives the statements of each event and the batches that wait on a person SHALL be one crate, `boom-judge`. For the machine and for `wasm32-unknown-unknown`, no dependency of the crate SHALL be a SQLite binding, an async runtime or a network client.

#### Scenario: The crate's dependencies

- **WHEN** `judge:lint` reads the normal dependencies of `boom-judge` for the machine and for `wasm32-unknown-unknown`
- **THEN** it finds none of `rusqlite`, `libsqlite3-sys`, `tokio`, `mio`, `socket2`, `hyper` and `reqwest`, and the same read of `boom` finds `rusqlite` and `tokio`

### Requirement: The crate builds for the machine and as WebAssembly from one source

`boom-judge` SHALL build for the machine and for `wasm32-unknown-unknown` from the same source, with the Rust that the tree pins. The WebAssembly build SHALL be a module for a JavaScript host. It SHALL export the store's tables, the materializer, the read of a table's rows, the batches that wait on a person, the batches that each accept or reject closed and a narrative's page, each running the code that the native build runs, and each reading the tables through a function that the host gives.

#### Scenario: Both builds type-check

- **WHEN** `judge:lint` runs
- **THEN** Clippy, which is the crate's type check, checks `boom-judge` for the machine and for `wasm32-unknown-unknown`, and both checks pass

#### Scenario: The module's exports

- **WHEN** `judge:test` builds the WebAssembly module and a JavaScript host loads it
- **THEN** the module gives each table of the store with its columns, its primary key and the statements that create it, and it exports the materializer, the read of a table's rows, the batches that wait, the batches that each accept or reject closed and a narrative's page

### Requirement: The module reads and gives JSON text

The WebAssembly module SHALL take an event as JSON text of the event as the log holds it: `number`, `parent`, `name`, `client`, `session` and `args`. It SHALL give the host's read function a statement's SQL and its binds as JSON text, and take the rows as a JSON array, each row an array of its columns' values. It SHALL give the statements as a JSON array of `{ sql, bindValues }`. Where the text is no event, it SHALL throw and say why.

#### Scenario: A statement that the host runs

- **WHEN** the WebAssembly test gives the module's materializer the first event of an example
- **THEN** it gives a JSON array of statements, each with its `sql` and its `bindValues`, which the host's SQLite runs

#### Scenario: Text that is no event

- **WHEN** the WebAssembly test gives the module's materializer each case of its table of text that is no event, one case for each kind of refusal: text that is not JSON, and an event that lacks each of its fields
- **THEN** each call throws, and its message is the case's snapshot, which says why the text is no event

### Requirement: The judge computes the batches that wait on a person

`boom-judge` SHALL compute each batch that waits on a person from the store's tables alone: an elaboration, a narrative with each proposed version that it includes, a revision with its cause, and each other proposed version alone, a ruling. It SHALL judge each batch as the accept of the person that its caller names, and give the oldest first. The WebAssembly module SHALL give them as a JSON array, each in the form of an example's `waiting`.

#### Scenario: An example's batches by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the batches that wait, judged as the accept of the example's `accepter`
- **THEN** the batches are the example's `waiting`, in its order

#### Scenario: An example's batches by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the batches that wait, judged as the accept of the example's `accepter`
- **THEN** the module gives the example's `waiting`, in its order

#### Scenario: A batch that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first batch that waits gives `counts` that the judge does not give
- **THEN** the comparison fails, naming the example, `waiting` and the batch

### Requirement: Each build makes the example ledgers' tables

Each example of `examples/` SHALL give the example's rows of each table in both builds of `boom-judge`. Natively, the build SHALL run through boom's store. As WebAssembly, it SHALL run in a JavaScript host whose tables are SQLite in memory. The host gives the module each event in the order of the log, and runs each event's statements before the next event.

#### Scenario: An example replayed by the native judge

- **WHEN** boom's test brings each example's events into a new store as the sync brings another copy's events
- **THEN** the rows of each table of the store are the example's rows of that table

#### Scenario: An example replayed by the WebAssembly judge

- **WHEN** the WebAssembly test creates the module's tables in SQLite in memory, gives each event of an example to the module's materializer with a function that reads those tables, and runs the statements that it gives
- **THEN** the module's read of each table gives the example's rows of that table

#### Scenario: A row that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose table `claims` gives a row with a `standing` that the judge does not make
- **THEN** the comparison fails, naming the example, the table `claims` and the row

### Requirement: The toolchain pins the WebAssembly target and its bindings

The Rust that the tree pins SHALL be installed with the target `wasm32-unknown-unknown`. The wasm-bindgen CLI SHALL be the release that `devenv.nix` pins, which is the version of the crate wasm-bindgen that `Cargo.lock` locks. wasm-opt SHALL be the binaryen release that `devenv.nix` takes from the flake's nixpkgs and asserts. `root:toolchain` SHALL fail where any of these does not hold.

#### Scenario: The toolchain checked

- **WHEN** `root:toolchain` runs in boom's shell
- **THEN** it says that the pinned Rust has the target `wasm32-unknown-unknown`, that wasm-bindgen is the version that `Cargo.lock` locks and that wasm-opt is the binaryen release that `devenv.nix` asserts

### Requirement: The WebAssembly module is built for size

The script that builds the WebAssembly module SHALL build it with cargo's profile `wasm`, which is optimised for size, with link-time optimisation in one codegen unit and its debug data stripped. It SHALL then run the module through wasm-opt for size, which strips its names, its producers and its target features. The module SHALL hold no custom section.

#### Scenario: The module holds no custom section

- **WHEN** `judge:test` builds the WebAssembly module with the script and reads its sections
- **THEN** the module holds no custom section: no debug data, no names, no producers and no target features

#### Scenario: The reader of sections finds a custom section

- **WHEN** the WebAssembly test reads the sections of a module that holds a type section and the custom section `name`
- **THEN** it finds the custom section `name` alone

### Requirement: The judge computes the batches that each accept or reject closed

`boom-judge` SHALL compute from the store's tables alone each batch that a person's counted accept or reject closed. It SHALL group the versions that one act decided as it groups those that wait: an elaboration, a narrative with each version that it includes, a revision with its cause, and each other version alone, a ruling. It SHALL give them by the act's number, the oldest first, and those of one act in the order of the batches that wait.

#### Scenario: A narrative accepted with its claims

- **WHEN** boom's test proposes a narrative that includes two proposed versions, a person accepts the narrative, and the test reads the batches that each accept or reject closed
- **THEN** the judge gives one batch, of the shape `narrative`, headed by the narrative, at the number of the accept

#### Scenario: A revision accepted with its cause

- **WHEN** boom's test proposes a cause and two new versions that name it, a person accepts the cause, and the test reads the closed batches
- **THEN** the judge gives one batch, of the shape `revision`, headed by the cause, at the number of the accept

#### Scenario: Two rulings rejected in one entry

- **WHEN** a person rejects two proposed versions in one entry, and boom's test reads the closed batches
- **THEN** the judge gives two batches of the shape `ruling`, each at the number of the reject, the version proposed first before the other

#### Scenario: Acts that close no batch

- **WHEN** an author withdraws a version, a newer draft supersedes a draft, an accept by a key that the store does not register counts for nothing, and boom's test reads the closed batches
- **THEN** the judge gives no batch for any of them

#### Scenario: An example's closed batches by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the batches that each accept or reject closed
- **THEN** the batches are the example's `closed`, in its order

#### Scenario: An example's closed batches by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the batches that each accept or reject closed
- **THEN** the module gives the example's `closed`, in its order

#### Scenario: A closed batch that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first closed batch gives a `person` that the judge does not give
- **THEN** the comparison fails, naming the example, `closed` and the batch

#### Scenario: An elaboration accepted whole

- **WHEN** three versions of one correlation id wait, a person accepts them in one entry, and boom's test reads the closed batches
- **THEN** the judge gives one batch, of the shape `elaboration`, with the id as `correlation`, at the number of the accept

### Requirement: A closed batch gives its act, its person and its time

Each closed batch SHALL give, in a JSON array of the WebAssembly module too, its `shape`; its head's `claim`, `version`, `kind` and `correlation`, an id or null; its `title`, the head's statement; `act`, `accepted` or `rejected`; `number`, the number of the act's entry; `person`, who signed the act; `at`, the time that the entry holds, in seconds since the Unix epoch; and `reason`, the reason of a reject, null for an accept.

#### Scenario: A rejected ruling as JSON

- **WHEN** a person rejects a proposed version with a reason, and boom's test reads the closed batches as JSON
- **THEN** the batch gives `shape` `ruling`, the version's `claim`, `version` and `kind`, its statement as `title`, `act` `rejected`, the reject's `number`, the person as `person`, the `at` of the reject's signed part and the reject's `reason`

#### Scenario: An accepted ruling as JSON

- **WHEN** a person accepts a proposed version, and boom's test reads the closed batches as JSON
- **THEN** the batch gives `act` `accepted`, the accept's `number`, the person as `person`, the `at` of the accept's signed part and `reason` null

### Requirement: The judge gives a narrative's page

`boom-judge` SHALL give a version of a narrative as its page, from the store's tables alone: its statement as paragraph 0, then each paragraph of its body, by Boom's rule of paragraphs, with its `number`, `kind`, `fingerprint` and `html`, and after each paragraph of the body, in the order of the version's includes, each included claim whose name that paragraph is the first to hold. The others SHALL follow as `unnamed`. Where the tables hold no such version, the judge SHALL give no page.

#### Scenario: The paragraphs of a page

- **WHEN** boom's test proposes a narrative whose body is a heading, a paragraph of text and a list of two items, and reads the judge's page of its version
- **THEN** the page gives the statement as paragraph 0, of the kind `statement`, and four paragraphs, numbered 1 to 4, of the kinds `heading`, `text`, `item` and `item`, each with the fingerprint that `boom show <name>@<version> --json` gives it

#### Scenario: A claim at its paragraph

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose paragraph 2 alone holds the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows paragraph 2, no other paragraph, and is not among `unnamed`

#### Scenario: A claim that two paragraphs name

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose paragraphs 2 and 4 hold the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows paragraph 2 alone

#### Scenario: A claim that no paragraph names

- **WHEN** boom's test proposes a narrative that includes a claim whose name no paragraph holds, and reads the judge's page
- **THEN** the claim follows no paragraph, and `unnamed` gives it

#### Scenario: A claim that the title names

- **WHEN** boom's test proposes a narrative that includes `status-read-from-events`, whose title alone holds the words `status-read-from-events`, and reads the judge's page
- **THEN** the claim follows no paragraph, and `unnamed` gives it

#### Scenario: A version that is no narrative

- **WHEN** boom's test asks the judge for the page of an invariant's version that the tables hold
- **THEN** the judge gives the invariant's page, with paragraph 0 alone and no included claim

#### Scenario: A version that the tables do not hold

- **WHEN** boom's test asks the judge for the page of a version that no claim of the store has
- **THEN** the judge gives no page

#### Scenario: An example's pages by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the judge's page of each version of a narrative that the store holds
- **THEN** the pages are the example's `pages`, in its order

#### Scenario: An example's pages by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the page of each version that the example's `pages` gives
- **THEN** the module gives each page of the example's `pages`, and the example's `pages` names each version of a narrative that its table `versions` holds

#### Scenario: A page that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first page gives a paragraph's `html` that the judge does not give
- **THEN** the comparison fails, naming the example, `pages` and the page

### Requirement: A page's included claim gives its version, kind, statement and status

Each included claim on a narrative's page SHALL give `claim`, its name; `version`, the version that the narrative includes; and that version's `kind`, `statement` and `status`. A page SHALL give its claim's `claim`, `kind` and `version`, then `paragraphs` and `unnamed`. The WebAssembly module SHALL give the page as JSON text of that form, and `null` where the judge gives no page.

#### Scenario: An included claim as JSON

- **WHEN** a narrative includes the accepted invariant `status-read-from-events` at its version `<v>`, and boom's test reads the judge's page as JSON
- **THEN** the claim gives `claim` `status-read-from-events`, `version` `<v>`, `kind` `invariant`, its statement as `statement` and `status` `accepted`

#### Scenario: An included version that a later version superseded

- **WHEN** a narrative includes `status-read-from-events` at its accepted version `<v1>`, a person then accepts the version `<v2>` that amends it, and boom's test reads the judge's page
- **THEN** the claim gives `version` `<v1>` and `status` `superseded`

#### Scenario: No page as JSON

- **WHEN** the WebAssembly test asks the module for the page of a version that no claim of the example `narratives` has
- **THEN** the module gives `null`

### Requirement: The judge writes a paragraph's HTML

The judge SHALL write each paragraph's `html` from its Markdown, CommonMark with tables: each raw HTML of the body as text; each fenced code block whose language is `mermaid` as `<pre class="mermaid">` with its source as text; each image whose address is `blob:sha256-<hex>`, with `<hex>` among the version's images, as `<img>` whose source is the host's image address and `<hex>`, with the image's words as `alt`; and each other image as `[image: <words>]`.

#### Scenario: A script in a paragraph

- **WHEN** the judge writes a paragraph that holds `<script>alert(1)</script>`
- **THEN** its HTML holds the text `&lt;script&gt;alert(1)&lt;/script&gt;` and no `<script>` element

#### Scenario: A diagram in a paragraph

- **WHEN** the judge writes a fenced `mermaid` code block that holds `a --> b`
- **THEN** its HTML is `<pre class="mermaid">` with the text `a --&gt; b`

#### Scenario: An image at the host's address

- **WHEN** a version names the image `<hex>`, the judge writes its paragraph `![The parts](blob:sha256-<hex>)`, and the host's image address is `/drives/d1/files/`
- **THEN** its HTML holds `<img src="/drives/d1/files/<hex>" alt="The parts">`

#### Scenario: An image that the version does not name

- **WHEN** a version's images are empty, and the judge writes its paragraph `![The parts](blob:sha256-<hex>)`
- **THEN** its HTML holds the text `[image: The parts]` and no `<img>` element

#### Scenario: An image of another host

- **WHEN** the judge writes a paragraph that holds `![The parts](https://example.com/parts.svg)`
- **THEN** its HTML holds the text `[image: The parts]` and no URL of `example.com`

### Requirement: The judge gives the page of a version of any claim

`boom-judge` SHALL give a version of any claim as its page, from the store's tables alone: its statement as paragraph 0, then each paragraph of its body, as it gives a narrative's page. The page of a claim that is not a narrative SHALL give no included claim after a paragraph, and `unnamed` empty. The WebAssembly module SHALL give it as it gives a narrative's page.

#### Scenario: The page of an invariant

- **WHEN** boom's test proposes an invariant with no body, and reads the judge's page of its version
- **THEN** the page gives `kind` `invariant` and one paragraph, number 0, of the kind `statement`, with the fingerprint and the words that `boom show <name>@<version> --json` gives it, and `unnamed` empty

#### Scenario: The page of a decision

- **WHEN** boom's test proposes a decision whose body is a heading and two paragraphs of text, and reads the judge's page of its version
- **THEN** the page gives paragraph 0, of the kind `statement`, and paragraphs 1 to 3, of the kinds `heading`, `text` and `text`

#### Scenario: An invariant's page by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `narratives` and asks the module for the page of an invariant's version that it holds
- **THEN** the module gives the page as JSON text, with `kind` `invariant` and paragraph 0 of the kind `statement`

### Requirement: Each paragraph of a page gives its words

Each paragraph of a page SHALL give `words`: its text and its code as a person reads them, each run of white space one space, in which the judge finds a note's selected words. Paragraph 0 SHALL give the statement's words as `words`, and the statement as text in one `<p>` as `html`.

#### Scenario: A paragraph's words

- **WHEN** paragraph 2 of a version's body is `Boom keeps *every*  claim in ` followed by a line break and `` `the log`. ``, and boom's test reads the judge's page
- **THEN** paragraph 2 gives `words` `Boom keeps every claim in the log.`

#### Scenario: The statement's paragraph

- **WHEN** a version's statement is `A record <b>never</b> holds its status.`, and boom's test reads the judge's page
- **THEN** paragraph 0 gives `words` `A record <b>never</b> holds its status.` and `html` `<p>A record &lt;b&gt;never&lt;/b&gt; holds its status.</p>`

### Requirement: The judge computes a person's notes not yet sent

`boom-judge` SHALL compute the notes of a person that are not yet sent from the store's tables alone, in the order written, each with its name, claim, version, paragraph, selected words, words and elaboration. The WebAssembly module SHALL give them as a JSON array in the form of an example's `unsent`.

#### Scenario: An example's notes not yet sent by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the notes not yet sent of the example's `accepter`
- **THEN** the notes are the example's `unsent`, in its order

#### Scenario: An example's notes not yet sent by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the notes not yet sent of the example's `accepter`
- **THEN** the module gives the example's `unsent`, in its order

### Requirement: The judge computes the sends after a position

`boom-judge` SHALL compute each counted send after a given entry from the store's tables alone, the oldest first, each with its entry's number, its person, its time and each note that it names, and the number of the last entry that the tables hold. The WebAssembly module SHALL give the sends after a position as a JSON array in the form of an example's `sends`.

#### Scenario: An example's sends by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the sends after entry 0
- **THEN** the sends are the example's `sends`, in its order

#### Scenario: An example's sends by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for the sends after entry 0
- **THEN** the module gives the example's `sends`, in its order

#### Scenario: A send that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first send names a note that the judge does not give
- **THEN** the comparison fails, naming the example, `sends` and the send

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

### Requirement: A narrative's heading in the book as JSON

Where the outline lists a narrative of the book under a heading, the narrative SHALL give `heading`, the title that it stands under, or `lacks`, the title that its level's template does not have. A narrative listed under none SHALL give neither.

#### Scenario: A heading that one of two levels has

- **WHEN** the outline lists `selling-a-thing` of `till` and `counting-the-stock` of `stock` under Commands, and only the template of `till` has that heading
- **THEN** `selling-a-thing` gives `heading` `Commands`, and `counting-the-stock` gives `lacks` `Commands`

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

The judge SHALL give a note as JSON: `note`, `claim`, `version`, `paragraph`, `fingerprint`; `selected`, with `words`, `before` and `after`, or null; `person`, `words`, `at` and `entry`, the entry that holds it; `elaboration`, or null; `correlation`, or null; `status`, `open` or `answered`; and `answer`, the `version` that answers it and its `words`, or null. `boom show --json` and `boom query --elaboration --json` SHALL give each note in this form.

#### Scenario: An open note as JSON

- **WHEN** ada writes a note on paragraph 0 of `status-read-from-events@<v>` with `--selected "status"`, and boom's test reads the judge's note
- **THEN** it gives `claim` `status-read-from-events`, `version` `<v>`, `paragraph` 0, `selected` with `words` `status`, `person` `ada`, `status` `open` and `answer` null, and `boom show status-read-from-events --json` gives the same note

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

Each batch that waits SHALL give `notes`: each note on its claims that no version answers once each version that the batch takes counts as rejected, in the order written, each in the judge's form of a note. A send back of the batch SHALL name these, and those of each narrative of another batch that it takes. The WebAssembly module SHALL give them with each batch, in the form of an example's `waiting`.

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

### Requirement: The judge writes the signed part of a person's act on a batch

`boom-judge` SHALL write, from the store's tables alone, the signed part of a person's accept, send back or drop of the batch that waits headed by a given version, at a given time, under the newest rule set. An accept SHALL name each proposed version that the batch takes. A send back SHALL reject them naming each note that its reject leaves open, and a drop SHALL reject them with the reason given.

#### Scenario: The accept of a ruling

- **WHEN** boom's test asks the judge for chuck's accept of the ruling `money-has-currency@<v>` at the time `1763424000`
- **THEN** the signed part names the act `accepted`, the time `1763424000`, the newest rule set, the actor chuck and `money-has-currency@<v>` by `name` and `version`

#### Scenario: The accept of a narrative

- **WHEN** a narrative includes the proposed `status-read-from-events@<s>`, and boom's test asks the judge for chuck's accept of the narrative's batch
- **THEN** the signed part names in `versions` the narrative's version, then `status-read-from-events@<s>`

#### Scenario: The send back of a narrative

- **WHEN** chuck wrote notes on paragraphs 2 and 3 of a narrative that waits, and boom's test asks the judge for chuck's send back of its batch
- **THEN** the signed part names the act `rejected`, `round` `send_back`, each proposed version of the batch and the two notes, the note on paragraph 2 first

#### Scenario: The drop of a revision

- **WHEN** boom's test asks the judge for chuck's drop of a revision that waits, with the reason `Not now.`
- **THEN** the signed part names the act `rejected`, `round` `drop`, the reason `Not now.`, each proposed version of the revision and no note

### Requirement: One act answers several batches

`boom-judge` SHALL write one signed part for a person's act on several waiting batches, each given by its head's claim and version, with its shape where two have one head, or an elaboration by its correlation id. It SHALL name each proposed version that they take one time, in the order given, and a send back each note that its reject leaves open. An act on one batch SHALL have the same bytes, asked for alone or in a list of one.

#### Scenario: Two batches accepted at once

- **WHEN** two rulings wait, and boom's test asks the judge for ada's accept of both, signs it one time and commits it
- **THEN** one entry names both versions in the order asked, and both are `accepted`

#### Scenario: Two batches sent back with a note each

- **WHEN** ada wrote a note on each of two rulings that wait, and boom's test asks the judge for ada's send back of both
- **THEN** one signed part says `send_back` and names both versions and both notes

#### Scenario: One batch in either form

- **WHEN** boom's test asks the judge for the accept of one ruling by `claim` and `version`, and again by `batches` with that one batch
- **THEN** both give the same bytes, which name the version by `name` and `version`

#### Scenario: An elaboration's batch by its id

- **WHEN** two versions of the id `run-a` and a ruling wait, and boom's test asks the judge for ada's accept of the batch of `run-a` and of the ruling
- **THEN** one signed part names the two versions, in the order that the batch gives them, and then the ruling's

### Requirement: An act on several batches is written whole or not at all

The judge SHALL judge an accept of several batches whole. Where one of the batches waits no more, or the judge refuses it, the judge SHALL write nothing, and SHALL say why in words that start `the batch of <claim>@<version>`.

#### Scenario: One of two batches answered already

- **WHEN** chuck accepted one of two rulings, and boom's test asks the judge for chuck's accept, send back and drop of both
- **THEN** the judge refuses each, saying that the batch of the accepted version waits no more, as it is accepted, and the other ruling waits as before

#### Scenario: A batch that needs the others

- **WHEN** a relationship and its two contexts wait, and boom's test asks the judge for one accept of the three, the relationship first
- **THEN** the judge writes it, though it refuses the accept of the relationship alone

### Requirement: An act answers one version of a batch alone

`boom-judge` SHALL write a person's act on one waiting version, or on several, each named alone by its claim and version, whatever batch it waits in, beside whole batches or not. An accept of a narrative SHALL take each proposed version that it includes. A drop, and a send back of a narrative, SHALL take the version alone. The other versions of the batch SHALL go on waiting.

#### Scenario: One, some and all of five

- **WHEN** five versions of the id `run-a` wait, a narrative that includes two of them among them, and boom's test asks the judge for ada's accept, send back and drop of one rule alone, of two rules, each alone, and of the whole batch by its id
- **THEN** the signed parts name one version, two versions and all five

#### Scenario: The batch's head alone

- **WHEN** the narrative heads that batch, and boom's test asks for the accept of its claim and version, and again for the accept of it alone
- **THEN** the first names all five versions, and the second the narrative and its two rules

#### Scenario: A rule sent back

- **WHEN** boom's test asks for the send back of a rule that the narrative includes, alone, and for its drop
- **THEN** the send back names the rule and then the narrative, and the drop names the rule alone

#### Scenario: A version alone that waits no more

- **WHEN** ada accepted one of the five, and boom's test asks for the drop of that version alone
- **THEN** the judge refuses it, saying that its batch waits no more, as it is accepted

#### Scenario: Two narratives that share a rule

- **WHEN** two waiting narratives include one rule, and boom's test asks for the send back of the rule alone
- **THEN** the send back names the rule and then both narratives

#### Scenario: A version alone and by its batch

- **WHEN** boom's test asks for one act on a version alone and on the whole batch that holds it
- **THEN** the signed part names each version one time

#### Scenario: A narrative that the person had not read

- **WHEN** a narrative that includes the rule was proposed after the entry `fixed`, and boom's test asks for the send back of the rule alone
- **THEN** the judge refuses it, naming the narrative

### Requirement: A send back takes each waiting narrative of what it rejects

A send back SHALL take, after the versions of each batch and each version alone that it answers, each other waiting narrative that includes one of them, in the order proposed, whatever batch the narrative waits in, and SHALL name its open notes. Its signed part SHALL have the same bytes as that of `boom reject --send-back` of the same versions, read up to the same entry.

#### Scenario: A whole batch and a narrative of another

- **WHEN** a narrative of `run-b`, with a note, includes a version of the batch of `run-a`, and boom's test asks the module's `act` for ada's send back of `run-a`, and then runs `boom reject` with `--send-back` on the versions of `run-a`
- **THEN** both signed parts are the same bytes, which name the versions of `run-a`, the narrative and its note

#### Scenario: A narrative newer than its reader

- **WHEN** a narrative that includes a version of `run-a` was proposed after the entry `fixed`, and boom's test asks for the send back of a ruling and of `run-a`
- **THEN** the judge refuses it, naming the batch of `run-a` and the narrative

### Requirement: A correlation id names what is left of an elaboration

Where one version alone of a correlation id waits, an act that names the id SHALL take that version, with what goes with it as if it were named alone. Where none waits, the judge SHALL refuse the act, saying that no proposed version carries the id.

#### Scenario: One version left

- **WHEN** ada accepted four of the five versions of `run-a`, and boom's test asks for the accept, the send back and the drop of `run-a`
- **THEN** each names the one version left

### Requirement: An accept of an elaboration leaves out a narrative with a closed rule

Where a narrative of an elaboration's batch includes a rejected, withdrawn, superseded or deprecated version, the accept of the batch SHALL leave waiting the narrative and each version of another origin that only such narratives include, and take the others. The batch SHALL give each and why in `remains`, and `refused` null. A send back and a drop of the batch SHALL take them too. Where each version of the id is such a narrative, Boom SHALL refuse the accept, naming the closed versions.

#### Scenario: The accept of the rest after a drop

- **WHEN** ada dropped one of five versions, which the batch's narrative includes, and boom's test asks for the accept of the batch
- **THEN** the signed part names the three other versions, and `remains` names the narrative and says that the dropped version is rejected

#### Scenario: A rule that only the narrative brought

- **WHEN** the narrative left waiting also includes two waiting versions of `run-b`, one of which another narrative of the batch includes, and boom's test asks for the accept of the batch
- **THEN** the signed part names that one, and `remains` names the other and says that the narrative includes it

### Requirement: An accept of a version alone names what it rests on

Where an accept takes a version named alone whose source or cause still waits, and does not take that one, the judge SHALL refuse it before it gives anything to sign. The refusal SHALL name each such version, with those that they rest on in turn, and SHALL say to accept them with it. A batch named whole SHALL be judged as before.

#### Scenario: A rule that rests on another

- **WHEN** `prices-in-cents@<p>` names `money-has-currency@<m>` as its source, both wait, and boom's test asks for the accept of `prices-in-cents@<p>` alone
- **THEN** the judge refuses it with `prices-in-cents@<p> rests on money-has-currency@<m>, which still waits: accept money-has-currency@<m> with it`, and writes the accept of both, each alone

#### Scenario: A chain

- **WHEN** a third version names `prices-in-cents@<p>` as its cause, and boom's test asks for its accept alone
- **THEN** one refusal names both versions to take with it

### Requirement: A refusal offers no version that Boom refuses too

Where Boom refuses the accept of a waiting source or cause too, the refusal of the version that rests on it SHALL NOT say to accept the two together. It SHALL say why Boom refuses that one, and that the accept goes through once it is accepted, sent back or dropped.

#### Scenario: The person's own proposal

- **WHEN** ada proposed `money-has-currency@<m>` with her key, a waiting version names it as its source, and boom's test asks for ada's accept of that version alone
- **THEN** the refusal says that no one accepts their own proposal, and what the accept waits for

#### Scenario: A source on an old base

- **WHEN** the source amends a version that is no longer the accepted one
- **THEN** the refusal names the accepted version, and once ada drops the source the accept goes through

### Requirement: An accept says which closed version it rests on

For each source and cause of a version that an accept takes, at a version that is rejected or withdrawn, or at a draft that a newer one replaced, the judge SHALL give, beside the signed part, both versions, the status, and the version of that claim that waits, else the accepted one. The accept SHALL go through. An accepted version that a later one took the place of SHALL NOT be named.

#### Scenario: A source sent back while its next version waits

- **WHEN** ada sent `money-has-currency@<m>` back, `<n>` amends it and waits, and boom's test asks for the accept of `prices-in-cents@<p>`, whose source is `<m>`
- **THEN** the judge says `prices-in-cents@<p> rests on money-has-currency@<m>, which is rejected; money-has-currency@<n> waits`

### Requirement: The judge writes the signed part of a person's act on an intent

`boom-judge` SHALL write, from the store's tables alone, the signed part of a person's accept, reject or split of a version of an intent that waits, and of their mark done, reopen or cancel of an intent by its words, at a given time, under the newest rule set. A split SHALL make the two intents given, each a first version with no body, split from the version answered.

#### Scenario: An act that the log holds already

- **WHEN** ada marked `orders-ship-in-a-day` done, and boom's test asks the judge for the same mark done of ada's
- **THEN** the judge gives no signed part, and names the entry that the act repeats

#### Scenario: Another split of a version that a split answered

- **WHEN** ada split `checkout-in-under-a-minute@<v>` into two intents, and boom's test asks the judge for ada's split of the same version into two other intents
- **THEN** the judge refuses it, saying that the version is `rejected` and waits on no answer

### Requirement: The judge writes a person's own new intent

`boom-judge` SHALL write, from the store's tables alone, the signed part of the first version of a person's new intent, byte for byte what `boom intent propose --key` gives their key for the same name, subject, body, person, time and place read. It SHALL refuse, in the words of the command, a name that an intent holds with other words, a name that is not kebab case, a subject that is empty or of two lines, and a body over 256 KiB.

#### Scenario: The bytes of a new intent are the command's

- **WHEN** boom's test runs `boom intent propose` with ada's key on the example `intents`, with a body, with an empty one and with none, and asks the judge for the same intent
- **THEN** the judge's `signed` is the key's bytes, and its `signed_data` the bytes that a signature signs over them

#### Scenario: A new intent signed

- **WHEN** ada's key signs the judge's bytes, and the sync brings the event
- **THEN** the entry counts, and the intent is `in_progress`

#### Scenario: A new intent that is refused

- **WHEN** boom's test asks the judge, and the command, for a new intent by the name `orders-ship-in-a-day` with other words, by the name `Refunds_Fast`, with an empty subject, with a subject of two lines, and with a body of 262 145 bytes
- **THEN** each refuses it with the same words, and no key is asked to sign

### Requirement: The judge names a new intent from its subject

Where a new intent is asked for with no name, the judge SHALL make one from the subject: its first words in kebab case, eight words and 60 characters at most, or `intent` where no word fits a name. Where an intent holds that name, whatever its state, the judge SHALL add the first free number from 2.

#### Scenario: A second intent of one name

- **WHEN** an intent holds the name `each-order-ships-within-a-day`, and ada's new intent is asked for with the subject `Each order ships: within a day!`
- **THEN** its name is `each-order-ships-within-a-day-2`

### Requirement: The same words open the intent that stands

Where the words, or the version that waits, of an intent that is `proposed` or `in_progress` have the subject of a new intent, spaces and case apart, the judge SHALL name that intent, the version and its state, and give nothing to sign, whatever name and body were asked for. An intent in another state SHALL not stand in the way.

#### Scenario: The subject of an intent that waits

- **WHEN** `returns-within-a-month` waits, and ada's new intent has its subject in other case and with other spaces
- **THEN** the judge gives `returns-within-a-month`, its version and `proposed`, and no signed part

#### Scenario: The subject of an intent that is done

- **WHEN** `orders-ship-in-a-day` is `done`, and ada's new intent has its subject
- **THEN** the judge gives a signed part of a new intent

### Requirement: An accept of an intent holds what it starts as asked

Where a person's accept of an intent's version is asked for with `starts`, 64 lowercase hexadecimal characters, the signed part that the judge writes SHALL hold `starts` as given, right after `answer`. The judge SHALL refuse a `starts` of another form, and one with any other act.

#### Scenario: One yes to two intents

- **WHEN** boom's test asks the judge for ada's accept of each of two intents that wait, each with the same `starts`, and ada's key signs each
- **THEN** each signed part holds that `starts` and is otherwise the accept without it, both entries count, and both intents are `in_progress`

### Requirement: What an accept starts changes no judgment

The judge SHALL count an accept of an intent's version that holds `starts` wherever it counts the same accept without it, under the same rule set, whatever `starts` holds. Boom SHALL refuse to commit an answer whose `starts` is no digest or stands beside another answer than `accept`, with no part of the value in the refusal.

#### Scenario: A digest changed after the signature

- **WHEN** the sync brings ada's accept with its `starts` taken out, or changed, after ada's key signed it
- **THEN** the entry counts for nothing, as its signature does not verify, and the intent stays `proposed`

#### Scenario: Words in place of the digest

- **WHEN** ada's key signed an accept whose `starts` is `a faster checkout`
- **THEN** boom refuses to commit it, and where the sync brings it, the entry counts and the intent is `in_progress`

### Requirement: The commands of an intent write their acts through the judge

`boom intent accept`, `reject`, `split`, `done`, `reopen` and `cancel` SHALL write their acts through the judge's function, so one act has one signed part, and one refusal, at a terminal and on a page.

#### Scenario: The judge's bytes are the command's

- **WHEN** boom's test brings the example `intents` into a store, runs the command of each of its acts on an intent with a key that keeps the bytes it is asked to sign and signs none, and asks the judge for the same act from the same store
- **THEN** for each of the six acts, the judge's `signed` is the key's bytes, byte for byte, and its `signed_data` is the bytes that a signature signs over them

#### Scenario: An act that the state of an intent does not allow

- **WHEN** boom's test asks the judge, and the command, for each case of its table: an accept of an intent or a version that the store does not hold, a reject and a split of an accepted version, a split into a name that an intent holds and into one name twice, a mark done of a proposed intent, a reopen of a canceled one, a cancel of a done one, and a mark done of words that are not the intent's
- **THEN** each refuses it with the same words, and no key is asked to sign

### Requirement: The signed part names what its signer had read

The signed part that the judge writes for a person's act SHALL name `read_up_to`, the number of the newest event that the host's store had fixed, which its caller gives, with the tree's head there, and `signers_last_act`, the act hash of the person's last signed act that the tables hold, or null where they hold none.

#### Scenario: An accept read up to the log's last entry

- **WHEN** chuck's registration is the store's entry 1, the store holds 4 entries, and boom's test asks the judge for chuck's accept of a ruling, read up to entry 4
- **THEN** the signed part names `read_up_to` with the number 4 and the tree's head at entry 4, and `signers_last_act` the act hash of entry 1

#### Scenario: An accept read up to an earlier entry

- **WHEN** the same test asks the judge for the same accept, read up to entry 3
- **THEN** the signed part names `read_up_to` with the number 3 and the tree's head at entry 3

### Requirement: The judge writes no act on what its signer had not read

The judge SHALL give no signed part of an act on a version, a claim's, a batch's or an intent's, that was proposed after the entry that the act names as `read_up_to`, naming the version and both entries. It SHALL give none of a mark done, a reopen or a cancel of an intent that another person moved after that entry, naming the person and both entries. This SHALL hold an act where it is written alone: an entry that the log holds SHALL count as it did.

#### Scenario: An act on a version proposed after the entry read

- **WHEN** boom's test asks the judge for each act of the example `intents` on a version that an entry after 6 proposed, read up to entry 6
- **THEN** the judge refuses each, saying that the version was proposed after the last entry that its signer had read

#### Scenario: A reopen of an earlier life of an intent

- **WHEN** ada marked an intent done in entry 4, bo reopened it in entry 5 and marked it done in entry 6, and ada's reopen is asked for, read up to entry 4
- **THEN** the judge refuses it, saying that bo moved the intent by entry 6 and that ada had read up to entry 4

### Requirement: The judge gives nothing to sign from stopped tables

Where an event stopped the tables, the judge SHALL give no signed part and no bytes to sign, saying that the tables are stale and naming the event. The module's `act` SHALL take the event as `stopped`, the object that the module's `stopped` gives of it, or null, since the host alone knows it.

#### Scenario: An act from stopped tables

- **WHEN** the WebAssembly test asks the module for each act of the example `intents`, with `stopped` `{"number": 16, "event": "v7.RepositorySet"}`
- **THEN** each call throws, and its message says that the tables stop before entry 16

#### Scenario: An act from tables that a rule set stopped

- **WHEN** the WebAssembly test asks the module for an act of the example `intents`, with the `stopped` that the module gives of the example `stopped-by-rule-set`
- **THEN** the call throws the `words` of that `stopped`

### Requirement: The judge's signed part counts once its person signs it

The judge SHALL judge the signed part that it writes as the act of a key that the person holds. An entry that holds that signed part as written, signed by a key that the person holds with the person present, SHALL count, and SHALL close the batch.

#### Scenario: A security key signs the judge's accept

- **WHEN** boom's test asks the judge for chuck's accept of a ruling, read up to the log's last entry, and commits an entry that holds the signed part as written, signed by chuck's security key
- **THEN** the entry counts, the ruling's version is `accepted`, and the batch waits no more

#### Scenario: A passkey signs the judge's send back

- **WHEN** bo is registered with a passkey's key, and boom's test asks the judge for bo's send back of a narrative's batch, and commits an entry that holds the signed part as written, signed by bo's passkey
- **THEN** the entry counts, and the narrative's version is `rejected`

#### Scenario: A key that an owner added signs the judge's accept

- **WHEN** bo is registered with a security key, chuck added bo's passkey's key to bo and removed bo's security key, and boom's test asks the judge for bo's accept of a ruling and commits an entry that holds the signed part as written, signed by bo's passkey
- **THEN** the entry counts, and the ruling's version is `accepted`

### Requirement: The judge refuses an act that would count for nothing

The judge SHALL refuse, saying why, an act on a batch where no batch that waits is headed by the version given, the accept of a batch whose accept Boom refuses, an act of a person that the store does not register, and an act read up to an entry at which the store's tree holds no head.

#### Scenario: A batch that waits no more

- **WHEN** chuck accepted the ruling `money-has-currency@<v>`, and boom's test asks the judge for chuck's drop of its batch
- **THEN** the judge refuses it, saying that the batch of `money-has-currency@<v>` waits no more

#### Scenario: The accept of a refused batch

- **WHEN** a narrative that includes a rejected version waits, and boom's test asks the judge for chuck's accept of its batch
- **THEN** the judge refuses it with the words of the batch's `refused`

#### Scenario: A person that the store does not register

- **WHEN** boom's test asks the judge for bo's accept of a ruling, and the store registers no person bo
- **THEN** the judge refuses it, saying that no person bo is registered

#### Scenario: An entry at which the tree holds no head

- **WHEN** the store holds 4 entries, and boom's test asks the judge for chuck's accept of a ruling, read up to entry 9
- **THEN** the judge refuses it, saying that the store's tree holds no head at entry 9

### Requirement: The judge gives the bytes that a signature signs over the signed part

Beside each signed part that it writes, the judge SHALL give the bytes that OpenSSH's signature format signs over it in the namespace `boom` with SHA-512: the bytes of `SSHSIG`, the namespace, the reserved field, the hash's name and the signed part's hash. They SHALL be the challenge of a passkey's signature of the act.

#### Scenario: A passkey signs the judge's bytes

- **WHEN** bo is registered with a passkey's key, boom's test asks the judge for bo's accept of a ruling, and bo's passkey signs it as a browser does, with the judge's bytes as the challenge of its client data
- **THEN** the signature verifies over the judge's signed part by bo's key, and an entry that holds them counts

### Requirement: The module gives a person's act as JSON text

The WebAssembly module SHALL export `act`, which takes the act asked as JSON text, `act` (`accept`, `send_back` or `drop`), `claim` and `version` of the batch's head, `person`, `at`, `fixed` and an optional `reason`, and the host's read function. It SHALL give JSON text of `signed`, the signed part, and `signed_data`, the base64url of the judge's bytes with no padding.

#### Scenario: The bytes of an act from the module

- **WHEN** the WebAssembly test replays the example `claims` into SQLite in memory and asks the module for the accept of its first batch that waits
- **THEN** `signed_data` decodes from base64url to bytes that begin with `SSHSIG` and end with the SHA-512 of `signed`

### Requirement: The module takes one act on several batches

The module's `act` SHALL take an act on several batches as JSON text of `act`, `batches`, `person`, `at`, `fixed` and an optional `reason`. `batches` SHALL be an array that gives, in place of `claim` and `version`, the `claim`, the `version` and an optional `shape` of each batch's head, or the `correlation` alone of an elaboration's batch. An act on one batch SHALL take `correlation` in the same way. It SHALL give `signed` and `signed_data` as for an act on one batch.

#### Scenario: Two batches in one act from the module

- **WHEN** the WebAssembly test replays the example `several-batches` and asks the module for the accept and the send back of its two batches that wait
- **THEN** each gives one signed part that names the versions of both, and the send back names the note on each

#### Scenario: An act on several batches that one refuses

- **WHEN** the WebAssembly test gives the module's `act`, after the example `narratives`, an accept of a ruling that waits with a closed batch, and one of the ruling with the batch that Boom refuses
- **THEN** each call throws, and its message starts with the batch that refuses the act, and says why

#### Scenario: An elaboration's batch from the module

- **WHEN** the WebAssembly test replays the example `correlation-ids` and asks the module for the accept of the batch of an id that two versions wait under
- **THEN** `signed` names both versions, and an id with no such batch throws, and the message names the id

### Requirement: The module takes a version alone

The module's `act` SHALL take `alone`, true or false, beside `claim` and `version`, at the top of an act on one batch and in each member of `batches`. True SHALL name that one version, whatever batch it waits in; false, or none, SHALL name the batch that the version heads. The module SHALL refuse `alone` true beside `shape` or `correlation`.

Two versions of an elaboration's batch in one act, each alone:

```json
{
  "act": "accept",
  "batches": [
    { "claim": "money-has-currency", "version": "c9eb54c4520d", "alone": true },
    { "claim": "prices-in-cents", "version": "404333dfae74", "alone": true }
  ],
  "person": "ada",
  "at": 1763424000,
  "fixed": 16
}
```

#### Scenario: A rule of an elaboration from the module

- **WHEN** the WebAssembly test replays the example `correlation-ids` and asks the module for the accept, the drop and the send back of the rule that its elaboration's narrative includes, with `alone` true
- **THEN** the accept and the drop name the rule alone, and the send back names the rule and the narrative

#### Scenario: Alone beside an id

- **WHEN** the same test gives `alone` true with the elaboration's `correlation`
- **THEN** the call throws, saying how a version alone is named

### Requirement: The module says what an act takes and what goes on waiting

For an act on batches, the module's `act` SHALL give, beside `signed` and `signed_data`: `takes`, each version of `signed` in its order, with `claim`, `version`, `kind`, `why` the act takes it, null where the person named it, and `notes`, those that a send back names on it; `remains`, each version that goes on waiting though the act touches it, with `why`; and `rests_on_closed`, each closed source or cause of an accepted version, with its `words`. An act on an intent SHALL give neither.

#### Scenario: A rule's narrative from the module

- **WHEN** the WebAssembly test asks the module, after the example `correlation-ids`, for the accept of the narrative and for the send back and the drop of its rule, each alone
- **THEN** `takes` says that the narrative includes the rule, that the narrative goes back with it, with the narrative's open note, and `remains` of the drop names the narrative

### Requirement: The module takes a person's act on an intent

The module's `act` SHALL take an act on an intent as JSON text of `act` (`accept`, `reject`, `split`, `done`, `reopen` or `cancel`), `intent`, the intent's name in place of `claim`, `version`, `person`, `at`, `fixed` and, for a split, `into`, the two intents that it makes, each its `name` and its `subject`. An accept MAY give `starts`, the digest of what it starts. It SHALL give `signed` and `signed_data` as for an act on a batch.

#### Scenario: The acts on an intent from the module

- **WHEN** the WebAssembly test replays the example `intents` and asks the module for each of its acts on an intent
- **THEN** the module gives each act's `signed` and `signed_data` as the example holds them

### Requirement: The module takes a person's new intent

The module's `act` SHALL take a new intent as JSON text of `act` `propose`, `subject`, `person`, `at`, `fixed` and an optional `intent`, its name, and `body`, its text. It SHALL give `signed` and `signed_data`, with the name as `intent`, the `version` and the body's fingerprint as `body`, or null. Where an intent stands with the same words, it SHALL give `stands` alone: its `intent`, `version` and `state`. It SHALL refuse any other field, naming it.

#### Scenario: A new intent from the module

- **WHEN** the WebAssembly test asks the module, after the example `intents`, for a new intent with a body and no name
- **THEN** the module gives its signed part, the name made from its subject, and the SHA-256 of the body

#### Scenario: An intent that stands

- **WHEN** the WebAssembly test asks for the subject of the intent that waits in the example
- **THEN** the module gives `stands`, with that intent's name, version and state, and nothing to sign

### Requirement: The module refuses an act that it does not read

The module's `act` SHALL throw an `Error` that says why where its text is not JSON, is not an object, lacks a field, holds a field of another form, names another act, gives a time or an entry that is not a whole number from 0 to 2^53 − 1, gives a reason with an accept, gives `into` with an act on an intent that is no split, gives `starts` with one that is no accept or in a form that is no digest, or repeats an act that the log holds, and with the judge's words where the judge refuses the act.

#### Scenario: Each refusal of an act

- **WHEN** the WebAssembly test gives the module's `act`, after the example `narratives`, each case of its table, one case for each kind of refusal: text that is not JSON, not an object, the lack of each field, a field of another form, another act, a time and an entry that are not whole numbers, a reason with an accept, a batch that waits no more, the accept of a refused batch, an unregistered person and an entry with no head
- **THEN** each call throws, and its message is the case's snapshot, which says why

#### Scenario: Each refusal of an act on an intent

- **WHEN** the WebAssembly test gives the module's `act`, after the example `intents`, each case of its table: an act with no `intent`, another act, `into` with an accept, a split with no `into`, a `reason`, a mark done of a proposed intent, a `starts` that is no digest, and a `starts` with a reject
- **THEN** each call throws, and its message is the case's snapshot, which says why

### Requirement: The module refuses an act or a note that holds a secret

The module's `act` and `note` SHALL refuse, before any other look at what is asked, a text of it that holds a secret's form, but for a `correlation`. The look SHALL be the one that the machine's check of a new entry calls, by weir's forms alone. The module SHALL give no way past it: as at the machine, the writer shortens an example or takes the secret out.

#### Scenario: A secret in each field of words

- **WHEN** the WebAssembly test gives a token, a run of 40 mixed characters and a private key in the subject, the body and the name of a new intent, in a subject and a name of a split, in the reason of a send back and of a drop of two batches, and in the words and the selected words of a note
- **THEN** each call throws, and gives nothing to sign

#### Scenario: The machine and the module take the same words

- **WHEN** boom's test gives a token, a mixed run, a path, a branch's name, a digest and a shortened token in the subject and in the body of a new intent, to the judge's `act` and to `boom intent propose --key`
- **THEN** both refuse the first two for a secret, and both take each other one

### Requirement: The refusal for a secret names its place

The `Error` of an act or a note that holds a secret, and no other `Error` of the module, SHALL have `secret`: `field`, the JSON Pointer in what was asked, `line`, from 1, `from` and `to`, the letters of the field's text that hold it, as JavaScript's `slice` counts them, and `form`, the form's name. The letters SHALL take in each whole word that holds a part of the secret. No part of the value SHALL stand in the `Error`.

#### Scenario: The letters of a secret

- **WHEN** the WebAssembly test gives a secret of each form on the second line of a field, behind letters of two UTF-16 units
- **THEN** `secret` names the field, line 2 and the form, `slice` of the field's text by `from` and `to` is the secret, and no eight letters of the secret stand in the `Error`

#### Scenario: Another refusal

- **WHEN** the WebAssembly test asks for an act on a batch that waits no more
- **THEN** the `Error` has no `secret`

### Requirement: Each build gives each example's acts

Each build of `boom-judge` SHALL give, for each act of an example's `acts`, asked as its `asked` gives it, the example's `signed` and `signed_data`, and, for the `signed` of an act on a batch, the example's `authors`.

#### Scenario: An example's acts by the native judge

- **WHEN** boom's test brings each example's events into a new store and asks the judge for each act of the example's `acts`, and for the authors of its `signed`
- **THEN** the judge gives each act's `signed`, `signed_data` and `authors`, in the order of `acts`

#### Scenario: An example's acts by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for each act of the example's `acts`, and for the authors of its `signed`
- **THEN** the module gives each act's `signed`, `signed_data` and `authors`, in the order of `acts`

#### Scenario: An act that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose first act gives a `signed` that the judge does not give
- **THEN** the comparison fails, naming the example, `acts` and the act

#### Scenario: Authors that the WebAssembly judge does not give

- **WHEN** the WebAssembly test compares a replay with an example whose first act gives `authors` with `by_author` true where the judge gives false
- **THEN** the comparison fails, naming the example, `acts` and the act

### Requirement: The judge gives the author of each version that a person's act names

`boom-judge` SHALL give, from the store's tables alone, for the signed part of a person's accept or reject as written: the person who acts, each version that it names, in its order, with its author, a person or an agent in the form of an entry's actor, and `by_author`, true where the person is the author of a version that it names, so a caller refuses an act by the version's author with no copy of the judge.

#### Scenario: The accept of an agent's ruling

- **WHEN** an agent proposed the ruling `money-has-currency@<v>` with the provenance `run-1`, and boom's test asks the judge for the authors of chuck's accept of it, as the judge wrote it
- **THEN** the judge gives the person chuck, `money-has-currency@<v>` with the author `{"agent":{"provenance":"run-1"}}`, and `by_author` false

#### Scenario: The send back of a narrative's batch

- **WHEN** an agent proposed a narrative that includes the proposed `status-read-from-events@<s>`, and boom's test asks the judge for the authors of chuck's send back of its batch
- **THEN** the judge gives the narrative's version, then `status-read-from-events@<s>`, each with the agent as its author, and `by_author` false

#### Scenario: The drop of a person's own proposal

- **WHEN** chuck proposed the ruling `money-has-currency@<v>` with chuck's key, and boom's test asks the judge for the authors of chuck's drop of its batch
- **THEN** the judge gives `money-has-currency@<v>` with the author `{"person":"chuck"}`, and `by_author` true

### Requirement: The judge refuses a signed part whose authors it does not give

The judge SHALL refuse, saying why, to give the authors of a signed part that is not an entry that boom reads, of an act that is neither `accepted` nor `rejected`, whose actor is no person, or that names a version that the store's tables do not hold.

#### Scenario: A version that the tables do not hold

- **WHEN** boom's test asks the judge for the authors of chuck's accept of `money-has-currency@000000000000`, and the tables hold no such version
- **THEN** the judge refuses, saying that the log holds no `money-has-currency@000000000000`

#### Scenario: A signed part of another act

- **WHEN** boom's test asks the judge for the authors of the signed part of chuck's note
- **THEN** the judge refuses, saying that only an accept or a reject names the versions that it answers

### Requirement: The module gives the authors of a person's act as JSON text

The WebAssembly module SHALL export `authors`, which takes the signed part of a person's accept or reject as written, and the host's read function, and gives JSON text of `person`, `versions`, each with its `claim`, `version` and `author`, and `by_author`. It SHALL throw an `Error` with the judge's words where the judge refuses.

#### Scenario: The authors of an act from the module

- **WHEN** the WebAssembly test replays the example `claims` into SQLite in memory, and gives the module's `authors` the `signed` of its first act
- **THEN** it gives JSON text of the person `ada`, the version of the batch's head with its agent as author, and `by_author` false

#### Scenario: Each refusal of the authors of an act

- **WHEN** the WebAssembly test gives the module's `authors`, after the example `claims`, each case of its table, one case for each kind of refusal: text that is not an entry, a note's signed part, a signed part whose actor is an agent and an accept of a version that the tables do not hold
- **THEN** each call throws, and its message is the case's snapshot, which says why

### Requirement: The judge gives each level with the claims that bind it

`boom-judge` SHALL give the levels of the store's tables alone: the whole system, then each repository that an owner registered or that a version or a context names, by name, each followed by each context of that repository, by name. Each level SHALL give the accepted and the proposed versions of each invariant, decision, assumption and term that bind it, and no claim of another kind.

#### Scenario: Three levels

- **WHEN** boom's test registers `shop`, and ada accepts the invariant `a-store-keeps-one-log` with no repository, the decision `money-is-an-integer` of `shop`, the context `billing` with the glob `shop:src/billing/**`, and the invariant `invoices-never-change` with `--context billing`, and the test reads the judge's levels
- **THEN** the levels are `system`, `shop` and `shop/billing`, in that order; `system` gives `a-store-keeps-one-log`, `shop` gives `money-is-an-integer`, and `shop/billing` gives `invoices-never-change`, and no other level gives it

#### Scenario: A registered repository with no claim

- **WHEN** an owner registers the repository `till`, no version and no context names it, and boom's test reads the judge's levels
- **THEN** the levels give `till`, with no accepted and no proposed version

#### Scenario: A proposed version apart

- **WHEN** ada accepts the invariant `amounts-in-cents` of `shop`, an agent proposes its next version, and boom's test reads the judge's levels
- **THEN** the level `shop` gives the accepted version in `accepted` and the next version in `proposed`

#### Scenario: No claim of another kind

- **WHEN** a store holds a narrative, an outline and a context, each accepted, and boom's test reads the judge's levels
- **THEN** no level gives the narrative, the outline or the context among its claims, and the context is a level of its own

#### Scenario: An example's levels by the native judge

- **WHEN** boom's test brings each example's events into a new store and reads the judge's levels
- **THEN** the levels are the example's `levels`

### Requirement: The judge places a version at each level that it binds

The judge SHALL place a version at each repository that it names, and at each context that it names, under each repository of that context. It SHALL place a version that names no repository and no context, or names only contexts of no repository, at the whole system. A context's repositories SHALL be those of its accepted version, or of its newest version where none is accepted.

#### Scenario: A claim that binds two repositories

- **WHEN** ada accepts the decision `prices-are-shown-with-tax` of `shop` and `till`, and boom's test reads the judge's levels
- **THEN** the levels `shop` and `till` each give the decision, and `system` does not

#### Scenario: A context of two repositories

- **WHEN** ada accepts the context `ledger` with the globs `shop:src/ledger/**` and `till:src/ledger/**`, and the invariant `entries-balance` with `--context ledger`, and boom's test reads the judge's levels
- **THEN** the levels `shop/ledger` and `till/ledger` each give `entries-balance`, and neither `shop` nor `till` gives it

#### Scenario: A version of a repository and a context

- **WHEN** ada accepts the invariant `refunds-name-their-payment` with `--repository shop` and `--context billing`, and boom's test reads the judge's levels
- **THEN** the levels `shop` and `shop/billing` each give it

### Requirement: A level as JSON

The judge SHALL give a level as JSON: `level`, which is `system`, `<repository>` or `<repository>/<context>`; `repository`, or null; `context`, with its `name`, its shown `version`, its `status`, its `statement` and the `globs` of its accepted version, or null; and `accepted` and `proposed`, each a list of claims in the order of the claims' names. Each claim SHALL give `claim`, `kind`, `version`, `statement`, `narratives` and `open_notes`.

#### Scenario: The whole system as JSON

- **WHEN** boom's test reads the judge's levels as JSON on a store that holds the invariant `a-store-keeps-one-log` of the whole system
- **THEN** the first level gives `level` `system`, `repository` null and `context` null, and its `accepted` gives `a-store-keeps-one-log` with its `kind` `invariant`, its version and its statement

#### Scenario: A context's level as JSON

- **WHEN** ada accepts the context `billing` of `shop`, whose statement is `Billing issues the invoices.` and whose glob is `shop:src/billing/**`, and boom's test reads the judge's levels as JSON
- **THEN** the level `shop/billing` gives `repository` `shop`, and `context` gives the name `billing`, its version, the status `accepted`, its statement and the globs `["shop:src/billing/**"]`

### Requirement: A level's claim gives the narratives that include it and its open notes

Each claim of a level SHALL give `narratives`: by name, each narrative of the design book whose version there includes a version of the claim. It SHALL give `open_notes`: the count of the notes on any version of the claim that no version answers.

#### Scenario: A claim that a narrative includes

- **WHEN** ada accepts the narrative `boom-end-to-end`, which includes `a-store-keeps-one-log`, and the invariant `persons-sign-their-acts`, which no narrative includes, and boom's test reads the judge's levels
- **THEN** `a-store-keeps-one-log` gives `narratives` `["boom-end-to-end"]`, and `persons-sign-their-acts` gives `narratives` `[]`

#### Scenario: A claim's open notes

- **WHEN** ada writes a note on the statement of the accepted decision `money-is-an-integer`, and no version answers it, and boom's test reads the judge's levels
- **THEN** the decision gives `open_notes` 1, and once ada accepts a next version that answers the note, it gives `open_notes` 0

### Requirement: The WebAssembly module gives the levels

The WebAssembly module SHALL export `levels`, which reads the tables through the host's function and gives the judge's levels as JSON text, in the form of an example's `levels`. It SHALL throw an `Error` that says why where the host's read throws.

#### Scenario: An example's levels by the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory and asks the module for its levels
- **THEN** the module gives the example's `levels`

#### Scenario: Levels that the WebAssembly judge does not make

- **WHEN** the WebAssembly test compares a replay with an example whose `levels` gives a claim an `open_notes` that the judge does not give
- **THEN** the comparison fails, naming the example and `levels`

#### Scenario: A read that fails

- **WHEN** boom's judge's test gives the host's levels a read that fails with the words `no such table: claims`
- **THEN** the judge does not run, and its words hold `no such table: claims`

### Requirement: The flake gives the WebAssembly module at boom's revision

boom's flake SHALL give, for each system that it gives, the package `boom-judge-wasm`: the WebAssembly module of `boom-judge` and its bindings for a JavaScript host, built from the flake's own tree at the `boom` package's revision, and giving no `version`. Its build SHALL run the script that `judge:test` builds the module with, its wasm-bindgen CLI SHALL be the version that `Cargo.lock` locks, and its wasm-opt the binaryen release that `devenv.nix` asserts.

#### Scenario: Every system's module evaluates

- **WHEN** `nix:typecheck` evaluates the flake with no store
- **THEN** the package `boom-judge-wasm` of each system that the flake gives evaluates to a derivation

#### Scenario: The module at boom's revision, by the crate's script

- **WHEN** `nix:test` evaluates the flake's `boom-judge-wasm` for each system
- **THEN** it gives no `version`, its `revision` is that system's `boom` package's, its build runs the script that `judge:test` builds the module with, its wasm-bindgen CLI is the version that `Cargo.lock` locks for the crate wasm-bindgen, and its wasm-opt is the binaryen release that `devenv.nix` asserts

### Requirement: The judge holds each act on an intent to its state

`boom-judge` SHALL judge each entry of an intent against the intent's state in the store's tables, by the rules that the capability `intents` gives, and SHALL count for nothing an entry that breaks one, saying which. The judge SHALL write the tables `intents`, `intent_versions` and `claim_intents` from each counted entry, in both builds.

#### Scenario: An example's intents by the native judge

- **WHEN** boom's test brings the events of the example `intents` into a new store
- **THEN** the rows of `intents`, `intent_versions` and `claim_intents` are the example's rows of those tables

#### Scenario: An example's intents by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `intents` into SQLite in memory
- **THEN** the rows of `intents`, `intent_versions` and `claim_intents` are the example's rows of those tables

### Requirement: The judge computes each intent with its state and its claims

`boom-judge` SHALL compute from the store's tables alone each intent in the order of its first version, with its state, its words, the version that waits, each of its versions, and each claim version that names a version of it, with its kind and its status, in the one form that `boom intents` and `boom intent show` give.

#### Scenario: The intents of the example

- **WHEN** boom's test brings the events of the example `intents` into a new store and reads its intents
- **THEN** each intent has the state that its row of `intents` gives, and its claims are the claim versions that the rows of `claim_intents` name for it

### Requirement: The judge computes the intent acts after a position

`boom-judge` SHALL compute each counted entry of an intent after a given entry from the store's tables alone, the oldest first, each with its number, its act, its actor, its time, the intent version it names, its answer and the versions a split makes, and the number of the last entry that the tables hold.

#### Scenario: The acts of the example after entry 0

- **WHEN** boom's test brings the events of the example `intents` into a new store and reads the intent acts after entry 0
- **THEN** the acts are the example's counted entries of an intent, in their order, and the last entry is the example's last event

### Requirement: The judge reads in full only the claims an event judges

For each event, the materializer and a write's judge SHALL read each version, with its `proposer` and its `proposal`, of each claim that the act proposes, accepts, rejects, withdraws or notes on, of each claim that those versions supersede, of each claim that a note it names is on, and of each outline it reads.

#### Scenario: A proposal that cites a claim

- **WHEN** boom's test folds, through a read that keeps what it hands the judge, a log in which fifty proposals each cite with `--source` a claim of twenty versions, whose proposers and proposals hold a marker that no other column of `versions` holds
- **THEN** no row that a read of those fifty events hands the judge holds the marker

#### Scenario: An author's accept of a version of a cited claim

- **WHEN** boom's test folds that log, then a person's proposal of a new version of the cited claim, then that person's accept of it
- **THEN** the accept counts for nothing, since no one accepts their own proposal, and the claim's rows in `versions` are those of the twenty versions and the proposal, each with its proposer and its proposal

#### Scenario: A generated log folds to what the judge replays

- **WHEN** boom's test generates logs of proposals that cite other claims, accepts and rejects by the versions' authors and by others, withdrawals, supersessions, narratives with notes and an outline, and brings each into a store
- **THEN** the store's tables hold the state that the judge's replay of the log in memory builds, which reads no table, and each table is the one that a replay of the log's events makes

### Requirement: One read gives every version that an event only cites

Of each claim that an event names and does not judge, the judge SHALL read the version named, and of a context its shown version, from the columns of `versions` but `proposer` and `proposal`, with no other version and none of the claim's notes, supersessions or bodies. One read SHALL give all of them.

#### Scenario: The claims that a version cites cost one read

- **WHEN** boom's test folds a proposal that cites none, the same proposal that cites one claim of three versions, and the same that cites two claims, each onto the same tables
- **THEN** the second and the third make the reads of the first and one more, which gives one row for each version cited

#### Scenario: The reads and the bytes of a fold

- **WHEN** boom's test folds those fifty proposals once onto a cited claim of one version and once onto a cited claim of twenty, each version's proposer and proposal together over 1,000 bytes
- **THEN** both folds make as many reads, and the second hands the judge fewer than 100 more bytes, each row counted as its JSON, for each event

### Requirement: The judge's cost for an entry does not grow with the log

The reads that the materializer makes for an event, the rows that they give, the rows that its statements write and the steps that SQLite takes for them SHALL be as many in a store of any length, but for the right edge of the log's tree, one row for each perfect subtree, and for what grows with what the entry itself names.

#### Scenario: One entry of each kind on two logs

- **WHEN** boom's test makes a made-up log of 100 entries and one of 1,000, adds to each a claim that waits and whose name sorts behind the others, since SQLite takes one step more for a seek that ends at a greater key than for one that ends with the index, and then adds to each one entry of each kind, on claims, persons and intents that the logs do not name
- **THEN** each kind makes as many reads, gets as many rows but those of the tree's edge and of the outline, writes as many rows but those of the tree, and takes SQLite as many steps but those of the tree and of a read that names the outline, on both

#### Scenario: The count at the size of a working store

- **WHEN** a person runs `moon run boom:count-reads`
- **THEN** it prints the reads, the rows read, the rows written and the steps of one entry of each kind, held equal on logs of 1,000 and 10,000 entries, or exits 1 and names each kind whose cost differs, with each statement whose steps do

#### Scenario: A note on a narrative among others

- **WHEN** boom's test folds a note on one narrative of a log that holds twenty other narratives, which no note is on and whose proposers and proposals hold a marker that no other column of `versions` holds
- **THEN** no row that a read of the note's event hands the judge names another narrative or the outline, and the table `book` holds the rows of the book that the judge computes from every narrative, context and outline read in full

### Requirement: An event reads persons, repositories and bodies only where its act needs them

The materializer SHALL read the persons and their keys only for a person's act, the repositories only for a repository that an owner sets or an outline with a body, the outlines only for a version of an outline, and the versions that came in from a file only for an import. It SHALL read a body's paragraphs only for a note on one, and only those of the version noted.

#### Scenario: An agent's proposal

- **WHEN** boom's test folds an agent's proposal
- **THEN** no read takes a row of `persons`, `keys`, `repositories`, `approvals` or `book`

### Requirement: The table versions is indexed by claim in the order proposed

The store's table `versions` SHALL have an index on `name`, `term` and `proposed_in`, and the judge's read of a claim's versions in the order proposed SHALL search that index and sort nothing. The index SHALL change no row of any table.

#### Scenario: The plan of the read of a claim's versions

- **WHEN** boom's test asks SQLite for the plan of the judge's read of a claim's versions, by name and term in the order proposed, on the store's tables
- **THEN** the plan searches `versions` with the index on `name`, `term` and `proposed_in`, and uses no temporary B-tree

#### Scenario: The index among the module's tables

- **WHEN** the judge's test reads the store's tables as the WebAssembly module gives them
- **THEN** the table `versions` gives the statement that creates its index on `name`, `term` and `proposed_in`

### Requirement: The materializer gives nothing from a stop on

For an event whose reading is stop or whose entry is of a rule set that the judge does not know, and for each event after it, the judge's materializer SHALL give no statement, in the native build and in the WebAssembly module alike. It SHALL tell this from the tables alone.

#### Scenario: The statements from a stop on

- **WHEN** the WebAssembly test gives the module's materializer the events of the example `stopped`, and those of `stopped-by-rule-set`, in order, running each event's statements before the next
- **THEN** the event that stops the tables and each later event give an empty JSON array, and each earlier event gives statements

### Requirement: The module names an event's reading

The WebAssembly module SHALL export `reading`, which takes the name of an event and gives `read`, `skip` or `stop`, as the native judge gives it, by the name alone.

#### Scenario: The readings that the module gives

- **WHEN** the WebAssembly test asks the module for the reading of `v1.Proposed`, of `v6.IntentAnswered` and of `v99.Example`
- **THEN** the module gives `read`, `stop` and `stop`

### Requirement: The module gives the stop that an event makes

The WebAssembly module SHALL export `stopped`, which a host asks of the event after the last that `tree` holds. Where that event stops the tables, it SHALL give `number`, `event`, `rules`, the entry's rule set where the judge does not know it, else `null`, and `words`, what a reader says of the tables. For an event that the judge reads or skips, it SHALL give `undefined`.

#### Scenario: The stops of the examples

- **WHEN** the WebAssembly test asks the module for the stop of each event of `stopped` and of `stopped-by-rule-set`
- **THEN** the first stop of each names entry 3, `v6.IntentAnswered` with `rules` `null` in the one and `v1.Proposed` with `rules` 99 in the other, and its `words` say that a newer boom reads or judges it

### Requirement: The materializer writes each batch that waits as rows

After each event, `waiting_batches` SHALL hold one row for each batch that waits on a person, `waiting_batch_versions` one row for each version that its accept takes, and `waiting_batch_notes` one row for each note that its send back names. Read by `since`, `batch` and `shape`, with the versions by `position` and the notes by `entry`, the rows SHALL give each field of an example's `waiting`, in its order.

#### Scenario: A narrative with its claims

- **WHEN** boom's test folds the proposals of two claims and then of a narrative that includes both
- **THEN** `waiting_batches` holds one row, of the shape `narrative`, and `waiting_batch_versions` holds the narrative at position 0 and the two claims after it in the order that it includes them

#### Scenario: A narrative that is withdrawn

- **WHEN** the author then withdraws the narrative
- **THEN** `waiting_batches` holds a row of the shape `ruling` for each of the two claims, and none for the narrative

#### Scenario: The last version of a revision is decided

- **WHEN** a person accepted a cause, two versions that name it wait, and the person accepts one and then the other
- **THEN** after the first accept the batch's row counts one new version and one already accepted, and after the second no row of the three tables names the batch

#### Scenario: A claim of several repositories

- **WHEN** boom's test folds the proposal of an invariant that binds `shop` and `billing`
- **THEN** its row's `repositories` gives both, in the order that the judge gives them

### Requirement: The rows of a waiting batch are judged for no person

The materializer SHALL judge each waiting batch as the accept of no person, and give in `refused` the judge's words where no person's accept would count, else null. A batch that a given person may not accept SHALL keep its rows, with nothing in them of that person.

#### Scenario: The person's own proposal

- **WHEN** ada proposes an invariant, boom's test reads its row, and then asks the judge for the batches judged as ada's accept
- **THEN** the row stands with `refused` null, and the judge's batch gives the words that no one accepts their own proposal

#### Scenario: A batch that no one may accept

- **WHEN** a waiting narrative includes a version that a person then rejects
- **THEN** the narrative's row stands, and its `refused` gives the words that name the rejected version

#### Scenario: A narrative that its batch's accept leaves waiting

- **WHEN** a waiting elaboration's narrative includes a version that a person dropped, and another version of the elaboration waits
- **THEN** the batch's `refused` is null, and the narrative's row of `waiting_batch_versions` gives in `refused` that the dropped version is rejected

#### Scenario: A version whose superseded claim moved on

- **WHEN** a waiting version supersedes the accepted version of another claim, and a person accepts a newer version of that other claim
- **THEN** the waiting version's row gives in `refused` that the version that it supersedes is no longer accepted

### Requirement: The materializer writes each batch that an act closed as rows

At each counted accept or reject of a person, the materializer SHALL write one row in `closed_batches` for each batch that the act closed, by the act's `number` and the batch's `position` in it, with each field of an example's `closed`. It SHALL read only the claims that the act names and the causes of their versions. No later event SHALL change such a row.

#### Scenario: A narrative accepted with its claims

- **WHEN** a person accepts a narrative that includes two proposed versions
- **THEN** `closed_batches` holds one row at the accept's number, of the shape `narrative`, with `act` `accepted`, the person, the act's time and `reason` null

#### Scenario: A round sent back and a round dropped

- **WHEN** a person sends back one ruling with a note and drops another
- **THEN** `closed_batches` holds one row for each at its reject's number, with `act` `rejected`

#### Scenario: A later act changes no closed row

- **WHEN** a person then accepts a version that supersedes one that an earlier accept closed
- **THEN** the earlier accept's rows are as they were

#### Scenario: A withdrawal and a newer draft

- **WHEN** an author withdraws a version, and a newer draft takes the place of another
- **THEN** `closed_batches` gains no row

### Requirement: A record writes again only the batches that hold a claim that it names

An event SHALL write rows only of the batches that hold, or hold a version that supersedes, a claim that it names or puts out of force, before or after it, and of the versions that such a batch takes from another batch or sets free. In a batch that stands before and after it, it SHALL write the batch's row and the rows of those versions and their claims' notes alone. An event that changes no claim and writes no note SHALL write no row of a batch.

#### Scenario: One batch among others

- **WHEN** twenty batches wait, and boom's test folds a person's reject of a version that one of them holds, keeping each statement that the judge gives
- **THEN** each statement on a batch's table names that batch, or a version that it set free

#### Scenario: A cause with many versions

- **WHEN** boom's test folds one more version that names a cause, once where 20 accepted versions and one waiting version name the cause, and once where 200 and one do
- **THEN** both folds make as many reads, hand the judge as many rows and give as many statements, those of the log's tree aside

#### Scenario: An event that names no claim

- **WHEN** boom's test folds the registration of a repository and an entry of another tool's type
- **THEN** no statement names a table of the batches

#### Scenario: An elaboration with many versions

- **WHEN** boom's test folds one more version of a correlation id, once where 20 accepted versions and two that wait carry the id, and once where 200 and two do
- **THEN** both folds make as many reads, hand the judge as many rows and give as many statements, those of the log's tree aside

### Requirement: The rows of the batches are what the judge answers

After every event of any log, the batches that the rows give SHALL be the batches that the judge computes from the tables: the batches that wait judged for no person, and the batches that each accept or reject closed, each in the same order. This SHALL hold in both builds.

#### Scenario: A log with each ending

- **WHEN** boom's test folds a log with an accept, a reject, a send back, a drop, a withdrawal, a newer draft of a waiting claim, a version that supersedes another claim, and a claim of several repositories
- **THEN** after each event the batches read from the rows are the judge's `waiting`, for no person, and its `closed`

#### Scenario: Generated logs

- **WHEN** boom's test folds the logs that its generator makes, with narratives, causes, notes, accepts, rejects, withdrawals and supersessions
- **THEN** after each event the batches read from the rows are the judge's

#### Scenario: The rows of the WebAssembly judge

- **WHEN** the WebAssembly test replays each example into SQLite in memory, reads the batches from the rows by SQL alone, and asks the module for `waiting`, for no person, and `closed`
- **THEN** the rows give the module's batches, in its order

### Requirement: A record writes again only the versions that it changed

An event SHALL write a version's rows in `edges`, `paths`, `bindings` and `claim_intents` only when it proposes the version. It SHALL write a row of `versions` only for a version that it proposes, or whose status, decision or reason it changes. Each table's rows SHALL be those that writing every version of the claim again gives.

#### Scenario: One more version of a claim

- **WHEN** boom's test folds a new version of a claim of twenty versions, and of a claim of two, each amending the accepted version with the same edges
- **THEN** both folds give as many statements, those of the log's tree aside

#### Scenario: Each table after a generated log

- **WHEN** boom's test folds the logs that its generator makes
- **THEN** each table is the one that the judge's replay in memory, which reads no table, gives

### Requirement: The module's tables say that it writes the batches

The tables that the WebAssembly module gives SHALL name `waiting_batches`, `waiting_batch_versions`, `waiting_batch_notes` and `closed_batches`, each with its columns and its primary key, exactly where the module's materializer writes the batches as rows. A host SHALL need no other sign, and an empty `waiting_batches` SHALL mean that no batch waits.

#### Scenario: The tables among the module's

- **WHEN** the judge's test reads the store's tables as the WebAssembly module gives them
- **THEN** they name the four tables, each with its columns and its key

#### Scenario: Nothing waits

- **WHEN** boom's test folds a proposal and a person's accept of it
- **THEN** `waiting_batches` holds no row, and `closed_batches` holds one

### Requirement: The judge gives the authors of an act past a field that it does not know

The judge SHALL give the authors of a person's accept or reject whose signed part holds a field that the judge does not know as it gives those of the same act without that field, in the native build and in the WebAssembly module alike.

#### Scenario: The authors of an accept with a field that the module does not know

- **WHEN** the WebAssembly test replays the example `claims` into SQLite in memory, and gives the module's `authors` the `signed` of its first act with a field `seen_on` added
- **THEN** it gives the JSON text that it gives for that `signed` as the example holds it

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

### Requirement: A page gives the correlation id of its version

The judge's page of a version of any claim SHALL give `correlation`, the version's correlation id, or null. The WebAssembly module SHALL give it too.

#### Scenario: The page of a version with an id and of one with none

- **WHEN** boom's test reads the judge's page of a version of the id `run-a` and of a version with none
- **THEN** the first gives `correlation` `run-a`, and the second gives null

#### Scenario: The module's page

- **WHEN** the WebAssembly test replays the example `correlation-ids` and asks the module for each page that the example holds
- **THEN** the module gives each page with the example's `correlation`

### Requirement: The versions of one correlation id wait as one batch

Where two proposed versions or more carry one correlation id, the judge SHALL give them as one batch of the shape `elaboration`: each of them in the order proposed, and after a narrative each proposed version that it includes. No version of it SHALL head another batch or make a revision. Where one proposed version alone carries an id, it SHALL wait as a version with none does, but a narrative that includes no other proposed version SHALL be a ruling.

#### Scenario: A narrative and two rules of one elaboration

- **WHEN** a narrative, an invariant that it includes and a decision that it does not include carry one id and wait
- **THEN** the judge gives one batch of the shape `elaboration`, whose accept takes the three, and no batch of the narrative or of the decision

#### Scenario: Two elaborations and a claim of none

- **WHEN** two versions of the id `run-a`, two of `run-b` and one with no id wait
- **THEN** the judge gives two batches of the shape `elaboration` and one ruling, the oldest first

#### Scenario: The second version comes

- **WHEN** one version of an id waits as a ruling, and an agent proposes another with that id
- **THEN** the judge gives one batch of the shape `elaboration` with both, and the ruling no more

#### Scenario: One version is left

- **WHEN** a person accepts one of the two versions of an id alone
- **THEN** the other waits as a ruling

#### Scenario: A narrative alone

- **WHEN** one narrative of an id waits, and it includes accepted claims alone
- **THEN** it waits as a ruling

#### Scenario: A version that another narrative includes

- **WHEN** two versions of an id wait, and a waiting narrative with no id includes one of them
- **THEN** the version stands in the elaboration's batch and in the narrative's

### Requirement: An elaboration's batch has a head and its id

An elaboration's batch SHALL have as its head its oldest proposed narrative that carries the id, else its oldest proposed version of the id, and as its title the head's statement. Each batch that waits SHALL give `correlation`, the correlation id of its head's version, or null. The rows of an elaboration's batch SHALL have the id as their `batch`, and `waiting_batches` and `closed_batches` SHALL have the column `correlation`.

#### Scenario: The head is the narrative

- **WHEN** an invariant and then a narrative of the id `run-a` wait
- **THEN** the batch gives the narrative as `claim`, its statement as `title`, `correlation` `run-a`, and counts that say 1 narrative and 1 invariant

#### Scenario: A ruling of an elaboration

- **WHEN** one version of the id `run-a` waits, and one with no id
- **THEN** each is a ruling, the first with `correlation` `run-a` and the second with null

#### Scenario: The rows of an elaboration's batch

- **WHEN** boom's test folds two proposals of the id `run-a` and reads the rows by `since`, `batch` and `shape`
- **THEN** one row of the shape `elaboration` stands with `batch` `run-a`, with a row for each of its two versions, and the ruling's row that the first made is gone

### Requirement: The page of a context's version gives its tiers

The judge's page of a version of a context SHALL give `testing_tier` and `planning_tier`, null where the version gives none, and `lighter`, a list. The page of a claim of another kind SHALL give none of the three. The WebAssembly module SHALL give them with the page.

#### Scenario: A context's page as JSON

- **WHEN** boom's test reads the judge's page of an accepted version of a context that gives the testing tier `critical` alone
- **THEN** the page gives `testing_tier` `critical`, `planning_tier` null and `lighter` empty

#### Scenario: An invariant's page

- **WHEN** boom's test reads the judge's page of an invariant's version
- **THEN** it holds no `testing_tier`, no `planning_tier` and no `lighter`

#### Scenario: A context's page by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `tiers` and asks the module for the page of its context that waits
- **THEN** the page is the one of the example's `pages`, with its tiers and its `lighter`

### Requirement: The judge finds the globs whose paths can get a lighter tier

For a version of a context that waits, `lighter` SHALL compare it with the context's accepted version, each tier by itself. Each item SHALL give `tier`, `glob`, `from` and `to`, null for the policy file's. An item SHALL stand for each glob whose `from` can be stricter than its `to`. A context that gives no tier, or does not own the glob, SHALL count as the policy file's, which can be any tier. The items SHALL be in the order of the tiers, testing first, then of the globs.

#### Scenario: Each move of a tier

- **WHEN** the judge's table of cases runs, one case for each pair of what the accepted and the waiting version give for one glob, for each of the two tiers
- **THEN** an item stands for a tier to a lighter one, for a tier other than the lightest to the policy file's, and for the policy file's to a tier other than the strictest, and none stands for any other pair

#### Scenario: The first version of a context

- **WHEN** a context has no accepted version, and its first version gives the testing tier `low` and the planning tier `manual`
- **THEN** `lighter` gives each glob with `tier` `testing_tier`, `from` null and `to` `low`, and no item of the planning tier

#### Scenario: A glob that the version drops

- **WHEN** the accepted version gives `critical` for two globs, and a version that gives `critical` for one of them waits
- **THEN** `lighter` gives the other glob alone, with `from` `critical` and `to` null

#### Scenario: One tier lighter and the other stricter

- **WHEN** a version that moves the testing tier from `critical` to `low` and the planning tier from `none` to `manual` waits
- **THEN** `lighter` gives an item of the testing tier for each glob, and none of the planning tier

### Requirement: A waiting batch gives the claims that its accept takes out of force

Each batch that waits SHALL give `leaves_force`: each claim that a version of the batch supersedes, in the order of the versions and then of each version's list, with its `claim`, `version`, `kind`, `statement`, its `reason`, null where the version gives none, and `by`, the version that supersedes it. It SHALL be empty where the batch supersedes nothing. The WebAssembly module SHALL give it with each batch, in the form of an example's `waiting`.

#### Scenario: A ruling that supersedes three claims

- **WHEN** `refund-within-payment@<r1>` supersedes three claims and waits, and boom's test reads the batches that wait
- **THEN** its batch gives the three in the order that the version names them, each with its reason, and `by` `refund-within-payment@<r1>`

#### Scenario: A batch of an amendment

- **WHEN** a version that amends an accepted claim and supersedes nothing waits, and boom's test reads the batches that wait
- **THEN** its batch gives `leaves_force` empty

#### Scenario: The claims by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `supersessions` and asks the module for the batches that wait
- **THEN** each batch's `leaves_force` is the one of the example's `waiting`
