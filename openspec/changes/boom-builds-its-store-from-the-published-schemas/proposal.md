# Proposal

## Why

boom keeps a copy of its store's schema, `schema/`, and lists by hand the versions and the events that it writes. The cloud defines that schema and publishes it in `boomdrivedev/schemas`, so the copy can only fall behind: it lacks `v3.Recorded`, which the published set holds. Where boom meets an event that it does not read, it records the event as not counted and goes on, so it answers from tables that miss an act.

## What Changes

- boom pins one commit of `boomdrivedev/schemas` in its devenv shell, and builds and tests its store's events from it. `schema/` goes, with the table of SHA-256s that held the copy.
- boom's gate fails a schema file of a store in boom's tree.
- boom offers each event of the pinned set, by the list that weir generates, with no list of its own. So `boom key add` and `boom key remove`, events of version 2, commit.
- boom commits no event that it does not read, and none that the cloud alone writes.
- **BREAKING**: boom's tables stop before an event that boom does not read, unless the event's schema marks it safe to skip. boom then answers from the tables as they stood before that event, says that they are stale, and refuses each write. It records no such event as not counted.
- The WebAssembly judge stops at the same place, and tells its host so.
- The gate of `main` requires `root:pins`, which refuses a set that the `stable` branch of `boomdrivedev/schemas` never held. A bolt's gate does not, so a bolt may pin a set of the `beta` branch.
- boom takes weir at `v0.13.0`, whose generator reads the mark `x-skippable`, and LiveStore at the revision that weir takes.

## Capabilities

### New Capabilities

- `schema-pin`: the one published schema set that boom's tree pins, the check that holds main's pin to the stable branch, and the check that fails a schema file of boom's own.

### Modified Capabilities

- `ledger-events`: the schema and its Rust come from the pinned set; the events that boom offers, reads and commits.
- `record-store`: the tables stop before an unread event, and what a read, a write, a reader's position and `boom verify` do then.
- `boom-host`: a stopped store through `boom host`, and its line in the log.
- `judge`: what the materializer gives from an unread event on, and how the WebAssembly module names an event's reading.
- `ledger-examples`: an example whose tables stop, and the events that the examples hold.
- `persons-acts`: a key's add and removal on a store that does not offer their events.
- `rounds`: `boom wait` on a stopped store.
- `session-context`: the hooks on a stopped store.
- `narrative-page`: `boom page` on a stopped store.
- `record-log`: the tree holds a leaf for each event before the stop.
- `intents`, `note-sends`: a reader's position is the last entry that the tables hold, and `boom intents` and `boom intent show` give `stopped`.
- `repository-rules`: the `head` and the `stopped` of `boom query`, and the `stopped` of `boom rules`.
- `agent-tools`: a result of `boom mcp` from a stopped store.
- `claim-search`: the `head` and the `stopped` of `boom search`.
- `lineage`, `claim-versions`: the views of the links, and a version's status, come from the entries before the stop, and `boom lineage` and `boom show` give `stopped`.
- `versioning`: the files that a version of boom is made from hold no schema folder.

## Impact

- `schema/`, and each reference to it in `treefmt.nix`, `biome.json`, `.config/timber.toml`, the moon projects, `nix/tests/policy.nix`, `README.md` and `CLAUDE.md`.
- `crates/judge`: the generated events, the classes of an event, the materializer and the module's exports.
- `crates/boom`: the store's opening, reads, writes, `boom host`, `boom verify`, `boom wait`, the hooks, `boom mcp` and `boom page`.
- `devenv.yaml` gains the inputs `schemas` and `headwater`. `.config/headwater.toml` is new.
- `.config/sluice.toml`: `main` requires `root:pins`, and the sandbox of boom's gate reaches the network, which that check needs.
- Dependencies: weir at `v0.13.0` and LiveStore at weir's revision, with the crates that weir brings.
- The bolt lands on `main` only once the `stable` branch of `boomdrivedev/schemas` exists and holds the pinned set.
