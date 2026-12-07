# Verify

The change `booms-store-schema-describes-each-entry-and-boom-publishes-examples`,
on `change/booms-store-schema-describes-each-entry-and-boom-publishes-examples`
at `a851b15`.

**Outcome: the whole checks pass, OpenSpec's checks pass, and the work
meets each requirement and scenario, so the change is archived.**

## The whole checks

They ran once, as `CLAUDE.md` names them:
`devenv shell -- sluice exec main -- moon run :#check-fast`. The layer
`check-fast` holds each task that `check-static` holds. The run exited 0:
`Tasks: 27 completed (16 cached)`.

Each task passed: `boom:format`, `boom:lint`, `boom:typecheck`,
`boom:test`, `claude-code:format`, `claude-code:lint`,
`claude-code:typecheck`, `claude-code:test`, `nix:lint`,
`nix:typecheck`, `nix:test`, `site:install`, `site:format`, `site:lint`,
`site:typecheck`, `site:test`, `site:build`, `models:typecheck`,
`root:format`, `root:toolchain`, `root:terms`, `root:specs` (29 passed,
0 failed), `root:changes`, `root:changes-cases`, `root:versions`,
`root:release` and `root:marketplace`.

`boom:test` came from the cache. A run that passed on this host with the
same inputs recorded it, and a test task always runs its whole suite
(`.moon/workspace.yml`). Its log: `899 passed; 0 failed; 1 ignored` in
the library's tests and `18 passed; 0 failed` in `end_to_end`. The one
test it ignores is `tests::examples::write_examples`, the examples'
writer, which a person runs by hand.

`root:terms` printed `terms: no store, so no term of boom is accepted,
and nothing is checked`. This is what it does in the sandbox of
`sluice exec`.

The branch holds `origin/main` (`a2a81f4`) and merges with it with no
conflict.

## OpenSpec

- `openspec instructions apply --change booms-store-schema-describes-each-entry-and-boom-publishes-examples --json`
  gives the state `all_done`: 13 of 13 tasks done, 0 remaining.
- `openspec validate booms-store-schema-describes-each-entry-and-boom-publishes-examples --strict`:
  `Change 'booms-store-schema-describes-each-entry-and-boom-publishes-examples' is valid`.

## Requirements and scenarios

Each scenario has a test with its name. Each test does what its scenario
says, and each one passed in the run above.

### ledger-events

| Requirement | Scenario | Test | Met by the work |
|---|---|---|---|
| The schema describes each entry's signed part | The definition of a proposal's entry | `tests::events::the_schema_read_by_weir` | yes: weir's `check_schema` takes the schema with no refusal, `shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `shared.schema.json#/$defs/proposed_entry` |
| | A definition for each event | `tests::events::a_definition_for_each_event` | yes: each of the ten event files names its `<event>_entry` in its description, and `shared.schema.json` defines each one |
| An entry's definition takes each form that boom wrote | Every entry that boom writes | `tests::events::every_entry_that_boom_writes` | yes: it writes entries of each act from a seed, with each field that can be left out both written and left out, and holds each signed part to its definition |
| | An accept of rule set 0 | `tests::events::an_accept_of_rule_set_0` | yes |
| | Each event's example | `tests::events::each_events_example` | yes |
| A signed part that boom refuses for its form fails its definition | A field that the entry does not name | `tests::events::a_field_that_the_entry_does_not_name` | yes: the entry counts for nothing, and its signed part fails `withdrawn_entry` at its root by `additionalProperties` |
| | Each refusal of a signed part's form | `tests::events::each_refusal_of_a_signed_parts_form` | yes: five cases, each counted for nothing. The place and the keyword of each case are compared with strings that the test holds |

### ledger-examples

| Requirement | Scenario | Test | Met by the work |
|---|---|---|---|
| Boom publishes its examples beside its schema | The examples' folder | `tests::examples::the_examples_folder` | yes: `claims`, `lineage`, `narratives`, `older-forms` and `refused`, each a kebab-case `<name>.json` that holds exactly the five keys, each of its type |
| An example's events are a log's, in order | The events of each example | `tests::examples::the_events_of_each_example` | yes: the numbers start at 1 with no gap, each `parent` is the number before it, each event holds to its schema and each signed part to its definition |
| An example's tables are what boom makes of its events | An example replayed | `tests::examples::an_example_replayed` | yes: the events go in through LiveStore's sync test backend, each at its number with its parent, client and session. A table that the store holds and the example does not name is a difference, and so is a table that the example names and the store does not hold |
| | A row that boom does not make | `tests::examples::a_row_that_boom_does_not_make` | yes: the difference names the example `claims`, the table `claims` and the row |
| An example's batches are the batches that wait after its events | The batches of an example replayed | `tests::examples::the_batches_of_an_example_replayed` | yes: each batch is the JSON of `boom accept --waiting --json` with no `command` |
| The examples hold each event, rule set, table and shape of batch | What the examples hold | `tests::examples::what_the_examples_hold` | yes: the ten events, rule sets 0 to `judge::RULES` (3), an entry that counts for nothing, a row of each table, the shapes `narrative`, `revision` and `ruling`, and a refused batch |
| | A table that no example fills | `tests::examples::a_table_that_no_example_fills` | yes: with the rows of `notes` taken out, the check names `a row of the table notes` alone |

The other parts of the change hold too. `crates/boom/moon.yml` gives
`boom:test` the input `/examples/**/*`. `treefmt.nix` has Biome format
`examples/*.json`. `README.md` and `CLAUDE.md` say what the schema
describes and what `examples/` holds.
