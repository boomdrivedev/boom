# Proposal

## Why

Boom keeps each intent of a drive: its words, its versions and each
member's act on it (`boom-keeps-each-intent`). An intent is a record of
Boom's own, apart from the claims, and each claim names the intent
version that it came from (`an-intent-is-a-record-of-booms-own`). Only a
member's act moves an intent: a yes, a drop or a split, mark done,
reopen or cancel (`an-intent-is-proposed-in-progress-done-or-canceled`).
boomdrive-cloud defines the events and publishes them, and production
speaks them: version 6 of boom's store holds the five events of an
intent, and version 5 holds `v5.Proposed`, the version of a claim that
names its intents. Boom writes none of them today. So no intent is in a
drive's store, no claim names its intent, and planning cannot read which
intents are in progress (`an-intents-state-steers-what-planning-plans`).

## What Changes

- `schema/v5/` and `schema/v6/` are the folders of boom's store that
  `boomdrivedev/schemas` publishes, copied whole. The Rust of the events
  is what weir writes from them. A test holds each file to the bytes
  that the set publishes.
- Boom opens each store speaking versions 1, 5 and 6. Version 2 stays
  unspoken: boom's folder holds two events that the published version 2
  does not hold.
- Boom's rule set becomes 10. Rule set 10 lets an entry be about an
  intent, and lets a claim's version name the intents that it came from.
  An older boom says that a newer boom judges an entry of rule set 10.
- An agent proposes an intent with `boom intent propose` and its
  provenance. A person proposes one with their key, and their own new
  intent is in progress at once. A person answers a proposed version
  with `boom intent yes`, `boom intent drop` or `boom intent split`, and
  marks an intent done, reopens it or cancels it with
  `boom intent done`, `boom intent reopen` and `boom intent cancel`.
  Each act of a person is signed with their key. Each is one event of
  version 6.
- Boom's judge holds each act to the intent's state: proposed,
  in progress, done or canceled, or dropped or split where an answer
  ends it. A new version amends the intent's newest version, and a
  version that waits is replaced by the one that amends it.
- `boom propose` and `boom supersede` take `--intent`, an intent
  version that the claim came from, any number of times. The list is
  part of the version's content. A version that names its intents is a
  `v5.Proposed`. A version that names none stays a `v1.Proposed`.
- The store's new tables `intents`, `intent_versions` and
  `claim_intents` hold each intent with its state, each version of it,
  and each claim version that names one.
- `boom intents` lists the intents apart from the claims, each with its
  state, its words and its claims. `boom intent show <name>` gives one
  intent with each version and each act. `boom show` gives the intents
  of a claim's version.
- `boom intent acts --after <entry>` gives every intent act after a
  reader's position, with the log's last entry, which the reader saves
  as its new position. It writes nothing.
- `boom log` gives a line for each intent entry.
- `boom intent propose` and `boom intent split` refuse an intent's
  version that holds a name of the drive's private list, as
  `boom propose` refuses a claim's.
- `boom mcp` serves `intent_propose`, `intents` and `intent_show`, and
  `propose` takes `intents`. It serves no act of a person on an intent,
  and no `intent acts`.
- The examples gain `intents`, with each intent event and each state.
  Every example is written again under rule set 10.

## Capabilities

### New Capabilities

- `intents`: an intent of a drive in boom's store: its name, its
  versions, a person's and an agent's acts on it, the rules of its
  state, and the commands that write it, list it and give its acts after
  a reader's position.

### Modified Capabilities

- `ledger-events`: the events of versions 5 and 6, the definition of
  each of their entries, and the versions that a store speaks, 1, 5
  and 6.
- `record-log`: each new entry names rule set 10, an entry of rule set
  11 is one that a newer boom judges, and `boom log` gives each intent
  entry.
- `record-store`: the tables `intents`, `intent_versions` and
  `claim_intents`.
- `claim-edges`: a version names the intent versions that it came from,
  as part of its content, and `boom show` gives them.
- `judge`: the judge computes each intent with its state and its
  claims, and the intent acts after a position.
- `command-line`: the commands of an intent.
- `private-names`: `boom intent propose` and `boom intent split` refuse
  an intent's version that holds a name of the drive's private list.
- `persons-acts`: a person's act on an intent signs with the key of
  Boom's settings where no `--key` is given, and `boom intent propose`
  takes only `--key`.
- `agent-tools`: the tools `intent_propose`, `intents` and
  `intent_show`, `intents` on `propose`, and the person's acts on an
  intent named absent.
- `ledger-examples`: the examples hold each event of versions 5 and 6,
  an entry of each rule set from 0 to 10, each state of an intent and a
  claim that names its intents.

## Out of scope

- Version 2 as a spoken version. boom's `schema/v2/` holds
  `PrivateNameAdded` and `PrivateNameRemoved`, which the published
  version 2 does not hold, so its tree is not the one that the cloud
  speaks.
- Version 3 and `v5.Proposed` of the kind `relationship`. The judge
  counts a `v5.Proposed` of the kind `relationship` for nothing, and
  says that this boom holds no relationship.
- A session's intent layer
  (`a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work`).
  Session start gives no intent in this change.
- `boom page` and the WebAssembly module's list of intents. Each build
  makes the intent tables from the events, and the module gives no list
  of them.
- Planning, the card that offers to mark an intent done, and the slip
  of a done intent (`a-done-intent-slips-when-a-claim-it-led-to-no-longer-holds`).
  They read Boom's intents and live in Rollway and the cloud.
- Whether a claim holds in a repository. `boom check` is not built, so
  an intent's claims give their status and not whether they hold.

## Impact

- Code: `crates/judge/src/entry.rs` (the five acts and the claim's
  intents, their form and their events), a new
  `crates/judge/src/intent.rs` (the state rules, the list and the acts
  after a position), `crates/judge/src/judge.rs` (rule set 10),
  `crates/judge/src/claim.rs` (the intents in a version's content),
  `crates/judge/src/ledger.rs` and `crates/judge/src/tables.rs` (the
  three tables), `crates/judge/src/events/` (what weir writes),
  `crates/boom/src/ledger.rs` (the materializers and the spoken
  versions), `crates/boom/src/cli.rs` (the commands, `--intent`,
  `boom show` and `boom log`) and `crates/boom/src/mcp.rs`.
- Schema: `schema/v5/` and `schema/v6/`, copied whole. Versions 1 and 2
  do not change.
- Tests: a new `crates/boom/src/tests/intents.rs`, and
  `crates/boom/src/tests/events.rs`, `examples.rs`, `log.rs`, `mcp.rs`,
  `signatures.rs` and `edges.rs`.
- Examples: every file of `examples/`, written again under rule set 10,
  and a new `examples/intents.json`.
- Pages: `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md`,
  and the skills `using-boom` and `proposing-claims`.
- The tables change shape, so each store builds them again from its log
  the first time that the new boom opens it.
- The cloud's store takes the new events from a host: production speaks
  versions 5 and 6. An older boom judges no entry of rule set 10.
