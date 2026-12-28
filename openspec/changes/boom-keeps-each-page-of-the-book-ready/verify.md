# Verify: boom-keeps-each-page-of-the-book-ready

Verified on 2026-12-28 at `a2d28ccb`, on
`change/boom-keeps-each-page-of-the-book-ready`, by reading the code, the
tests and the documents, and by one run of the format and the lint. The
branch leaves `bolt/boom-29-december` at `b5d70ed5`, which is still that
bolt's head here.

**Verdict: the change goes back to its apply stage. `program:lint` fails,
since the end-to-end tests of `boom-program` do not compile. Nothing is
archived. By reading, the rest of the work holds.**

## What fails

`sluice exec main -- moon run program:lint` ends with exit code 101:

```
error[E0433]: cannot find module or crate `boom_judge` in this scope
    --> crates/boom-program/tests/end_to_end/../../../boom/src/tests/support.rs:1849:26
     |
1849 |         let mut judged = boom_judge::page::page(db, claim, version, "blob:sha256-")
     |                          ^^^^^^^^^^ use of unresolved module or unlinked crate `boom_judge`
error: could not compile `boom-program` (test "end_to_end") due to 1 previous error
```

`crates/boom-program/tests/end_to_end` takes in
`crates/boom/src/tests/support.rs` as a module, and `boom-program` does not
depend on `boom-judge`. This change added the call, in `held_to_pages`.
`program:test` compiles the same file, so it fails too.

The compiler stops at this error, so `program:lint` has to be run again
after the fix: it can have more to say about the functions that this change
added to `support.rs`.

## The checks

`sluice exec bolt/boom-29-december` was started once and ended before its
verdict, with nothing recorded: an instruction that came during the run says
to run no tests on this computer, and that a bolt's whole tests run on the
Mac Studio. No test was run in this stage to its end.

Run once at this head, through `sluice exec main -- moon run`:

- passed, from moon's cache: `boom:format`, `judge:format`,
  `program:format`, `boom:lint` and `judge:lint`;
- failed: `program:lint`, as above.

Owed, on the bolt's newest head and after the fix: `boom:test`, `judge:test`
with its WebAssembly module, `program:test` and the rest of the gate's
tasks. Each task of `tasks.md` whose check is a test has that run owed. The
figures of `boom:measure-book` on 10,000 entries and on a real store, which
the design wants before the landing, are not in the change's documents.

## OpenSpec

- `openspec instructions apply --json`: 21 of 21 tasks done, `all_done`.
- `openspec validate --strict`: the change is valid.
- `openspec archive`: not run.

## The requirements

Each was read against the code and its test. "Holds" means by reading: no
test ran.

| Requirement | Finding |
|---|---|
| The rows give each level of the store | holds: `write_system`, `write_repositories` and `write_contexts`; the 4 scenarios are in `each_level_of_the_store` |
| The rows give each level that a version binds | holds: `view::binds_at` serves the rows and `claim_levels`; the 5 scenarios are in `each_level_that_a_version_binds`, that of a context of no repository on tables changed by hand, since no such proposal counts |
| The rows give each paragraph of each version | holds: a repeated version counts for nothing, so no row is written twice; the 3 scenarios are in `each_paragraph_of_a_version` |
| A row's HTML names an image by its fingerprint | holds: both scenarios are in the same test |
| The rows give the claims that a narrative includes | holds: `page::first_naming` serves the rows and the page; both scenarios have their test |
| The rows give each note with whether it is open | holds: the 3 scenarios are in `a_note_open_and_answered`, that of two answers on tables changed by hand, since the judge counts no answer to a note that is not open |
| Each page opens from the rows alone | holds in the code; the helper that proves it for the machine's build is the one that does not compile in `boom-program` |
| An event writes only the rows that it changes | holds: the 3 scenarios are in `an_event_writes_the_rows_that_it_changes` |
| An event writes only the rows of the book that it changes | holds: `write_book` compares by position and deletes past the end; the 4 scenarios have their test |
| The module's tables say that it writes the pages | holds: `the_tables_name_the_pages` |
| The tables of the book's pages are for a reader that runs no judge | holds: no command and no page reads the five; the 3 scenarios are in `no_command_reads_the_pages_rows` and `tables_of_a_boom_that_wrote_no_page` |
| Boom makes a made-up log of any length | holds: `a_made_up_log_counts` and `the_same_log_twice` |

The 16 files of `examples/` differ from the bolt's only in the rows of the
five tables, and together they hold rows of each.
