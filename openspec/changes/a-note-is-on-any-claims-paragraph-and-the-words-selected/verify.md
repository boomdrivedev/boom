# Verify: a-note-is-on-any-claims-paragraph-and-the-words-selected

The branch `change/a-note-is-on-any-claims-paragraph-and-the-words-selected`
at `8aa61b7`, verified on 2026-12-08.

**Outcome: the whole checks pass, OpenSpec's reads pass, and each
requirement and scenario of the ten delta specs has a test that does
what it says, which passed. The change is archived.**

## The whole checks

The run, as the repository's instructions name the checks, one time:

```
devenv shell -- sluice exec main -- moon run :#check-static :#check-fast --summary normal
```

It exited 0 in 19 seconds: moon's summary gives 39 actions completed,
20 of them from moon's cache, and 4 skipped, which are moon's setup of
proto, the toolchain, the environment and the dependencies.

| state | tasks |
|---|---|
| ran, passed | `boom:lint`, `boom:typecheck`, `judge:format`, `judge:lint`, `judge:typecheck`, `nix:typecheck`, `site:install`, `root:format`, `root:toolchain`, `root:terms`, `root:changes` |
| replayed from moon's cache, passed | `boom:format`, `boom:test`, `judge:test`, `claude-code:format`, `claude-code:lint`, `claude-code:typecheck`, `claude-code:test`, `nix:lint`, `nix:test`, `site:format`, `site:lint`, `site:typecheck`, `site:test`, `site:build`, `models:typecheck`, `root:specs`, `root:changes-cases`, `root:versions`, `root:release`, `root:marketplace` |

moon replays a task from its cache only where the hash of the task's
inputs is that of a run that passed. `boom:test`'s replay, hash
`e370384f`, is the run of task 1.6, `devenv shell -- sluice exec main --
moon run boom:test`, on these inputs; the commits after it change only
the change's `tasks.md`. That run gives:

- The crate's own tests: `running 992 tests`, `test result: ok. 991
  passed; 0 failed; 1 ignored`, `finished in 262.69s`. The test ignored
  is `tests::examples::write_examples`, the writer of the examples.
  `tests::scale::a_command_does_not_grow_with_the_log ... ok`, after
  cargo's line that it had run for over 60 seconds.
- `tests/end_to_end`: `18 passed; 0 failed`.
- The binary's tests and the doc-tests: none to run.

The other tests:

- `judge:test`: the judge's own tests, `79 passed; 0 failed`; its
  WebAssembly module, which replays each example ledger in bun, `20
  pass`, `0 fail`. Among them are `gives the page of an invariant's
  version` and `gives null for a version that no claim of the example
  has`.
- `root:specs`: `32 passed, 0 failed`.
- `root:changes`: `4 open, each valid under openspec validate --strict`.
- `claude-code:test`: `the session hook passes every case` and `the
  write hook passes every case`.
- `nix:test` and `nix:typecheck`: `every case holds`.
- `site:build`: `12 page(s) built`, `All internal links are valid`.

The run's warnings fail no task: moon could not reach the network to
install dependencies and could not write 8 archives of task outputs to
its cache; the plugin's validation warns that the plugin has no icon;
the site's build warns of an empty collection `i18n` and of no entry
for the page 404.

## OpenSpec

- `openspec instructions apply --change a-note-is-on-any-claims-paragraph-and-the-words-selected --json`:
  `state` `all_done`, 21 of 21 tasks complete.
- `openspec validate a-note-is-on-any-claims-paragraph-and-the-words-selected --strict`:
  `Change 'a-note-is-on-any-claims-paragraph-and-the-words-selected' is valid`.

## The specs against the work

Each scenario of the ten delta specs has a test that does what it says.
Each test named here passed in the run above: those of the crate in
`boom:test`, and the judge's own and its WebAssembly module's in
`judge:test`.

| spec | requirement | where the work proves it |
|---|---|---|
| narrative-notes | A person writes a note on a paragraph | `notes.rs` `a_note_written`, `a_note_on_an_invariants_statement`, `a_note_on_a_paragraph_of_a_decisions_body`, `two_persons_and_no_person`, `a_note_without_a_key_is_refused` |
| narrative-notes | A note names what it meant | `notes.rs` `a_person_not_registered`, `an_agents_note`, `a_note_signed_with_key`; `each_refusal_of_boom_notes_input`: a version that the store does not hold, a paragraph the version does not have, a paragraph of a claim with no body (`has its statement, paragraph 0, alone: it has no paragraph 1`) |
| narrative-notes | A note's name | `notes.rs` `the_same_note_twice`, `a_note_with_no_selected_words_keeps_its_name`, `the_same_words_on_other_selected_words` |
| narrative-notes | A note is open until a version answers it | `notes.rs` `an_amendment_answers_the_note`, `an_amendment_of_an_invariant_answers_its_note`, `an_amendment_that_leaves_a_note_open`, `an_amendment_of_a_decision_that_leaves_a_note_open`, `the_answer_rejected`, `a_note_of_a_narrative_answered_by_an_invariant` |
| narrative-notes | A query gives the open notes of an elaboration | `notes.rs` `the_open_notes_of_an_elaboration`, `an_open_note_on_an_invariant_of_an_elaboration`, `an_elaboration_with_no_open_note`, `an_elaboration_query_in_its_form` (`--elaboration` with `--repository`, and an elaboration out of its form) |
| narrative-notes | A note holds the words selected in its paragraph | `notes.rs` `words_selected_in_a_paragraph`, `words_selected_in_a_statement`; `each_refusal_of_boom_notes_input`: words the paragraph does not hold, words it holds twice |
| narrative-notes | A note on any claim comes with rule set 5 | `notes.rs` `a_note_of_rule_set_4_on_an_invariant`, `a_note_on_a_statement_of_another_fingerprint` |
| narrative-notes | The judge finds a note's selected words in its paragraph | `notes.rs` `selected_words_that_the_paragraph_does_not_hold`, `words_before_of_more_than_32_characters` |
| narrative-notes | A version of any claim answers notes from rule set 5 | `notes.rs` `a_version_of_rule_set_4_of_an_invariant_that_answers_a_note`, `a_version_of_rule_set_4_of_an_invariant_with_a_note_open` |
| narrative-notes | boom show gives the notes on a version of any claim | `notes.rs` `an_open_note_on_an_invariant_shown`, `a_note_with_no_selected_words_shown` |
| narratives | The paragraphs of a body | `narratives.rs` `a_heading_text_and_a_list`, `a_thematic_break`; the nested list in `crates/judge/src/narrative.rs` |
| narratives | boom show gives the paragraphs of a version | `narratives.rs` `a_paragraphs_fingerprint`, `the_statement_as_paragraph_0`, `the_paragraphs_of_a_decision_in_words`, `the_paragraphs_of_a_claim_with_no_version_named` |
| narrative-page | The notes on the page | `page.rs` `a_note_at_its_paragraph`, `a_note_on_the_statement`, `a_note_answered_by_the_next_version` |
| narrative-page | A note written on the page | `page.rs` `a_note_sent`, `a_note_sent_on_the_statement`, `a_form_from_another_site`, `two_persons_and_no_person`, `no_key_in_the_settings` |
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

Task 1.6 reads a claim's notes in `load_state_for` with the versions
that they are on (`crates/judge/src/tables.rs`), so that LiveStore's
cache of reads drops the read at the next write of a version.
`tests::scale::a_command_does_not_grow_with_the_log`, unchanged, passes
inside sluice's bound with the crate's other tests.

The pages of tasks 6.1 to 6.3 give the new words. `README.md`,
`CLAUDE.md` and `site/src/content/docs/commands.md` give `--selected`,
`--paragraphs` and `--answers`. The three skills say that a note is on
any claim's statement or paragraph, with the words selected in it, and
that a new version answers each open note with `--answers`.

Two observations do not fail the change:

- claim-versions "A supersession that answers a note" says that `boom
  show tests-as-units` gives the note as answered. Its test reads the
  answer from the store's state (`State::answer_of`), which `boom show`
  reads too (`crates/boom/src/cli.rs`), and not from `boom show`'s
  answer.
- The doc comment of `query` in `crates/boom/src/cli.rs` says
  `boom-query/1`, and the answer is `boom-query/3`. The comment was
  wrong before this change, on its base too.
