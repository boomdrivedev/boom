# Verify: boom-keeps-each-intent-with-its-state

Verified on `change/boom-keeps-each-intent-with-its-state` at `eea69736`,
22 commits on `bolt/boom-keeps-each-intent` at `435b7e0`.

The checks pass, OpenSpec takes the change, and the work meets each
scenario of its specs. The change archives.

## The checks

`sluice exec bolt/boom-keeps-each-intent` ran, one time, the checks for
what the head touched since `435b7e0`, and exited 0: "passed: 15 tasks
(8 replayed)", with `site:install` before them.

| Task | Outcome |
|---|---|
| `boom:format`, `boom:lint`, `boom:typecheck` | passed |
| `judge:format`, `judge:lint`, `judge:typecheck` | passed |
| `claude-code:format`, `claude-code:lint`, `claude-code:typecheck` | passed |
| `nix:lint`, `nix:typecheck` | passed |
| `site:format`, `site:lint`, `site:typecheck` | passed |
| `root:format` | passed |

`judge:lint` passes on `proposed_in.is_multiple_of(2)` in the tests of
`crates/judge/src/tables.rs`, task 2.5. Its read of the judge's normal
dependencies says "boom-judge takes none of rusqlite libsqlite3-sys
tokio mio socket2 hyper reqwest, for the machine or
wasm32-unknown-unknown, and boom takes rusqlite and tokio", and
cargo-deny says "licenses ok".

What the run said beside its outcome, none of which changes it:

- moon skipped its install of the Rust dependencies: "No internet
  connection", under sluice's sandbox, whose network is `localhost`.
- `claude-code:typecheck` gave the plugin directory's findings, a
  missing `README.md` in the plugin's folder and no icon, which "do not
  change the result", and then "Validation passed".
- cargo-deny warned that `livestore-core`, `livestore-macros` and
  `livestore-schema` give no license field. The branch takes no new
  crate of these.

The judge takes `rusqlite` as a dev-dependency alone, for its test
`the_intents_read_back`. The judge spec's "The crate's dependencies"
reads the normal dependencies, and the check finds none of the banned
crates, so the crate meets `booms-judge-crate-takes-no-sqlite-runtime-or-network`.

## OpenSpec

- `openspec instructions apply --change boom-keeps-each-intent-with-its-state --json`
  gives `state` `all_done`: each of the 22 tasks, 1.1 to 6.2, is done.
- `openspec validate boom-keeps-each-intent-with-its-state --strict`
  says "Change 'boom-keeps-each-intent-with-its-state' is valid".

## The specs against the work

The eleven delta specs hold 126 scenarios. 104 have a test of their own
name. Of the rest, 12 have the test that their task names, and 10 are
scenarios of a modified requirement that the change carries as the main
spec words them, with their tests from before.

| Spec | Where its scenarios are proved |
|---|---|
| `intents` | `crates/boom/src/tests/intents.rs`, a test for each of its 42 scenarios |
| `claim-edges` | `crates/boom/src/tests/edges.rs`; `one_more_intent_gives_another_version` and `a_version_with_no_intent_keeps_its_fingerprint` in `crates/judge/src/claim.rs` |
| `command-line` | `crates/boom/src/tests/command_line.rs` |
| `agent-tools` | `crates/boom/src/tests/mcp.rs`: `the_tools_listed`, `a_tools_arguments_are_its_commands` and `each_command_served_or_absent` read `intent_propose`, `intents` and `intent_show`, and the seven commands that `ABSENT` names; `an_intent_proposed_through_its_tool`, `a_claim_proposed_from_an_intent_through_its_tool`, `a_yes_asked_of_the_server` and `the_intent_acts_asked_of_the_server` |
| `judge` | `an_example_replayed`, `the_intents_of_the_example` and `the_intent_acts_of_the_example` in `crates/boom/src/tests/examples.rs`; `crates/judge/tests/wasm/examples.test.mjs` replays every file of `examples/`, `intents.json` among them, and holds the rows of `intents`, `intent_versions` and `claim_intents` |
| `ledger-events` | `crates/boom/src/tests/events.rs`: `the_published_versions_are_copied_whole`, `a_byte_changed_in_a_published_version`, `each_example_reads_and_writes_back`, `each_whole_number_gives_its_maximum`, `every_entry_that_boom_writes`, `a_relationship_of_version_5`, `boom_offers_versions_1_5_and_6` and the tests of the other scenarios' names; `a_keys_events_where_the_store_does_not_speak_version_2` in `keys.rs`, the member's in `member_acts.rs`, and `an_intents_act_where_the_store_speaks_version_1_alone` in `intents.rs` |
| `ledger-examples` | `what_the_examples_hold`, `intents_among_the_examples`, `a_state_that_no_example_holds` and `an_intents_event_that_no_example_holds` in `crates/boom/src/tests/examples.rs` |
| `persons-acts` | `a_yes_to_an_intent_with_no_key` and `an_intent_proposed_with_no_key` in `crates/boom/src/tests/intents.rs` |
| `private-names` | `an_intent_whose_subject_names_a_client` and `a_split_into_an_intent_whose_subject_names_a_client` in `crates/boom/src/tests/private_names.rs` |
| `record-log` | `crates/boom/src/tests/log.rs`, `signatures.rs` and `intents.rs` |
| `record-store` | `the_tables_built_again`, `an_intent_answered_in_the_tables` and `a_claim_that_names_two_intents_in_the_tables` in `crates/boom/src/tests/intents.rs`; `the_intents_read_back` in `crates/judge/src/tables.rs` |

The tests of the intents' refusals run through the helper `refused` of
`crates/boom/src/tests/support.rs`, which holds each to exit 2, the
scenario's words and a log with nothing appended. The code holds what
the specs name: `RULES` and `INTENTS` are 10 in
`crates/judge/src/judge.rs`, `SPOKEN` names versions 1, 5 and 6 in
`crates/boom/src/ledger.rs`, `schema/v5/` holds `Proposed` and
`schema/v6/` the five events of an intent, and `crates/boom/src/mcp.rs`
serves `intent propose`, `intents` and `intent show` and names the other
seven commands of an intent absent, each with its reason.

`README.md`, `CLAUDE.md` and `site/src/content/docs/commands.md` give
the commands of an intent, the last with a section for each, and the
skills `using-boom` and `proposing-claims` name them and `--intent`.

The verify stage ran no test: the checks are those that sluice names,
and the tests are the apply stage's to run, as each task names them.
