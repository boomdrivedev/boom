# Verify

The work falls short at `6c5030a9`: the mend of `program:lint` is in the
place's files and in no commit, and task 4.6 is open. The change is not
archived. Everything else holds against the change, judged by reading the
code, the tests and the documents. No test ran: by the person's word, tests
run on the Mac Studio, on the bolt's newest head. The runs under "Owed"
have not happened, and this report claims no result for them.

## What fails

`crates/boom/src/tests/support.rs`, line 1659, calls
`boom_judge::tables::repository_names`. The end-to-end tests of
`boom-program` compile that file, and at `6c5030a9`
`crates/boom-program/Cargo.toml` names no `boom-judge`, so the crate's tests
do not compile and `program:lint`, which the gate requires, cannot pass. The
merge queue found that failure, as the message of `6c5030a9` says.

Three files hold the mend, uncommitted: `crates/boom-program/Cargo.toml` and
`Cargo.lock`, which add `boom-judge` as a dev-dependency, and `tasks.md`,
which adds task 4.6 with no tick. With them in place `program:lint` passes.
What is left is to tick 4.6 and commit the three.

## The checks

`sluice exec bolt/boom-maps-contexts-and-their-relationships`, the whole
gate, was not run, for the same reason as the tests. So the gate gave no
verdict. These checks, which run no test, ran alone, on `6c5030a9` with the
three uncommitted files:

| Check | Outcome |
|---|---|
| `program:format`, `program:lint` | pass |
| `judge:format`, `judge:lint` | pass |
| `boom:format`, `boom:lint` | pass |
| `root:format` | passes, 352 files, 0 changed |
| `root:schemas` | passes |
| `check-openspec` | passes: 39 specs and 5 open changes, each valid and each archiving to valid specs |

## OpenSpec

- `openspec validate booms-judge-gives-the-map-of-every-context-and-its-relationships --strict`:
  valid.
- `openspec instructions apply --json`: 22 of 23 tasks done; 4.6 is left. A
  tick that names a test run is not evidence here that the test passes.

## The requirements

Each scenario has a test that asserts it, read and not run. Those of
`context-map` are in `crates/boom/src/tests/context_map.rs` but where the
table names another file.

| Requirement | Where the work meets it | Its test |
|---|---|---|
| Each repository with its counts | `write_repositories` in `map_rows.rs` | `each_repository_with_its_counts` |
| Each accepted context one time | `write_context` | `each_accepted_context_one_time` |
| A context's counts | `write_counts` | `the_counts_of_a_context` |
| Each relationship, its pattern and direction | `write_relationship` | `each_accepted_relationship_with_its_direction` |
| A context's neighbours | the columns and indexes of `map_relationships` | `the_neighbours_of_a_context` |
| The same order for the same claims | the tables' keys, made of names and positions | `the_same_claims_in_another_order` |
| The claims behind a relationship | `write_relationship`, `write_in_narrative` | `the_claims_behind_a_relationship` |
| The terms that cross | `write_relationship` | `the_terms_that_cross_a_relationship` |
| The narratives that cross a context | `write_narratives`, `write_narrative` | `the_narratives_that_cross_a_context` |
| The narratives that cross a relationship | the same | `the_narratives_that_cross_a_relationship` |
| The rows are the map after every event | `view::map`, `support::held_to_the_map` | `the_rows_are_the_map_after_each_event`; `a_generated_log_folds_to_what_the_judge_replays` in `ledger.rs`; `examples.test.mjs` |
| Only an event that changes the map writes it | `changed` in `map_rows.rs` | `an_event_that_changes_no_part_of_the_map`, `one_context_among_others` |
| The module's tables name the map | `TABLES` in the judge's `ledger.rs` | `the_tables_name_the_map` in `host.rs` |
| `record-store`: for a reader that runs no judge | no command reads the six tables | `no_command_reads_the_maps_rows` in `verify.rs`, `tables_of_a_boom_that_wrote_no_map` in `store.rs` |
| `ledger-examples`: each part of the map | `examples/context-map.json`, `map_not_held` | `the_maps_of_the_examples`, `an_example_replayed` in `examples.rs` |

A comparison of the examples with those of the merge base, as JSON, found
each older example's events, its other parts and its other tables the
same, with the six tables added. The six tables of `context-map` hold each
part that the requirement names, and leave out the context and the
relationship that wait.

## Owed

- The whole tests, on the Mac Studio, on the bolt's newest head: the
  suites of `boom`, `program` and `judge`, with the WebAssembly module's,
  and each test that `tasks.md` names.
- The gate's verdict on the branch, `#check-static`, `#check-fast` and
  `#check-openspec`.
