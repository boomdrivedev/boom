# Design

## Context

- `boomdrivedev/schemas` holds boom's store in `stores/boom/`, one folder for each version: 1, 2, 3, 5, 6 and 7. Each folder that boom keeps is the published one, byte for byte. boom lacks version 3, whose one event is `Recorded`.
- `boomdrivedev/schemas` has the one branch `main`. boomdrive-cloud's change `each-schema-set-reaches-its-branch-once-its-installation-runs-it` makes `beta` and `stable`.
- weir's generator writes `NAMES`, `VERSIONS` and `check` for a store. At the revision that boom names, `d9d6029e`, it refuses a file that holds `x-skippable`, and weir-resident takes the versions that a tool offers. From `v0.9.0` the generator writes `SKIPPABLE` too, and weir-resident takes the names of the events.
- LiveStore keeps an event with no materializer in the log, runs nothing for it, and goes on to the next.
- The judge's table `tree` has a row for each event that it materialized: its number, its leaf and the tree's head there. `judgments` says whether each entry counted.
- sluice reads a branch's gate from the branch's own revision, never from the candidate (`a-branchs-gate-is-read-from-its-current-revision`). boom's gate runs in a sandbox that reaches localhost alone.

## Goals / Non-Goals

**Goals:**

- One source of boom's store schema, with no list of its versions, files or events by hand.
- Tables that never pass over an act in silence, on the machine and in the WebAssembly module alike.

**Non-Goals:**

- Reading `v3.Recorded`, `v6.IntentAnswered` or `v7.RepositorySet`. boom's own store holds none of them, and a later change that needs one adds its reading.
- An entry of a rule set that is newer than boom's. boom reads its event, so it is judged by its rules, and counts for nothing (`an-entry-is-judged-by-the-rules-it-was-written-under`).
- An event that boom reads and that holds a property its set lacks (`a-reader-ignores-properties-its-pinned-set-lacks`). boom still counts it for nothing; that claim is work of its own.
- The branches of `boomdrivedev/schemas`, which boomdrive-cloud publishes.

## Decisions

### 1. The set is an input of the devenv shell

`devenv.yaml` names the input `schemas`, `github:boomdrivedev/schemas/<commit>` with `flake: false`, and `devenv.nix` gives its path as `BOOM_PUBLISHED_SCHEMAS`. `devenv.lock` keeps the commit and the hash. The commit is `f3135766a4453a7ad47ccefc1886a829d7e2704b`, whose `marks.json` marks each version of boom's store stable, and which weir, flume and sluice pin. sluice builds its store in this way (`a-tool-builds-each-schema-only-from-its-pinned-set`).

One helper of boom's tests gives `stores/boom/` of that path. Where the variable is unset or empty, it fails and names the variable and the devenv shell. No build of boom reads the set: the crates hold the generated Rust, so the flake needs no new input.

Not taken: a byte copy held to its SHA-256, which is a schema folder of boom's own; a git submodule, which each worktree would fetch.

### 2. The generated Rust is the one list

`crates/judge/src/events/` is what `weir schema gen "$BOOM_PUBLISHED_SCHEMAS/stores/boom" --rust crates/judge/src/events` writes, and a test holds it so (`each-stores-events-have-one-schema-and-one-generator`). It gains `v3.rs` and `SKIPPABLE`. The judge takes its versions' files from it.

`ledger::SPOKEN.names` is the generated `NAMES`, whole. A set of the stable branch holds only what production speaks, so nothing marks a version as offered or not (`each-tool-offers-only-schema-versions-the-cloud-speaks`). The seam that lets a test open a store that offers fewer events stays, and gives names.

### 3. boom commits only what it writes

The names that a store offers hold events that boom must not commit:

- One that boom does not read, which would stop its own tables.
- `v2.Accepted` and `v2.Rejected`, whose permission is `boomdrive.record.accept`. The cloud writes them, and its object refuses a host's push of one (`a-members-accept-and-reject-are-events-of-version-2-and-boom-writes-version-1`). A refused push holds each later event of the drive on the machine.

So boom's commit, alone and through `boom host`, refuses an event unless the judge reads it and its file names `boomdrive.host.report`. It reads the permission from the generated text of the file, so no list by hand can miss a new event.

### 4. Each event has one of three readings

The judge gives an event's name one reading:

| reading | the event | what the judge writes |
|---|---|---|
| `read` | has a reading in the judge | its leaf, its judgment and its rows |
| `skip` | has none, and is in `SKIPPABLE` | its leaf alone |
| `stop` | has none, and is not in `SKIPPABLE` | nothing |

The set `f3135766` marks no event skippable, so the function takes the two lists as arguments and a test gives it a skippable name. `UNREAD` and `CARRIES_NOTHING` go: an unread event is each name of `NAMES` with no reading, `v3.Recorded`, `v6.IntentAnswered` and `v7.RepositorySet` today, and a test names those three so that a new event of a later set fails it until someone decides (`a-reader-names-each-event-by-its-stores-generated-definition`).

An event that the pinned set lacks has the reading `stop`. Its schema may mark it skippable, but boom cannot see that mark, and an event is critical unless its schema marks it (`each-event-is-critical-unless-its-schema-marks-it-skippable`).

### 5. The tree says where the tables stopped

The judge materializes event n only where the last row of `tree` is n − 1. An event with the reading `stop` writes no row there, so no later event writes one, and every table stays as it was before the event. This needs no new table or flag, holds for an event that has no materializer at all, and gives the WebAssembly module the same stop from the same code. The rule that no event stops a store's tables allows this stop by name (`no-event-stops-a-stores-tables`).

A store is stopped where its log's last number is greater than its tree's. The event after the tree's last is the one that stopped it, and its name comes from the log. The process that leads the store reads both under one lock, and gives them with each answer to a read, as `stopped`: `null`, or the entry's `number` and `event`.

A newer boom that reads the event fills the tables from the log at its first opening, since each build does (`every-copy-of-a-stores-tables-names-the-build-that-filled-them`).

Not taken: a materializer that fails, which stops the store's leader and so its sync; an error state in a table, which every query would have to join.

### 6. A stopped store answers and takes no write

- **A read** answers from the tables as they stand and exits as it would. It says on standard error `boom: the tables are stale: they stop before entry <n>, <event>, which this boom does not read; a newer boom reads it`. With `--json`, each answer that gives the log's `head` gives `stopped` beside it, and `head` is the last entry that the tables hold. The answers of `boom show`, `boom rules`, `boom intents`, `boom intent show` and `boom lineage`, which give no `head`, give `stopped` too. No reader of them in boom or its plugin refuses a key that it does not know, so their formats keep their numbers.
- **A write** is refused before it judges or asks for a key, with those words and exit 3. Each write of boom judges against the tables, so each depends on them. The check is in `writable`, which every write calls, and again in `boom host`'s commit.
- **A reader's position** is the last entry of the tables, never the log's. So `boom sends --after` and `boom intent acts --after` give a position from which the reader misses nothing once a newer boom runs (`a-reader-keeps-its-own-position`). A position past it is refused with "the tables end at entry <n>" on a stopped store, and with "the log ends at entry <n>" on any other.
- **`boom wait`** exits 3 with those words where the round has not ended in the tables, since the end of the round may lie past the stop.
- **`boom verify`** checks the leaves and the tables up to the stop, says that the entries from it on are not checked, and exits 3.
- **The hooks** give the same words in their one line and their text, and exit as they do now. **`boom page`** gives them at the top of each page, and an act from it is refused with them. A 404 for a claim, a narrative or an outline that the tables lack gives them first, since the log may hold it past the stop.
- **`boom mcp`** gives the words as a second text item of each result whose command answered from the stopped tables, after the command's JSON. An agent gets no standard error, and `mcp::call` adds the item for every tool, so it covers a tool added later, and a refusal, such as `show` of a claim proposed after the stop, that the field `stopped` misses.
- **`boom host`** goes on with the sync, and writes the words once for each stop.
- **A skipped event** gives one warning on the standard error of the process that materializes it: `boom host`'s log, or the command's.

The claim asks a reader to name the least version that reads the event. boom cannot know it, for neither the log nor the cloud's answer gives it, so boom names the event and says that a newer boom reads it. This is the one departure from `each-event-is-critical-unless-its-schema-marks-it-skippable`.

The least version, and the mark of an event that the pinned set lacks (decision 4), both come later, with weir's own answer to an event that a tool does not know, which the cloud's answer to a sync token feeds; boom takes them from weir then.

### 7. The WebAssembly module names an event's reading

`materialize` gives `[]` for the event that stops the tables and for each later one. A host cannot tell that from an event that changes nothing, so the module exports `reading`, which takes an event's name and gives `read`, `skip` or `stop`. A host that meets `stop` marks its tables stale.

### 8. Main's gate asks the stable branch

`.config/headwater.toml` names `stable` as the branch of `pkg:github/boomdrivedev/schemas`, and the task `root:pins` runs `headwater check` (`each-pin-on-main-is-on-its-dependency-channel`, `dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`). `devenv.yaml` pins headwater at `v0.10.0`, and the shell gives `gh`, which headwater asks GitHub through.

- `[branches.main]` requires `root:pins`, and `[branches."bolt/*"]` does not. The task has no layer's tag, which both branches require. So a bolt may pin a set of `beta`, and main takes stable alone.
- Its inputs are `devenv.yaml`, `devenv.lock` and `.config/headwater.toml`, so sluice runs it for a change that moves a pin and for no other.
- `[executor] network` becomes `true`. sluice sets the network for the whole gate, never for one check. The GitHub runner of the pool `forge` reaches the network, but a check there has no token, and `gh` asks nothing without one. boomdrive's gate reaches the network for the same reason.

Not taken: a check that reads only the branch's name in `devenv.lock`, which passes a commit that the branch never held; a script of boom's own, which the decision on dependency channels refuses.

### 9. The gate fails a schema file of boom's own

`check-schemas.sh`, run as `root:schemas`, fails each JSON file that git tracks and that holds the key `x-permission` at its root, and names it. That key is what makes a file an event of a store's schema, so the check finds a folder of any name. A JSON file that does not parse fails too (`a-gate-check-fails-what-it-cannot-read`). It is in both layers, as each static check is.

Not taken: a check that `schema/` is absent, which a folder of another name passes.

### 10. weir at v0.13.0

Each weir crate moves to `b3a12ed09e39a29def2a326c390894f74bc5ea65`, `v0.13.0`, and LiveStore to `edeedc8a6522c08229500c429f71e0ccf4d11b4f`, the revision that weir names there (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`). A build of boom against both fails only in `host.rs`, where weir's key store now takes a halt and answers asynchronously, in `SPOKEN`, and in the tests of the two. weir's health has two new fields, which the tests of `boom host`'s log give.

## Risks / Trade-offs

- [One event that boom does not read stops each write of its drive on that machine] → That is the claim's choice: an act on tables that miss an act can be wrong. boom's words name the event, and the fix is a newer boom. boom refuses to commit such an event itself.
- [A gate that reaches the network can pass or fail by what it reads] → `root:pins` alone needs it. Each other check keeps its pinned inputs, and a site's packages still come from the shell's cache.
- [GitHub does not answer] → `root:pins` fails and names why, only for a change that moves a pin. A second submission runs it again.
- [Offering version 2 lets a key's add reach the cloud] → The set marks version 2 stable, so production takes it.
- [An older `boom host` leads a store that a newer one filled] → A newer command has it take over, as now.

## Migration Plan

1. The change lands on its bolt, whose gate does not ask for a stable pin.
2. sluice judges the bolt's landing on `main` by main's gate before the landing, which does not require `root:pins` yet. So `headwater check` must pass on the bolt before it lands: the `stable` branch exists, and the pin is a commit that it held. Where the set on `stable` differs from the pinned one, `headwater bump` moves the pin and the generated Rust is written again.
3. Each boom fills its tables again from the log at its first opening. No event changes.

A revert of the landing brings the folder and the lists back. A store that then holds a `v2.KeyAdded` or a `v2.KeyRemoved` still reads, for boom reads both today.
