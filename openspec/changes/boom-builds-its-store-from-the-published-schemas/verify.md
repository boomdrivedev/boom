# Verify: boom-builds-its-store-from-the-published-schemas

Verified on 2026-12-25 at `7ab78cc2`, on
`change/boom-builds-its-store-from-the-published-schemas`, against
`bolt/booms-records-have-one-definition` at `51b7e5fc`.

**Verdict: the work falls short on one point, and the change is not
archived.** The checks pass, all 30 tasks are done, and `openspec validate
--strict` passes. The code and its tests hold each requirement of the ten
delta specs. One requirement of the main specs, which the change makes
false, has no delta.

## What falls short

`openspec/specs/ledger-examples/spec.md`, "The examples hold each state of
an intent", still says that Boom's examples SHALL hold "a
`v6.IntentAnswered`, which counts for nothing". Its scenario "Intents among
the examples" still finds "a `v6.IntentAnswered` that counts for nothing".

The work does the opposite, as the change means it to:

- `examples/intents.json` lost that event (task 5.5), and the test
  `examples::intents_among_the_examples` no longer looks for one.
- The one `v6.IntentAnswered` left is in `examples/stopped.json`, where it
  stops the tables and has no judgment, so it does not count for nothing.

The archive would leave that text in the main spec beside the change's own
"An example's tables stop before an event that boom does not read" (the
same spec) and "The tables stop before an event that boom does not read"
(record-store), which it contradicts.

What it needs: in the change's `specs/ledger-examples/spec.md`, the
requirement "The examples hold each state of an intent" under MODIFIED,
whole with its three scenarios, without the `v6.IntentAnswered` in its text
and in the scenario "Intents among the examples". No code changes.

## The checks

Run once, with no command: `sluice exec
bolt/booms-records-have-one-definition`. Exit 0: `Tasks: 26 completed (21
cached)`, `passed: 25 tasks (21 replayed)`, so 21 results are those of an
earlier run on the same inputs. The logs that it gave:

- `boom:test`: 1390 passed, 0 failed, 1 ignored; the end-to-end suite, 38
  passed.
- `judge:test`: 122 passed on the machine; the WebAssembly module in bun,
  43 pass, 0 fail.

## OpenSpec

- `openspec instructions apply --change
  boom-builds-its-store-from-the-published-schemas --json`: `state`
  `all_done`, 30 tasks, 30 complete, 0 remaining.
- `openspec validate boom-builds-its-store-from-the-published-schemas
  --strict`: `Change 'boom-builds-its-store-from-the-published-schemas' is
  valid`.

## The delta specs against the work

Each test named is in the logs above, and passed.

| Spec | Held by |
|---|---|
| schema-pin | `tests::published::`, the end-to-end `schemas::`, `root:schemas`; `headwater check`, below |
| ledger-events | `tests::events::`, `keys::a_keys_events*`, `intents::an_intents_act_where_the_store_offers_version_1_alone`, `host::boom_host_refuses_an_event_that_boom_does_not_commit`; the judge's `entry::tests::` |
| record-store | `tests::stopped::`, `ledger::a_skipped_event_is_said_once`; the judge's `ledger::tests::` |
| boom-host | `stopped::a_read_through_another_process_gives_the_stop`, `stopped::boom_host_refuses_a_commit_to_a_stopped_store`, `stopped::boom_host_says_a_stop_once`, `host_log::the_log_says_a_stop_once` |
| judge | the WebAssembly test of the example `stopped`, and of the readings |
| ledger-examples | `examples::the_example_that_stops`, and the check of what the examples hold |
| persons-acts | `tests::keys::` |
| rounds | `stopped::a_wait_*` |
| session-context | `stopped::a_hook_*` |
| narrative-page | `stopped::a_page_of_a_stopped_store`, `stopped::a_note_from_a_page_of_a_stopped_store` |
| versioning | the cases of `nix/tests/policy.nix` |

The text searches of tasks 3.1, 3.3, 6.8 and 7.3 were run again, and pass.

`headwater check`, run on the tree outside sluice, names the commit
`f3135766a4453a7ad47ccefc1886a829d7e2704b` and the branch `stable`, as the
scenario "The pin asked about" asks. It exits 1: `gh: Branch not found
(HTTP 404)`, for `boomdrivedev/schemas` has no branch `stable` yet. No
bolt's gate asks for it. The bolt cannot land on `main` until that branch
holds the pinned set, as the proposal says.

## Notes, none of which holds the change back

- `stopped::boom_host_says_a_stop_once` looks three times at a store that
  is stopped already; no test brings three more events by the sync, as the
  scenario "One line for one stop" words it. `Heard::stop` compares the
  stop alone, so later events change nothing of it.
- `stopped::verify_of_an_entry_changed_before_the_stop` asserts that the
  exit code is not 0, where the scenario says 3. The code gives 3, as each
  store whose tree does not hold does.
