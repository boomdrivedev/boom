# Proposal

## Why

A person told the agents to name no client in public design, and the agents answered with a feature of boom that keeps such names in a list and checks each version against it. The person asked for no such feature and wants none: "It's not a feature of Boomdrive." They retired the rule that asked for it on 2026-12-22, and `no-tool-of-the-family-holds-a-list-of-private-names@6c53b5d9736b` now stands in its place.

## What Changes

- **BREAKING** `boom private-names add` and `boom private-names remove` go, with their answer `boom-private-names/1` and their two rows among the commands that `boom mcp` does not serve.
- **BREAKING** `boom propose`, `boom supersede`, `boom import adr`, `boom import rules`, `boom intent propose` and `boom intent split` check no text for a name of a list.
- The events `v2.PrivateNameAdded` and `v2.PrivateNameRemoved` go from `schema/v2/` and from the Rust that weir writes from it, with their two acts in the judge. No store and no published schema set holds either (design, decision 1). `schema/v2/` is then the published version 2, byte for byte.
- The table `private_names` goes from the store's tables and from each example.
- `boom log --json` gives the signed part and the signature of every entry.
- The example `private-names` goes, and so does the entry of the example `refused` that adds a private name.
- The spec `private-names` is retired. The README, `CLAUDE.md`, the site's page of the commands and the plugin's skills say nothing of the feature.
- No list, file or setting takes its place, and boom reads no name from anywhere. That a public design names no client and no private person stays a rule for whoever writes it, `public-design-names-no-client@511893be3f0a`, and the skill `proposing-claims` still teaches it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `private-names`: every requirement is removed, and the capability is retired.
- `ledger-events`: version 2 holds four events, a private name's entry has no form, and the requirement on the versions that boom speaks gives no private name as its reason.
- `record-store`: the table of the drive's private list is removed.
- `command-line`: the commands of the drive's private list are removed.
- `ledger-examples`: the examples hold no private list.

## Impact

- `crates/boom`: `private_names.rs` and its tests, `cli.rs`, `mcp.rs`, `ledger.rs`, `lib.rs`, `terms.rs`, and the tests that name the feature.
- `crates/judge`: `entry.rs`, `judge.rs`, `tables.rs`, `ledger.rs`, `intent.rs`'s tests, and the generated `events/`.
- `schema/v2/` and `examples/`.
- `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md`, and the skills `using-boom` and `proposing-claims`.
- Each store: boom builds its tables again from its log, one time, since the tables' shape changes. No event of any store changes.
- Other repositories: none. The cloud speaks the published version 2, which never held the two events.
- Boom: this change proposes no claim. Its sources are `no-tool-of-the-family-holds-a-list-of-private-names@6c53b5d9736b`, `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b` and `public-design-names-no-client@511893be3f0a`.
