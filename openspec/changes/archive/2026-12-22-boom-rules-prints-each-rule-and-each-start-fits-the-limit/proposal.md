# Proposal

## Why

Boom's hook gives a starting session every rule in full, 45,000 to 170,000 characters, and Claude Code shows an agent 10,000 at most. On 2026-12-22 about 317 of 321 build sessions had that text cut, and an agent that plans, which edits no file, had no other way to get the rules. No command prints the rules as a text to start an agent with, and a session that compacts loses what it read of a rule and is not told so.

## What Changes

- A new command, `boom rules`, prints each accepted rule that binds a repository, one line each with its name and what it says: the whole system's first, then the repository's, then those of each of its contexts. The decisions and the assumptions follow by name. It cuts nothing, and prints the same bytes until a claim that it gives changes.
- `boom rules --json` answers `boom-rules/1`, and `boom mcp` serves the command as the read-only tool `rules`.
- **BREAKING** `boom hook session-start` gives no rule, no list of decisions or assumptions and no menu. Its text says how an agent knows whether it holds the rules, how many bind the repository, and how to read them before it plans and before it builds. It has under 5,000 characters in every repository.
- After a compaction, the text also tells the agent to read again, with `boom show`, each rule that its plan, its brief or its draft names.
- Where boom cannot read the store, the start's text names `boom rules` in place of `boom query`.
- The person's one line at each hook, and the rules of a context at the first edit in it, stay as they are.
- The plugin's skill `using-boom`, the README, `CLAUDE.md` and the site's page of the commands say the same.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `repository-rules`: `boom rules` is added, with its lines, its order, its JSON and when its bytes change.
- `session-context`: session start says how to read the rules, within the limit and again after a compaction, in place of the rules in full, the other claims by name and the menu.
- `claude-code-plugin`: the session hook hands on that text, at each source of a start.
- `command-line`: `rules` is among the commands.
- `agent-tools`: `rules` is among the tools.
- `narratives`, `views`: what session start gives beside a narrative or an outline is a count of rules, and no statement.

## Impact

- `crates/boom`: a new `rules.rs`; `hook.rs`, `cli.rs`, `mcp.rs`, `store.rs` and `lib.rs`; and their tests.
- `plugins/claude-code`: the descriptions in `hooks/hooks.json` and the manifest, which `.claude-plugin/marketplace.json` and `nix/packages/claude-plugin.nix` give too, `tests/session.sh` and `skills/using-boom/SKILL.md`.
- `README.md`, `CLAUDE.md` and `site/src/content/docs/commands.md`.
- No event, schema, table or rule set changes, so no store builds its tables again.
- Other repositories: none in this change. flume runs `boom rules` once a repository names it in `.config/flume.toml` (`a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository@fbd08dd92c51`), which is flume's work.
- Boom: this change proposes no claim. It builds these:
  - `boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with@cdf6df5e70a5`
  - `session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit@b150b7c57861`
  - `a-session-that-compacts-gets-the-repositorys-rules-again@4953cc196a27`
  - `the-first-edit-in-a-context-gives-its-rules@d1835f6f5902`
  - `each-hook-shows-the-person-one-line@a5c74bee4d1e`
  - `boom-hook-session-start-never-fails-because-of-the-store@8b00c843b804`
