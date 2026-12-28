# Verify: a-persons-note-counts-without-a-key

Verified on 2026-12-28 at `6b65add3`, on
`change/a-persons-note-counts-without-a-key`, against
`bolt/boom-29-december` at `5d665d5c`, which the branch holds whole.

**Verdict: the bolt's checks pass and the work holds by reading, so the
change is archived. No test was run here.** All 29 tasks are ticked,
`openspec validate --strict` passes, and the code and its tests, as read,
meet each requirement of the eight delta specs. The runs under "Runs
owed" are still to be made.

## The checks

`sluice exec bolt/boom-29-december`, with no command, ran once, to its
end: exit 0, "passed: 15 tasks", recorded for `6b65add`. The bolt's gate
holds no test task, so this run proves no test.

| Project | Tasks that passed |
|---|---|
| `boom` | `format`, `lint` |
| `program` | `format`, `lint` |
| `judge` | `format`, `lint` |
| `claude-code` | `typecheck` |
| `nix` | `lint`, `typecheck` |
| `site` | `format`, `lint`, `typecheck` |
| `root` | `format`, `schemas`, `openspec` (38 specs, 5 open changes) |

While this stage worked, boomdrive-ops passed on the person's word that
tests of a bolt run on the Mac Studio and not on this computer. The run
above had ended by itself by then, and nothing was started after it but
OpenSpec's own commands.

## Runs owed

Tests not run: they run on the Mac Studio, on the bolt's newest head.

- `boom:test`, with the tests that the tasks name.
- `judge:test`, which replays the examples in the WebAssembly module.
- `program:test`, which runs `notes.spec.cjs` and `forms.spec.cjs` in
  Chromium.
- The rest of `#check-fast` that the bolt's gate leaves out.

The tasks name test runs as their checks. They are ticked as written, and
this stage saw none of those runs.

## OpenSpec

- `openspec instructions apply --change
  a-persons-note-counts-without-a-key --json`: 29 of 29 tasks complete,
  0 remaining.
- `openspec validate a-persons-note-counts-without-a-key --strict`: the
  change is valid.
- Each modified requirement keeps every scenario that the main spec has
  for it, so the archive drops none by accident. The scenarios of the
  removed requirement "A note names what it meant" are in "Boom refuses a
  note that it cannot place or whose writer it cannot tell", but for the
  two on a note's signing key, which no longer hold.

## The requirements, by reading

The code of the change was read whole, and each test that a task names
was found in the tree. The tests named here were read, not run.

| Spec | What holds it |
|---|---|
| `judge` | `act::noted` prepares the note from the tables, judges it with no proof and gives no bytes to sign. `host::note` and `wasm::note` give `note` and `signed`, and refuse a repeat, a stop and each wrong input. Tests: `acts_of_notes.rs`, `the_commands_note_is_the_judges`, two tests of `examples.test.mjs` |
| `narrative-notes` | `check_person` takes a note with no signature in rule sets 0, 1 and from 11, and refuses a signed one there. `boom note` takes `--person` and no `--key`. Tests: `a_note_is_judged_by_its_rule_set`, `a_note_on_a_version_of_each_status`, `a_note_on_an_older_draft`, `each_refusal_of_boom_notes_input`, `a_note_on_a_proposal_that_the_cloud_does_not_hold` |
| `narrative-page` | `Server::note` writes on the request, with no signing thread and no 409. `waiting::notes_html` gives each note with its field `note`. `write_act_seen` asks no key where a send back names a note that the form did not give, and looks again before a second signature. Tests: `page.rs`, `page_acts.rs`, `page_touch.rs`, `fit_signed.rs`, `notes.spec.cjs`, `forms.spec.cjs` |
| `persons-acts` | `had_read` reads no note, and one signature covers a send back that names notes with none. Tests: `notes_with_no_signature`, `looks.rs`, `intent_acts.rs` |
| `record-log` | `RULES` and `UNSIGNED_NOTES` are 11. Tests: `a_new_entry_names_its_rule_set`, `a_rule_set_that_this_boom_does_not_hold`, `a_note_written` |
| `record-store` | The stop follows `RULES`. Tests: `a_judge_that_does_not_know_an_entrys_rule_set_stops_before_it`, `stopped.rs`, `import_ledger.rs`, which take the numbers from `RULES` |
| `ledger-examples` | `rounds` and `sends` hold notes of rule set 11 with no signature, and `rounds` a send back that names two. `narratives`, `claims-by-level` and `cloud-acts` keep signed notes of rule set 10. In the 12 other changed examples only `acts` differs from the bolt. Tests: `what_the_examples_hold`, `a_form_of_note_that_no_example_holds` |
| `boom-host` | A note asks no key while a reject's key signs and `boom host` ends. Test: `a_reject_and_a_note_commit_where_boom_host_ends_while_the_key_signs` |

The merge of the bolt's judge that reads past an unknown field holds
both sides: its tests take their rule set from `RULES`, and its two tests
of an intent stand beside this change's in `intent_acts.rs`.

`README.md`, `CLAUDE.md`, the site's `commands.md` and the skill
`using-boom` say what the code does.

## For the landing

- The design names two other open branches that also take rule set 11.
  The one that lands later takes the next number.
- A `boom host` or a cloud whose judge knows rule set 10 stops its tables
  at the first entry of rule set 11. Each takes this version before a
  boom of rule set 11 writes to a drive that it reads.
