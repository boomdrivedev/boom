# Design

## Context

See `proposal.md` for the reason. The feature reaches every layer: two events of version 2, two acts of the judge, a table, a check at each write of a version, a command, a case of `boom log`, two rows of `boom mcp`, two examples, five specs and the pages.

The brief gives the write hook a part in the feature. `crates/boom/src/hook.rs` and `plugins/claude-code/hooks/` name no private name and call no check of one, so that part holds nothing to remove.

## Goals / Non-Goals

**Goals:**

- Outside `openspec/changes/archive/`, no file of the tree names a private name or `PrivateName` once the change is archived.
- boom reads each store that it reads today, each entry with the same verdict.

**Non-Goals:**

- The refusal of a value that reads as a credential. It is another feature, and it stays as it is.
- The names of clients in this repository's files. They are other work.
- Speaking version 2 of the store (decision 3).

## Decisions

### 1. Both events go whole, since nothing holds one

Read on 2026-12-22:

| where | what it holds |
|---|---|
| the one store under this host's folder of boom's stores, to entry 7771 | events of version 1 alone, and no row in `private_names` |
| the ledger that boom kept in one SQLite file before its stores, 3670 entries | no entry of either act |
| `stores/boom/` of `boomdrivedev/schemas` at `ac3cdcf11df0`, its one branch, versions 1, 2, 3, 5, 6 and 7 | version 2 holds `Accepted`, `KeyAdded`, `KeyRemoved` and `Rejected`, and its `shared.schema.json` defines no private name |

A store on another host was not read. None can hold either event: no commit of `crates/boom` has a store speak version 2, `ledger::SPOKEN` having named 1, then 1, 5 and 6, then 1, 5, 6 and 7, and weir refuses a commit of a version that the store does not speak. So the two event files, their two definitions, the two acts and their readings go, and no reading of them stays.

- Not taken: keep reading both events with no effect. It serves a log that does not exist, and leaves the name in the tree.

### 2. `schema/v2/` becomes the published version 2

`schema/v2/` differs from the published folder by the two event files and by their two definitions in `shared.schema.json`, and by nothing else. With them gone, each file of `schema/v2/` is the published one, byte for byte; the published `shared.schema.json` has the SHA-256 `fe715c6157dfa6e2da4e35f4cb7d4b731a9dc83e8c80d5ca1bf4692688d0fa78`. `crates/judge/src/events/` is then written again by `weir schema gen schema --rust crates/judge/src/events`, with weir at the revision that `Cargo.toml` names, and never by hand (`each-stores-events-have-one-schema-and-one-generator`). The devenv shell holds no `weir`: it runs from cargo's checkout of that revision, with a target folder outside the place.

### 3. Boom goes on speaking versions 1, 5, 6 and 7

The spec and the pages say that version 2 is unspoken because boom's folder holds a private name's events. That reason ends here, but this change keeps `ledger::SPOKEN` as it is. The spec now states the four versions and that version 2 is unoffered. The requirement is renamed, since boom then holds a published version whole that it does not speak.

- Not taken: speak version 2 too. It makes `boom key add` and `boom key remove` work on each drive's store, which nobody asked of this change. It is now possible, and is a change of its own.

### 4. Rule set 9 stays a number that adds no rule

Each entry names its rule set, and boom judges it by that set (`an-entry-is-judged-by-the-rules-it-was-written-under@c1609c15f0c3`). `RULES` stays 10 and `INTENTS` stays 10, so each entry of rule set 9 is judged as before. The constant `PRIVATE_NAMES` goes, and a test that means the rule set before intents names `INTENTS - 1`. The comment of `INTENTS` says that rule set 9 adds no rule over rule set 8.

- Not taken: renumber intents to 9. It would change the verdict of entries that stores hold.

### 5. The table goes, and each store's tables are built again

`private_names` leaves `TABLES`. The name of a store's file of tables comes from the shape of its tables, so the new boom makes a new file from the whole log at its first opening, as it does for each change of shape. The event log is not written.

### 6. What only the check used goes with it

- `cli.rs`: `check_records`, `lines_before`, the reading of the body as written in `propose`, and the field `named` of `KeptImages` with the copy of each image's bytes that fills it.
- `judge.rs`: `private_name`, `PrivateName`, `State::private_names` and `State::private_list`.
- `terms.rs`: `TABLE`, `OPEN`, `CLOSE` and `split_names` stay for `boom terms check` and are private to the module again.

`images_beside` still reads each image and refuses one that is missing, too large or of another kind.

### 7. The examples keep their events

`examples/private-names.json` goes. The last event of `examples/refused.json`, number 11, is ada's add of a private name; it goes, and no other event of the file changes. `write_examples` keeps the events of a file that stands and writes its tables again, so each example loses the empty table and keeps its bytes elsewhere. The examples still hold an entry of each rule set from 0 to 10: `older-forms` holds the intent's proposal of rule set 9.

### 8. The spec `private-names` is retired

The change removes every requirement of the spec, and its `.openspec.yaml` says `retire_capabilities: true`, so `openspec archive` deletes the spec's folder. OpenSpec refuses a modified requirement that drops a scenario, so "One event for each act" is removed and "Each act is one event" added in its place, with every other scenario as it was.

## Risks / Trade-offs

- [A store on a host that was not read holds one of the events] → No build of boom could commit one (decision 1), and the store read here is the synced copy of its drive's log.
- [A rebuild of the tables gives another answer] → Task 4.5 replays a copy of each store of the host with the new build, and `boom verify` holds the tables to the log.
- [A public design names a client, and nothing stops it] → Accepted. The person chose it, and the rule stays with the writer.

## Proof over the tree

Each task searches the files that it touches, and together they are every file outside `openspec/` that names the feature. The archive of this change takes the five specs. This search over the tree prints nothing once each task is done. It leaves out Mermaid's script, which boom keeps byte for byte and whose own code holds `_private.list`:

```sh
git ls-files -z -- ':!openspec' ':!crates/boom/assets/mermaid/mermaid.min.js' | xargs -0 perl -0777 -ne 'if (/private[^a-z]*(name|list)/i) { print "$ARGV\n"; $f = 1 } END { exit($f // 0) }'
```
