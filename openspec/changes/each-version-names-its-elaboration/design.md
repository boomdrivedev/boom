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
`versions_correlation`. The materializer writes it, and both reads of a claim,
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

## Risks / Trade-offs

- [An older boom stops at the first entry of rule set 14, also one with no
  id] → The order of each rule set before: the cloud and each host of a drive
  take this boom first. Its tables stay whole up to there, and a newer boom
  fills them.
- [A kind of flume's that sets the variable and still tells its agent to name
  `--origin elaboration:…` gets a refusal at each proposal] → The words say
  that the id names the elaboration, so the agent drops the argument. flume's
  kinds drop it in the change that sets the variable.
- [Each example's notes and pages gain a field] → The writer keeps every
  event and writes the rest again, so the diff of an old example is that field
  and the column alone.
- [A person who runs `boom propose` in a flume shell writes the place's id] →
  True of the version: that run of work made it.

## Migration Plan

Each store builds its tables again at the first open. The log does not
change. To go back to an older boom is safe until an entry of rule set 14 is
in the log.
