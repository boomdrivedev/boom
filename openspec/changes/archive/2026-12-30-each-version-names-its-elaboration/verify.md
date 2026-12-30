# Verify

The work at `f5fcb3f7` meets the change, judged by reading. No test ran: the
tests are owed, on the Mac Studio, on the bolt's newest head.

## Checks

`sluice exec bolt/boom-29-december` ran once, against the bolt at `f8ea2f4`.
It was ended before its end, on the word of boomdrive-ops that no test runs on
this computer. It says `stopped: the run was ended; nothing recorded`, exit
130, so the merge queue holds no run of this head. No check had failed.

| Check | Outcome |
|---|---|
| Format: `boom`, `program`, `judge`, `claude-code`, `site`, `root` | passed in that run |
| Lint: `boom`, `judge`, `claude-code`, `nix`, `site`; `root:schemas` | passed in that run |
| Type check: `claude-code`, `nix`, `models` | passed in that run |
| `root:openspec` | passed in that run |
| `program:lint`, `site:typecheck` | cut off by the end of that run, then each run once alone: passed |
| Every test, and the other tasks of `#check-fast` that are not above | not run |

Runs owed, on the bolt's newest head:

- `boom:test`, each test that `tasks.md` names among them
- `judge:test`, with the WebAssembly module's replay of the examples (task 8.3)
- `program:test`, with `a_shell_reads_the_command_of_a_correlation_id`
- the rest of `#check-fast`

The tasks that ask for a passing test are ticked by the apply stage. This stage
read each of those tests and ran none.

## OpenSpec

- `openspec instructions apply --change each-version-names-its-elaboration --json`:
  35 tasks of 35 done.
- `openspec validate each-version-names-its-elaboration --strict`: valid.

## Requirements

Each requirement was read against the code and against the test of each of its
scenarios. Tests are in `crates/boom/src/tests/correlations.rs` unless named.

| Spec | Met by | Tests, read and not run |
|---|---|---|
| `correlation-ids` | `Env::correlation`, `propose`, `import`, `correlated` in `cli.rs`; `versions_correlation` in the judge's `ledger.rs`; `made_in.rs` | `proposed_`, `also_`, `fingerprint_`, `origin_`, `shown_`, `the_table_`, `query_`, `note_`, `made_in_` |
| `ledger-events` | `Event::of`, `Event::check`, `READINGS`, `not_held_of` in `entry.rs` | `version_7_`, `version_8_` in `events.rs`; `a_version_with_a_correlation_id_`, `the_events_that_stop_the_tables` in `entry.rs` |
| `record-log` | `RULES` 14 and `check_correlation_of` in `judge.rs` | `rule_set_14_`, `a_correlation_id_of_` |
| `record-store` | the stop at a rule set past `RULES`, which did not change | the tests of the stop, which did not change |
| `rounds` | `Target::Correlation`, `spans_of`, `work_spans` in `round.rs`; `wait_input`, `acts_input` in `cli.rs` | `wait_`, `acts_` |
| `judge` | `grouped`, `of_correlation` in `batch.rs`; `write_by_the_judge` in `batch_rows.rs`; `Head::Correlation` in `act.rs`; `host.rs` | `judges_page_`, `batch_`, `rows_`, `act_`; `examples.test.mjs` |
| `persons-acts` | `accept_takes`; `correlation_argument` | `accept_`; `a_shell_reads_the_command_of_a_correlation_id` in `command_line.rs` |
| `narrative-page` | `waiting.rs`, `made_in.rs`, `touch.rs`, `write_act_seen` | `view_`, `page_` |
| `agent-tools` | the arguments of `query`, from which its tool is made | `a_tools_arguments_are_its_commands` in `mcp.rs` |
| `ledger-examples` | `examples/correlation-ids.json` | `correlation_ids_`, `what_the_examples_hold` in `examples.rs` |

Checked without a test:

- Each example that was there before keeps its `events` as they were.
- `examples/correlation-ids.json` holds each part that its requirement names.
- The pin, `8636a05e1e55a86ab3f4e09db46838313daa95da`, is the head of `main` of
  `boomdrivedev/schemas`, and `devenv.yaml` and `devenv.lock` both name it.
- `README.md`, `CLAUDE.md` and the site's page of commands give the variable
  and `--correlation`, and the five events that stop.

Nothing was found for the apply stage.
