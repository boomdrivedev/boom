# Design

## Context

See `proposal.md` for why. What shapes the approach:

- Boomdrive Cloud defines version 8 of boom's store. Its `v8.Proposed`
  holds a claim whose kind may be `relationship`, with one field
  `relationship`. The schema gives the form, and leaves to Boom what the
  schema's keywords cannot say: the two contexts differ and stand, equals
  are sorted, no role repeats, a pattern's role is among its side's
  roles, and a term's context is one of the two.
- Version 8 is on the cloud's `main` and is not published: no `beta` or
  `stable` set of `boomdrivedev/schemas` that this change can read holds
  it.
- Boom keeps copies of the published folders in `schema/`, and other
  tools build from a pinned set. The unit
  `boom-builds-its-store-from-the-pinned-stable-set` brings Boom to the
  same.
- Boom judges an entry by its rule set, so a new kind takes a new one
  (`an-entry-is-judged-by-the-rules-it-was-written-under@c1609c15f0c3`).

The design relies on
`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind@0b9d2cbe08af`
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
- No store of a drive holds a relationship before production reads one.
- Every fingerprint, entry and answer about a claim of another kind stays
  as it was.

**Non-Goals:** those that the proposal names under "Left out", each with
its planned work.

## Decisions

### 1. Boom builds from a copy of the cloud's version 8

`schema/v8/` is `workers/control-plane/stores/boom/schema/v8/` of
boomdrive-cloud's `main` as it is when this change is built, byte for
byte. The version still moves: the cloud adds two optional fields to a
context's claim, a risk tier and a planning level. The commit of the copy
names the cloud's commit and the folder's tree.
`weir schema gen` writes `events/v8.rs`, and the test that holds versions
5, 6 and 7 to the SHA-256 of their published bytes holds version 8 to
those of the cloud's.

This departs from
`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`, as the
folders of versions 1 to 7 do today. The tools that pin a set would pin a
`beta` commit on this bolt. Boom has no pin to move yet, and no published
set holds the version.
`rollways-store-builds-from-a-copy-of-the-clouds-schema-until-production-publishes-it@cb9cfa9ecc68`
is the same answer to the same wait. The copy lives on the bolt only.

Not taken: the pin built here, which is the planned unit's work, and a
wait for the publication, which holds the bolt for no gain.

### 2. No build of boom speaks version 8

`ledger::SPOKEN` stays 1, 5, 6 and 7. weir-resident checks each commit
against it, alone or through `boom host`, so `boom propose relationship`
on a drive's store is refused, naming version 8, and appends nothing.
Version 2 waits in the same way. A test opens its store with `Speaks` of
version 8 too, through the seam that tests of version 2 use, so each
scenario runs through the commands. The end-to-end tests run the binary,
which speaks no version 8, and hold the refusal alone.

The last piece of the bolt moves the pin to a stable set that holds
version 8 and adds 8 to `SPOKEN`. The bolt lands on main only with it
(`each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`,
`each-pin-on-main-is-on-its-dependency-channel@b1867a6e4b5f`).

Not taken: a flag or a setting that lets a store speak version 8. It
would be a second way for the event to reach the cloud early.

### 3. The pinned set comes first, on main

`boom-builds-its-store-from-the-pinned-stable-set` needs nothing of
version 8, and lands on main before this bolt does. The bolt then takes
main: `schema/` goes, `v8/` with it, the pin moves on the bolt to a
`beta` commit that holds version 8, and the SHA-256 rows go with the
copies. The last piece moves the pin to the stable commit. The two meet
in three places: the folder, those rows, and the path that `weir schema
gen` reads. The generated Rust is the same bytes from either source.

This change waits for neither. If the bolt is ready first, it waits for
that unit, since a bolt that lands `schema/v8/` would add a copy that the
unit removes.

### 4. Rule set 11

`RULES` is 11 and `RELATIONSHIPS` is 11. A relationship of an earlier rule
set counts for nothing. The cloud's example of a relationship names rule
set 10. It is an example of the schema's form, and Boom's test reads it
and writes it back without judging it.

An entry of any kind that this Boom writes names rule set 11, and a judge
of rule set 10 counts it for nothing. So the cloud and each host take
this judge before the bolt's last piece reaches a machine, the order that
each earlier rule set took. The kind `example` takes rule set 11 in the
cloud's own example. Whichever of the two reaches main second takes 12.

### 5. The form in the judge

`crates/judge/src/relationship.rs` holds `Relationship`: `Pattern`,
`Equals` or `Sides` with their roles, and the crossings. It reads and
writes the entry's JSON, checks the form, and writes the line. `Kind`
gains `Relationship`, and `Proposal` and `Content` gain `relationship`,
last and left out where absent, so no other fingerprint moves.

`Event::of` writes a relationship as `v8.Proposed`, and any other version
as today. `events_of("proposed")` gains `v8.Proposed`, so the judge reads
one of any kind that it holds, since the cloud may write one. The kind
`example`, a `correlation`, and a context's risk tier and planning level
are refused by name: taken in silence, a later Boom would read more in the
entry than this one said it did. Each stays refused until the piece that
builds it. Where the copied folder does not yet hold the tier and the
level, the schema's check refuses them first, and the same words are given
from the claim's JSON.
`v8.RepositorySet` joins `UNREAD`, beside version 7's.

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
them alone, and where a pair has more than one, each names its terms.
Direction and pattern play no part: two relationships contradict each
other where they say how one term crosses, in whatever direction. Two that
name no term, or one that names none beside one that does, cannot be told
apart, so Boom says which has to name its terms.

A pair is two contexts by name, in either order. A term is its claim, not
its version, so a new version of `price` is the same term, and `price` of
two repositories is two. The check reads each accepted and each proposed
version of each other relationship of the pair, and no version of the
relationship itself. So an amendment may turn its sides or change its
pattern with the same terms, and is refused where it takes another's.

The check runs at the proposal, in the judge, so it holds for an entry of
another machine too: the log's order decides which counts. No later entry
can bring a rejected, withdrawn or superseded version back, so the accept
needs no second check.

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
<context>`, the first edit and the pair check. For a proposal, the judge
loads the relationships that name either context. For an accept, it loads
the contexts of the relationship that it accepts, as `superseded_names`
loads the claims of a supersession. `boom show <term>` does not list a
crossing among the claims that rest on it, since a term that crosses is
no source.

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

The rule of decision 7 belongs to
`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`, whose
next version the design work proposes. This change proposes none: the
rest is what it builds.

## Risks / Trade-offs

- [Every entry of the new Boom names rule set 11, so an older judge drops
  invariants and accepts too] → the order of decision 4, which the bolt's
  last piece states and holds.
- [The cloud changes version 8 before it publishes it] → the last piece
  pins the published set, and the generated Rust and the examples fail
  their tests where a byte that matters differs.
- [A ruling on a relationship waits while its contexts wait apart, and
  "Waiting on you" shows it refused] → the refusal names the contexts to
  accept first, and a narrative that includes the three is one accept.
- [Each version of a relationship that waits holds its terms, first
  versions that wait together among them] → the refusal names the
  version, which its author withdraws.
- [An accepted relationship with no term blocks a second one of its pair
  until a person accepts an amendment that names its terms] → the refusal
  says which version has to name them. A design that draws two
  relationships of one pair gives each its terms from the start.
- [An accepted relationship cannot be taken out of force] → `boom deprecate`
  holds it, as the proposal says.

## Migration Plan

No store changes at this change's landing on the bolt: version 8 is not
spoken. The tables are built again from the log where their hash changes,
as at each earlier rule set. To go back is to revert the bolt.
