# Verify

The work on `change/booms-judge-writes-each-batch-as-a-row` at `1c4fadc4` meets the change. Nothing goes back to the apply stage.

## The repository's checks

`sluice exec bolt/booms-copy-holds-each-batch-as-a-row`, run once at `1c4fadc4` against the bolt at `3bb46257`: exit 0, 19 tasks passed. 18 of them were replayed from an earlier run with the same inputs, and `root:terms` ran. `root:terms` found no store and so checked no term. `site:archive` was left out, since it runs only in the forge.

| Task | Result |
|---|---|
| `boom:test` | 1,372 and 26 passed, 0 failed, 1 ignored: `write_examples`, which writes the examples by hand |
| `judge:test` | 118 passed natively, and 41 in bun against the WebAssembly module |
| `root:openspec` | 37 specs and 5 open changes valid, each change archiving to valid specs |

## OpenSpec

- `openspec instructions apply --change booms-judge-writes-each-batch-as-a-row --json`: 20 tasks of 20 complete, none remaining.
- `openspec validate booms-judge-writes-each-batch-as-a-row --strict`: valid.

## The requirements

Each test named here passed in the run above, and was read against its scenarios.

| Requirement | Held by |
|---|---|
| judge: The materializer writes each batch that waits as rows | `fold::the_rows_of_the_batches_that_wait` (four scenarios), `fold::the_rows_give_a_batchs_open_notes` |
| judge: The rows of a waiting batch are judged for no person | `fold::the_rows_judge_a_batch_for_no_person` (three scenarios) |
| judge: The materializer writes each batch that an act closed as rows | `fold::an_act_writes_the_batches_that_it_closed` (four scenarios) |
| judge: A record writes again only the batches that hold a claim that it names | `fold::a_record_writes_the_batches_of_its_claims_alone`, `fold::a_version_costs_the_same_in_a_large_batch` |
| judge: The rows of the batches are what the judge answers | `fold::the_rows_are_the_judges_batches_after_each_event`, `ledger::a_generated_log_folds_to_what_the_judge_replays`, and in bun `gives the batches from the rows alone` |
| judge: A record writes again only the versions that it changed | `fold::one_more_version_of_a_claim_writes_that_version_alone`, `ledger::a_generated_log_folds_to_what_the_judge_replays` |
| judge: The module's tables say that it writes the batches | `host::tests::the_tables_name_the_batches`, `fold::the_rows_of_the_batches_that_wait` for "Nothing waits" |
| record-store: The batches' tables are for a reader that runs no judge | `verify::no_command_reads_the_batches_rows`, `store::views_of_an_older_form_are_built_again` |

Read in the code beside the tests:

- No source of `crates/boom` outside its tests names a table of the batches.
- The judge's check of an accept for no person depends on the version's own claim and on the claim that it supersedes. `batch_rows.rs` judges a waiting version again where either changes.
- A note's form holds nothing of its send, so a send leaves no row of `waiting_batch_notes` out of date.
- Each of the 14 examples has the events that it had, and differs in `tables` alone. Together they hold 16, 22, 1 and 45 rows of the four tables.

## The timing

The figures under "Measured" in `design.md` were read and not taken again. They are of the module at `cd4d217b`, and the one commit after it changes only `design.md` and `tasks.md`. The module after was not slower by the tool's own rule, on a computer that was not quiet.

## Noted

That a revision's batch names every accepted version of its cause (`design.md`, decision 10) is built and tested by `batches::a_revision_names_each_accepted_version_of_its_cause`. The delta specs do not state it in words of their own.
