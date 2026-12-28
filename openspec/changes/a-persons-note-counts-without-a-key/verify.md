# Verify: a-persons-note-counts-without-a-key

Verified on 2026-12-28 at `0dca5807`, on
`change/a-persons-note-counts-without-a-key`, against
`bolt/boom-29-december` as origin holds it. The bolt has no commit that
the branch lacks.

**Verdict: the work holds by reading, so the change is archived. The
tests were not run to their end.** All 28 tasks are ticked, `openspec
validate --strict` passes, and the code and its tests meet each
requirement of the eight delta specs. The runs under "Runs owed" are
still to be made.

## The checks

`sluice exec bolt/boom-29-december`, with no command, was started once
and ended before it finished, by SIGTERM to its own process (exit 143).
The person's word of 2026-12-28, passed on by boomdrive-ops, is that no
test runs on this computer: the tests of a bolt run on the Mac Studio,
and a verify stage judges by reading. The run was not started again, so
it gives no verdict of the gate.

These tasks had passed when it ended, and none had failed:

| Task | Outcome |
|---|---|
| `boom:format`, `boom:lint` | passed, from Moon's cache |
| `program:format`, `program:lint` | passed, from Moon's cache |
| `judge:format`, `judge:lint` | passed |
| `claude-code:typecheck` | passed, from Moon's cache |
| `nix:lint`, `nix:typecheck` | passed |
| `site:format`, `site:lint` | passed, the first from Moon's cache |
| `root:format`, `root:schemas` | passed, from Moon's cache |
| `root:openspec` | passed: 38 specs and 5 open changes |

## Runs owed

On the Mac Studio, on the bolt's newest head:

- the whole gate of the bolt, `#check-static`, `#check-fast` and
  `#check-openspec`. No task that is not in the table above has a result
  here;
- among them the tests that prove this change: `boom:test`,
  `judge:test`, which replays the examples in the WebAssembly module, and
  `program:test`, which runs `notes.spec.cjs` and `forms.spec.cjs` in
  Chromium.

The tasks name a test run as their check. They are ticked as written, and
this stage saw none of those runs.

## OpenSpec

- `openspec instructions apply --change
  a-persons-note-counts-without-a-key --json`: `all_done`, 28 of 28
  tasks.
- `openspec validate a-persons-note-counts-without-a-key --strict`: the
  change is valid.

## The requirements, by reading

Each scenario was read against the code and against the test that proves
it. The tests named here were read, not run.

| Spec | What holds it |
|---|---|
| `judge` | `act::noted` prepares the note from the tables, judges it with no proof, and gives no bytes to sign. `host::note` and `wasm::note` give `note` and `signed`, and refuse a repeat and each wrong input. Tests: `acts_of_notes.rs`, `the_commands_note_is_the_judges`, and two tests of `examples.test.mjs` |
| `narrative-notes` | `check_person` takes a note with no signature in rule sets 0, 1 and from 11, and refuses a signed one there. `boom note` takes `--person` and no `--key`. Tests: `notes.rs`, with `a_note_is_judged_by_its_rule_set`, `a_note_on_a_version_of_each_status` and `each_refusal_of_boom_notes_input`, and `a_note_on_a_proposal_that_the_cloud_does_not_hold` |
| `narrative-page` | `Server::note` writes on the request, with no signing thread and no 409. `waiting::notes_html` gives each note with its field `note`. `write_act_seen` asks no key where a send back names a note that the form did not give, and looks again before a second signature. Tests: `page.rs`, `page_acts.rs`, `page_touch.rs`, `fit_signed.rs`, `notes.spec.cjs` and `forms.spec.cjs` |
| `persons-acts` | `had_read` reads no note, and a send back names notes with no signature under one signature. Tests: `notes_with_no_signature`, `looks.rs`, `intent_acts.rs` |
| `record-log` | `RULES` and `UNSIGNED_NOTES` are 11. Tests: `a_new_entry_names_its_rule_set`, `a_rule_set_that_this_boom_does_not_hold`, `a_note_written` |
| `record-store` | The stop follows `RULES`. Tests: `a_judge_that_does_not_know_an_entrys_rule_set_stops_before_it`, which takes the newest rule set and the one before it, `stopped.rs` and `import_ledger.rs`, which take `RULES + 1` |
| `ledger-examples` | `rounds` and `sends` hold notes of rule set 11 with no signature, and `rounds` a send back that names two. `narratives`, `claims-by-level` and `cloud-acts` keep signed notes of rule set 10. Tests: `what_the_examples_hold`, `a_form_of_note_that_no_example_holds` |
| `boom-host` | A note asks no key while the reject's key signs and `boom host` ends. Test: `a_reject_and_a_note_commit_where_boom_host_ends_while_the_key_signs` |

The design's decisions hold in the code, and the work departs from no
claim that the design names. `README.md`, `CLAUDE.md`, the site's
`commands.md` and the skill `using-boom` say what the code does.

## For the landing

- The bolt's rule set is 10, so 11 is free on it. The design names two
  other open branches that also take 11: the one that lands later takes
  the next number.
- A `boom host` or a cloud whose judge knows rule set 10 stops its tables
  at the first entry of rule set 11. Each takes this version before a
  boom of rule set 11 writes to a drive that it reads.
