# Verify: a-persons-round-ends-in-three-acts-that-boom-wait-returns

The branch `change/a-persons-round-ends-in-three-acts-that-boom-wait-returns`
at `2d5623b`, verified on 2026-12-08.

**Outcome: not archived.** The whole checks fail at `boom:lint`, a task
that the gate requires (`#check-static`). The change goes back to its
code stage.

## The whole checks

One run, as the repository's instructions name them:

```
devenv shell -- sluice exec main -- moon run :#check-static :#check-fast --summary normal
```

It exited 1. `boom:lint` (clippy `-D warnings`) failed:

```
error: very complex type used. Consider factoring parts into `type` definitions
    --> crates/boom/src/page.rs:1890:44
     |
1890 |                     let (targets, causes): (&[(&str, &str)], &[(&str, &str)]) = match batch.shape {
     |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
     |
     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#type_complexity
     = note: `-D clippy::type-complexity` implied by `-D warnings`
error: could not compile `boom` (lib) due to 1 previous error
error: could not compile `boom` (lib test) due to 1 previous error
```

The line comes from `ca7430c` (feat(page): Accept, Send back and Drop
under each batch that waits), a commit of this change. `boom:lint` is
tagged `check-static`, so the queue's gate refuses the branch as it is.

moon stopped at that failure. The tasks that ended before it:

| state | tasks |
|---|---|
| passed | `boom:format`, `boom:typecheck`, `judge:format`, `judge:test` (its WebAssembly module among it), `claude-code:typecheck`, `nix:lint`, `nix:typecheck`, `nix:test`, `site:install`, `site:format`, `site:lint`, `site:typecheck`, `site:test`, `site:build`, `root:format`, `root:toolchain`, `root:terms`, `root:specs`, `root:changes`, `root:changes-cases`, `root:versions`, `root:release`, `root:marketplace` |
| replayed from the cache, passed | `models:typecheck`, `claude-code:format`, `claude-code:lint` |
| failed | `boom:lint` |
| cut short when moon stopped | `boom:test` (780 tests passed and none failed by then), `claude-code:test`, `judge:lint`, `judge:typecheck` |

## OpenSpec

- `openspec instructions apply --change a-persons-round-ends-in-three-acts-that-boom-wait-returns --json`:
  `state` `all_done`, 17 of 17 tasks complete.
- `openspec validate a-persons-round-ends-in-three-acts-that-boom-wait-returns --strict`:
  `Change 'a-persons-round-ends-in-three-acts-that-boom-wait-returns' is valid`.

## The specs against the work

Each scenario of the six delta specs has a test that does what it says.

| spec | requirement | where the work proves it |
|---|---|---|
| persons-acts | Only a person accepts or rejects | the earlier tests of `claims.rs`; `rounds.rs` `a_drop_with_no_reason`, `no_note_and_a_reason` |
| persons-acts | Several versions rejected together | `claims.rs` and `withdraw.rs`, read as `boom-reject/4`; `rounds.rs` `a_reject_that_says_neither` |
| persons-acts | A person sends versions back with their open notes | `rounds.rs` `a_narrative_with_two_open_notes`, `a_note_whose_answer_is_sent_back`, `the_notes_before_the_key` (the words go through `Signer::tell`, which writes standard error, `sign.rs`), `no_note_and_no_reason`, `no_note_and_a_reason` |
| persons-acts | A person drops versions | `rounds.rs` `a_drop_with_no_reason`, `a_drop_and_a_send_back` |
| persons-acts | The judge holds a send back to the open notes of what it rejects | `rounds.rs` `a_note_of_another_narrative`, `a_round_under_rule_set_3`, `a_note_answered_by_a_version_that_stands`; the judge's check in `judge.rs` (`ROUNDS`, `check_sent_back`) |
| rounds | boom wait waits on one version | `wait.rs` `a_version_accepted_already`, `the_person_accepts_while_boom_wait_waits`, `a_newer_draft`, and the table `each_refusal_of_boom_waits_input` |
| rounds | boom wait waits on each version of an origin | `wait.rs` `the_rounds_of_an_origin` (the three scenarios in turn) and the table of refusals |
| rounds | What ends a round | `wait.rs` `a_send_back`, `a_drop`, `a_withdrawal`, `a_reject_that_says_neither`, `an_accept_and_a_drop_of_one_origin`; `round.rs` `an_end_of_each_word` |
| rounds | boom wait gives each act and each note | `wait.rs` `a_send_back_with_two_notes`, `the_words_of_a_send_back` |
| rounds | boom wait ends at its timeout | `wait.rs` `the_time_ends` and the table of refusals |
| rounds | boom wait writes nothing and holds the store only to read | `wait.rs` `an_accept_while_boom_wait_waits_with_no_boom_host`, `no_store`; `cli.rs` `wait` opens the store for each read and tries a later read that cannot run again |
| narrative-page | What the page gives | `page.rs` `the_accept_of_a_proposed_version`; `page_acts.rs` `the_accept_of_a_proposed_version_with_the_key_in_the_settings` |
| narrative-page | The view "Waiting on you" gives the acts that end a round | `page_acts.rs` `three_acts_under_a_narrative_batch`, `a_batch_that_the_judge_refuses` |
| narrative-page | An act sent from the page | `page_acts.rs` `send_back_from_the_page`, `accept_from_the_page`, `drop_from_the_page`, `a_batch_that_waits_no_more`, `an_act_from_another_site` |
| narrative-page | The view gives the commands of a round where the page cannot sign | `page_acts.rs` `no_key_in_the_settings` |
| narrative-page | A narrative's page gives the acts of its batch | `page_acts.rs` `the_acts_on_a_narratives_page` |
| command-line | The commands; Exit codes; One JSON object with its format | `command_line.rs` `a_wait_answered_as_json`, `boom_wait_on_a_send_back`, `a_reject_answered_as_json` |
| ledger-events | An entry's definition takes each form that boom wrote | `events.rs` `every_entry_that_boom_writes` (rejects with each `round` and with `notes`) and the row "a round that is not one" of its form refusals (`/round fails enum`) |
| ledger-examples | The examples hold each event, rule set, table and shape of batch | `examples.rs` `what_the_examples_hold`, `a_round_that_no_example_sends_back`, the example `rounds`, and `older_forms` with an entry of rule set 3 |

## What the code stage does again

Make `crates/boom/src/page.rs:1890` pass clippy's `type_complexity`
under `-D warnings`, then run `boom:lint` and the four tasks that moon
cut short: `boom:test`, `claude-code:test`, `judge:lint` and
`judge:typecheck`.
