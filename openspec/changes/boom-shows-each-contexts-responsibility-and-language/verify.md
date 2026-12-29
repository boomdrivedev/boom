# Verify

The head read is `aeb337b7`, against
`bolt/boom-maps-contexts-and-their-relationships` at `ed619390`. The
branch was cut from the bolt at `51fd73b8`.

**Outcome: not archived.** By reading, the work meets the change's own
specs. The bolt has since landed the context map (#143), and the branch
does not merge with it and makes one of its requirements false.

## Checks

- **The gate has no result.** `sluice exec
  bolt/boom-maps-contexts-and-their-relationships` was started once and
  ended while it waited for room on the host, before any check ran: tests
  of a bolt run on the Mac Studio, not on this computer. It neither passed
  nor failed.
- **No test, lint or type check ran in this stage.** The verdict on the
  code is from reading the code and its tests.
- **Format:** `cargo fmt --all --check` gives no difference.
- **OpenSpec:** `openspec instructions apply` gives `all_done`.
  `openspec validate --strict` says that the change is valid.

Owed on the Mac Studio, on the bolt's newest head: the whole gate,
`check-static`, `check-fast` and `check-openspec`, with the WebAssembly
module's replay of the examples (`judge:test`).

## Work to do

1. **The branch conflicts with its bolt**, in
   `crates/boom/src/tests/examples.rs` (five places) and
   `crates/boom/src/tests/mod.rs` (one). Both sides add an example, a check
   of what the examples hold, and a test module.
2. **A requirement of the bolt becomes false.**
   `openspec/specs/context-map/spec.md`, "A context's row counts the
   claims that bind it", says: "Boom's judge refuses a term that binds a
   context, so `terms` SHALL be 0 while no such term counts." This change
   lets such a term count. It needs a delta for `context-map`, with a
   scenario of an accepted term that binds a context. A term that moves
   from a repository to a context changes the counts of both rows, so it
   needs a scenario too. The delta comes before the archive.
3. **A test says the same.** `crates/boom/src/tests/context_map.rs` on the
   bolt has the comment "A term binds no context", and no case counts a
   term of a context. By reading, `map_rows.rs` counts one through
   `bindings`, so the code may need no change. No test proves it.
4. **The examples are of one side each.** `examples/context-terms.json`
   has no table of the map, and the signed acts in
   `examples/context-map.json` name rule set 12, where this boom writes 13.
   Both need `write_examples` again on the merged tree.

## Requirements

Each was read in the code and in the test named for it.

| Spec | Finding |
|---|---|
| `term-claims` | Holds. `Binding::of_term` is the one check of the command and the judge. `check_move`, `check_accepted_moves` and `apply_accept` hold a move and its accept, before a key signs. `terms_of_file` gives the narrowest term. |
| `claim-versions` | Holds. The context's name is in the content only where present, so an older fingerprint stays. `Binding`'s order gives the order of `boom show`. |
| `context-claims` | Holds. The page gives the three headings, and leaves terms out of the claims that bind the context. |
| `repository-rules` | Holds. `context_shown` gives the body and the language, in JSON and in words, with no old word. |
| `session-context` | Holds. The first edit gives the terms after the invariants, and the narrowest terms check the text. |
| `term-check` | Holds. A context's own word is left out of the old words in its files. |
| `context-relationships` | Holds. `resolve_term` takes the context's own term first. |
| `record-log`, `record-store` | Hold. A term of a context under an earlier rule set is refused by name, and tables stop before rule set 14. |
| `ledger-examples` | Holds on this branch: each older example keeps its events, and only its acts change, to rule set 13. On the merged tree, see 4 above. |

The skills, `README.md`, `CLAUDE.md` and the site say what the code does.
