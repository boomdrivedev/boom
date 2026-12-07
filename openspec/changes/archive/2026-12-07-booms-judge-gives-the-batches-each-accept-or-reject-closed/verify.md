# Verify

The change `booms-judge-gives-the-batches-each-accept-or-reject-closed`,
on `change/booms-judge-gives-the-batches-each-accept-or-reject-closed`
at `72901df`, which holds its base,
`bolt/booms-judge-gives-the-rail-what-it-shows` at `0f3bcfd`.

**Outcome: the whole checks pass, OpenSpec's checks pass, and the work
meets each requirement and scenario, so the change is archived.**

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`sluice exec main -- moon run :#check-fast`, the layer that holds each
project's format, lint and typecheck, the tasks that `#check-static`
names, and its tests. The run exited 0:
`Tasks: 31 completed (9 cached)`.

Twenty-two tasks ran: `boom:format`, `boom:lint`, `boom:typecheck`,
`boom:test`, `judge:format`, `judge:lint`, `judge:typecheck`,
`claude-code:test`, `nix:typecheck`, `nix:test`, `root:format`,
`root:terms`, `root:toolchain`, `root:specs`, `root:changes`,
`root:changes-cases`, `root:versions`, `root:release`,
`root:marketplace`, `site:install`, `site:test` and `site:build`. moon
gave the other nine from its cache, each a pass at the same inputs:
`judge:test`, `claude-code:format`, `claude-code:lint`,
`claude-code:typecheck`, `nix:lint`, `models:typecheck`, `site:format`,
`site:lint` and `site:typecheck`.

- `boom:test`: `860 passed; 0 failed; 1 ignored` in the library's tests
  and `18 passed; 0 failed` in `end_to_end`. The one test it ignores is
  `tests::examples::write_examples`, the examples' writer, which a
  person runs by hand.
- `judge:test`, from the cache, as its logs give it: `54 passed;
  0 failed` in the crate's tests, then the module built by
  `build-wasm.sh` and `14 pass, 0 fail, 1 snapshots, 254 expect()
  calls` in bun, among them "holds no custom section: no debug data, no
  names, no producers and no target features" and the closed batches of
  each of the six examples.
- `judge:lint`: clippy for the machine and for `wasm32-unknown-unknown`,
  Biome, then `check-dependencies.sh`: `boom-judge takes none of
  rusqlite libsqlite3-sys tokio mio socket2 hyper reqwest, for the
  machine or wasm32-unknown-unknown, and boom takes rusqlite and tokio`.
- `judge:typecheck`: `cargo check` for the machine and for
  `wasm32-unknown-unknown`, both finished.
- `root:specs`: `31 passed, 0 failed`. `root:toolchain`: `rust 1.99.1
  has the target wasm32-unknown-unknown` and `wasm-bindgen is 0.2.127`.
  `root:changes-cases`: `every case holds`.
- `nix:typecheck` and `nix:test`: `every case holds`.
- `claude-code:test`: the session hook and the write hook pass every
  case.
- `root:terms`: `no store, so no term of boom is accepted, and nothing
  is checked`. The task found no store under sluice, so it checked no
  term.
- moon warned, for each task that ran, that it could not package the
  task's outputs into `.moon/cache/outputs/`, the cache that each
  agent's login opens read-only. No task failed for it.

## OpenSpec

- `openspec instructions apply --change booms-judge-gives-the-batches-each-accept-or-reject-closed --json`
  gives the state `all_done`: each of its 10 tasks done.
- `openspec validate booms-judge-gives-the-batches-each-accept-or-reject-closed --strict`:
  `Change 'booms-judge-gives-the-batches-each-accept-or-reject-closed' is valid`.
- `openspec/specs/` is the base's at `0f3bcfd`, with the requirement
  "The WebAssembly module is built for size" in
  `openspec/specs/judge/spec.md`. The change's delta specs modify no
  requirement that the base changed, so the archive applies them over
  the base's spec.

## Requirements and scenarios

Each scenario is proved by the test named here, and each one passed in
the run above.

### judge

| Requirement | Scenario | Proved by | Met by the work |
|---|---|---|---|
| The crate builds for the machine and as WebAssembly from one source | Both builds type-check | `judge:typecheck` | yes: `cargo check` of `boom-judge` for the machine and for `wasm32-unknown-unknown` |
| | The module's exports | `judge:test`, "gives each table with its columns, its key and its statements, and exports the materializer, the read of rows, the batches that wait and the closed batches" | yes: `crates/judge/src/wasm.rs` exports `closed(read)` over `host::closed`, which calls `batch::closed`, the function that boom's tests read; the test holds that `closed` is a function beside `materialize`, `rows` and `waiting` |
| The judge computes the batches that each accept or reject closed | A narrative accepted with its claims | `boom:test`, `tests::batches::a_narrative_accepted_with_its_claims` | yes: one batch, `narrative`, headed by the narrative, at the accept's number. `batch::closed` reads the counted `accepted` and `rejected` rows of `acts` (`tables::deciding_acts`), the versions whose `decided_in` is each act's number, and groups them through `grouped`, the one function that `batches` groups the versions that wait with |
| | A revision accepted with its cause | `boom:test`, `tests::batches::a_revision_accepted_with_its_cause` | yes: after the two rulings that the first accept closed, one batch, `revision`, headed by the cause, at the accept's number |
| | Two rulings rejected in one entry | `boom:test`, `tests::batches::two_rulings_rejected_in_one_entry` | yes: two `ruling` batches at the reject's number, the version proposed first before the other, though the reject names them in the other order; `grouped` orders by the oldest `proposed_in`, then the head's `<name>@<version>` |
| | Acts that close no batch | `boom:test`, `tests::batches::acts_that_close_no_batch` | yes: a withdrawal, a newer draft and an accept by `bo`, whose key the store does not register, appended by hand, give `[]`; only rows of `acts` with `counted = 1` and an act `accepted` or `rejected` close a batch |
| | An example's closed batches by the native judge | `boom:test`, `tests::examples::the_closed_batches_of_an_example_replayed` | yes: each example's events go into a new store, and `boom_judge::host::closed` gives the example's `closed` in its order |
| | An example's closed batches by the WebAssembly judge | `judge:test`, "makes the rows of each table, the batches that wait and the closed batches of the example …", one test for each of the six examples | yes: `replay` reads `closed(read)` from the module that `build-wasm.sh` builds for size, and `difference` compares it with the example's `closed`, batch by batch, after `waiting` |
| | A closed batch that the WebAssembly judge does not make | `judge:test`, "names the example, closed and the batch where a closed batch is not the judge's" | yes: the example `claims` with the `person` of its first closed batch set to `bo`; `difference` answers `claims: closed differs at its batch 0: ` and names that batch |
| A closed batch gives its act, its person and its time | A rejected ruling as JSON | `boom:test`, `tests::batches::a_rejected_ruling_as_json` | yes: the whole object, `shape` `ruling`, the version's `claim`, `version` and `kind`, its statement as `title`, `act` `rejected`, the reject's `number`, `person` `ada`, the `at` of the reject's signed part and its `reason`. `Closed::json` gives these ten keys, `at` and `reason` read from the act's signed part with `Entry::parse` |
| | An accepted ruling as JSON | `boom:test`, `tests::batches::an_accepted_ruling_as_json` | yes: `act` `accepted`, the accept's `number`, `person` `ada`, the `at` of the accept's signed part and `reason` null |

### ledger-examples

| Requirement | Scenario | Proved by | Met by the work |
|---|---|---|---|
| Boom publishes its examples beside its schema | The examples' folder | `boom:test`, `tests::examples::the_examples_folder` | yes: each of the six files holds exactly `accepter`, `closed`, `description`, `events`, `tables` and `waiting`, and `closed` is an array |
| The examples hold each event, rule set, table and shape of batch | What the examples hold | `boom:test`, `tests::examples::what_the_examples_hold` | yes: `not_held` finds a closed batch of each shape and a batch that an accept and one that a reject closed. The example `accepts-and-rejects` closes a `narrative` and a `revision` by accepts and two rulings by one reject, and accepts one ruling alone |
| | A table that no example fills | `boom:test`, `tests::examples::a_table_that_no_example_fills` | yes: still `["a row of the table notes"]`, so the closed batches add nothing missing |
| | A shape that no example closes | `boom:test`, `tests::examples::a_shape_that_no_example_closes` | yes: with each closed `revision` taken out, `not_held` gives `["a closed batch of the shape revision"]` |
| An example's closed batches are the batches that its accepts and rejects closed | The closed batches of an example replayed | `boom:test`, `tests::examples::the_closed_batches_of_an_example_replayed` and `an_example_replayed` | yes: the replay's closed batches are each example's `closed` in order. In the five examples beside `accepts-and-rejects`, only `closed` is new against the base |

## The waiting batches stay as they were

`batches` groups through `grouped`. For the versions that wait it heads
and holds the same versions as before: a narrative holds the proposed
versions that it includes, a revision the proposed versions of the
state that name its cause, and each other proposed version is a ruling;
each batch's order is the oldest `proposed_in` among them and its head.
The tests of `tests::batches` assert what they asserted, and each
example's `waiting` is unchanged.

## The claims the work names

The design proposes two claims, which wait on a person in the store:
the decision
`booms-judge-crate-gives-the-batches-that-each-accept-or-reject-closed@ea230476c0d0`,
which the code names in `batch.rs` and `host.rs`, and
`boom-publishes-example-ledgers-that-its-tests-replay@feb928d4b095`,
which amends `781e956b8292` and names the first as its cause, so one
accept takes both. The code also names the accepted decision
`proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`,
and `booms-webassembly-judge-speaks-json-text-to-a-javascript-host`,
which an earlier change proposed and which still waits on a person.
