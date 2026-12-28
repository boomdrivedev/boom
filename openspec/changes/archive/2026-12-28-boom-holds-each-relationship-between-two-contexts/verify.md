# Verify

The work holds against the change, judged by reading the code, the tests
and the documents. No test ran on this computer: the whole tests run on
the Mac Studio, on the bolt's newest head, and are owed there.

## The checks

`sluice exec bolt/boom-maps-contexts-and-their-relationships` ran once on
`fd305db0`, against the bolt at `aeab020`, and was ended before its end
(exit 143), by the person's word that the whole gate does not run here. So
the gate gave no verdict.

Before that, moon ended its 18 tasks with no failure, 8 of them from its
cache: the format, lint and type check of the projects that the branch
touches. sluice then set out to run eight of them again, since it had no
result of its own for them: `boom:format`, `boom:lint`, `judge:format`,
`judge:lint`, `program:format`, `program:lint`, `root:schemas` and
`site:format`. It was ended while it waited for room.

## OpenSpec

- `openspec validate boom-holds-each-relationship-between-two-contexts
  --strict`: valid.
- `openspec instructions apply --json`: `all_done`, 32 of 32 tasks. A tick
  that names a test run says that the test is written, and no more.

## The requirements

| Capability | Where the work meets it | Its tests, read and not run |
|---|---|---|
| `context-relationships` | `relationship.rs`, `judge.rs` (`check_relationship`, `check_accepted_relationships`), `tables.rs`, `batch_rows.rs`, `cli.rs`, `search.rs`, `page/claims.rs` | `tests/relationships.rs`, a test for each scenario, but for "A relationship among many", in `tests/fold.rs` |
| `claim-versions` | `Kind::Relationship` in `claim.rs` | `show::a_relationship_with_no_body` |
| `ledger-events` | `Event::of`, `Event::check`, `not_held_of` and `READINGS` in `entry.rs` | `tests/events.rs`, `version_8_*` and `a_relationship_of_version_5`; `entry.rs`'s own |
| `record-log` | `RULES` 12, `check_relationships_rule_set` | `tests/signatures.rs`, `by_hand::a_relationship_of_rule_set_10` |
| `record-store` | the stop before a rule set later than `RULES` | `tests/stopped.rs` and `tests/import_ledger.rs`, each at `RULES + 1` |
| `ledger-examples` | `examples/relationships.json` | `tests/examples.rs`, `examples.test.mjs` |
| `agent-tools` | the flags of `Relating`, which `propose` takes | `tests/mcp.rs` |
| `repository-rules` | the order in `State::standing_for` | `find::relationships_after_the_contexts` |
| `session-context` | `edit_layer` and `pre_tool_use` in `hook.rs` | `tests/hooks.rs`, `relationships_*` |

Each test that `tasks.md` names in the crate `boom` is there.

## Found, and no reason to stop

- `crates/judge/src/entry.rs`: the comment of the test of each event's
  class says that five events stop the tables. The test and the spec name
  six.

## Owed

- The whole tests, on the Mac Studio: the suites of `boom`, `program` and
  `judge`, with the WebAssembly module's, and each test that `tasks.md`
  names.
- The gate's verdict on the branch, `#check-static` and `#check-openspec`.
