# Verify

The work holds, as read at `c0b2d423`, with `bolt/boom-next` at `9223c84d` merged in. No test ran in this stage: the runs owed are named below.

## The checks

`sluice exec bolt/boom-next` ran one time on `c0b2d423` and exited 0: `passed: 11 tasks (5 replayed)`, recorded for that head.

- Format: `boom`, `judge`, `program`, `root`.
- Lint: `boom`, `judge`, `program`, `nix`.
- Type check: `claude-code`, `nix`.
- `root:openspec`.

None of the 11 is a test.

## OpenSpec

- `openspec instructions apply --change boom-takes-the-present-weir --json`: 23 tasks, 23 complete, 0 remaining.
- `openspec validate boom-takes-the-present-weir --strict`: the change is valid.

## Requirements and scenarios

Each was judged by reading the code and its test. Tests are in `crates/boom/src/tests/`.

| Scenario | Test |
|---|---|
| Two proposals at once | `host.rs` `two_proposals_at_once_through_boom_host` |
| A store that moves during a send; a commit during a slow send | `slow_sends.rs` `a_commit_during_a_slow_send` |
| A store that stops during a send | `slow_sends.rs` `a_store_that_stops_during_a_send` |
| A read during a slow send | `slow_sends.rs` `a_read_during_a_slow_send` |
| A send longer than the idle time | `slow_sends.rs` `a_send_longer_than_the_idle_time` |
| A path in each kind of words | `fit.rs` `a_path_in_each_kind_of_words` |
| An event with a path that a store holds | `fit.rs` `an_event_with_a_path_that_a_store_holds` |
| A proposal whose statement holds a token | `fit.rs` `a_proposal_whose_statement_holds_a_token`, and the same through boom host |
| A person's reason that holds a token | `fit_signed.rs` `a_persons_reason_that_holds_a_token` |
| A note from the page | `fit_signed.rs` `a_note_from_the_page` |
| A program that asks boom host | `fit.rs` `a_program_that_asks_boom_host_with_a_token` |
| Keys on a fresh store | `fit.rs` `keys_on_a_fresh_store` |
| A token in an act on a key | `fit.rs` `a_token_or_a_path_in_an_act_on_a_key` |
| Each event of the set has a reading for its fields | `events.rs` `each_event_has_a_reading_of_its_fields` |
| The five scenarios of a new body | `fit_bodies.rs`, one test for each |
| The two scenarios of a body that a store holds | `fit_bodies.rs`, one test for each |
| Two entries that hold a token | `import_ledger.rs` `entries_that_hold_a_token_stop_the_move` |
| An old ledger with each act on a key | `import_ledger.rs` `an_old_ledger_with_each_act_on_a_key` |
| A stop in the middle | `verify.rs` `a_verify_that_stops_in_the_middle_loses_nothing` |
| Tables lost and an entry changed | `verify.rs` `a_changed_entry_leaves_the_tables_as_they_were` |
| The log after the tables are built again | `verify.rs` `the_log_is_the_same_after_the_tables_are_built_again` |

The code follows the design's decisions:

- `host::commit` drops the host before the send, and looks at the stop and the base again before the write.
- `Store::sign` calls `Store::look` before it lets go of the store and asks for the key. The look judges the act, then holds its event and each new body to `fit::words`, then to weir's check as the open store speaks its events. So the check of a secret and the bolt's look both stand before the touch. Where `boom host` answers the look, the command makes the check of a secret itself first, so an older `boom host` lets none through.
- `boom init` makes the same checks through `takes_first`, before its key signs.
- `verify_then` checks the tree and the signed heads before it takes a table's file away.
- Each `weir-*` crate is at `959b478c`, and LiveStore is at the revision that Weir's workspace names there.

One wording of design.md differs from the code, and changes no behavior: decision 5 says that the event is checked before the key with a `null` signature. The look gives it an empty signature's frame in its place. Task 7.2 states the look as built.

## Runs owed

Tests not run: they run on the Mac Studio on the bolt's newest head.

- `boom:test`, `judge:test`, `program:test` and `claude-code:test`.
- The ignored `each_stored_text_passes_weirs_check` was not run again here. Its counts are those in design.md.
