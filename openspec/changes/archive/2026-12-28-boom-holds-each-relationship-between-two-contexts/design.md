# Design

## Context

See `proposal.md` for why. What shapes the approach:

- The set that `boomdrivedev/schemas` publishes holds version 8 of boom's
  store, marked `beta`. Its `v8.Proposed` holds a claim whose kind may be
  `relationship`, with one field `relationship`. The schema gives the form,
  and leaves to Boom what the schema's keywords cannot say: the two
  contexts differ and stand, equals are sorted, no role repeats, a
  pattern's role is among its side's roles, and a term's context is one of
  the two.
- Boom builds from the set that `devenv.yaml` pins, opens each store
  offering each event of the set, and commits each event that it reads and
  that a host reports. An event that it does not read stops its tables.
- Boom judges an entry by its rule set, so a new kind takes a new one
  (`an-entry-is-judged-by-the-rules-it-was-written-under@c1609c15f0c3`).

The design relies on
`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind@d73d9582fc87`
for the kind and its fields,
`design-work-draws-and-revises-the-context-map@168ade57193f` for who
proposes one and when,
`a-rule-about-another-contexts-data-binds-the-context-that-keeps-it@24b9365d15d1`
for a rule that names a relationship as its source, and
`the-first-edit-in-a-context-gives-its-rules@d1835f6f5902` for the edit.

## Goals / Non-Goals

**Goals:**

- The whole path of a relationship: proposed, judged, accepted, shown,
  found, and given to an agent and to a person.
- Each part of version 8 that Boom does not read is refused by its name, or
  stops the tables, and never passed over in silence.
- Every fingerprint, entry and answer about a claim of another kind stays
  as it was.

**Non-Goals:** those that the proposal names under "Left out", each with
its planned work.

## Decisions

### 1. The bolt pins the beta set

`devenv.yaml` pins `boomdrivedev/schemas` at
`520da9352c925a82e326a4b1a15f1f9d0d6e2f88`, whose `stores/boom/v8/` holds
`Deprecated`, `Proposed` and `RepositorySet`. `weir schema gen` writes
`events/v8.rs` from it. Boom keeps no copy of the folder
(`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`).

A bolt may pin a set that the branch `stable` never held, and waits to land
on main until it holds it
(`each-pin-on-main-is-on-its-dependency-channel@b1867a6e4b5f`). The last
piece of the bolt moves the pin to that commit.

### 2. Boom reads v8.Proposed and stops at the other three

`v8.Proposed` is read, so a relationship commits on every store.
`v8.Deprecated` and `v8.RepositorySet` stop the tables, and so does
`v7.Proposed`, which the set holds too, with a correlation id: each is an
event that the judge does not read and that its set does not mark skippable
(`each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`).
No tool writes one of them before the hosts of its drive read it.

### 3. The parts of a v8.Proposed that Boom refuses

The kind `example`, a `correlation`, a context's `testing_tier` and
`planning_tier`, and `supersedes` as a list are each refused by name,
before the claim is read, so the entry counts for nothing with a reason
that says what this Boom lacks. Taken in silence, a later Boom would read
more in the entry than this one said it did. Each stays refused until the
piece that builds it takes its line out of one list in `entry.rs`.

### 4. Rule set 12

`RULES` is 12 and `RELATIONSHIPS` is 12. A relationship of an earlier rule
set counts for nothing. Rule set 11 is that of the other parts of version
8, a context's tiers and a list of superseded claims, whose pieces are
built beside this one. Boom judges an entry of rule set 11 by the rules of
10, and refuses those parts by name, so whichever piece lands first, no
rule set means two things.

The set's examples of a relationship name rule set 10. They are examples of
the schema's form, and Boom's test reads them and writes them back without
judging them.

An entry of any kind that this Boom writes names rule set 12, and the tables
of a judge of rule set 10 stop before it. So the cloud and each host take
this judge before the bolt's last piece reaches a machine, the order that
each earlier rule set took.

### 5. The form in the judge

`crates/judge/src/relationship.rs` holds `Relationship`: `Pattern`,
`Equals` or `Sides` with their roles, and the crossings. It reads and
writes the entry's JSON, checks the form, and writes the line. `Kind`
gains `Relationship`, and `Proposal` and `Content` gain `relationship`,
last and left out where absent, so no other fingerprint moves.

`Event::of` writes a relationship as `v8.Proposed`, and any other version
as before. `events_of("proposed")` holds `v8.Proposed` too, so the judge
reads one of any kind that it holds, since the cloud may write one. A
relationship in an event of version 1 or 5 counts for nothing: version 5
gives it another form.

### 6. The flags, in the method's words and the schema's spelling

| Flag | Value |
|---|---|
| `--pattern` | one of the seven, such as `open_host_service` |
| `--between` | a context, two times, for two equals |
| `--upstream`, `--downstream` | a context |
| `--upstream-role`, `--downstream-role` | a role, any number of times |
| `--term` | `<term>=<context>`, any number of times |

The values keep the schema's underscores, so one spelling serves the
command, the tool, the JSON and the entry. The pattern's own role needs no
flag. Roles are written in the schema's order, so their order at the
command changes no fingerprint. `--answers <note>=<words>` gives the form
of `--term`.

`--context` stays the binding flag, and is refused here: with it for the
two equals, one flag would mean two things.

An amendment names its contexts, roles and terms again, as an amendment of
a context names its globs again.

### 7. The two refusals that matter most

**The contexts exist.** At the proposal, each is a version of a context
that the store holds, neither rejected nor withdrawn. It may still wait:
design work proposes contexts and their relationship in one round. At the
accept, each has an accepted version, or that accept names one, so no
line of the map ends at a context that nobody accepted. The accept does
not ask for the version that the relationship meant: an edge remembers
its version, and `boom show` marks it out of date.

The claim says that a relationship names its two contexts, and the
schema that they "stand". Neither says when. This reading holds each: a
proposal binds nothing until its accept.

**A term crosses in one relationship of two contexts.** A relationship is
about one model that crosses, and two contexts can share several: each may
be upstream of the other with a term of its own, and a shared kernel may
stand beside an upstream and a downstream side. What tells two
relationships of a pair apart is their terms. So a term crosses in one of
them alone, and where a pair has more than one accepted, each names its
terms. Direction and pattern play no part: two relationships contradict
each other where they say how one term crosses, in whatever direction. Two that
name no term, or one that names none beside one that does, cannot be told
apart, so Boom refuses the accept that would leave them so, and says which
names none.

A pair is two contexts by name, in either order. A term is its claim, not
its version, so a new version of `price` is the same term, and `price` of
two repositories is two. The check reads each accepted and each proposed
version of each other relationship of the pair, and no version of the
relationship itself. So an amendment may turn its sides or change its
pattern with the same terms, and is refused where it takes another's.

The check of a term runs at the proposal, in the judge, so it holds for an
entry of another machine too: the log's order decides which counts. No
later entry can bring a rejected, withdrawn or superseded version back, so
the accept needs no second check of it.

The check of a relationship with no term runs at the accept, over what the
whole accept leaves. So a person takes an amendment that names the first
one's terms and a second relationship in one act, and a proposal that
waits blocks no other.

Where a pair has two, `boom show <context>`, the first edit in a context
and the page of a context give one line for each, by name.

### 8. What it binds

The entry's `attach` is the repositories of the two context versions,
which the tables hold, and the judge holds it to that. A context that
gains a repository later does not move the relationship's binding, as no
attachment moves; the out-of-date mark shows it, and an amendment binds
the new one.

### 9. The tables

The version's `proposal` holds the relationship. The table `edges` gains
two kinds of edge, `relates` to each context version and `crosses` to each
term version, in no new table. Its index by target answers `boom show
<context>` and the pair check. For a proposal, the judge loads the other
relationships of its two contexts. For an accept, it loads those and the
contexts of each relationship that it accepts. `boom show <term>` does not
list a crossing among the claims that rest on it, since a term that crosses is
no source.

The rows of the batches that wait hold what the judge says of each accept.
A relationship's accept turns on claims that its own row does not name: its
contexts and the other relationships of the pair. So an entry that changes
the accepted version of a context, or of a relationship, has the waiting
relationships that stand on it judged again, found by the edges `relates`.
A batch that holds a relationship beside other versions is judged whole,
since its contexts may be accepted in the same act.

The table `search` keeps the words of a claim. For a relationship, its
statement's words gain no others: the names of the contexts and the terms
go into its `section`, which no relationship uses, so the table keeps its
columns.

### 10. What an agent is given

- **The first edit in a context** gives the context's relationships after
  its globs, each as `<name>@<version>: <line>`, one line for each where
  two contexts have several, then the rules. A
  context that has a relationship and no claim of its own stops the edit
  once too: that its model is another context's is what an agent there
  most needs to know.
- **`boom query`** gives them after contexts, for a repository and a path.
- **Session start and `boom rules`** do not change. A relationship is no
  rule, and the start's text has a limit. `boom rules` keeps its bytes.
- **A rule that crosses contexts** names the relationship with
  `--source`, which works today for any claim, so `boom show
  <relationship>` lists it.

### 11. What a person is given

The accept signs a direction and a pattern, which the statement may not
say. So the page that a person opens from "Waiting on you" gives the line,
and so does `boom show`. The judge writes the line one time, for the
command, the hook and the page, and its page of a version carries it for
the cloud's page. The whole map is the next unit's.

The change `boom-page-has-a-claims-view` holds the requirement of the
claims view in its own delta, not yet archived. This change adds the
kind to the view in a requirement of its own, and touches no text of
that delta.

### 12. No new claim

`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind@d73d9582fc87`
holds the rules of decision 7. This change proposes no claim: the rest is
what it builds.

## Risks / Trade-offs

- [Every entry of the new Boom names rule set 12, so an older judge's
  tables stop at the first one] → the order of decision 4, which the bolt's
  last piece states and holds.
- [The set changes version 8 before `stable` holds it] → the last piece
  moves the pin, and the generated Rust and the examples fail their tests
  where a byte that matters differs.
- [A ruling on a relationship waits while its contexts wait apart, and
  "Waiting on you" shows it refused] → the refusal names the contexts to
  accept first, and a narrative that includes the three is one accept.
- [Each version of a relationship that waits holds its terms, first
  versions that wait together among them] → the refusal names the
  version, which its author withdraws.
- [An accepted relationship with no term blocks the accept of a second one
  of its pair] → the refusal says which version names none, and one accept
  takes its amendment and the second. A design that draws two relationships
  of one pair gives each its terms from the start.
- [An accepted relationship cannot be taken out of force] → `boom deprecate`
  holds it, as the proposal says.

## Migration Plan

A store takes a relationship once its boom is this one. The tables are built
again from the log where their hash changes, as at each earlier rule set.
To go back is to revert the bolt before a drive's log holds an entry of
rule set 12; after that, an older boom's tables stop there.
