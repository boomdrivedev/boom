# Verify: boom-keeps-each-intent-with-its-state

Verified on `change/boom-keeps-each-intent-with-its-state` at `e2436d7f`,
20 commits on `bolt/boom-keeps-each-intent` at `435b7e0a`.

The change does not archive: the checks fail. `judge:lint` fails on a
line that this branch adds, and the change goes back to its apply stage.

## The checks

`sluice exec bolt/boom-keeps-each-intent` ran the checks for what the
head touched since `435b7e0`: 15 tasks passed, and 1 failed.

| Task | Outcome |
|---|---|
| `boom:format`, `boom:lint`, `boom:typecheck` | passed |
| `judge:format`, `judge:typecheck` | passed |
| `judge:lint` | **failed** |
| `claude-code:format`, `claude-code:lint`, `claude-code:typecheck` | passed |
| `nix:lint`, `nix:typecheck` | passed |
| `site:install`, `site:format`, `site:lint`, `site:typecheck` | passed |
| `root:format` | passed |

`judge:lint` fails in clippy, with `-D warnings`, on the judge's test
code:

```text
error: manual implementation of `.is_multiple_of()`
    --> crates/judge/src/tables.rs:1836:17
     |
1836 |                 (proposed_in % 2 == 0).then(|| "b".repeat(64)),
     |                 ^^^^^^^^^^^^^^^^^^^^^^ help: replace with: `proposed_in.is_multiple_of(2)`
     |
     = note: `-D clippy::manual-is-multiple-of` implied by `-D warnings`
error: could not compile `boom-judge` (lib test) due to 1 previous error
```

The line came with `bb819a07` ("feat(judge): rule set 10 judges each
act on an intent by its state"), on this branch. The gate,
`#check-static`, requires `judge:lint`, so the branch cannot land as it
stands.

sluice also said that its sandbox refused moon's network access, a name
lookup through `mDNSResponder`, and moon skipped its install of the
Rust dependencies for want of a connection. Every task but `judge:lint`
passed under it, and the failure is clippy's finding, not the network.

## OpenSpec

- `openspec instructions apply --change boom-keeps-each-intent-with-its-state --json`
  gives `state` `all_done`: each of the 21 tasks, 1.1 to 6.2, is done.
- `openspec validate boom-keeps-each-intent-with-its-state --strict`
  says that the change is valid.

## The specs against the work

Each scenario of the eleven delta specs has a test of its name, or the
name that its task gives, in the crate that the task names:

| Spec | Where its scenarios are proved |
|---|---|
| `intents` | `crates/boom/src/tests/intents.rs`, one test for each of its 42 scenarios |
| `claim-edges` | `crates/boom/src/tests/edges.rs`; `one_more_intent_gives_another_version` and `a_version_with_no_intent_keeps_its_fingerprint` in `crates/judge/src/claim.rs` |
| `command-line` | `crates/boom/src/tests/command_line.rs` |
| `agent-tools` | `crates/boom/src/tests/mcp.rs`, with `each_command_served_or_absent` |
| `judge` | `an_example_replayed`, `the_intents_of_the_example` and `the_intent_acts_of_the_example` in `crates/boom/src/tests/examples.rs`; the WebAssembly replay of `examples/intents.json` in `judge:test` |
| `ledger-events` | `crates/boom/src/tests/events.rs`, with `every_entry_that_boom_writes` over each act on an intent; `crates/boom/src/tests/keys.rs`, `member_acts.rs` and `intents.rs` for the versions a store speaks |
| `ledger-examples` | `what_the_examples_hold`, `intents_among_the_examples`, `a_state_that_no_example_holds` and `an_intents_event_that_no_example_holds` in `crates/boom/src/tests/examples.rs` |
| `persons-acts` | `a_yes_to_an_intent_with_no_key` and `an_intent_proposed_with_no_key` in `crates/boom/src/tests/intents.rs` |
| `private-names` | `an_intent_whose_subject_names_a_client` and `a_split_into_an_intent_whose_subject_names_a_client` in `crates/boom/src/tests/private_names.rs` |
| `record-log` | `crates/boom/src/tests/log.rs`, `signatures.rs` and `intents.rs` |
| `record-store` | `the_tables_built_again`, `an_intent_answered_in_the_tables` and `a_claim_that_names_two_intents_in_the_tables` in `crates/boom/src/tests/intents.rs`; `the_intents_read_back` in `crates/judge/src/tables.rs` |

`README.md`, `CLAUDE.md` and `site/src/content/docs/commands.md` give
the commands of an intent, the last with a section for each, and the
skills `using-boom` and `proposing-claims` name them and `--intent`.

The verify stage ran no test: the checks are those that sluice names,
and the tests are the apply stage's to run, as each task names them.

## What the apply stage fixes

`crates/judge/src/tables.rs:1836`: write `proposed_in.is_multiple_of(2)`
for `proposed_in % 2 == 0`, so that `judge:lint` passes.
