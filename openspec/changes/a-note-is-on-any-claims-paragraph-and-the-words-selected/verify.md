# Verify: a-note-is-on-any-claims-paragraph-and-the-words-selected

The branch `change/a-note-is-on-any-claims-paragraph-and-the-words-selected`
at `02e0b4f`, verified on 2026-12-08.

**Outcome: the whole checks fail. `boom:test` did not finish inside
sluice's bound of 10 minutes: the test
`tests::scale::a_command_does_not_grow_with_the_log` was still running
when sluice ended the run. The change is not archived, and goes back to
its code stage.**

OpenSpec's own reads pass, and each scenario of the delta specs has a
test that does what it says, which passed in this run.

## The whole checks

The run, as the repository's instructions name the checks:

```
devenv shell -- sluice exec main -- moon run :#check-static :#check-fast --summary normal
```

The first call of this command ran no task. sluice refused it before
moon started: `sluice: sluice's host process answers on no socket at
/private/tmp/sluice-501/host-a14228014e.sock`. The host then answered
(`sluice overview --json`), and the same command ran the checks one
time. That run is the run that this report gives.

It exited 1, with sluice's words `timed out`, after 600 seconds, which
is the `timeout = "10m"` of `[branches.main]` in `.config/sluice.toml`.

| state | tasks |
|---|---|
| ran, passed | `boom:format`, `boom:lint`, `boom:typecheck`, `judge:format`, `judge:lint`, `judge:typecheck`, `judge:test`, `claude-code:typecheck`, `claude-code:test`, `nix:lint`, `nix:typecheck`, `nix:test`, `site:install`, `site:format`, `site:lint`, `site:typecheck`, `site:test`, `site:build`, `root:format`, `root:toolchain`, `root:terms`, `root:specs`, `root:changes`, `root:changes-cases`, `root:versions`, `root:release`, `root:marketplace` |
| replayed from the cache, passed | `claude-code:format`, `claude-code:lint`, `models:typecheck` |
| did not finish | `boom:test` |

`boom:test` (`cargo test -p boom`):

- The crate's own tests: `running 992 tests`. 990 passed, 0 failed,
  and 1 was ignored (`tests::examples::write_examples`, the writer of
  the examples).
- `tests::scale::a_command_does_not_grow_with_the_log` did not end.
  After about 60 seconds of the test binary, cargo said `test
  tests::scale::a_command_does_not_grow_with_the_log has been running
  for over 60 seconds`. moon then said `boom:test (running for 600s)`,
  and sluice said `timed out`.
- The integration tests `tests/end_to_end` and the doc-tests did not
  run, because the crate's own tests did not end.

The run of the change before this one,
`a-persons-round-ends-in-three-acts-that-boom-wait-returns` at
`7d7a517`, passed all of `boom:test` with this command, in the same
bound. The test was not run again. The cause is not proved here. The
change's diff alters the path that the test measures, on a log of
20,000 proposals of rule set 5:

- `crates/judge/src/judge.rs`: from rule set 5, `check_answers` runs
  for each proposal of each kind, and before it ran only for a
  narrative.
- `crates/judge/src/tables.rs`: `load_state_for` reads the notes of
  each claim that a scope names (`WHERE claim = ?`), and before it read
  only the notes of a narrative. `read_all_paragraphs` and
  `read_body_of` read the body of each version of each kind.
- `crates/judge/src/ledger.rs`: the table `notes` changes its columns,
  so each store builds its tables again from its log.

The other tests that ran:

- `judge:test`: the judge's own tests, 79 passed; its WebAssembly
  module, which replays each example ledger in bun, 20 passed and 0
  failed. Among them are `gives the page of an invariant's version` and
  `gives null for a version that no claim of the example has`.
- `root:specs`: 32 passed, 0 failed.
- `claude-code:test`: `the session hook passes every case` and `the
  write hook passes every case`.
- `nix:test`: `every case holds`.

The run's warnings are moon's own, about its shared cache and the
hashing of the folders under `.claude/skills`. The site's build warns
of an empty collection `i18n`. None of these fails a task.

## OpenSpec

- `openspec instructions apply --change a-note-is-on-any-claims-paragraph-and-the-words-selected --json`:
  `state` `all_done`, 20 of 20 tasks complete.
- `openspec validate a-note-is-on-any-claims-paragraph-and-the-words-selected --strict`:
  `Change 'a-note-is-on-any-claims-paragraph-and-the-words-selected' is valid`.

## The specs against the work

Each scenario of the ten delta specs has a test that does what it says.
Each of these tests is among the crate's own tests or `judge:test`, and
each passed in this run.

| spec | requirement | where the work proves it |
|---|---|---|
| narrative-notes | A person writes a note on a paragraph | `notes.rs` `a_note_written`, `a_note_on_an_invariants_statement`, `a_note_on_a_paragraph_of_a_decisions_body`, `two_persons_and_no_person`, `a_note_without_a_key_is_refused` |
| narrative-notes | A note names what it meant | `notes.rs` `a_person_not_registered`, `an_agents_note`, `a_note_signed_with_key`; `each_refusal_of_boom_notes_input`: a version that the store does not hold, a paragraph the version does not have, a paragraph of a claim with no body |
| narrative-notes | A note's name | `notes.rs` `the_same_note_twice`, `a_note_with_no_selected_words_keeps_its_name`, `the_same_words_on_other_selected_words` |
| narrative-notes | A note is open until a version answers it | `notes.rs` `an_amendment_answers_the_note`, `an_amendment_of_an_invariant_answers_its_note`, `an_amendment_that_leaves_a_note_open`, `an_amendment_of_a_decision_that_leaves_a_note_open`, `the_answer_rejected`, `a_note_of_a_narrative_answered_by_an_invariant` |
| narrative-notes | A query gives the open notes of an elaboration | `notes.rs` `the_open_notes_of_an_elaboration`, `an_open_note_on_an_invariant_of_an_elaboration`, `an_elaboration_with_no_open_note`, `an_elaboration_query_in_its_form` |
| narrative-notes | A note holds the words selected in its paragraph | `notes.rs` `words_selected_in_a_paragraph`, `words_selected_in_a_statement`; `each_refusal_of_boom_notes_input`: words the paragraph does not hold, words it holds twice |
| narrative-notes | A note on any claim comes with rule set 5 | `notes.rs` `a_note_of_rule_set_4_on_an_invariant`, `a_note_on_a_statement_of_another_fingerprint` |
| narrative-notes | The judge finds a note's selected words in its paragraph | `notes.rs` `selected_words_that_the_paragraph_does_not_hold`, `words_before_of_more_than_32_characters` |
| narrative-notes | A version of any claim answers notes from rule set 5 | `notes.rs` `a_version_of_rule_set_4_of_an_invariant_that_answers_a_note`, `a_version_of_rule_set_4_of_an_invariant_with_a_note_open` |
| narrative-notes | boom show gives the notes on a version of any claim | `notes.rs` `an_open_note_on_an_invariant_shown`, `a_note_with_no_selected_words_shown` |
| narratives | The paragraphs of a body | `narratives.rs` `a_heading_text_and_a_list`, `a_thematic_break`; the nested list in `crates/judge/src/narrative.rs` |
| narratives | boom show gives the paragraphs of a version | `narratives.rs` `a_paragraphs_fingerprint`, `the_statement_as_paragraph_0`, `the_paragraphs_of_a_decision_in_words`, `the_paragraphs_of_a_claim_with_no_version_named` |
| narrative-page | The notes on the page | `page.rs` `a_note_at_its_paragraph`, `a_note_on_the_statement`, `a_note_answered_by_the_next_version` |
| narrative-page | A note written on the page | `page.rs` `a_note_sent`, `a_note_sent_on_the_statement`, `a_form_from_another_site`, `no_key_in_the_settings` |
| narrative-page | A note form takes the selected words | `page.rs` `a_note_on_selected_words_sent_from_the_page`, `selected_words_that_the_paragraph_does_not_hold_sent_from_the_page`, `selected_words_in_a_notes_box` |
| narrative-page | A note written on a claim's page | `page.rs` `a_note_sent_on_an_invariants_statement`, `a_note_sent_on_a_decisions_paragraph`, `a_claims_page_with_no_key` |
| judge | The judge gives a narrative's page | `narratives.rs` `the_judges_page_gives_its_paragraphs`, `…_a_claim_at_its_paragraph`, `…_a_claim_that_two_paragraphs_name_after_the_first`, `…_a_claim_that_no_paragraph_names_as_unnamed`, `…_a_claim_that_the_title_names_as_unnamed`, `the_judges_page_of_a_version_that_is_no_narrative`, `the_judges_page_of_a_version_that_the_tables_do_not_hold`; `examples.rs` `the_pages_of_an_example_replayed`; the WebAssembly test's replay of each example |
| judge | A page's included claim gives its version, kind, statement and status | `narratives.rs` `the_judges_page_gives_an_included_claim_as_json`, `…_an_included_version_that_a_later_version_superseded`; the WebAssembly test `gives null for a version that no claim of the example has` |
| judge | The judge gives the page of a version of any claim | `narratives.rs` `the_judges_page_of_an_invariant`, `the_judges_page_of_a_decision`; the WebAssembly test `gives the page of an invariant's version` |
| judge | Each paragraph of a page gives its words | `narratives.rs` `the_judges_page_gives_a_paragraphs_words`, `the_judges_page_gives_the_statements_paragraph` |
| claim-versions | A claim shown by its name | `boom-show/3` in `claims.rs` and `edges.rs`; `command_line.rs` `a_show_answered_as_json` |
| claim-versions | boom supersede answers the notes of the claim that it versions | `supersede.rs` `a_supersession_that_answers_a_note`, `a_supersession_that_leaves_a_note_open` |
| command-line | The commands; one JSON object with its format | `command_line.rs` `a_note_answered_as_json` (`boom-note/2`), `a_note_on_an_invariant_answered_as_json`, `a_show_answered_as_json` (`boom-show/3`) |
| repository-rules | Answered in one JSON object; nothing where nothing is declared | `boom-query/3` in `query.rs` and `mcp.rs` |
| rounds | boom wait gives each note's claim and selected words | `wait.rs` `a_send_back_of_an_invariant_with_a_note_on_selected_words`, `a_note_with_no_selected_words` |
| ledger-events | An entry's definition takes each form that boom wrote | `events.rs` `every_entry_that_boom_writes`, `a_note_of_rule_set_5_on_a_statement_with_selected_words`, and the table of form refusals: selected words with no words (`/selected/words fails minLength`), words before of 33 characters (`/selected/before fails maxLength`) |
| ledger-examples | The examples hold each event, rule set, table and shape of batch | `examples.rs` `what_the_examples_hold` (each rule set from 0 to `RULES`, 5), `a_table_that_no_example_fills`, `a_shape_that_no_example_closes`, `a_round_that_no_example_sends_back` |
| ledger-examples | The examples hold a note on any claim | `examples.rs` `what_the_examples_hold` (a note on a claim that is not a narrative, on a statement, with selected words, and a version of a claim that is not a narrative that answers a note), `a_note_on_a_claim_that_no_example_writes`, `selected_words_that_no_example_holds` |

The pages of tasks 6.1 to 6.3 give the new words. `README.md`,
`CLAUDE.md` and `site/src/content/docs/commands.md` give `--selected`,
`--paragraphs` and `--answers`. The three skills say that a note is on
any claim's statement or paragraph, with the words selected in it, and
that a new version answers each open note with `--answers`.

Two observations do not fail the change:

- claim-versions "A supersession that answers a note" says that `boom
  show tests-as-units` gives the note as answered. Its test reads the
  answer from the store's state (`State::answer_of`), which `boom show`
  reads too, and not from `boom show`'s answer.
- The doc comment of `query` in `crates/boom/src/cli.rs` says
  `boom-query/1`, and the answer is `boom-query/3`. The comment was
  wrong before this change, on its base too.

## What goes back to the code stage

`boom:test` must end inside sluice's bound with each test passing. The
test `tests::scale::a_command_does_not_grow_with_the_log` was still
running after about 9 minutes on this branch. It builds a log of 20,000
invariants proposed under rule set 5. Find what makes it slow, fix it,
and keep the test as it is.
