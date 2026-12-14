# Design

## Context

See proposal.md, Why. What the tree holds today:

- `schema/v1/` and `schema/v2/`. `crates/judge/src/events/` is what
  `weir schema gen schema --rust crates/judge/src/events` writes from
  them: a struct `<Name>` in the lowest version that holds `<Name>`,
  and `V<N><Name>` in each later version. weir reads the version
  folders in the order of their numbers and takes a gap between them.
- `boom::ledger::SPOKEN` names version 1 alone. weir refuses at a
  commit each event of a version that the store does not speak. boom's
  tests open a store speaking versions 1 and 2 with `SPEAKS_1_AND_2`.
- `boom_judge::judge::RULES` is 9. Each rule set has a constant beside
  it, `PRIVATE_NAMES = 9` the newest.
- `crates/judge/src/entry.rs` holds each act, its form, `event_name`,
  `events_of`, `EVENT_NAMES` (seventeen) and `definition_of`.
  `crates/judge/src/claim.rs` holds `Proposal` and the `Content` whose
  SHA-256 names a version; each field that a version may leave out is
  left out of the content where it is empty, so an older version keeps
  its fingerprint.
- `crates/judge/src/ledger.rs` holds the tables. The table `acts` holds
  each entry with its act, whether it counted, its signer and its
  signed part. `crates/judge/src/sends.rs` reads the counted `sent`
  rows of `acts` after a position, with the greatest `seq`, and boom
  answers `boom sends` from it.
- `crates/boom/src/private_names.rs` finds a name of the drive's private
  list in the texts of a version, and `cli::propose` runs it before any
  key signs.

What boomdrive-cloud publishes: `boomdrivedev/schemas` at
`19d09f427c23` ("production speaks control-plane build ef1edbd2…")
holds `stores/boom/` with `marks.json` marking versions 1, 2, 3, 5
and 6 `stable`. Its `v1` tree is `831bc9d9bcfa`, boom's `schema/v1/`
tree. Its `v2` tree is not boom's: boom's version 2 holds
`PrivateNameAdded` and `PrivateNameRemoved` as well. Its `v5` tree is
`5c43e320f11e` and its `v6` tree is `f9b144d644cd`.

- `v5/Proposed.schema.json` is a claim's version of any kind. Its
  claim holds each field of version 1's claim, `intents`, each
  `<name>@<version>`, and a relationship's `upstream`, `downstream`,
  `pattern` and `terms`.
- `v6/` holds `IntentProposed`, `IntentAnswered`, `IntentMarkedDone`,
  `IntentReopened` and `IntentCanceled`, each under
  `boomdrive.host.report`. `shared.schema.json` defines `intent`, its
  `name`, `version`, `base`, `subject`, `body` and `split_from`, and an
  `_entry` for each event. An answer holds `name`, `version`, `answer`
  (`yes`, `drop` or `split`) and, for a split, `into`, two intents.
  Each act of a person holds `read_up_to` and `signers_last_act`. The
  description of each `rules` says that no rule set before 9 writes an
  entry of an intent.

Claims that bind this design:

- `boom-keeps-each-intent`, `an-intent-is-a-record-of-booms-own`,
  `an-intent-is-proposed-in-progress-done-or-canceled`: the brief's
  sources, the record, its acts and its states.
- `a-split-intent-reads-split`: a split replaces a proposed intent with
  two proposed ones, each naming the version that it was split from;
  the split intent reads split.
- `what-a-member-makes-is-approved-by-their-act`: a person's own new
  intent is in progress at once.
- `an-intent-has-versions-and-work-keeps-the-version-it-started-with`:
  each change of an intent's words is a new version.
- `everything-done-for-an-intent-names-it-by-version`: a claim names the
  version of each intent that it came from.
- `a-reader-keeps-its-own-position` and
  `boom-sends-gives-the-sends-after-a-readers-position`: a reader asks
  for the acts after its saved position, and boom keeps no list of
  deliveries.
- `an-intents-state-steers-what-planning-plans`: why a reader needs each
  intent's state and its claims.
- `boom-is-a-claims-engine-that-coordinates-no-work`: Boom keeps the
  intent and plans nothing.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`,
  `the-cloud-leads-each-stores-schema` and
  `a-released-schema-version-never-changes`: the cloud defines versions
  5 and 6 and production speaks them, so boom takes them as published.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: the new
  entries come with a new rule set.
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed` and
  `a-persons-act-counts-only-by-a-key-they-held-at-its-place`: each act
  of a person on an intent is a signed act.
- `the-status-words`: a version's status is one of six words.
- `boom-refuses-a-version-that-names-a-private-name` and
  `public-design-names-no-client`: no record of the store names a
  client.
- `boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`.
- `booms-judge-crate-holds-the-stores-tables-and-reads-them-through-its-host`
  and `tables-are-livestores-wherever-they-are-read`: the intents are
  tables that the judge writes in both builds.
- The cloud's proposed
  `an-intents-versions-and-each-members-act-on-it-are-events-of-booms-version-6@eff5a4379bff`
  and `a-relationship-is-proposed-in-version-5-of-booms-store@a4a74071edc8`
  give the events as the published set holds them. This design writes
  them as those drafts say: each act on an intent as its event of
  version 6, under `boomdrive.host.report`, and a claim that names its
  intents as a `v5.Proposed`.
- `a-stores-narrative-draws-its-newest-schema-version`: the store's
  narrative draft `booms-store-and-its-events@83a71c75ee6e` draws
  versions 5 and 6 already, with the states of an intent as this design
  holds them. This change adds no version to the cloud's schema, so it
  proposes no new version of the narrative.

## Goals / Non-Goals

**Goals:**

- Each act of the brief is one event of the published set, judged by
  boom's judge and kept in the store's tables, in both builds of the
  judge.
- A reader reads each intent with its state and its claims, and the
  intent acts after its own position, with no state that boom keeps
  for it.

**Non-Goals:**

- A pin of `boomdrivedev/schemas` through headwater. The test of the
  published folders holds the copy until a change of boom pins the set.
- The WebAssembly module's functions for intents, `boom page`, and the
  intent layer of a session's start.
- A withdrawal of an intent's version. Version 6 holds no event for it.

## Decisions

### 1. Versions 5 and 6 come in whole, as published

`schema/v5/` and `schema/v6/` are copies of `stores/boom/v5/` and
`stores/boom/v6/` of `boomdrivedev/schemas` at `19d09f427c23`, byte for
byte. The Rust is what weir writes from `schema/`, so `crates/judge/src/
events/` gains `v5.rs` (`V5Proposed`) and `v6.rs` (the five intent
events). A new test, `the_published_versions_are_copied_whole`, holds
each file of the two folders to the SHA-256 of its published bytes,
written in the test, and fails on a changed, missing or added file. No
test reads the network.

Alternatives considered:

- Pin `boomdrivedev/schemas` with headwater and build from the pin.
  boom has no such pin yet, and the set's branches are the cloud's
  change in flight. A later change of boom takes it.
- A version 7 of boom's own. The cloud defines each version first
  (`the-cloud-leads-each-stores-schema`), and production speaks 5
  and 6 already.

### 2. A store speaks versions 1, 5 and 6

`SPOKEN.versions` is `[1, 5, 6]`. Each is a version that the published
set marks stable, so production speaks it, and whose folder boom holds
as published. Version 2 stays unspoken: boom's folder holds two events
that the published version 2 does not hold, so its tree is not the one
that production speaks. A key's act and a private name's act stay
refused, naming version 2. The tests gain `SPEAKS_1` and
`SPEAKS_1_2_5_AND_6` beside `SPEAKS_1_AND_2`.

This departs from `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`,
which names a pin of boom's store in boomdrive-cloud. boomdrive-cloud
keeps no such pin now: it defines boom's store and publishes its
versions, with their marks, in `boomdrivedev/schemas`
(`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`).
The ledger-events requirement that named the pin is removed, and a new
one names the published versions that boom holds whole.

Alternatives considered:

- Version 1 alone until a pin marks more. Then weir refuses each event
  that this change writes, and no intent reaches a store.
- Versions 1, 2, 5 and 6. Production would refuse boom's private-name
  events, which its version 2 does not hold.

### 3. The event of each act

- `intent_proposed` is a `v6.IntentProposed`, `intent_answered` a
  `v6.IntentAnswered`, `intent_marked_done` a `v6.IntentMarkedDone`,
  `intent_reopened` a `v6.IntentReopened`, `intent_canceled` a
  `v6.IntentCanceled`.
- `proposed` is a `v5.Proposed` where its claim names one intent or
  more, and a `v1.Proposed` where it names none. `events_of("proposed")`
  gives both, and `EVENT_NAMES` gives twenty-three events.
- The judge reads a `v5.Proposed` as a `v1.Proposed`, by the same rules.
  It counts a `v1.Proposed` whose claim names `intents` for nothing,
  saying that a version that names its intents is a `v5.Proposed`. It
  counts a `v5.Proposed` of the kind `relationship` for nothing, saying
  that this boom holds no relationship.

Alternatives considered:

- Every proposal as a `v5.Proposed`. A claim that names no intent reads
  in each release of boom as a `v1.Proposed`, and in version 1 the
  cloud and each machine read it the same way.
- A `Proposed` of version 6. The published version 6 holds none.

### 4. Rule set 10

`RULES` is 10, with `INTENTS = 10` and its comment naming
`boom-keeps-each-intent`. An entry of an intent, and a `proposed` entry
whose claim names `intents`, count only from rule set 10. An entry of
rule set 11 is one that a newer boom judges. The published schema says
that no rule set before 9 writes an entry of an intent. Rule set 9
brought the private names, so the intents take the next number, and
the schema still holds.

### 5. An intent's name and version

An intent's name is kebab case, as a claim's name is, and it is the
intent's for life. Intents have a name space of their own: an intent
and a claim may share a name. `boom show` reads claims, and
`boom intent show` intents. A claim names an intent only through
`--intent`, and `intents` in its entry is typed, so no reader takes one
for the other.

A version's subject is one line with words, as a claim's statement is
(`claim::check_statement`). Its body is a Markdown file of 256 KiB or
less, carried in the event's `blobs` the first time that an entry names
it. The version is the first 12 hexadecimal characters of the SHA-256
of its content, the JSON of `name`, `base`, `subject`, `body` and,
where present, `split_from`, in that order. The same content again
gives the same version and appends nothing.

Alternative considered: one name space with the claims. Curation names
an intent with no list of the claims' names, and an intent's name is
never read as a claim's.

### 6. The state of an intent

An intent's state is one of `proposed`, `in_progress`, `done`,
`canceled`, `dropped` and `split`. The first four are the states of
`an-intent-is-proposed-in-progress-done-or-canceled`. A drop and a
split end a proposed intent, and the intent reads `dropped` or `split`
(`a-split-intent-reads-split`). The text of each command writes
`in progress`.

A version's status is one of `proposed` (it waits for an answer),
`accepted` (a person's own version, or a yes), `rejected` (a drop or a
split answered it) and `superseded` (a newer version amended it while
it waited). Each is a word of `the-status-words`. The answer itself,
`yes`, `drop` or `split`, is kept beside the status. The intent's
words are its newest version that is `accepted`.

| Act | Counts where | Then |
|---|---|---|
| An agent's first version | the name is no intent's | intent `proposed`, version `proposed` |
| A person's first version | the name is no intent's | intent `in_progress`, version `accepted` and the words |
| An agent's later version | it amends the head; the intent is not `dropped` or `split` | version `proposed`; a head that waits is `superseded`; the state stays |
| A person's later version | as an agent's | version `accepted` and the words; a head that waits is `superseded`; a `proposed` intent is `in_progress` |
| A yes | the version is `proposed` | version `accepted` and the words; a `proposed` intent is `in_progress` |
| A drop | the version is `proposed` | version `rejected`; an intent with no `accepted` version is `dropped` |
| A split | the version is `proposed`, the intent `proposed` | version `rejected`, intent `split`; two new intents, each `proposed` |
| A mark done | it names the words; the intent is `in_progress` | `done` |
| A reopen | it names the words; the intent is `done` | `in_progress` |
| A cancel | it names the words; the intent is `in_progress` | `canceled` |

The head of an intent is its newest version, by entry, that is
`accepted` or `proposed`. A later version names the head as its base,
so at most one version of an intent waits at a time, and a new draft
replaces the draft that it amends, as a claim's does
(`a-new-draft-replaces-the-one-before`). A refusal names the head.

Mark done, reopen and cancel name the intent's words, the version that
the person read. An act that names an older version is refused, naming
the words, as an accept stands only on its base. A reopen takes only a
`done` intent, and a cancel only an intent `in_progress`, as
`an-intent-is-proposed-in-progress-done-or-canceled` gives the moves.

Each refusal says the intent's state or the version's status in the
words of this table. At a write, boom refuses before any key signs and
exits 2. Where another program commits the entry, it counts for
nothing, and `boom log --json` gives the same words.

### 7. A split

A split answers the version that waits of a `proposed` intent. `into`
holds two first versions, in the order given, each with its name, its
subject, no body, and `split_from` the answered version. boom refuses
two names alike, a name that an intent holds, a subject that is not one
line, and a version that is not the fingerprint of its content. Each of
the two is `proposed`, with the person who split as its proposer, and
waits for a yes, a drop or a split.

Any person answers each of the two, the person who split too. A drive
of one member answers its own splits, and
`separation-of-duties-is-the-accounts-choice` holds a Boom record's
accept, a claim's, never its author's. A split's two intents carry no
body: a person who splits gives a subject for each, and a later version
gives their words.

`boom intent split <name>@<version> --into <name>=<subject> --into
<name>=<subject>` reads each `--into` at its first `=`.

### 8. Who acts

A person's act is signed by a key that the person held at its place,
and names `read_up_to` and `signers_last_act`, as each signed act of
rule set 2 or later does. Any registered person answers, marks done,
reopens or cancels. An agent only proposes a version, with no signature
and with its provenance. An answer, a mark done, a reopen or a cancel
with no signature, or whose actor is an agent, counts for nothing,
saying that only a person acts on an intent.

`boom intent propose` takes `--key` or `--provenance`, and no key of
Boom's settings, as `boom propose`. The other five acts take `--key` or
the key of Boom's settings, as `boom accept`, and close the connection
to boom host before the key signs
(`a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`),
through `write_told` as each act of a person does.

A repeated act adds nothing: the same version proposed again, or an act
that the log holds from the same person on the same version with the
same answer. boom answers as the first time.

### 9. The tables

`crates/judge/src/ledger.rs` gains three tables:

- `intents`: `name` (key), `state`, `words` (nullable), `first_in`,
  the entry of its first version, and `changed_in`, the entry of its
  last change of state.
- `intent_versions`: `name` and `version` (key), `base`, `subject`,
  `body` (a fingerprint), `split_from` (`<name>@<version>`), `proposer`
  (as `versions.proposer` writes an actor), `proposed_in`, `status`,
  `answer`, `answered_by` and `answered_in`, each of the last four
  nullable.
- `claim_intents`: `name`, `version` and `position` (key), `term`, as
  `edges` holds it, `intent` and `intent_version`, with an index on
  `intent`.

The materializer writes them from each counted entry, in the
transaction of its event. `tables::load_intents` reads them into
`State::intents`, which the check of each intent's entry reads. The
shape of the tables changes, so each store builds them again from its
log the first time that this boom opens it.

### 10. A claim's intents

`--intent` takes `<name>` or `<name>@<version>`, any number of times. A
name stores the intent's words, or its head where no version of it is
`accepted`, as `--source` stores a claim's accepted version or its
newest. `Proposal` gains `intents`, written only where there is one, and
`Content` gains it the same way, so a version that names none keeps its
fingerprint. The judge refuses an intent version that the log does not
hold, and two versions of one intent. It does not read the intent's
state: planning reads it (`an-intents-state-steers-what-planning-plans`).
A new version of a claim names only the intents given to it.

`boom show <name>@<version>` gives an `intents:` line for each intent
version, with its subject and the intent's state now. Its JSON gives
`intents`, each `{intent, version, subject, state}`.

### 11. The views

`crates/judge/src/intent.rs` computes from the tables alone:

- `intents(db, states)`: each intent, in the order of `first_in`, as
  `{name, state, words, waiting, split_from, claims}`. `words` and
  `waiting` are each `{version, subject}` or null. `claims` is each row
  of `claim_intents` that names a version of it, as `{claim, kind,
  version, status, intent_version}`, in the order of the entries.
- `intent(db, name)`: the same, with `versions`, each `{version, base,
  subject, body, split_from, proposer, proposed_in, status, answer,
  answered_by, answered_in}`, the body as its text, and `acts`, the
  intent's acts in order as `acts_after` gives them.
- `acts_after(db, after)`: each counted row of `acts` whose act is one
  of the five, with `seq > after`, the oldest first, as `{entry, act,
  person, provenance, at, intent, version, answer, into}`, and `head`,
  the greatest `seq`. `person` or `provenance` is null where the other
  is given. `intent` and `version` are those that the entry names: an
  answer's and an act's `name` and `version`, a proposal's intent.
  `answer` is null but on an answer, and `into` is empty but on a split.

`boom intents` answers `boom-intents/1` with `store` and `intents`.
`boom intent show` answers `boom-intent/1` with `store` and the intent.
`boom intent acts` answers `boom-intent-acts/1` with `after`, `head`
and `acts`, and refuses a position as `boom sends` does. Each act's
command answers `boom-intent-act/1` with `store`, `act`, `entry`,
`intent`, `version`, `status`, `state` and `yes`. The words of each
answer give the same, one line for each intent or act.

### 12. The log

`boom log` gives an intent's entry as
`<n> <act> <name>@<version>[ <answer>][ into <a>, <b>] by <actor>`,
with the actor as a proposal's line names it. Its JSON gives the intent
version as `target` and in `targets`.

### 13. boom mcp

`boom mcp` serves `intent propose` as `intent_propose`, `intents` and
`intent show` as `intent_show`, the last two read-only, and `propose`
takes `intents`. `ABSENT` names `intent yes`, `intent drop`,
`intent split`, `intent done`, `intent reopen` and `intent cancel`:
"an answer to an intent, and its mark done, reopen and cancel, are a
person's acts, signed with their key". It names `intent acts`: "the
tool that runs the work reads the acts after its own position with
boom intent acts, and an agent keeps no position", as `sends`.

### 14. The private list

`boom intent propose` and `boom intent split` run
`private_names::find` on the version's name, subject, body and the
provenance, inside the build of `write_told`, before the judge and
before any key signs, as `cli::propose` does. Each place is named by its
field, `subject` or `body:<line>`, and for a split by the name of its
`--into`.

### 15. The examples

`crates/boom/src/tests/examples.rs` gains the scenario `intents`. An
agent proposes `checkout-in-under-a-minute`, and proposes a newer
draft of it that supersedes the first. ada splits the draft into two
intents, says yes to one and drops the other. ada opens
`orders-ship-in-a-day` by her own version, an agent proposes an
invariant that names both intents in progress, and ada marks
`orders-ship-in-a-day` done, reopens it, marks it done again. ada opens
a third intent and cancels it. An agent proposes a fourth intent, which
waits, and an agent's unsigned yes to it counts for nothing. The scenario `older-forms` gains an intent's proposal of rule
set 9, which counts for nothing. Every example is written again under
rule set 10. No name of the examples is a client's.

### 16. The pages

`README.md` and `CLAUDE.md` say that Boom keeps each intent of a drive
apart from the claims, with the commands of an intent, rule set 10 and
versions 5 and 6. `site/src/content/docs/commands.md` gives each command
of an intent. The skill `using-boom` names the intent commands and which
are a person's, and `proposing-claims` says that a claim of an
elaboration names the intent versions that it served with `--intent`.

### 17. The claims of this design

The decisions of this design are proposed to Boom as:

- `boom-speaks-each-published-version-of-its-store-that-it-holds-whole`:
  decision 2.
- `boom-judges-each-act-on-an-intent-and-gives-each-intent-with-its-state-and-claims`:
  decisions 3 to 14.

## Risks / Trade-offs

- [An older boom on another machine of the drive pulls a `v5.Proposed`
  or an event of version 6, which its schema does not name] → Each host
  takes boom's release from the flake. The older boom stops at the
  event until its host takes this release.
- [The bolt of relationships, `bolt/boom-maps-contexts-and-their-relationships`,
  also takes `schema/v5/` and the next rule set] → Its `schema/v5/` is
  the same bytes. The bolt that lands second takes the next free rule
  set, and lifts the refusal of a `relationship` where it is that
  bolt's.
- [A published version changes] → A stable version never changes
  (`a-released-schema-version-never-changes`), and the test of the
  published folders fails on a change of boom's copy.
- [An older boom judges no entry of rule set 10] → It says that a newer
  boom judges it, and each host takes one release.
- [A split's two intents carry no body] → A person gives each a subject
  at the split, and a later version gives its words.

## Migration Plan

The tables change shape, so each store builds its tables again from its
log the first time that this boom opens it. No event changes. To roll
back, a host takes the release before this one: it counts each entry of
rule set 10 for nothing, and keeps each other entry's judgment.
