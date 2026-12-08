# Design

## Context

See proposal.md for why. The design rests on these claims:

- `the-book-and-the-drawer-take-notes-and-send-them@12aa2fdee62f`: the
  cloud's book shows each narrative, invariant, decision and context
  with its notes. The drawer of a waiting batch shows each claim with
  each note at its paragraph, and Send back with the count of open
  notes.
- `booms-judge-is-one-crate-that-the-page-runs-as-webassembly@ffba457dd6e9`:
  the machine runs the judge natively, the cloud runs it as
  WebAssembly, and no other language holds a copy of it.
- `booms-webassembly-judge-speaks-json-text-to-a-javascript-host@5309ab42de30`
  and `booms-judge-crate-computes-the-batches-that-wait-on-a-person@9c388952a120`:
  the module gives each read as JSON text, through the host's `read`.
- `booms-judge-crate-gives-the-page-of-a-version-of-any-claim`
  (proposed): the judge gives a version of any claim as its page, with
  numbered paragraphs.
- `a-note-is-on-a-paragraph-of-any-claims-version@f0f028401d19`: a note
  is on one paragraph of a version, and can hold the words selected in
  it.
- `a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop@5081b96760be`
  and `a-send-back-names-each-note-that-its-reject-leaves-open`
  (proposed): a send back names each note that no version answers once
  its reject counts.
- `views-computed-from-the-ledger@36a056c1145b` and
  `the-design-book-follows-the-three-binding-levels@38bb84679958`: the
  book is computed from the log, and its parts come from the levels.
- `boom-publishes-example-ledgers-that-its-tests-replay@2e684860cd1b`
  and `booms-webassembly-judge-is-held-to-the-examples-by-bun@23535e2af964`:
  both builds are held to the examples.

Today the judge crate holds the book (`view::book`, `Book::rows`,
`Book::of_rows`) and writes it into the table `book`. The read of that
table back into a `Book` is `store::book`, in `crates/boom`. `boom show
<outline>` and `boom page` each choose between the kept book and a
book computed for another outline. The judge's page (`page::page`)
gives paragraphs and included claims, but no notes. `boom page` puts
the notes at their paragraphs itself, from `State::notes_of`, and reads
the bodies of other versions for the notes on them. The count on Send
back is `State::left_open` in `crates/boom/src/page/waiting.rs`. The
JSON of a shown note is `note_shown` in `crates/boom/src/cli.rs`, which
`boom show` and `boom query --elaboration` give.

## Goals / Non-Goals

**Goals:**

- The cloud gets the book, each version's notes and each batch's open
  notes from the module, computed by the same code that `boom page`
  runs.
- A note has one JSON form wherever Boom shows one.

**Non-Goals:**

- Sends. The count of a person's notes not yet sent, and Send, are the
  module's `unsent` and `sends`
  (`booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends`).
  A shown note gives no `sent_in`: whether a note is sent is for
  `unsent` to say.
- The cloud's book and drawer. They are boomdrive-cloud's work.
- Rows of invariants, decisions and contexts in the book. The cloud
  reads those claims through `rows` and the page of each version, as
  it can today.
- A new event, rule set or table. Everything is computed from the
  tables that the store holds.

## Decisions

### 1. The judge reads the book, and gives the book of an outline

`store::book` moves into the judge as `view::kept(db)`: it reads the
table `book` back into a `Book`. A new `view::book_of(db, outline)` gives
the book of an outline:

- with no outline named, or the book's own outline, the kept book;
- with another outline that the tables hold, `view::book` over
  `tables::view_state(db)`, named by it;
- with an outline that the tables do not hold, `None`.

`boom show <outline>` and `book_of` in `crates/boom/src/page.rs` call
it. Each keeps its own refusal of a name that is no outline. `Book`
already derives `Serialize`. Its JSON is the form that `boom show
<outline> --json` gives as `book`, and that the spec names.
`host::book(outline, db)` gives it as JSON text, or `null` for `None`.
`wasm::book(outline, read)` exports it, and an empty `outline` asks for
the book of the view `book`.

Not taken: the cloud reads `rows("book")` and folds the rows into parts
and chapters. That is a second copy of `Book::of_rows` in TypeScript,
which `booms-judge-is-one-crate-that-the-page-runs-as-webassembly`
forbids. Also not taken: the module computes the book from the state
for each read. The table `book` exists so that a read does not do that
work, and `boom page` reads it.

### 2. One form of a shown note, in the judge

A new `crates/judge/src/notes.rs` holds `Shown`: a `Note`, its
elaboration, and its answer, the answering version and its words, or
none. It has `Shown::of(state, note)` and `Shown::json()`. The JSON is
the form that `note_shown` gives today: `note`, `claim`, `version`,
`paragraph`, `fingerprint`, `selected`, `person`, `words`, `at`,
`entry`, `elaboration`, `status` and `answer`. `selected_json` and
`elaboration_json` move with it. `sends.rs` uses the judge's
`elaboration_json` in place of its own copy. Both gave the same JSON:
`State::elaboration_of` gives only an origin of the kind
`elaboration`. In `crates/boom/src/cli.rs`, `note_shown` keeps its
words and takes its JSON from `Shown::json`, so the output of `boom
show` and `boom query --elaboration` does not change.

Not taken: `SentNote`'s form for every note. It gives no time, entry,
status or answer, which the book and the drawer show, and changing it
changes `boom-sends/1`. Also not taken: a third form for the page. That
makes three forms of one note that can drift apart.

### 3. A page gives its notes

`page::Paragraph` gains `notes: Vec<Shown>`: each note on the page's
version at that paragraph, in the order written. `Page` gains `others:
Vec<Other>`. An `Other` is a `Shown` and `paragraph_words`, the words of
its paragraph in the version that it is on. Its JSON is the note's
object with `paragraph_words` added. `page::page` already loads the
claim's notes with its state: `load_state_for` reads the notes of each
claim that it names. It reads the body of each other version that a
note is on one time, and numbers its paragraphs with
`narrative::numbered`. A note whose paragraph its version lacks cannot
be counted, because the judge checked the paragraph when it counted the
note. Where the tables hold such a note, `page::page` does not run, and
it says which note.

`boom page` draws the notes of a narrative's page (`page.rs`) and of a
claim's page (`page/claims.rs`) from the judge's page. `note_box` takes
a `Shown` and, for a note of another version, its `paragraph_words`.
The page's own `notes_of` filters and its reads of other versions'
bodies go.

### 4. A waiting batch gives its open notes

`Batch` gains `notes: Vec<Shown>`. `batches(state, accepter)` sets it to
`state.left_open(&batch.proposed())`. `proposed`, the versions that the
batch takes as `entry::Named`, moves from
`crates/boom/src/page/waiting.rs` to `Batch::proposed` in the judge. The
send back of the page and the batch's notes then name the same
versions. `waiting_state` already loads the notes of each claim that it
names, and these include each claim of each batch. `Batch::json` gives
`notes`, so the module's `waiting`, each example's `waiting` and `boom
accept --waiting --json` give them. `acts_html` counts `batch.notes`,
and `waiting::noted`, the state that it counted with, goes.

The answer of `boom accept --waiting --json` stays `boom-waiting/1`.
The answer gains a field and loses none, so a reader that checks the
format still reads each field that it read before. Not taken:
`boom-waiting/2`. It would break a reader that checks the format, for
no field that the reader loses.

### 5. The examples

`Made` in `crates/boom/src/tests/examples.rs` gains `book`, read
through `host::book("", db)`, and the files give it after `sends`. The
versions to give a page are each version of a narrative, as before,
then each version of another claim that a row of `notes` names, all by
`proposed_in`. `difference` compares `book`. `not_held` names a waiting
batch with a note and a page with a note of another version, which
`narratives` and `rounds` hold today. `write_examples` keeps each
example's events, and writes again what the judge makes of them.

The WebAssembly test asks the module for `book("")`. It pages the same
versions, and compares `book`. It adds a case that alters an example's
`book`, and a case for the book of an outline that the tables do not
hold.

### 6. The claim of this design

This design is proposed to Boom as the decision
`booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch`:
Boom's judge crate gives the design book, the notes on each paragraph
of a version's page and the open notes of each waiting batch, from the
store's tables, each note in one form. Its WebAssembly module gives
them as JSON text. Its sources are the claims of the context above. Its
origin is this file at the commit of the change.

## Risks / Trade-offs

- [A reader of `boom accept --waiting --json` or of the module that
  refuses an unknown field breaks] → In this tree, no reader checks
  `boom-waiting/1`. The cloud reads the module, and takes the new
  fields with its own change.
- [The page reads the bodies of other versions for each request] →
  `boom page` reads them today. The judge reads each body once, and
  only for a version that a note is on.
- [The examples grow with the notes of each page and batch] → The
  notes are what the cloud draws. An example that holds them is the
  form that the cloud reads.
- [The book of another outline is computed for each read] → `boom
  page --view` and `boom show` do this today. The design book itself is
  read from its table.

## Migration Plan

The log, the schema and the tables do not change, so no store builds
its tables again. A release gives the module's new export, `book`, and
the new fields of `narrative` and `waiting`. A host of the older module
reads the older fields as before.
