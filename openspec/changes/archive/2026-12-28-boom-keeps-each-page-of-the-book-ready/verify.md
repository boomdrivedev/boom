# Verify: boom-keeps-each-page-of-the-book-ready

Verified on 2026-12-28 at `a387e35a`, on
`change/boom-keeps-each-page-of-the-book-ready`, which leaves
`bolt/boom-29-december` at `b5d70ed5`, that bolt's head on this computer.

**Verdict: the bolt's checks pass, and by reading, the work meets each
requirement. The change can be archived. No test ran in this stage: the
test runs under "Owed" are still to be made.**

## The checks

`sluice exec bolt/boom-29-december` ran once, to its end, on `a387e35a`:
exit 0, 11 tasks passed, and their results recorded for that commit.

- `boom:format`, `boom:lint`, `judge:format`, `judge:lint`,
  `program:format`, `program:lint`, `nix:lint`, `nix:typecheck`,
  `root:format`, `root:schemas` and `root:openspec`.
- `program:lint` compiles the end-to-end tests of `boom-program`, with
  `boom-judge` as a dev-dependency.
- `root:openspec` found 38 specs and 5 open changes valid, and each change
  archives to specs that pass `--strict`.

A bolt's gate does not require `#check-fast`, so none of these is a test.

## Owed

An instruction of the day says to run no tests on this computer: they run on
the Mac Studio, on the bolt's newest head. Owed there:

- `boom:test`, with the tests of the example `scale`;
- `judge:test`, with the WebAssembly module's replay of the examples;
- `program:test`, and the rest of `#check-fast`.

Each task of `tasks.md` whose check is a test is ticked with that run owed.

The figures of `boom:measure-book`, on 10,000 entries and on a real store,
are in none of the change's documents. The design wants them before this
lands ("Size", and the first of its risks). No task waits for them.

## OpenSpec

- `openspec instructions apply --json`: 22 of 22 tasks done, `all_done`.
- `openspec validate --strict`: the change is valid.

## The requirements

Each was read against the code and its test. "Holds" means by reading.

| Requirement | Finding |
|---|---|
| The rows give each level of the store | holds: `write_system`, `write_repositories` and `write_contexts`; the 4 scenarios are in `each_level_of_the_store` |
| The rows give each level that a version binds | holds: `view::binds_at` serves the rows and `claim_levels`; the 5 scenarios are in `each_level_that_a_version_binds`, that of a context of no repository on tables changed by hand, since no such proposal counts |
| The rows give each paragraph of each version | holds: `versions` has the same key, so no counted version writes a row twice; the 3 scenarios are in `each_paragraph_of_a_version` |
| A row's HTML names an image by its fingerprint | holds: `page::html_of` serves the rows and the page; both scenarios are in the same test |
| The rows give the claims that a narrative includes | holds: `page::first_naming` serves the rows and the page; both scenarios are in `the_claims_that_a_narrative_includes` |
| The rows give each note with whether it is open | holds: the 3 scenarios are in `a_note_open_and_answered`, that of two answers on tables changed by hand, since the judge counts no answer to a note that is not open |
| Each page opens from the rows alone | holds: `held_to_the_book` and `held_to_every_page` compare SQL with the judge on the log written by hand and on both generators' logs, and the bun test does so with the module on each example |
| An event writes only the rows that it changes | holds: the 3 scenarios are in `an_event_writes_the_rows_that_it_changes` |
| An event writes only the rows of the book that it changes | holds: `write_book` compares by position and deletes past the end; the 4 scenarios are in `an_event_writes_the_changed_rows_of_the_book` |
| The module's tables say that it writes the pages | holds: `the_tables_name_the_pages` |
| The tables of the book's pages are for a reader that runs no judge | holds: in the crates' sources only `book_rows.rs`, which writes the rows, reads any of the five; the 3 scenarios are in `no_command_reads_the_pages_rows` and `tables_of_a_boom_that_wrote_no_page` |
| Boom makes a made-up log of any length | holds: `a_made_up_log_counts` and `the_same_log_twice` |

The 16 files of `examples/` were compared with the bolt's: they differ only
in the rows of the five tables, and together they hold rows of each.
