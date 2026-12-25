# Design

## Context

See `proposal.md` for why. What shapes the approach:

- A proposal's `supersedes` is one object today, with a reason that may be
  left out. Versions 1 and 5 of boom's store hold that form and are
  stable, so neither can hold a list
  (`a-released-schema-version-only-grows@0255d45b5e20`).
- Version 8 is on boomdrive-cloud's `main`. Its `supersedes` is a list of
  one or more, each with a required reason. On 2026-12-25 `boomdrivedev/schemas`
  does not hold it yet: its newest is version 7.
- The judge already refuses an accept that names two versions which
  supersede one claim, or a version and the claim that it supersedes. Each
  check reads one supersession for a version.
- A mark "out of date" is computed in six places, and each asks only
  whether another version of the target is accepted.

The design relies on `boom-supersede-retires-an-accepted-claim@251c67318837`,
`a-claims-links-form-a-graph-and-a-link-behind-its-targets-newest-version-is-out-of-date@4f670215f2e9`,
`the-accept-of-a-narrative-accepts-the-claims-it-includes@7faf58e5f66c`,
`an-entry-is-judged-by-the-rules-it-was-written-under@c1609c15f0c3` and
`the-cloud-leads-each-stores-schema@f83a036313fb`.

## Goals / Non-Goals

**Goals:**

- Boom writes one form of a supersession, and reads the older one where a
  log holds it.
- Every fingerprint and judgment of an entry that a log holds stays.
- The judge computes what leaves force once, for the command, the page and
  the cloud's page.

**Non-Goals:** the parts that the proposal names under "Left out".

## Decisions

### 1. Boom builds from the cloud's version 8, and this change ends on the published one

`schema/v8/` is `workers/control-plane/stores/boom/schema/v8/` of
boomdrive-cloud's `main`, byte for byte, as it is when the work starts.
`weir schema gen` writes `events/v8.rs`, and the test of the published
folders holds each file to its SHA-256. `ledger::SPOKEN` gains 8, so every
command and test runs as a machine will.

A boom that speaks version 8 may reach main only once production speaks it
(`each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`). So
the last task compares the git tree of `schema/v8` with the tree of
`stores/boom/v8` in `boomdrivedev/schemas`, and reads its mark `stable`.
git names a folder by its bytes, so equal names are equal folders. The
change is not submitted while that task is open. Where the set does not
hold version 8 yet, the work stops short there and says so. Where the
published bytes differ, the folder, its Rust and its SHA-256 are taken
again from the published set.

The copy departs from `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`,
as the folders of versions 1 to 7 do. `boom-builds-its-store-from-the-published-schemas`
replaces the copies with a pin. If it lands first, there is no
`schema/`: the pin moves to a set that holds version 8, and the same last
check reads the pinned set.

Not taken: version 8 held and unspoken, with a later piece to speak it.
`boom supersede` works today, and it would stop working or keep writing the
old form. Not taken: waiting for the set before any work, which holds back
everything that needs only the bytes.

### 2. One form is written, and two are read

`Proposal.supersedes` becomes a type with two forms: the one object of an
older entry, and a list. It is read and written back as the entry holds it.
Everything else reads it through one accessor that gives each supersession
in order, so no caller asks which form it was.

The list keeps the place of `supersedes` in the content that a fingerprint
covers, after `cause` and before `intents`, each item its `claim` and then
its `reason`. The cloud's example gives a vector: its version is
`2191cdb625f6`. An older entry's object is written as before, so its
fingerprint stays.

Every version that supersedes is a `v8.Proposed`, whether `boom propose` or
`boom supersede` made it, and whether it names its intents or not. A
version that supersedes nothing stays a `v1.Proposed` or a `v5.Proposed`.

Not taken: one claim as an object and more as a list, which gives one fact
two forms. Not taken: every proposal as version 8, which changes entries
that this change has no reason to touch.

### 3. What boom reads of version 8

The judge reads a `v8.Proposed` of each kind that it holds, by the rules of
a `v1.Proposed`. It refuses by name what it does not hold: the kinds
`relationship` and `example`, a `correlation`, and a context's testing tier
and planning tier. To take one in silence would let a later boom read more
in the entry than this one said it did.

`v8.RepositorySet` and `v8.Deprecated` join `UNREAD`. No boom writes a
`v8.Deprecated` before `boom-deprecates-an-accepted-claim`, which takes it
out of that list.

Version 8's origin names a file or a commit, and no elaboration. So
`--supersedes` with `--origin elaboration:...` is refused before anything
is written, in words that say to leave that origin out. The run of work
that made a version is its correlation id
(`a-version-carries-the-correlation-id-of-the-place-that-proposed-it@d7230a5237b0`),
which this change does not build.

### 4. Rule set 11

`RULES` is 11, with one constant for what it brings:

- a version names the claims that it supersedes in a list, each with a
  reason of one line, and no claim twice;
- an accept that names a narrative does not take one of its includes out
  of force;
- a version does not amend a claim that left force.

An entry of rule set 10 or earlier with a list counts for nothing, and so
does one of rule set 11 with the one object. A version of an older rule set
that waits can still be accepted: the accept reads either form.

Other open changes also claim rule set 11. The second to reach main takes
12, its constant and its specs with it.

### 5. The judge's checks

| Check | Where | What it holds |
|---|---|---|
| Form | the version's own check | each edge is a version of another claim, no claim twice, each reason one line of words, the kind is one of three, no history |
| Proposal | `check_superseded`, for each | the store holds it, it is of one of the three kinds, and it is the accepted version |
| Accept of one version | `check_accept`, for each | it is still the accepted version; the refusal names the first that is not |
| Accept of several | `check_supersessions_of` | no two versions supersede one claim, and none is named beside a claim that it supersedes |
| Accept of a narrative | a new check beside it | no include is a version that the accept takes out of force |

Every check runs before `apply_accept` changes the state, and one entry is
one event, so an accept takes every claim or none.

An include leaves force in two ways: a version in the accept supersedes its
claim, or the accept names a newer version of its claim. The check holds
both, since the claim says "one that the same accept takes out of force".
Under `boom accept --waiting`, a batch that would do so to a batch before
it is left out, with the judge's words, as today.

`Scope`, `superseded_names` and `batch::superseded` load each superseded
claim. The rows of `edges` hold `position` already, so no table changes.

### 6. What leaves force is computed once

The judge's batch gains `leaves_force`: for each claim that a version of
the batch supersedes, in order, its `claim`, `version`, `kind`,
`statement`, `reason` and `by`, the version that supersedes it. The reason
is null where an older entry gave none. `boom accept`, `boom accept
--waiting` and `boom page` write their words from it, and the WebAssembly
module gives it with each batch, so the cloud's page has it too.

A claim that an amendment moves to a new version is not in the list: the
claim stays in force.

`boom-waiting/1` keeps its format, which crew compares, since a field is
added and none changes. `supersedes` changes its type in `boom-show/3` and
`boom-accept/2`, so they become `boom-show/4` and `boom-accept/3`. No other
tool of the family reads either. `boom-propose/2` gains `supersedes`, and
`boom-supersede/1` keeps its fields, as it names one claim.

### 7. A claim that left force

A claim left force where it has no accepted version and a version of it
stood. A draft that a newer draft superseded never stood, and neither did a
record that came in as history, so a link to either stays as it is today.

One function answers whether a link is out of date, and why: another
version is accepted, or the claim left force, with the version that
superseded it where one did. `boom show` for each edge and each included
claim, `boom show` of a change record, `boom lineage` and the page's three
places call it in place of their own test. In JSON, `accepted` is null,
`out_of_date` is true, and `superseded_by` names the version. The sibling
that deprecates claims adds its words to that function alone.

Bindings to a context and the narratives of an outline keep their own
marks: neither kind can be superseded.

### 8. A name that comes back

A first version of a claim with no accepted version is taken today, and
stays so. What is new is the refusal of an amendment whose line of bases
reaches a version that stood, where the claim has no accepted version now.
Today boom takes that proposal, and then refuses every accept of it.

The same words with no base give the same fingerprint as the claim's old
first version, which the log holds already. Boom refuses that proposal and
says that the version left force and that the claim comes back in a version
of other content. To answer it as a repeat, as today, would tell the agent
that its proposal waits when nothing does.

### 9. No new claim

The three claims of the brief hold every rule here. The rest is what this
change builds.

## Risks / Trade-offs

- [The set is not published when the work reaches its last task] → the work
  stops short there and names what it waits for. Nothing is submitted.
- [A host runs this boom before the cloud's judge reads version 8] → the
  store syncs, and the cloud's page shows a retired claim as accepted until
  its pin moves. `the-cloud-runs-a-booms-judge-that-reads-each-version-it-accepts`
  comes before a host takes this version.
- [An older boom on another machine counts every entry of rule set 11 for
  nothing] → the order that each earlier rule set took: the machines take
  the version together.
- [`boom supersede` in a script with no `--reason` fails] → the refusal
  names the flag, and the skill's commands name it already.
- [An elaboration that retires rules cannot name itself as the origin] →
  the refusal says so, and `boom wait <name>@<version>` waits on the
  version by name.

## Migration Plan

No table changes its columns, and no log holds an event of version 8. A
store reads its log as before. To go back is to revert the change before
any store holds a `v8.Proposed`; after that, an older boom stops at the
event.
