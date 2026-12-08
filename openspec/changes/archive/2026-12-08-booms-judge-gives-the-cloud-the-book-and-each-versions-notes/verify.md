# Verify

The change `booms-judge-gives-the-cloud-the-book-and-each-versions-notes`
on `change/booms-judge-gives-the-cloud-the-book-and-each-versions-notes`
at `141a91b4`, cut from `bolt/a-persons-round-ends-in-three-acts`. The
work holds: the whole checks pass, OpenSpec takes the change, and each
requirement and scenario of its four delta specs has a test that passes.

## The whole checks

`sluice exec main -- moon run :#check-fast`, the layer that holds every
project's format, lint, typecheck and tests, exit 0:
`Tasks: 31 completed (8 cached)`, in 3m 17s.

- `boom:test`: 1065 passed, 0 failed, 1 ignored (`write_examples`, run
  by hand); the end-to-end suite 18 passed.
- `judge:test`: 83 passed natively; the WebAssembly module in bun, 27
  pass, 0 fail.
- `boom`, `judge`, `claude-code`, `nix`, `site`, `models` and `root`:
  each format, lint and typecheck task passes, with `claude-code:test`,
  `nix:test`, `site:test`, `site:build`, `root:terms`, `root:specs`
  (33 passed), `root:changes`, `root:changes-cases`, `root:versions`,
  `root:release`, `root:marketplace` and `root:toolchain`.

moon warned that it could not write the archive of `boom:test`'s outputs
into `.moon/cache/outputs/` under sluice's bound. The warning is of the
cache, not of a check, and the tree is clean after the run.

Three runs before this one ran no check. Two wrapped the command in
`devenv shell` inside `sluice exec`, whose bound refused nix's daemon
socket (`cannot connect to socket at '/nix/var/nix/daemon-socket/socket':
Operation not permitted`); sluice enters devenv itself through
`[tests] toolchain`. One found sluice's host on no socket for a moment,
with a broken pipe in the host's log at that second.

## OpenSpec

- `openspec instructions apply --change booms-judge-gives-the-cloud-the-book-and-each-versions-notes --json`:
  `state` `all_done`, the 12 tasks of `tasks.md` each done.
- `openspec validate booms-judge-gives-the-cloud-the-book-and-each-versions-notes --strict`:
  `Change 'booms-judge-gives-the-cloud-the-book-and-each-versions-notes' is valid`.

## The specs against the work

Each scenario and the test that proves it, each passing in the run
above.

### judge

| Scenario | Test |
|---|---|
| An example's book by the native judge | `tests::examples::the_book_of_an_example_replayed` |
| The book of another outline | `tests::views::the_book_of_another_outline` |
| An outline that the tables do not hold | `tests::views::an_outline_that_the_tables_do_not_hold` |
| The book shown as the judge gives it | `tests::views::the_book_shown_as_the_judge_gives_it` |
| A narrative's open notes in the book | `tests::views::a_narratives_open_notes_in_the_book` |
| An example's book by the WebAssembly judge | bun: "makes the rows of each table, … and the book of the example `<name>`", for each of the 9 examples |
| A book that the WebAssembly judge does not make | bun: "names the example and book where a book is not the judge's" |
| No book as JSON | bun: "gives null for the book of an outline that the example does not hold" |
| An open note as JSON | `tests::judge_notes::an_open_note_as_json` |
| An answered note as JSON | `tests::judge_notes::an_answered_note_as_json` |
| A note at its paragraph | `tests::judge_notes::a_note_at_its_paragraph` |
| A note on an invariant's statement | `tests::judge_notes::a_note_on_an_invariants_statement` |
| Two notes on one paragraph | `tests::judge_notes::two_notes_on_one_paragraph` |
| A version with no note | `tests::judge_notes::a_version_with_no_note` |
| A note answered by the next version | `tests::judge_notes::a_note_answered_by_the_next_version` |
| The note on its own version's page | `tests::judge_notes::the_note_on_its_own_versions_page` |
| A narrative batch with two open notes | `tests::judge_notes::a_narrative_batch_with_two_open_notes` |
| A note that an accepted version answers | `tests::judge_notes::a_note_that_an_accepted_version_answers` |
| A note on the version that waits | `tests::judge_notes::a_note_on_the_version_that_waits` |
| A batch with no note | `tests::judge_notes::a_batch_with_no_note` |

`view::kept` and `view::book_of` in `crates/judge/src/view.rs` give the
kept book where no outline is named or the named one is the book's, the
book of another outline computed from the tables, and none where the
tables hold no outline of that name. `host::book` and the module's
`book` give it as JSON text, and `null` for no book.

### ledger-examples

| Scenario | Test |
|---|---|
| The examples' folder | `tests::examples::the_examples_folder` |
| The pages of an example replayed | `tests::examples::the_pages_of_an_example_replayed` |
| The page of an invariant that a note is on | `tests::examples::the_page_of_an_invariant_that_a_note_is_on` |
| The notes that the examples hold | `tests::examples::what_the_examples_hold` |
| A note on a claim that no example writes | `tests::examples::a_note_on_a_claim_that_no_example_writes` |
| Selected words that no example holds | `tests::examples::selected_words_that_no_example_holds` |
| A waiting batch's note that no example holds | `tests::examples::a_waiting_batchs_note_that_no_example_holds` |
| A note of another version that no page holds | `tests::examples::a_note_of_another_version_that_no_page_holds` |
| The book of an example replayed | `tests::examples::the_book_of_an_example_replayed` |
| An example with no outline | `tests::examples::an_example_with_no_outline` |

Each of the 9 files of `examples/` holds `description`, `accepter`,
`events`, `tables`, `waiting`, `closed`, `pages`, `unsent`, `sends` and
`book`, in that order. `narratives` holds a waiting batch with a note in
its `notes`, its book with an outline, and a page with a note in its
`others`; `rounds` holds two notes in `others`; every other example's
`book` gives `outline` null.

### narrative-page

| Scenario | Test |
|---|---|
| The paragraphs of the judge's page | `tests::page::*`, unchanged by this change |
| The notes of the judge's page | `tests::page::the_notes_of_the_judges_page` |
| The notes of a claim's page | `tests::page::the_notes_of_a_claims_page` |
| Three acts under a narrative batch | `tests::page_acts::three_acts_under_a_narrative_batch` |
| A batch that the judge refuses | `tests::page_acts::a_batch_that_the_judge_refuses` |
| A batch whose notes an accepted version answers | `tests::page_acts::a_batch_whose_notes_an_accepted_version_answers` |

### persons-acts

| Scenario | Test |
|---|---|
| The batches listed | `tests::batches::the_batches_listed` |
| The open notes of a batch listed | `tests::batches::the_open_notes_of_a_batch_listed` |
| Nothing waits | `tests::batches::nothing_waits` |
| Each batch in one sign | `tests::batches::each_batch_in_one_sign` |
| A refused batch is left out | `tests::batches::a_refused_batch_is_left_out` |

## Claims

The change's decision,
`booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch@6a2c8ba11876`,
is proposed in Boom and waits on a person. Its sources,
`the-book-and-the-drawer-take-notes-and-send-them@12aa2fdee62f` and
`booms-judge-is-one-crate-that-the-page-runs-as-webassembly@ffba457dd6e9`,
are accepted.
