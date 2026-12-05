# Verify: booms-ledger-is-the-drives-boom-store

Verified on `change/booms-ledger-is-the-drives-boom-store` at `a6b99d4`,
cut from `bolt/booms-ledger-lives-in-the-drives-store`, 2026-12-05.

## Outcome

**Ready to archive.** The whole checks pass, OpenSpec counts every task as
done, the change validates strictly, and the work meets each requirement
and scenario of its delta specs. Each spec that the archive writes passes
`openspec validate --strict`.

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`sluice exec main -- moon run :#check-static :#check-fast --summary`.
It exited 0: `Actions: 34 completed (20 cached), 4 skipped`.

| Project | Tasks, each passed |
|---|---|
| `boom` | `format`, `lint`, `typecheck`, `test` |
| `claude-code` | `format`, `lint`, `typecheck`, `test` |
| `nix` | `lint`, `typecheck`, `test` |
| `site` | `install`, `format`, `lint`, `typecheck`, `test`, `build` |
| `models` | `typecheck` |
| `root` | `format`, `toolchain`, `terms`, `specs`, `changes`, `changes-cases`, `versions`, `release`, `marketplace` |

A cached task is a replay of a run that passed on this host with the same
inputs. No file under `crates/`, `plugins/`, `nix/` or `site/` changed
after the last full run of their tests.

- `boom:test` gave `835 passed; 0 failed` in its main binary and
  `17 passed; 0 failed` in the end-to-end binary.
- `root:specs` gave `Totals: 26 passed, 0 failed`.
- `root:changes` gave "3 open, each valid under openspec validate
  --strict and archiving to specs that are" valid: the three
  requirements of agent-tools, command-line and record-log now hold 500
  characters or less.
- `root:terms` said "no store, so no term of boom is accepted, and
  nothing is checked": the sandbox holds no store. Run outside it on the
  108 files that the change adds or modifies, `boom terms check
  --repository boom` gave "No old word in 108 files, at entry 3090 of
  the store's log."
- `nix:test` and `nix:typecheck` each said "every case holds".

moon warned that it could not write task outputs to `.moon/cache/outputs`
from the sandbox. The warnings concern the replay cache only and change no
task's verdict.

## OpenSpec

- `openspec instructions apply --change booms-ledger-is-the-drives-boom-store --json`:
  state `all_done`, 31 of 31 tasks complete.
- `openspec validate booms-ledger-is-the-drives-boom-store --strict`:
  "Change 'booms-ledger-is-the-drives-boom-store' is valid".
- `openspec archive booms-ledger-is-the-drives-boom-store --yes`, run on
  a scratch copy of `openspec/`, applied `+ 24, ~ 37, - 1, → 4`, and
  `openspec validate --specs --strict` on the result gave
  `Totals: 29 passed, 0 failed`.

## Requirements and scenarios

The verify at `8b3b70a` read every requirement and scenario of the delta
specs against the code and found them met. The commits after it,
`6f7685d` and `a6b99d4`, change no code. They change three requirements'
words, a scenario and three Purposes. This check read each of them
against the code.

| What | What the check found |
|---|---|
| agent-tools, "Each tool is one of boom's commands" | Each tool leaves out `key`, `store`, `drive` and `json` (`crates/boom/src/mcp.rs:127`). The scenario "Each command served or absent" names `terms check`, `approve`, `append`, `host` and `import ledger` absent, as `ABSENT` does (`mcp.rs:44`), and `each_command_served_or_absent` proves that no command is both |
| command-line, "One JSON object with its format" | The majors agree with the code: `boom-reject/3`; `boom-propose/2`, `-accept/2`, `-show/2`, `-query/2`, `-search/2`, `-log/2`, `-verify/2`, and `boom-import/2` for `import adr` and `import rules`; every other command at 1, `boom-import-ledger/1` among them |
| record-log, "A changed or removed entry is found" | The behavior is whole: `check_signed_heads` checks the head that each act signed by a registered key names in `read_up_to`, and exits 3 naming the act. The reason for the check is kept in the design |
| The Purposes of narrative-notes, record-log and record-store | They say that a person's key signs a note, that a hash tree proves the log, and that the drive's boom store keeps the records. They agree with the requirements that the archive writes |

### How the Purposes change

The change edits the three Purposes in `openspec/specs/` on its own
branch, as task 9.12 names it. OpenSpec 1.14.3 cannot carry them in a
delta: its archive ignores a delta's Purpose for a spec that exists
(`dist/core/specs-apply.js:243`, "A delta Purpose only seeds a spec that
does not exist yet"). The edit is carried by this change, with its
proposal, its deltas and its tasks, as `CLAUDE.md` asks of a change to
`openspec/specs/`.

### Words the archive keeps

record-log's scenario "The act hash leaves out the chain" keeps its title,
although the requirement it proves now says "its leaf". The scenario's
steps say a different `leaf`, which the code gives. The title names no
behavior that the work lacks.
