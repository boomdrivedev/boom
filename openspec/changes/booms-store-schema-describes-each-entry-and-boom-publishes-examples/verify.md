# Verify

The change `booms-store-schema-describes-each-entry-and-boom-publishes-examples`,
on `change/booms-store-schema-describes-each-entry-and-boom-publishes-examples`
at `c71ad9a`.

**Outcome: the whole checks fail, so the change is not archived.** The
task `boom:lint` refuses two errors of clippy in
`crates/boom/src/tests/examples.rs`. OpenSpec's checks pass, and the work
meets each requirement and scenario as far as reading it shows.

## The whole checks

They ran once, as `CLAUDE.md` names them,
`sluice exec main -- moon run :#check-fast`. The layer `check-fast`
holds each task that `check-static` holds. The run exited 1.

`boom:lint` (`cargo clippy -D warnings`) fails:

```
error: very complex type used. Consider factoring parts into `type` definitions
  --> crates/boom/src/tests/examples.rs:68:17
   |
68 |     pub tables: Vec<(String, Vec<Vec<(String, Value)>>)>,
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: `-D clippy::type-complexity` implied by `-D warnings`

error: very complex type used. Consider factoring parts into `type` definitions
   --> crates/boom/src/tests/examples.rs:299:19
    |
299 | struct Tables<'a>(&'a [(String, Vec<Vec<(String, Value)>>)]);
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: could not compile `boom` (lib test) due to 2 previous errors
```

`boom:lint` is tagged `check-static` too, so the merge gate refuses the
branch for the same two errors.

moon stopped the run when `boom:lint` failed. These tasks had started
and did not end, so this run gives no result for them: `boom:test`,
`claude-code:test` and `root:terms`.

These tasks passed: `boom:format`, `boom:typecheck`,
`claude-code:format`, `claude-code:lint`, `claude-code:typecheck`,
`nix:lint`, `nix:typecheck`, `nix:test`, `site:install`, `site:format`,
`site:lint`, `site:typecheck`, `site:test`, `site:build`,
`models:typecheck`, `root:format`, `root:toolchain`, `root:specs` (29
passed, 0 failed), `root:changes`, `root:changes-cases`,
`root:versions`, `root:release` and `root:marketplace`.

sluice reported before the run: `would conflict:
crates/boom/src/tests/events.rs with main`.

## OpenSpec

- `openspec instructions apply --change booms-store-schema-describes-each-entry-and-boom-publishes-examples --json`
  gives the state `all_done`, with 12 of 12 tasks done.
- `openspec validate booms-store-schema-describes-each-entry-and-boom-publishes-examples --strict`:
  `Change 'booms-store-schema-describes-each-entry-and-boom-publishes-examples' is valid`.

## Requirements and scenarios

Each scenario has a test with its name, and the test does what the
scenario says. Since the run stopped before `boom:test` ended, this
report gives no proof that these tests pass.

### ledger-events

| Requirement | Scenario | Test | Met by the work |
|---|---|---|---|
| The schema describes each entry's signed part | The definition of a proposal's entry | `tests::events::the_schema_read_by_weir` | yes: weir's `check_schema` takes the schema, `proposed_entry` is defined, and `v1/Proposed.schema.json` names it in its description |
| | A definition for each event | `tests::events::a_definition_for_each_event` | yes: each of the ten event files names its `<event>_entry`, and `shared.schema.json` defines each |
| An entry's definition takes each form that boom wrote | Every entry that boom writes | `tests::events::every_entry_that_boom_writes` | yes: 2,000 entries from a seed, each with its nulls written and left out, each held to its definition, and each field that a definition names is written and, where it is not required, left out |
| | An accept of rule set 0 | `tests::events::an_accept_of_rule_set_0` | yes |
| | Each event's example | `tests::events::each_events_example` | yes |
| A signed part that boom refuses for its form fails its definition | A field that the entry does not name | `tests::events::a_field_that_the_entry_does_not_name` | yes: the entry counts for nothing, and it fails at its root by `additionalProperties` |
| | Each refusal of a signed part's form | `tests::events::each_refusal_of_a_signed_parts_form` | yes: five cases. The places and keywords are compared with strings written in the test |

### ledger-examples

| Requirement | Scenario | Test | Met by the work |
|---|---|---|---|
| Boom publishes its examples beside its schema | The examples' folder | `tests::examples::the_examples_folder` | yes: `claims`, `lineage`, `narratives`, `older-forms` and `refused`, each with the five keys |
| An example's events are a log's, in order | The events of each example | `tests::examples::the_events_of_each_example` | yes |
| An example's tables are what boom makes of its events | An example replayed | `tests::examples::an_example_replayed` | yes: the events go in through LiveStore's sync test backend, each at its number with its parent, client and session. Each example names 21 tables |
| | A row that boom does not make | `tests::examples::a_row_that_boom_does_not_make` | yes: the difference names the example `claims`, the table `claims` and the row |
| An example's batches are the batches that wait after its events | The batches of an example replayed | `tests::examples::the_batches_of_an_example_replayed` | yes: `Batch::json` is the JSON of `boom accept --waiting --json` with no `command`, and no batch in an example holds `command` |
| The examples hold each event, rule set, table and shape of batch | What the examples hold | `tests::examples::what_the_examples_hold` | yes: `narratives` holds a refused batch, and the shapes `narrative`, `revision` and `ruling` are each held |
| | A table that no example fills | `tests::examples::a_table_that_no_example_fills` | yes |

## What goes back to the code stage

1. Make `boom:lint` pass on `crates/boom/src/tests/examples.rs:68` and
   `:299`, the two `clippy::type_complexity` errors above. A `type`
   alias for a table's rows, used by `Made::tables` and `Tables`, fixes
   both.
2. Run `boom:test`, `claude-code:test` and `root:terms` to their end,
   since this run stopped before them.
3. sluice says that `crates/boom/src/tests/events.rs` would conflict
   with `main`.
