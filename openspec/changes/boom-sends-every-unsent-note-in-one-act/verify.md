# Verify: boom-sends-every-unsent-note-in-one-act

Branch `change/boom-sends-every-unsent-note-in-one-act` at `b6b610ff`,
verified 2026-12-08.

**Outcome: not archived.** The whole checks fail on `boom:lint`. The change
goes back to its code stage.

## The whole checks

Command, run once:
`devenv shell -- sluice exec main -- moon run :#check-fast`. The layer
`check-fast` holds every task of `check-static` too.

**Result: failed, exit 1.** `boom:lint` failed. moon then stopped the run,
so some tasks did not finish.

The failure, as clippy gives it:

```
boom:lint | error: unnecessary use of `clone` to create a slice from a reference
boom:lint |    --> crates/boom/src/tests/note_sends.rs:288:5
boom:lint |     |
boom:lint | 288 |     assert_eq!(names(&answer), [note.clone()]);
boom:lint |     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
boom:lint |     |
boom:lint |     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#cloned_ref_to_slice_refs
boom:lint |     = note: `-D clippy::cloned-ref-to-slice-refs` implied by `-D warnings`
boom:lint |     = help: to override `-D warnings` add `#[allow(clippy::cloned_ref_to_slice_refs)]`
boom:lint |
boom:lint | error: could not compile `boom` (lib test) due to 1 previous error
task_runner::run_failed
  × Task boom:lint failed to run.
  ╰─▶ Process cargo failed: exit code 101
```

`boom:lint` is tagged `check-static`, so the merge gate fails on it too.

These tasks passed before the stop: `boom:format`, `boom:typecheck`,
`judge:format`, `judge:lint`, `judge:typecheck`, `judge:test` (82 passed,
the WebAssembly replay among them), `claude-code:format`,
`claude-code:lint`, `claude-code:typecheck`, `nix:lint`, `nix:typecheck`,
`nix:test`, `site:install`, `site:format`, `site:lint`, `site:typecheck`,
`site:test`, `site:build`, `models:typecheck`, `root:format`,
`root:toolchain`, `root:specs` (32 passed), `root:changes`,
`root:changes-cases`, `root:versions`, `root:release` and
`root:marketplace`.

These tasks did not finish, so their result is unknown:

- `boom:test`: 1040 tests started. 295 had passed when the run stopped.
  No test of `tests::note_sends` or `tests::page_sends` had run yet.
- `claude-code:test`: the session hook's cases passed. The run stopped
  before the other cases finished.
- `root:terms`: the run stopped while it was compiling.

## OpenSpec

- `openspec instructions apply --change boom-sends-every-unsent-note-in-one-act --json`:
  state `all_done`, with 20 of 20 tasks marked done.
- `openspec validate boom-sends-every-unsent-note-in-one-act --strict`:
  `Change 'boom-sends-every-unsent-note-in-one-act' is valid`.

## The specs against the work

I read each requirement and scenario of the delta specs against the
code and the tests on the branch. Each scenario has a test that
asserts its THEN. The checks above did not run the tests of
`note_sends.rs` and `page_sends.rs`, so these results come from reading
the tests only.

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
| narrative-page: A send from the page | 6 | `a_send_from_the_book`, `a_send_from_a_claims_page`, `a_send_with_nothing_to_send`, `a_back_that_leaves_the_page`, `a_send_where_the_page_knows_no_person`, `a_send_from_another_site` |
| judge: notes not yet sent, sends after a position | 5 | `tests::examples::an_example_replayed` (native judge); `crates/judge/tests/wasm/examples.test.mjs` (module, and the altered first send); `the_judge_reads_the_notes_not_yet_sent_and_the_sends` |
| command-line: The commands of a send | 2 | `tests::command_line::{a_send_answered_as_json, the_sends_answered_as_json}` |
| agent-tools: No tool writes or sends a note | 2 new | `tests::mcp::{a_send_asked_of_the_server, the_instructions_name_the_send}` |
| ledger-events | 3 new | `tests::note_sends::a_sends_event`; `tests::events::{a_definition_for_each_event, a_send_of_rule_set_6, each_refusal_of_a_signed_parts_form}` and `every_entry_that_boom_writes` with sends |
| ledger-examples | 4 changed or new | `tests::examples::{the_examples_folder, what_the_examples_hold, a_note_not_yet_sent_that_no_example_holds, an_example_replayed}`; each of the nine files in `examples/` holds `unsent` and `sends`, and `examples/sends.json` holds one send and one note not yet sent |

I found no gap between the specs and the work. The change is held back
only because the whole checks failed.

## What the code stage must do

1. Remove the clone at `crates/boom/src/tests/note_sends.rs:288`, which
   clippy refuses. For example, write
   `assert_eq!(names(&answer), std::slice::from_ref(&note));`.
2. Run the whole checks again. They must pass, and the tests that this run
   did not finish must run too: `boom:test` (with `tests::note_sends` and
   `tests::page_sends`), `claude-code:test` and `root:terms`.
