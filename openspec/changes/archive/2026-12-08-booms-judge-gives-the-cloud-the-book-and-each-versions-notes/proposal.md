# Proposal

## Why

The cloud's book and the drawer of a waiting batch show each version
with its notes. Under a batch, the drawer shows Send back with the
count of its open notes
(`the-book-and-the-drawer-take-notes-and-send-them`). The cloud runs
Boom's judge as WebAssembly, and no other language holds a copy of the
judge (`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`).
Today the module gives a version's paragraphs, but not the design book,
the notes on a version or a batch's open notes. `boom page` computes
the notes and the open notes itself, in `crates/boom`. So the cloud can
show them only with a second copy of that code.

The count of a person's notes not yet sent, and Send, are not part of
this change. The module gives them as `unsent` and `sends`
(`booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends`).

## What Changes

- The judge crate gives the design book from the store's tables: the
  book that the table `book` keeps, or the book of another outline,
  computed from the tables. `boom show <outline>`, `boom page` and the
  WebAssembly module all get the book from this one function. The
  module exports `book`, which gives the book as JSON text, in the form
  that `boom show <outline> --json` gives as `book`.
- The judge crate gives one JSON form of a note as shown. This is the
  form that `boom show --json` gives a note today: its name, claim,
  version, paragraph, fingerprint, selected words, person, words, time,
  entry, elaboration, `open` or `answered`, and its answer. `boom show`
  and `boom query --elaboration` give the judge's form, and their
  output does not change.
- The judge's page of a version gives each note on that version after
  its paragraph, as `notes`. The page also gives `others`: each note on
  another version of its claim, with the words of its paragraph in that
  version. The module's page gives both. `boom page` draws the notes of
  a narrative's page and of a claim's page from the judge's page.
- Each batch that waits gives `notes`: each note that a send back of
  the batch names, in the order written. The module's `waiting` and
  `boom accept --waiting --json` give the notes with each batch. The
  Send back of `boom page` counts the batch's `notes`.
- Each example gains `book`, the design book of its tables, which both
  builds of the judge give. Each example's pages and batches gain their
  notes. `pages` also gives the page of each version of a claim that is
  not a narrative when a note is on that version. No example gains an
  event. The examples are written again from the events that they
  hold.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `judge`: the module exports the design book; the judge gives the
  design book, the notes of a version's page and the open notes of each
  waiting batch, each in one form for the machine and the module.
- `ledger-examples`: each example gives `book`; `pages` gives the page
  of each version that a note is on; together the examples hold a
  waiting batch with an open note and a note of another version on a
  page.
- `narrative-page`: `boom page` draws each note from the judge's page,
  and counts a batch's open notes from the judge's batch.
- `persons-acts`: `boom accept --waiting --json` gives the notes that
  the send back of each batch names.

## Impact

- Code: `crates/judge/src/view.rs` (the read of the table `book` and the
  book of an outline), a new `crates/judge/src/notes.rs` (the note as
  shown), `crates/judge/src/page.rs` (`notes` and `others`),
  `crates/judge/src/batch.rs` (a batch's `notes`),
  `crates/judge/src/host.rs` and `crates/judge/src/wasm.rs` (the module's
  `book`), `crates/judge/src/sends.rs` (one JSON form of an
  elaboration), `crates/boom/src/store.rs` and `crates/boom/src/cli.rs`
  (the book and the note from the judge), and `crates/boom/src/page.rs`,
  `crates/boom/src/page/claims.rs` and `crates/boom/src/page/waiting.rs`
  (the notes and the Send back count from the judge).
- Tests: `crates/boom/src/tests/` (`examples.rs`, `notes.rs`,
  `rounds.rs`, a new `judge_notes.rs`) and
  `crates/judge/tests/wasm/examples.test.mjs`.
- Examples: every file of `examples/`, written again from its events.
- Pages: `README.md` and `CLAUDE.md`.
- Nothing changes in the log, the schema, the rule set or the tables.
  The format of `boom accept --waiting --json` stays `boom-waiting/1`.
- The cloud's book and drawer read the module's `book`, a page's
  `notes` and `others`, and a batch's `notes`. That work is
  boomdrive-cloud's.
