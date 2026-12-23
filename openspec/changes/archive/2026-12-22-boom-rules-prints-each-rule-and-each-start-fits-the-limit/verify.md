# Verify

The work at `b006b45f` meets the change. Nothing goes back to the apply stage.

## The checks

`sluice exec bolt/an-agent-can-read-every-rule-of-its-repository`, run once at `b006b45f` against `b9cb698`: exit 0, 20 tasks passed. sluice left out `site:archive`, which runs only in the forge.

- `boom:test`: 1360 unit tests and 26 end-to-end tests passed, none failed. One is ignored, `write_examples`, which writes `examples/` and is run by hand.
- `root:specs`: 37 passed, none failed.

## OpenSpec

- `openspec instructions apply --change boom-rules-prints-each-rule-and-each-start-fits-the-limit --json`: `all_done`, 17 of 17 tasks.
- `openspec validate boom-rules-prints-each-rule-and-each-start-fits-the-limit --strict`: valid.

## The requirements

Each requirement that the change adds or alters was read against the code and its tests. The scenarios that the deltas carry over unchanged rest on the suite, and were not each traced to a test.

| Spec | What meets it |
|---|---|
| `repository-rules` | `rules.rs` reads the tables into one value and writes the text and the JSON from it. `store::rules_changed_in` gives the entry that the text names. `tests/rules_text.rs` has a test for each scenario, and for a level with no rule. |
| `session-context` | `hook::session_layer` gives the five parts in order, and the contexts' number where their names would reach 5,000 characters. The compaction's line comes for `compact` alone, on a store that cannot be read too, and the cause is cut at 1,000 characters. `tests/hooks.rs` holds the whole text, 300 rules, 200 contexts, each source, and a cause of 6,000 characters. |
| `claude-code-plugin` | The one `SessionStart` hook names no matcher, which `tests/session.sh` holds. The end-to-end test holds the person's line and the text's first words. |
| `command-line` | `boom rules --json` answers one object, `boom-rules/1`: `the_rules_answered_as_json`. |
| `agent-tools` | `rules` is served, takes `repository` alone and is read-only. Its result is the command's JSON: `the_rules_through_their_tool`. |
| `narratives`, `views` | A start counts 1 rule and names no narrative, note or outline: `session_start_gives_no_narrative`, `session_start_gives_no_outline`. |

The text and the hook also agree with the accepted claims that the proposal names for them, `boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with@cdf6df5e70a5`, `session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit@b150b7c57861` and `a-session-that-compacts-gets-the-repositorys-rules-again@4953cc196a27`.

The README, `CLAUDE.md`, the site's page of commands, the skill `using-boom` and the plugin's descriptions say the same as the code. The requirement "Session start gives the rules in full and the other claims by name" still stands in `openspec/specs/session-context/spec.md` until the archive removes it.

## Limits

`boom rules` was run by the tests on their own stores, and not on this machine's store.
