# Verify

The work holds against the change at `97ed49c4`. The format, lint and type
checks of what it changed pass, each task is done and OpenSpec takes the
change. No test ran in this stage: by the person's word, tests run on the
Mac Studio, on the bolt's newest head. The requirement is judged by reading
the guide, the skills, the test script and Boom's code, and the runs under
"Owed" have not happened.

## The checks

The whole gate, `sluice exec bolt/boom-maps-contexts-and-their-relationships`
with no command, did not run, by the same word. In its place these tasks ran
one time on `97ed49c4`, through `sluice exec` on that bolt, and passed, six
of the nine from moon's cache:

| Check | Outcome |
|---|---|
| `claude-code:format`, `claude-code:lint` | pass |
| `claude-code:typecheck` | passes: the pinned Claude Code's strict validation of the plugin |
| `boom:format`, `boom:lint` | pass |
| `root:format` | passes, 356 files, 0 changed |
| `root:schemas` | passes |
| `root:openspec` | passes: 40 specs and 5 open changes, each valid and each archiving to valid specs |
| `root:terms` | passes, and checked nothing: its sandbox has no store |

`boom terms check` over the 14 files that the change touches, run by hand
against the store at entry 10251, finds no old word.

## OpenSpec

- `openspec validate booms-plugin-teaches-contexts-and-context-maps --strict`:
  valid.
- `openspec instructions apply --json`: `all_done`, 15 of 15 tasks. A tick
  that names a test run is not evidence here that the test passes.
- The text searches that tasks 1.2 to 1.7, 2.1 to 2.4 and 3.1 name, run by
  hand, pass. The guide has 270 lines.

## The requirement

The plugin has a guide to contexts and context maps:

| Part | Where the work meets it |
|---|---|
| What a context is, what a map says, how to draw and change one | `context-maps.md`, "What a context is" to "Change the map" |
| A part of the family's own map as the example | `context-maps.md`, "Example": seven contexts, five relationships, one diagram |
| The skill says what a context is, and sends an agent to the guide first | `proposing-claims/SKILL.md`, "A context, a relationship and the map" |
| No task reads the words of the guide | `tests/skills.sh` looks only whether the file is there. `claude-code:typecheck` is Claude Code's own validation |

| Scenario | What proves it |
|---|---|
| The guide at its path | `tests/skills.sh` lists `proposing-claims/context-maps.md`. Read, not run |
| A plugin without the guide | `tests/skills.sh` runs itself over a copy that lacks the file, and holds it to exit 1 and to the path on standard error. Read, not run |
| The plugin with its guide validated | `claude-code:typecheck` passed |

The guide's facts, read against Boom:

- The statements of the seven contexts, and the body of `boom`, are those of
  the versions that design, decision 3 names, word for word.
- The five relationships agree with the tables of
  `what-each-context-of-the-family-is-responsible-for@d6f901e945dd`.
- The patterns, roles, equals and accepts are those of
  `context-relationships`, and the move of a term is that of `term-claims`.
- `boom search` gives 10 matches with no `--limit`, and its first line gives
  the number that wait.
- `the_guides_context_and_relationship` in
  `crates/boom/src/tests/relationships.rs` holds the values of the guide's
  two commands and its line. It compiles under `boom:lint`.

## Owed

On the Mac Studio, on the bolt's newest head:

- `claude-code:test`, with `tests/skills.sh` (task 1.1).
- `boom:test`, with
  `tests::relationships::propose::the_guides_context_and_relationship`
  (task 1.8).
- The rest of the whole tests.
