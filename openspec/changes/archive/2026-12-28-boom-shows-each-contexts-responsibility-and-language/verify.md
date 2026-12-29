# Verify

The head read is `4cb2dcef`, against
`bolt/boom-maps-contexts-and-their-relationships` at `ed619390`, which
the branch holds.

**Outcome: the checks pass, and by reading, the work meets the change.**
No test ran in this stage. The tests are owed on the Mac Studio.

## Checks

- **The gate passes.** `sluice exec
  bolt/boom-maps-contexts-and-their-relationships` ran once and exited 0:
  15 tasks passed, recorded for `4cb2dce`. They are the format, lint and
  type check of each project that the branch touches, `root:schemas` and
  `root:openspec`.
- **The gate ran no test.** Tests of a bolt run on the Mac Studio, not on
  this computer. The verdict on behavior is from reading the code and its
  tests.
- **OpenSpec:** `openspec instructions apply` gives `all_done`, 36 of 36
  tasks. A task whose check is a test run is ticked as written, and this
  stage did not run it. `openspec validate --strict` says that the change
  is valid.

Owed on the Mac Studio, on the bolt's newest head: the tests of `judge`,
with the WebAssembly module's replay of the examples (`judge:test`), of
`boom`, of `program` and of `claude-code`, and `root:terms`.

## Requirements

Each was read in the code and in its tests.

| Spec | Finding |
|---|---|
| `term-claims` | Holds. `Binding::of_term` is the one check of the command and the judge. `check_move`, `check_accept` and `check_accepted_moves` hold a move and its accept before a key signs, and `apply_accept` retires the wider term. `terms_of_file` gives the narrowest term. |
| `claim-versions` | Holds. The context's name is in the content only where present, so an older fingerprint stays. `Binding`'s order gives the order of `boom show`. |
| `context-claims` | Holds. The page gives the three headings, and leaves terms out of the claims that bind the context. |
| `context-map` | Holds. A row counts through `bindings`, by the claim's key and version, so a term counts at the one level that it binds. `an_accepted_term_of_a_context` and `a_term_that_moves_from_a_repository_to_a_context` hold the counts and compare the rows with the judge's map after each event. |
| `repository-rules` | Holds. `context_shown` gives the language, in JSON and in words, with no old word, and the body's text stands beside it. |
| `session-context` | Holds. The first edit gives the terms after the invariants, and the narrowest terms check the text. |
| `term-check` | Holds. A context's own word is left out of the old words in its files. |
| `context-relationships` | Holds. `resolve_term` takes the context's own term first. |
| `record-log`, `record-store` | Hold. A term of a context under an earlier rule set is refused by name, and the tables stop before rule set 14. |
| `ledger-examples` | Holds. `examples/context-terms.json` holds the six tables of the map, where `billing` counts two terms and `checkout` one. The acts of `examples/context-map.json` name rule set 13. |

The skills, `README.md`, `CLAUDE.md` and the site say what the code does.
