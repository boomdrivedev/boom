# Design

## Context

See proposal.md, Why. The state the design starts from:

- Each act of Boom is one event, `v1.<Name>`, whose arguments hold
  `signed`, the entry's signed part exactly as boom wrote it, `signature`,
  `blobs` and `files` (`booms-event-holds-the-signed-part-as-written-and-its-new-blobs`).
  `schema/v1/shared.schema.json` gives `signed` as a string of one
  character or more, and nothing of what it holds.
- Boom reads a signed part with its own structs in
  `crates/boom/src/entry.rs`, one for each act (`RegisteredPart`,
  `ProposedPart` and the rest), each with `deny_unknown_fields`, after it
  checks `format` and reads `act`. A field may be left out, null, or
  both: `signers_last_act` is null for a signer's first act and absent
  outside a signed act of rule set 2, and `content` of an appended entry
  is kept as written.
- The schema is in the form weir reads (`a-stores-schema-holds-one-file-for-each-event-with-its-permission`):
  draft 2020-12, closed objects or maps, and only the keywords both sides
  write. `oneOf` takes only objects that fix one tag property by `const`;
  the set has no `contentSchema`, `minProperties`, `not` or
  `dependentRequired`. weir's generator writes one Rust type and one
  Effect Schema for each definition of `shared.schema.json`, referred to
  or not (`each-stores-events-have-one-schema-and-one-generator`).
- The store's tables are the ones `crates/boom/src/ledger.rs` lists,
  made by boom's judge in LiveStore's materializers
  (`booms-ledger-is-the-drives-boom-store`). The page and the store's
  object will make the same tables with materializers of their own
  (`tables-are-livestores-wherever-they-are-read`). The batches that
  wait are computed from the tables (`views-computed-from-the-ledger`),
  and `boom accept --waiting --json` gives them.
- The cloud pins boom's `schema/` by revision and tree in
  `workers/control-plane/stores/boom/pin.json` of boomdrive-cloud. No
  tool of the family publishes examples of its store yet.

## Goals / Non-Goals

**Goals:**

- A reader with boom's schema alone reads each entry of a store,
  whichever rule set wrote it.
- A reader that makes boom's tables, or computes the batches that wait,
  has examples to hold itself to, and the examples stay true because
  boom's own tests replay them.

**Non-Goals:**

- No change to an event's arguments, to a signed part as boom writes it,
  or to the judge: an entry counts or not as it does today.
- No new schema version: the events stay `v1`.
- The cloud's pin of `examples/`, its materializers and its tests are
  the cloud's work. Nothing here reaches the control plane.
- weir's TypeScript gives each definition as its generator gives it
  today; whether it exports the entry definitions for the cloud to
  import is weir's to decide.

## Decisions

### 1. One definition for each event's entry, in the shared definitions

`shared.schema.json` defines the signed part of each event's entry,
named for the event in snake case with `_entry`: `registered_entry`,
`proposed_entry`, `accepted_entry`, `repository_set_entry`,
`rejected_entry`, `withdrawn_entry`, `noted_entry`, `approved_entry`,
`recorded_entry` and `appended_entry`. The parts that entries share are
definitions of their own: `actor`, `read_up_to`, `named` (a version by
its claim's name and its version), `claim` (the version that a proposal
holds), `origin`, `answer`, `supersession`, `history`, `imported`,
`attach`, `change` and `change_file`. No name is an event's name, nor
one of the definitions already there (`blob`, `blobs`, `file`, `files`,
`signed`, `signature`). Each event's file says in its root
`description` which definition its `signed` holds, as
`shared.schema.json#/$defs/proposed_entry`, and the description of
`signed` says that each event's definition is named for it. `signed`
keeps its `$ref` and stays a string: a signature covers its bytes.

weir's generator then writes a Rust type and an Effect Schema for each
entry, so a reader decodes `JSON.parse(signed)` by the definition named
for the event, with no code of boom's.

Each entry's definition fixes `format` to `boom-entry/1` and `act` to
its event's act by `const`, and `appended_entry` gives `act` the
pattern of two kebab names joined by a dot. It names every field that
boom's struct for the act names, with `additionalProperties: false`
where the struct denies unknown fields. It requires each field that
serde requires: a field that is an `Option`, or has a default, is not
required. `rules` is an integer of 1 or more and absent for rule set 0.
`content` is a map of any value. A definition is no stricter than
boom's read of the signed part: a pattern or a limit goes in only where
boom counts for nothing each entry that breaks it, so no entry that
counts in a store today fails its definition.

Where the keywords cannot give a form, the field's description gives
it, and the tests hold boom to it: an `actor` names one of `person` and
`agent`; an `origin` one of `file`, `git` and `elaboration`; an accept
or a reject of one version names `name` and `version`, and of several
names `versions`; a signed act names both `read_up_to` and
`signers_last_act`, or neither.

Alternatives:

- `contentSchema` on `signed`: the keyword that says what a string
  holds, but outside weir's set, so weir refuses the schema and the
  generator writes nothing for it.
- A typed argument for each field: refused by
  `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`,
  since a copy that writes the JSON again breaks the signature.
- A second folder of schema for the entries: weir reads a store's
  schema and a schema of calls, and a third form would have no
  generator, no check and no pin.
- A `oneOf` of the actor's or the origin's forms: weir takes a `oneOf`
  only where each object fixes one tag property by `const`, and boom
  writes these as one key that names the form.

### 2. Boom's read stays its own, and the tests hold it to the definitions

The judge reads a signed part with boom's structs, as today. Boom gains
`entry::held_to_definition(event, signed)`, which holds a signed part
to its event's entry definition with the `jsonschema` validator that
`held_to_schema` uses, compiled once for each event from a reference to
the definition with `shared.schema.json` as its resource, and names
each place and keyword that refuse it. The tests call it:

- a property test writes entries of every act, through boom's own
  writer, each field that may be left out both written and left out,
  and each actor, origin and form of accept, and holds each signed part
  to its definition (`a-rule-over-every-input-is-one-property-test`);
  it generates them from a seed, as `tests::tree` does, and takes no
  new crate;
- one table of cases gives each kind of signed part that boom refuses
  for its form, and holds that boom counts its entry for nothing and
  that its definition refuses it, the places and keywords as a snapshot
  (`wrong-input-is-one-table-of-cases-for-each-input`);
- each event's example in its schema file, and each event of each
  example ledger, holds to its definition.

Alternatives:

- The judge holds each signed part to its definition: a new refusal
  for the entries written before it, which
  `an-entry-is-judged-by-the-rules-it-was-written-under` forbids
  without a new rule set, and it would refuse nothing that boom's read
  takes if the definitions are right.
- Boom reads signed parts with weir's generated types: typify's types
  keep no difference between a null `signers_last_act` and an absent
  one, keep no `content` as written, and write fields in another order.

### 3. The examples lie in `examples/` beside `schema/`, one file each

`examples/<name>.json` at the root of the repository, beside
`schema/`, so a reader pins the examples at the revision at which it
pins the schema, with a pin of the same kind as the cloud's for
`schema/`. Not in `schema/`: weir refuses any entry of a schema's folder
but a version's folder. Not in the crate: the examples belong to the
store and its readers, not to the binary.

Each file is one object:

```json
{
  "description": "Claims proposed, accepted, rejected and withdrawn.",
  "accepter": "ada",
  "events": [
    {
      "number": 1,
      "parent": 0,
      "name": "v1.Registered",
      "client": "c1",
      "session": "s1",
      "args": { "signed": "{\"format\":\"boom-entry/1\",...}", "signature": "-----BEGIN SSH SIGNATURE-----...", "blobs": [], "files": [] }
    }
  ],
  "tables": {
    "persons": [{ "name": "ada", "key": "sk-ssh-ed25519@openssh.com AAAA...", "owner": 1, "registered_in": 1 }],
    "notes": []
  },
  "waiting": [
    { "shape": "ruling", "claim": "amounts-in-cents", "version": "5d1c3b2a9f8e", "kind": "invariant", "title": "...", "counts": "1 invariant", "proposer": { "agent": { "provenance": "run-1" } }, "repositories": ["shop"], "refused": null, "versions": [], "accepted": [], "closed": [] }
  ]
}
```

An event is as the log holds it, `Logged` of `ledger.rs`: a tree's leaf
reads its number, its parent, its name, its client, its session and its
arguments (`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`),
so a reader computes the same `tree` rows. `tables` names every table
of `ledger::TABLES`, with the rows that `ledger::rows_of` reads, in the
order of its primary key, each written as an object of the table's
columns. A batch is the one JSON form that `boom accept --waiting
--json` gives, which moves out of `cli.rs` into `batch.rs` so the
command and the examples share it, less `command`, which names a
machine's key.

Alternatives:

- A folder for each example with a file for each part: three files to
  keep in step, where one file keeps an example whole in a pin and in a
  diff.
- Events as the arguments alone, numbered in order: the tree's rows
  would depend on the client and session that the replay gave them.

### 4. Five examples

- `claims`: an owner registers, registers a second person and sets a
  repository; an agent proposes an invariant with a body, a decision
  with `source`, `changes` and an origin of each form, an assumption, a
  term that replaces words, a context with paths, a version that binds
  the context, a draft and the version that amends it, a version that
  supersedes an accepted claim and a revision that names its cause; a
  person accepts one version and then several, rejects several, and an
  agent withdraws one. Batches: a ruling and a revision.
- `narratives`: a narrative that includes claims and names an image, a
  note on a paragraph, a version that answers the note, the book's
  outline, and a narrative that includes a rejected version. Batches: a
  narrative batch, and one that Boom refuses.
- `lineage`: a plan's approval, a version of a change record that links
  it with its files, and another tool's entry that links both.
- `older-forms`: entries as older booms wrote them, hand-made as
  `tests::rules` makes them: an accept of rule set 0 with no `rules`
  and its version by `name` and `version`, a reject of rule set 1, a
  version in the old form with scenarios, an imported version with its
  history, a signed act of rule set 2, and an older boom's event with no `files` that carries a
  file in `blobs`.
- `refused`: entries that count for nothing: an accept by a key that
  the store does not register, a signature that does not verify, an
  event whose name is not its act's, an event that breaks its schema
  and a signed part with a field that its act does not name.

A check of what the examples hold reads all of them and names each
event, rule set, table or shape that none holds; the replay alone would
not find a table that no example fills.

### 5. Boom's tests write the events once, and replay them every time

`tests::examples` holds a scenario for each example. Its writer,
`tests::examples::write_examples`, is `#[ignore]`d, so only a person or
an agent that changes the examples runs it:
`devenv shell -- moon run boom:test-files -- tests::examples::write_examples -- --ignored`.
For an example with no file, it runs the scenario in a new place, with
boom's commands, the tests' keys made from seeds and the place's fixed
clock, and hand-made events where the scenario needs an older form or a
refusal, and writes the whole file from the place's log, its tables and
its batches. For an example whose file stands, it keeps the events as
written and writes its `tables` and `waiting` again from the replay:
events are appended and never changed (`events-are-appended-never-changed`),
and a reader reads an old event for as long as a store holds one.

The replay brings an example's events into a new store through
LiveStore's sync test backend, as `tests::sync` does, so that each keeps
its number, its parent, its client and its session, and the store need
not keep the files its events list. It then reads every table's rows
and the batches judged as the example's `accepter`, and compares each
with the example's, as JSON values and never as bytes. A difference
fails the test, naming the example, the table or `waiting`, and the
first row that differs.

The published events hold public keys and signatures alone. The seeds
stay in the tests, as the tests' keys are made today; a key made from a
test's seed signs nothing outside the tests (`no-credential-in-the-repository`).

### 6. The tree's checks

- treefmt formats `examples/*.json` with Biome, as it formats
  `schema/*.json` (`each-tracked-file-has-a-formatter`); the writer
  writes serde_json's pretty JSON and the test reads values, so Biome's
  layout changes nothing that a test reads.
- `boom:test` reads `/examples/**/*` among its inputs
  (`a-test-tasks-key-changes-only-with-what-its-tests-read`).
- `crates/boom/src/events/v1.rs` is what `weir schema gen` writes from
  the schema, held by `tests::events::the_generated_rust_is_what_weir_writes`.

### Claims

The design rests on `each-stores-events-have-one-schema-and-one-generator`,
`tables-are-livestores-wherever-they-are-read`,
`booms-ledger-is-the-drives-boom-store`,
`booms-event-holds-the-signed-part-as-written-and-its-new-blobs`,
`a-stores-schema-holds-one-file-for-each-event-with-its-permission`,
`an-entry-is-judged-by-the-rules-it-was-written-under` and
`events-are-appended-never-changed`. A reader still takes an entry's
files from `files`, as `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`
says, though the definitions now describe the fingerprints that a
signed part names. Decisions 1 and 3 are proposed to Boom as
`booms-schema-describes-each-entry-in-a-definition-named-for-its-event`
and `boom-publishes-example-ledgers-that-its-tests-replay`.

## Risks / Trade-offs

- [A definition stricter than boom's read refuses an entry that counts
  in a store, and a reader that holds to the schema drops it] → a
  definition adds a pattern or a limit only where boom counts for
  nothing what breaks it; the property test, `older-forms` and each
  event's example hold the definitions to every form boom writes and has
  written.
- [A definition looser than boom's read: a reader takes an entry that
  boom counts for nothing] → the table of cases holds each refusal of a
  signed part's form to its definition; what the keywords cannot say,
  such as one of two fields, is in the field's description, and a
  reader that makes boom's tables holds itself to `refused`.
- [The examples grow stale when boom's tables change shape] → the
  replay fails at once, and the writer writes `tables` and `waiting`
  again from the replay without changing the events.
- [An example's judge words, `judgments.reason` and a batch's
  `refused`, are boom's own English] → they are what the tables and the
  command hold; a reader that only shows them may compare the rest.
- [weir's TypeScript does not export the entry definitions] → the
  definitions are in the schema the cloud pins; how weir exposes them
  to TypeScript is weir's, and asked of weir where the cloud needs it.
