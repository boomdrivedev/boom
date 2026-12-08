# Verify: boom-sends-every-unsent-note-in-one-act

Branch `change/boom-sends-every-unsent-note-in-one-act` at `4551277f`,
verified 2026-12-08.

**Outcome: the whole checks pass and the work holds. The change is
archived.**

## The whole checks

Command, run once:
`devenv shell -- sluice exec main -- moon run :#check-fast`. The layer
`check-fast` holds every task of `check-static` too.

**Result: passed, exit 0.** moon completed 31 tasks, 19 of them from its
cache, and none failed:

- `boom:format`, `boom:lint`, `boom:typecheck`, `boom:test`: 1039 passed,
  0 failed, 1 ignored (`tests::examples::write_examples`, which runs only
  with `--ignored`). The 18 tests of the binary passed too. The 42 tests of
  `tests::note_sends` and `tests::page_sends` ran and passed.
- `judge:format`, `judge:lint`, `judge:typecheck`, `judge:test`: 82
  passed. The 24 cases of the WebAssembly module in bun passed, with the
  replay of the examples' `unsent` and `sends` among them.
- `claude-code:format`, `claude-code:lint`, `claude-code:typecheck`,
  `claude-code:test`: the session hook and the write hook pass every case,
  the long stop gave the whole reason, and each skill is at its path.
- `nix:lint`, `nix:typecheck`, `nix:test`.
- `site:install`, `site:format`, `site:lint`, `site:typecheck` (0
  errors), `site:test`, `site:build`.
- `models:typecheck`.
- `root:format`, `root:toolchain`, `root:specs` (32 passed),
  `root:changes` (4 open changes, each valid under
  `openspec validate --strict`), `root:changes-cases`, `root:versions`,
  `root:release`, `root:marketplace`, `root:terms`. Under `sluice exec`
  `root:terms` finds no store, so it checks no term and passes.

moon gave warnings that it could not write its shared cache. They are not
failures of a task.

## OpenSpec

- `openspec instructions apply --change boom-sends-every-unsent-note-in-one-act --json`:
  21 of 21 tasks done, 0 remaining. Task 7.4 records the fix of the clone
  that `boom:lint` refused.
- `openspec validate boom-sends-every-unsent-note-in-one-act --strict`:
  `Change 'boom-sends-every-unsent-note-in-one-act' is valid`.

## The specs against the work

I read each requirement and scenario of the delta specs against the code
and the tests on the branch. Each scenario has a test that asserts its
THEN, and each of those tests passed in the run above.

| Spec | Scenarios | Where the work proves them |
|---|---|---|
| note-sends: A note not yet sent | 7 | `tests::note_sends::{a_note_on_an_accepted_version, a_note_on_a_version_that_waits_is_not_sent, a_note_on_a_version_accepted_after_it, a_note_that_a_send_back_named, a_note_that_a_version_answers, a_note_on_a_dropped_version, another_persons_note_is_not_sent}` |
| note-sends: boom send sends every note not yet sent | 4 | `two_notes_sent`, `the_notes_said`, `nothing_to_send_as_json`, `a_send_again` |
| note-sends: boom send refuses a person it cannot name | 3 | `each_refusal_of_boom_sends_input`, one table of cases |
| note-sends: A send changes no claim | 1 | `the_claims_after_a_send` |
| note-sends: A send counts with the person's name and no signature | 3 | `a_send_of_an_agent`, `a_signed_send`, `a_send_of_rule_set_5`; `check_person` in `crates/judge/src/judge.rs` |
| note-sends: The judge holds a send to the person's notes not yet sent | 4 | `a_note_of_another_person`, `a_note_sent_before`, `a_note_on_a_version_that_waits`, `a_send_of_no_note`; `check_sent` and `State::may_send` also refuse a note named twice, a note that the log does not hold and an answered note |
| note-sends: boom sends gives the sends after a reader's position | 3 | `the_sends_after_a_position`, `a_reader_at_the_head`, `a_send_that_counts_for_nothing_is_not_given` |
| note-sends: boom sends refuses a position it cannot read | 2 | `each_refusal_of_boom_sends_after`, one table of cases |
| narrative-notes: Only a withdrawal and a send count with no signature | 1 new | `an_unsigned_send_of_rule_set_6` |
| persons-acts: A person's act is signed with the person present | 1 new | `a_send_with_no_signature` |
| narrative-page: The bar counts the person's notes not yet sent | 5 | `tests::page_sends::{the_book_with_two_notes_not_yet_sent, a_claims_page_with_a_note_not_yet_sent, no_note_to_send, no_key_in_the_settings, two_persons_and_no_person}` |
| narrative-page: A send from the page | 6 | `tests::page_sends::{a_send_from_the_book, a_send_from_a_claims_page, a_send_with_nothing_to_send, a_back_that_leaves_the_page, a_send_where_the_page_knows_no_person, a_send_from_another_site}`; `send` in `crates/boom/src/page.rs` takes a `back` that starts with one `/` only |
| judge: notes not yet sent, sends after a position | 5 | `tests::examples::an_example_replayed` (native judge); `crates/judge/tests/wasm/examples.test.mjs` (module, and the altered first send); `the_judge_reads_the_notes_not_yet_sent_and_the_sends` |
| command-line: The commands of a send | 2 | `tests::command_line::{a_send_answered_as_json, the_sends_answered_as_json}` |
| agent-tools: No tool writes or sends a note | 2 new | `tests::mcp::{a_send_asked_of_the_server, the_instructions_name_the_send}` |
| ledger-events | 3 new | `tests::note_sends::a_sends_event`; `tests::events::{a_definition_for_each_event, a_send_of_rule_set_6, each_refusal_of_a_signed_parts_form}` and `every_entry_that_boom_writes` with sends |
| ledger-examples | 4 changed or new | `tests::examples::{the_examples_folder, what_the_examples_hold, a_note_not_yet_sent_that_no_example_holds, an_example_replayed}`; each of the nine files in `examples/` holds `unsent` and `sends`, and `examples/sends.json` holds one send and one note not yet sent |

I found no gap between the specs and the work.
