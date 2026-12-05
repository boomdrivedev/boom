# Verify: booms-ledger-is-the-drives-boom-store

Verified on `change/booms-ledger-is-the-drives-boom-store` at `8b3b70a`,
2026-12-05.

## Outcome

**Not archived.** The whole checks fail: `root:changes` finds that three
specs the change would write fail `openspec validate --strict`. Each holds
a MODIFIED requirement whose text is longer than OpenSpec's 500
characters. The change goes back to its code stage.

OpenSpec counts every task as done, and the change validates on its own.
The code meets each requirement and scenario that the check below read.
One passage of an existing spec still contradicts the change's
requirements after the archive (narrative-notes' Purpose, below).

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`sluice exec main -- moon run :#check-static :#check-fast --summary`.
It exited 1.

| Task | Outcome |
|---|---|
| `root:changes` | **Failed**, exit 1. The words are below |
| `site:typecheck`, `site:test`, `site:build` | **Not run**: moon stopped the run when `root:changes` failed, before `site:install` finished |
| `boom:format`, `:lint`, `:typecheck`, `:test`; `claude-code:format`, `:lint`, `:typecheck`, `:test`; `nix:lint`, `:typecheck`, `:test`; `models:typecheck`; `site:install`, `:format`, `:lint`; `root:format`, `:toolchain`, `:terms`, `:specs`, `:changes-cases`, `:versions`, `:release`, `:marketplace` | Passed. Some of them replayed from moon's cache |

- `boom:test` gave `835 passed; 0 failed` in its main binary and
  `17 passed; 0 failed` in the end-to-end binary.
- `boom:lint` passed: clippy with `-D warnings` finds nothing.
- `root:specs` gave `Totals: 26 passed, 0 failed`.
- `root:terms` said "no store, so no term of boom is accepted, and
  nothing is checked": the sandbox holds no store.

`root:changes` said, for each of the three specs:

```
changes: booms-ledger-is-the-drives-boom-store would not archive cleanly: the spec agent-tools it writes fails openspec validate --strict:
  Specification 'agent-tools' has issues
  ⚠ [WARNING] requirements[1]: Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior.
```

The same words name `command-line` at `requirements[2]` and `record-log`
at `requirements[2]`. The requirements, and the length of their text in
the change's delta specs:

| Spec | Requirement | Characters |
|---|---|---|
| agent-tools | "Each tool is one of boom's commands" | 580 |
| command-line | "One JSON object with its format" | 541 |
| record-log | "A changed or removed entry is found" | 589 |

Commits `73c3651` and `5b10aaa` made each of them longer than 500. The
task holds the rule of `open-changes-archive-cleanly` and
`each-open-change-is-validated-as-it-would-archive-alone-against-the-trees-specs`.
`openspec validate booms-ledger-is-the-drives-boom-store --strict` does
not see the length, because it validates the delta and not the spec that
the archive writes.

## OpenSpec

- `openspec instructions apply --change booms-ledger-is-the-drives-boom-store --json`:
  state `all_done`, 30 of 30 tasks complete.
- `openspec validate booms-ledger-is-the-drives-boom-store --strict`:
  "Change 'booms-ledger-is-the-drives-boom-store' is valid".
- `openspec archive` was not run, since the whole checks fail.

## Requirements and scenarios

The earlier verify read each requirement and scenario of the delta specs
against the code at `38ef935`. This check read the 11 commits after that
report, `087e0d2` to `8b3b70a`, against the delta specs as they now
read, and the delta specs against each other and against the code.

| What | What the check found |
|---|---|
| ledger-events, record-log and persons-acts | They agree. ledger-events' "An event names no place in the log" and record-log's "The log is proved by a hash tree" let an entry name another event only by a link, `signers_last_act` and `read_up_to`, as persons-acts gives them. `no_place_in_the_log` checks a signed accept |
| command-line, "One JSON object with its format" | The majors agree with the code: `boom-reject/3`; `boom-log/2`, `boom-verify/2` and the others at 2; `boom-import-ledger/1` |
| agent-tools, "Each tool is one of boom's commands" | Agrees with `mcp.rs`: a tool leaves out `key`, `store`, `drive` and `json` |
| narrative-notes, "A note names what it meant"; persons-acts, "An agent proposes" and "A person's act signs with the key of the settings" | Each takes a signed note, and `a_note_signed_with_key` proves it |
| repository-rules, claim-search | No scenario names `views_head`; neither does `crates/boom/src` |
| record-log, "A changed or removed entry is found" | `check_signed_heads` (`crates/boom/src/store.rs:992`) checks the head that each act signed by a registered key names in `read_up_to` against the tree that the replay gives, and exits 3 naming the act. `an_entry_changed_and_the_tables_lost_is_found` and `the_tables_lost_from_a_log_unchanged` prove it |
| ledger-events, "Each event is checked against its schema" | `entry::held_to_schema` holds each event to its file of `schema/v1/` through `jsonschema`. `Event::input` returns a refusal, not a panic, and a command alone and `boom host` refuse such an event. A read counts it for nothing. Each names the place and the keyword. The tests in `tests::events` and `tests::host` prove it |
| The scenarios and clauses that had no test, or only part of one | Each has a test now, as tasks 9.5 to 9.10 name them, and each passes in `boom:test` |

### What still contradicts the change

**narrative-notes' Purpose.** `openspec/specs/narrative-notes/spec.md:4`
says that a note is "an entry of the log that names the person and has
no signature". The change's narrative-notes delta makes a person's key
sign a note, and persons-acts lists `boom note` among the acts that sign
with the key of the settings. The archive applies requirements, not a
Purpose, so the spec it writes would still say this.

## What goes back

1. Make the text of the three requirements 500 characters or less. Keep
   each behavior: put examples and edge cases into scenarios, or split
   the requirement into requirements that each state one behavior. Then
   run `root:changes`, and the site tasks that the run cut off:
   `sluice exec main -- moon run root:changes site:typecheck site:test site:build`.
2. Settle narrative-notes' Purpose, which says that a note has no
   signature.
