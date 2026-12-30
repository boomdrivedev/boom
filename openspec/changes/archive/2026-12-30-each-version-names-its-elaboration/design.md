# Design

## Context

See `proposal.md` for why. What shapes the approach:

- `a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`
  fixes the design: one opaque value of 1 to 128 characters, handed over in
  `BOOM_CORRELATION`, stored on the `Proposed` event of version 7 and of each
  later version, whose origin names no elaboration.
- The pinned set holds the field already. `v7.Proposed` holds each kind but
  `example`, a relationship in version 5's old form, and one superseded
  claim. `v8.Proposed` holds a relationship in the form that boom writes, and
  a list of superseded claims, which boom does not read.
- The judge refuses by name each entry that holds a `correlation`
  (`entry.rs`, `not_held_of`), and `v7.Proposed` stops its tables.
- Boom judges an entry by its rule set, and tables stop before a rule set
  that a boom does not know
  (`an-entry-is-judged-by-the-rules-it-was-written-under`,
  `no-event-stops-a-stores-tables`).

## Goals / Non-Goals

**Goals:**

- One value on each version, from the variable to the table, and one way to
  read by it for a person, an agent and flume.
- Each version, entry and fingerprint written before stays as it is.

**Non-Goals:**

- What the proposal names under "Left out". No code here depends on it.
- What a person's accept means. An elaboration's batch is one more way to
  gather versions into an `accepted` entry of the form that boom has.
- Any meaning in the id. Boom asks neither Rollway nor flume what it is.

## Decisions

### 1. The variable alone gives the id

`Env` gains `boom_correlation`, read beside `boom_drive`. `propose`,
`supersede` and both imports take it from there, and `boom mcp` too, which
runs its commands on its own `Env`. Text that is no Unicode is refused and
never dropped: a version without its id would be written for good, and
nobody would see it.

- Not taken: `--correlation` on `boom propose`. An agent could then give a
  wrong id, and the claim has flume hand it over. `--correlation` on a
  command that reads is a filter, which the claim names.

### 2. The entry holds it, not the claim

`Act::Proposed` gains `correlation: Option<String>`, beside `imported` and
`attach`, and `ProposedPart` the same, left out where absent. `Proposal` and
its fingerprint do not change. So two elaborations that write the same words
make one version, and the entry that proposed it first gives its id. The
second proposal is a repeated write, which appends nothing.

### 3. A version with an id is a v7.Proposed, a relationship a v8.Proposed

`Event::of` chooses, in this order: a relationship is a `v8.Proposed`, a
version with a correlation id a `v7.Proposed`, one that names its intents a
`v5.Proposed`, any other a `v1.Proposed`. `Event::check` holds the reverse:
a correlation id in version 1 or 5, and a relationship in version 7, count
for nothing. A version with no id stays the event that it was, so nothing
changes for a place whose flume hands none over.

- Not taken: `v8.Proposed` for every version with an id. Version 8 holds
  superseded claims as a list, so `boom supersede` would need the reading
  that `boom-supersede-retires-an-accepted-claim` asks for, which is another
  piece of work.

`v7.Proposed` joins `READINGS`, `events_of("proposed")`, and `raw_event!`
and `schema()` in `crates/boom/src/ledger.rs`. Five events still stop.
The other parts that `not_held_of` refuses stay refused, in version 7 too.

### 4. Rule set 14

`RULES` is 14 and `CORRELATIONS` is 14. An entry of an earlier rule set that
names a correlation id counts for nothing, as each boom until now judged a
`v8.Proposed` with one. Without a rule set of its own, an older boom would
read past such a relationship as not counted while a newer one counts it, and
two copies of a drive would differ.

The length is checked in the judge, by characters as the schema counts them,
and before the write, where the refusal names the variable. The check of a
secret's form reads the whole signed part, the id among it, and stays as it
is: an id of 32 hexadecimal characters or a UUID passes it, as boom's test
of version 8 shows for the first.

### 5. One column

`versions` gains `correlation`, null where there is none, with the index
`versions_correlation` over it and `status`. The materializer writes it, and both reads of a claim,
whole and short, give it as `Version::correlation`. A changed schema builds a
store's tables again from its log, which weir does at the open. A reader that
runs no judge, such as the cloud's page, takes the column as it is
(`a-stores-materializers-write-what-a-view-reads`).

- Not taken: a row in `edges`, as `--origin` has. An edge leads to a claim or
  to a thing that the version came from, and the id is neither.

### 6. Waits, acts and queries

`round::Target` gains `Correlation(String)`. The spans of an origin and of an
id differ in two things: the select that finds the versions, and the test
whether a newer draft is of the same work. Both go into one function, so a
round means the same for each. `Acts` and `Round` do not change, and the two
answers gain `correlation`.

`boom query --correlation` is a function of its own beside
`elaboration_notes`, in the same `boom-query/3`: it adds `correlation`,
`after` and `versions`. `--after` gives flume the versions of one stage, since
it keeps the log's last entry at the ask, as point 5 of the claim has it.

`--elaboration` and `--origin elaboration:…` stay for the versions that carry
one. Boom ties no id to such a name: only Rollway knows both.

### 7. An elaboration named two times is refused

Beside the variable, `--origin elaboration:…` is refused before anything is
written, for each kind and in the imports' shared path. The schema would
refuse it later with words that no agent can act on.

- Not taken: to drop the origin in silence. The agent would believe that it
  was stored.

### 8. What a person sees

`boom show` gives the id. `boom page` cannot give the elaboration's name, so
"Made in" gives the version's provenance, as
`a-claims-page-opens-the-elaboration-and-each-artifact-it-came-from` asks,
and links to `<base>/made-in/<id>`, the id percent-encoded as one segment,
which lists the elaboration's versions. The id is any text that a launcher
chose, so the page escapes it in each place.

A note's one form and the judge's page give `correlation` too, so flume takes
a sent note back to its elaboration, and the cloud asks Rollway for the name.

### 9. A batch of the shape `elaboration`

`grouped` in `batch.rs` makes these first: each id that two versions or more
of the set carry. The versions that such a batch holds head no other batch and
make no revision; a narrative or a cause outside it takes them as before,
since its accept does. The waiting and the closed batches both go through
`grouped`, so both get the shape. The accept takes, after each narrative of
the id, what it includes, since the judge accepts the two together.

One version alone waits as it would with no id, and a lone narrative that
includes nothing else proposed is a ruling, as the claim on batches has it.
Its accept is still worked out as a narrative's, so a rejected version that
it includes still refuses it.

An id is no claim, and the module, the rows and `boom page` name a batch by a
claim and its version. So the batch has a head, its oldest narrative or else
its oldest version, which gives the title. The head can change while the batch
waits, so the id and not the head names it: in the rows' key, in the page's
form and in an act, where `act::Head` gains the form by the id.

`batch_rows.rs` finds the other waiting versions of an id through
`versions_correlation`, an index over `correlation` and `status`, so an
elaboration that has been open for weeks costs what it has waiting and not
what it ever proposed.

- Not taken: the newest version as the head. The title would change at each
  proposal.

### 10. Nobody signs what they did not see

A narrative's version fixes what it includes. An elaboration's batch grows
while a person reads it. So its form names each version that it shows, and an
act that would take another asks for no key and gives the form again, as it
does for a note that a send back's form did not give. In a terminal, `boom
accept` lists what it takes before the key signs, as today. The module refuses
a version proposed after the `fixed` that its caller gives.

The id is any text, and Boom prints a command that holds it. Each command
quotes it for a shell, and gives it as `--correlation=<id>` where it begins
with `-`.

## What waits for the publish

The code of this change is on hold until a person publishes the forms of an
elaboration's life. This is what needs them, and what does not.

| Part | Needs the publish |
|---|---|
| The judge, the events, the tables, the batch, every command and page (tasks 1 to 9) | no. The pinned set holds `correlation` in `v7.Proposed` and `v8.Proposed`, and the value comes from a variable that any launcher or test can set |
| The pin on the branch `main` of the published schemas (task 10) | yes. The task stays open on this change until a person publishes, and the pin then names the published commit on that `main`. No branch `stable` is made for it |

Outside boom, the value waits too. The launch offer that names the elaboration
is one of the forms, and flume can give the elaboration's id only once the
offer holds it. Until then flume gives the place's own id, or sets no
variable, and boom does the right thing with each: a place's versions are one
batch, or a version has no id. Nothing in boom changes on the day that the
elaboration's id arrives. The versions written before keep what they carry.

The published forms change no field of Boom's store. Where the published set
holds an event of Boom's store that the pinned one lacks, task 10 gives it a
reading in `READINGS`, `stop` unless the set marks it skippable, and no more.

## Risks / Trade-offs

- [An older boom stops at the first entry of rule set 14, also one with no
  id] → The order of each rule set before: the cloud and each host of a drive
  take this boom first. Its tables stay whole up to there, and a newer boom
  fills them.
- [A kind of flume's that sets the variable and still tells its agent to name
  `--origin elaboration:…` gets a refusal at each proposal] → The words say
  that the id names the elaboration, so the agent drops the argument. flume's
  kinds drop it in the change that sets the variable.
- [A reader of the batches' rows does not know the shape `elaboration`] → It
  is told in the proposal's impact. No version carries an id before flume hands
  one over, so the shape appears only then.
- [Each example's notes and pages gain a field] → The writer keeps every
  event and writes the rest again, so the diff of an old example is that field
  and the column alone.
- [A person who runs `boom propose` in a flume shell writes the place's id] →
  True of the version: that run of work made it.

## Migration Plan

Each store builds its tables again at the first open. The log does not
change. To go back to an older boom is safe until an entry of rule set 14 is
in the log.
