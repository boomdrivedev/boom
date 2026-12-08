# Verify: a-persons-round-ends-in-three-acts-that-boom-wait-returns

The branch `change/a-persons-round-ends-in-three-acts-that-boom-wait-returns`
at `7d7a517`, verified on 2026-12-08.

**Outcome: the whole checks pass and the work holds. The change is
archived.**

## The whole checks

One run, as the repository's instructions name them:

```
devenv shell -- sluice exec main -- moon run :#check-static :#check-fast --summary normal
```

It exited 0: 39 actions completed, 20 of them replayed from the cache,
and 4 skipped (the toolchain's setup). Every task passed.

| state | tasks |
|---|---|
| ran, passed | `boom:format`, `boom:lint`, `boom:typecheck`, `boom:test`, `claude-code:test`, `nix:typecheck`, `site:install`, `root:format`, `root:toolchain`, `root:terms`, `root:changes` |
| replayed from the cache, passed | `judge:format`, `judge:lint`, `judge:typecheck`, `judge:test`, `models:typecheck`, `claude-code:format`, `claude-code:lint`, `claude-code:typecheck`, `nix:lint`, `nix:test`, `site:format`, `site:lint`, `site:typecheck`, `site:test`, `site:build`, `root:specs`, `root:changes-cases`, `root:versions`, `root:release`, `root:marketplace` |
| failed | none |

The tests that ran:

- `boom:test` (`cargo test -p boom`): the crate's own tests, 946
  passed, 0 failed, 1 ignored (the writer of the examples); its
  integration tests `tests/end_to_end`, 18 passed; its doc-tests, none.
  The two tests of `crates/boom/src/tests/signatures.rs` read the rule
  set from `boom::judge::RULES` (`eee9d06`) and pass under rule set 4.
- `judge:test`: the judge's own tests, 72 passed; its WebAssembly
  module, which replays every example ledger in bun, 19 passed, 0
  failed.
- `root:specs`: 31 passed, 0 failed.

The run's warnings are moon's own, about its cache and the hashing of
the folders under `.claude/skills`, and the site's build warns of an
empty collection `i18n`; none fails a task.

## OpenSpec

- `openspec instructions apply --change a-persons-round-ends-in-three-acts-that-boom-wait-returns --json`:
  `state` `all_done`, 19 of 19 tasks complete.
- `openspec validate a-persons-round-ends-in-three-acts-that-boom-wait-returns --strict`:
  `Change 'a-persons-round-ends-in-three-acts-that-boom-wait-returns' is valid`.

## The specs against the work

Each scenario of the six delta specs has a test that does what it says,
and each of those tests passed in this run's `boom:test` or `judge:test`.

| spec | requirement | where the work proves it |
|---|---|---|
| persons-acts | Only a person accepts or rejects | the earlier tests of `claims.rs`; `rounds.rs` `a_drop_with_no_reason`, `no_note_and_a_reason` |
| persons-acts | Several versions rejected together | `claims.rs` and `withdraw.rs`, read as `boom-reject/4`; `rounds.rs` `a_reject_that_says_neither` |
| persons-acts | A person sends versions back with their open notes | `rounds.rs` `a_narrative_with_two_open_notes`, `a_note_whose_answer_is_sent_back`, `the_notes_before_the_key`, `no_note_and_no_reason`, `no_note_and_a_reason` |
| persons-acts | A person drops versions | `rounds.rs` `a_drop_with_no_reason`, `a_drop_and_a_send_back` |
| persons-acts | The judge holds a send back to the open notes of what it rejects | `rounds.rs` `a_note_of_another_narrative`, `a_round_under_rule_set_3`, `a_note_answered_by_a_version_that_stands`; the judge's check in `judge.rs` (`ROUNDS`, `check_sent_back`) |
| rounds | boom wait waits on one version | `wait.rs` `a_version_accepted_already`, `the_person_accepts_while_boom_wait_waits`, `a_newer_draft`, and the row "a version that the store does not hold" of `each_refusal_of_boom_waits_input` |
| rounds | boom wait waits on each version of an origin | `wait.rs` `the_rounds_of_an_origin` (two batches of one origin, the round that ends on its last version, the next round) and the row "an origin of another form" |
| rounds | What ends a round | `wait.rs` `a_send_back`, `a_drop`, `a_withdrawal`, `a_reject_that_says_neither`, `an_accept_and_a_drop_of_one_origin`; `round.rs` `an_end_of_each_word` |
| rounds | boom wait gives each act and each note | `wait.rs` `a_send_back_with_two_notes`, `the_words_of_a_send_back` |
| rounds | boom wait ends at its timeout | `wait.rs` `the_time_ends` and the row "a time of another form" |
| rounds | boom wait writes nothing and holds the store only to read | `wait.rs` `an_accept_while_boom_wait_waits_with_no_boom_host`, `no_store` |
| narrative-page | What the page gives | `page.rs` `the_accept_of_a_proposed_version`; `page_acts.rs` `the_accept_of_a_proposed_version_with_the_key_in_the_settings` |
| narrative-page | The view "Waiting on you" gives the acts that end a round | `page_acts.rs` `three_acts_under_a_narrative_batch`, `a_batch_that_the_judge_refuses` |
| narrative-page | An act sent from the page | `page_acts.rs` `send_back_from_the_page`, `accept_from_the_page`, `drop_from_the_page`, `a_batch_that_waits_no_more`, `an_act_from_another_site` |
| narrative-page | The view gives the commands of a round where the page cannot sign | `page_acts.rs` `no_key_in_the_settings` |
| narrative-page | A narrative's page gives the acts of its batch | `page_acts.rs` `the_acts_on_a_narratives_page` |
| command-line | The commands; Exit codes; One JSON object with its format | `command_line.rs` `a_wait_answered_as_json`, `boom_wait_on_a_send_back`, `a_reject_answered_as_json` |
| ledger-events | An entry's definition takes each form that boom wrote | `events.rs` `every_entry_that_boom_writes` (rejects with each `round` and with `notes`) and the row "a round that is not one" of its form refusals |
| ledger-examples | The examples hold each event, rule set, table and shape of batch | `examples.rs` `what_the_examples_hold`, `a_round_that_no_example_sends_back`, the example `rounds`, and `older_forms` with an entry of rule set 3 |

## The archive

The whole checks pass, every task is done, the change validates
strictly, and the work meets each requirement and scenario of its
specs, so the change is archived with
`openspec archive a-persons-round-ends-in-three-acts-that-boom-wait-returns --yes`.
