# Design

## Context

See `proposal.md` for why. What shapes the approach:

- A proposal's `supersedes` is one object today, with a reason that may be
  left out. Versions 1 and 5 of boom's store hold that form and are
  stable, so neither can hold a list
  (`a-released-schema-version-only-grows@0255d45b5e20`).
- Version 8, which boom's pin of `boomdrivedev/schemas` holds, gives
  `supersedes` as a list of one or more, each with a required reason. Boom
  writes a relationship and a context's tier as it already.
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

### 1. Boom takes version 8 from its pinned set

`crates/judge/src/events/v8.rs` is the Rust that weir writes from the set
that `devenv.yaml` pins
(`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`). This
change alters no event, no file of the schema and no table.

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
`boom supersede` made it, and whether it names its intents or a
correlation id or neither. A version that supersedes nothing keeps the
event that it had.

Not taken: one claim as an object and more as a list, which gives one fact
two forms. Not taken: every proposal as version 8, which changes entries
that this change has no reason to touch.

### 3. An origin of version 8 names no elaboration

Version 8's origin names a file or a commit, and no elaboration. So
`--supersedes` with `--origin elaboration:...` is refused before anything
is written, in words that say to leave that origin out. The run of work
that made a version is its correlation id, which a version that supersedes
carries as any other
(`a-version-carries-the-correlation-id-of-the-place-that-proposed-it@d7230a5237b0`).

### 4. Rule set 16

`RULES` is 16, which a context's tiers brought in the same release, with one constant for what it brings:

- a version names the claims that it supersedes in a list, each with a
  reason of one line, and no claim twice;
- an accept that names a narrative does not take one of its includes out
  of force;
- a version does not amend a claim that left force.

An entry of rule set 15 or earlier with a list counts for nothing, and so
does one of rule set 16 with the one object. A version of an older rule set
that waits can still be accepted: the accept reads either form.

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
The column `supersedes` of `waiting_batch_versions` holds the name of each
superseded claim, with one space between two, so one claim reads as before,
and the writer of the rows finds a version by its edge. Where a version can
take an included claim of a waiting narrative out of force, the writer
judges that batch whole, as the judge does.

A claim that a term's move takes out of force is out of force for a
narrative that includes it too.

### 6. What leaves force is computed once

The judge's batch gains `leaves_force`: for each claim that a version of
the batch supersedes, in order, its `claim`, `version`, `kind`,
`statement`, `reason` and `by`, the version that supersedes it. A version
that the accept leaves waiting takes nothing out of force. The reason
is null where an older entry gave none. `boom accept`, `boom accept
--waiting` and `boom page` write their words from it, and the WebAssembly
module gives it with each batch, so the cloud's page has it too.

A claim that an amendment moves to a new version is not in the list: the
claim stays in force.

A reader of the rows finds the same claims by the edges `supersedes` of the
versions that the batch takes, and each reason in the version's `proposal`.

`boom-waiting/1` keeps its format, since a field is added and none
changes. `supersedes` changes its type in `boom-show/3` and
`boom-accept/2`, so they become `boom-show/4` and `boom-accept/3`. `boom-propose/2` gains `supersedes`, and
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

- [A computer runs this boom before the cloud that keeps its drive reads
  rule set 16] → the cloud's tables stop at the first entry of the set, so
  the cloud takes its judge first
  (`the-cloud-runs-a-booms-judge-that-reads-each-version-it-accepts`).
- [An older boom on another machine stops at the first entry of rule set
  16] → the machines of a drive take the version together.
- [A boom built after a context's tiers and before this change writes rule
  set 16 with the one object, and this boom counts that entry for nothing]
  → no live drive runs such a build: the two changes reach a drive in one
  version of boom.
- [The cloud's page refuses a field of a batch that it does not name] → its
  form of a batch gains `leaves_force` in the change that takes this judge.
- [Rollway reads `supersedes` of `boom show` as one object] → Rollway takes
  a reader of the list before its computer takes this boom.
- [`boom supersede` in a script with no `--reason` fails] → the refusal
  names the flag, and the skill's commands name it already.
- [An elaboration that retires rules cannot name itself as the origin] →
  the refusal says so, and `boom wait <name>@<version>` waits on the
  version by name.

## Migration Plan

No event and no table changes. A store reads its log as before. To go back
is to revert the change before any store holds an entry of rule set 16;
after that, an older boom stops at the entry.
