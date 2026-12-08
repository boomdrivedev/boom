# Proposal

## Why

A person reads narratives, invariants, decisions and contexts, in a
waiting batch and in the book, and `boom note` takes one paragraph of a
narrative's version alone. A person who disagrees with an invariant has
no place for the note, and a note on a long paragraph cannot say which
words it is about. A person's note is on one paragraph of a version of
any claim, its statement or a paragraph of its body, and may hold the
words that the person selected in that paragraph
(`a-note-is-on-a-paragraph-of-any-claims-version`).

## What Changes

- A note is on a version of any claim: an invariant, a decision, an
  assumption, a term, a context, a narrative or an outline.
- The statement of a version is its paragraph 0, with the fingerprint
  of the statement's bytes. The paragraphs of a body keep their numbers
  from 1.
- `boom note --selected "<words>"` writes a note that holds the words
  that the person selected in the paragraph, with up to 32 characters
  before and after them, so that a reader finds them again. Boom refuses
  selected words that the paragraph does not hold, or holds more than
  one time.
- Boom's rule set becomes 5. Under it, the judge counts a note on a
  version of any kind, on paragraph 0, and with selected words that the
  paragraph holds. A version of any kind answers notes with
  `--answers`, and Boom refuses a new version of any claim that leaves a
  note of that claim open. Under rule set 4 and before, these stay
  refused.
- `boom supersede` takes `--answers`, as `boom propose` does.
- `boom show <name>@<version>` gives the paragraphs and the notes of a
  version of any claim. `--paragraphs` gives each paragraph's number,
  its kind and its words, the statement first.
- **BREAKING**: each note in an answer names its claim by `claim`, not
  `narrative`, with its selected words. `boom show` answers
  `boom-show/3`, `boom query` `boom-query/3`, and `boom note`
  `boom-note/2`.
- The judge gives the page of a version of any claim, with the
  statement's paragraph and the words of each paragraph, which a page
  that anchors a note on selected words reads.
- `boom page` gives a note form at the statement and at each paragraph
  of a narrative's page and of a claim's page, each with a field for the
  selected words.
- The store's table `notes` names the claim and keeps the selected
  words, so each store builds its tables again from its log one time.
- The schema's `noted_entry` takes paragraph 0 and `selected`. The
  examples hold a note on an invariant's statement with selected words,
  and its answer, and are written again under rule set 5.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narrative-notes`: a note is on any claim's version, the statement as
  paragraph 0, and may hold selected words; its name; rule set 5; a
  version of any claim answers its open notes; `boom show` and
  `boom query --elaboration` give each note with its claim.
- `narratives`: `boom show <name>@<version>` gives the paragraphs of a
  version of any claim, the statement as paragraph 0, and
  `--paragraphs` gives their words.
- `narrative-page`: a note form at the statement and at each paragraph,
  with the selected words, on a narrative's page and on a claim's page.
- `judge`: the judge gives the page of a version of any claim, with its
  statement and the words of each paragraph.
- `claim-versions`: `boom supersede` takes `--answers`.
- `command-line`: the majors of `show` and `query` become 3, and of
  `note` 2.
- `repository-rules`: `boom query` answers `boom-query/3`.
- `rounds`: each note that `boom wait` gives names its claim, of any
  kind, with its selected words.
- `ledger-events`: `noted_entry` takes paragraph 0 and `selected`.
- `ledger-examples`: the examples hold a note on a claim that is not a
  narrative and a note with selected words, and an entry of each rule
  set from 0 to 5.

## Impact

- Code: `crates/judge/src/judge.rs` (rule set 5, the check of a note
  and of answers, the state's paragraphs), `crates/judge/src/entry.rs`
  (the note's `selected`), `crates/judge/src/narrative.rs` (paragraph 0,
  the note's name, finding selected words), `crates/judge/src/claim.rs`
  (answers on any kind), `crates/judge/src/tables.rs` and
  `crates/judge/src/ledger.rs` (the table `notes`),
  `crates/judge/src/page.rs` and `crates/judge/src/wasm.rs` (a claim's
  page), `crates/boom/src/cli.rs` (`boom note --selected`, `boom show
  --paragraphs`, `boom supersede --answers`, the answers' notes),
  `crates/boom/src/page.rs` and `crates/boom/src/page/claims.rs` (the
  forms), `crates/boom/src/mcp.rs` (the words of `propose`'s
  `answers`).
- Schema: `schema/v1/shared.schema.json`, `schema/v1/Noted.schema.json`
  and the Rust that weir writes from them.
- Tests: `crates/boom/src/tests/` (`notes.rs`, `narratives.rs`,
  `page.rs`, `events.rs`, `examples.rs`, `signatures.rs`,
  `supersede.rs`, `command_line.rs`), `crates/judge/src/` unit tests,
  and `crates/judge/tests/wasm/`.
- Examples: every file of `examples/`, written again under rule set 5.
- Pages: `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md`,
  and the skills `using-boom`, `proposing-claims` and
  `writing-narratives`.
- An older boom judges no entry of rule set 5: it says that a newer
  boom judges it.
- flume reads the notes of `boom query --elaboration` by `claim` under
  `boom-query/3`; that change is flume's. `boom wait` names each note's
  claim by `claim` already.
  The cloud's book selects the words with Recogito's Text Annotator
  (`the-page-selects-words-with-recogitos-text-annotator`) and writes
  the same entry; that change is the cloud's.
