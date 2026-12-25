# Design

## Context

See `proposal.md` for why. What shapes the approach:

- The cloud's version 8 of boom's store, on boomdrive-cloud's `main`,
  defines `testing_tier` and `planning_tier` on a claim. Versions 1 and 5
  are stable and closed, so neither can hold them
  (`a-released-schema-version-only-grows@0255d45b5e20`). On 2026-12-25
  `boomdrivedev/schemas` holds versions to 7 alone.
- The schema gives "only a context gives a tier" in words. Boom's judge
  holds the rule.
- Boom reads no policy file yet, and matches the text of a path without
  reading a repository. So it knows a context's globs, and neither the files
  under them nor the file's tiers.
- `boom-supersedes-several-claims-with-one-version` is being built beside
  this change. It brings version 8 and a rule set 11 too, and refuses a
  context's tiers by name until this change.

The design relies on `a-context-can-hold-its-own-planning-level@2749bbd6d2b1`,
`a-tier-changes-in-boom-for-a-context-and-in-the-file-for-a-path@39911b6d589c`,
`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts@b39d4c420a65`,
`only-an-accepted-version-binds-work@51a7940397b6`,
`views-computed-from-the-ledger@a2e6d27d4f28`,
`an-entry-is-judged-by-the-rules-it-was-written-under@c1609c15f0c3` and
`the-cloud-leads-each-stores-schema@f83a036313fb`.

## Goals / Non-Goals

**Goals:**

- No reader can take "gives no planning tier" for the planning tier `none`.
- The judge finds the lighter tiers once, for boom's page and the cloud's.
- Every fingerprint and judgment of an entry that a log holds stays.

**Non-Goals:** the parts that the proposal names under "Left out". Boom
computes no path's tier here.

## Decisions

### 1. Boom builds from the cloud's version 8, and this change ends on the published one

`schema/v8/` is `workers/control-plane/stores/boom/schema/v8/` of
boomdrive-cloud's `main`, byte for byte. `weir schema gen` writes
`events/v8.rs`, a test holds each file to its SHA-256, and `ledger::SPOKEN`
gains 8.

A boom that writes version 8 may reach main only once production speaks it
(`each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`). So
the last task compares the git tree of `schema/v8` with the published one,
and reads its mark `stable`. Where the set does not hold version 8 yet, the
work stops short there and says so.

The copy departs from `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`,
as the folders of versions 1 to 7 do.
`boom-builds-its-store-from-the-published-schemas` replaces the copies with
a pin. If it lands first, the pin moves to a set that holds version 8, and
the same last check reads the pinned set.

### 2. Where another change brings version 8 or rule set 11 first

Each task of group 1 says what is true at its end, so it holds at once
where the branch has version 8 already. Where
`boom-supersedes-several-claims-with-one-version` lands first:

- its reading of a list of superseded claims stays, and this change takes a
  context's tiers out of what boom refuses by name, and adds nothing else to
  that refusal;
- a version is a `v8.Proposed` where it supersedes or gives a tier;
- the tiers come with rule set 12, and each `11` of this change's code,
  tests, examples and specs that means the tiers' rule set is `12`. Rule
  set 11 as that change defines it holds no tier, so its number cannot mean
  both;
- the deltas here of `ledger-events`, `record-log` and `ledger-examples`
  that give the versions, the counts of events and the newest rule set are
  taken from the specs as they then stand. Both changes name those
  requirements in the same words, so each is one block to compare.

Not taken: waiting for that change. Nothing here needs its list, and the
schema's bytes are the same for both.

### 3. The two tiers in a version

`tier.rs` in `crates/judge` holds two enums, `TestingTier` (`low`,
`standard`, `critical`) and `PlanningTier` (`none`, `auto`, `manual`), each
ordered from the lightest to the strictest. `Proposal` gains
`testing_tier` and `planning_tier`, each optional and written only where
given. They are two types, so no code can set one from the other.

In the content that a fingerprint covers, they come last, after `intents`,
the testing tier first, each only where given. The published example proves
the order of the globs and the two tiers: with both, its version is
`009eda12381d`. A version with neither keeps its fingerprint.

`Proposal::check` refuses either on another kind. `boom propose` refuses it
first, in the words that `--path` has on another kind.

The table `versions` keeps each proposal as JSON in its column `proposal`,
so the tiers need no column. `claims` and `paths` stay as they are.

Not taken: an amendment that keeps its base's tiers where no flag names
one. An amendment names its globs anew already, and a version that gives
none is a choice that boom must be able to write. The page tells the person
of a tier that an amendment leaves out.

### 4. Which event, and which rule set

A version that gives a tier is a `v8.Proposed`. One that gives none stays a
`v1.Proposed` or a `v5.Proposed`, so this change touches no entry that it
has no reason to. The judge reads a `v8.Proposed` of each kind that it
holds, and refuses by name a relationship, an example, a `correlation` and a
list of superseded claims. To take one in silence would let a later boom
read more in the entry than this one said it did. `v8.RepositorySet` and
`v8.Deprecated` join `UNREAD`.

Version 8's origin names no elaboration, so `boom propose` refuses
`--origin elaboration:...` beside a tier, before it writes anything.

`RULES` is 11, with one constant for what it brings: a context gives its
tiers.

### 5. How boom shows a tier that a context does not give

In JSON it is null. In words it is `the policy file's`, since that tier
counts for the context's paths. A blank or "none" would read as the planning
tier `none`. `boom show`, `boom query` and the page take these words from
one function of `tier.rs`.

`boom-show/3` and `boom-query/3` keep their numbers, since fields are added
and none changes. Only a context has the fields. `boom query` gives a
context among its claims already, by the repositories of its globs, so
`paths` keeps its form, and a reader finds a path's contexts by name among
`claims`.

### 6. Which globs get a lighter tier

One function of `tier.rs` compares two versions of a context, the accepted
one, where there is one, and the one that waits, and gives a list of items,
each a tier, a glob, `from` and `to`. It reads no table. For each tier and
each glob that either version owns, `from` is what the accepted version
gives, and `to` is what the waiting one gives. A version that does not own
the glob, or gives no tier, counts as the policy file's, null.

| `from` | `to` | An item |
|---|---|---|
| a tier | a lighter tier | yes |
| a tier | the same or a stricter tier | no |
| a tier other than the lightest | the policy file's | yes |
| the lightest tier | the policy file's | no |
| the policy file's | a tier other than the strictest | yes |
| the policy file's | the strictest tier | no |
| the policy file's | the policy file's | no |

So an item says that a path *can* get a lighter tier. Another context or a
pattern of the policy file can still hold the path at a stricter one, and
the file's tier can be as light already. The page says this one time under
the list, and says that a path which another glob of the version owns takes
the version's tier. For the policy file's it says "where the file's is
stricter" or "where the file's is lighter".

This errs to the side of naming too much. Boom cannot say that one glob
holds every path of another, so a glob written as two gets named though its
paths may keep their tier.

The page is for a person who has never seen a tier. So it gives each tier
with what it does, in one short phrase of `tier.rs`, as version 4 of the
policy file's format describes it: a testing tier says what each gate
requires, and a planning tier what comes before a build.

The judge's page gives the list as `lighter`, for a version that is
`proposed`, and an empty list otherwise. `boom page` draws the claim's page
and the view "Waiting on you" from the same function. The view is there
because its Accept is one press away from a person who never opened the
version's page.

Not taken: the paths of the files that the globs match. Boom reads no
repository (`views-computed-from-the-ledger`), and the list would change
with each commit. Not taken: a comparison with the version's base. The
accept replaces the accepted version, and that is what the paths have now.

### 7. No new claim

The three claims of the brief hold every rule here. The rest is what this
change builds.

## Risks / Trade-offs

- [The set is not published when the work reaches its last task] → the work
  stops short there and names what it waits for. Nothing is submitted.
- [The page names a glob whose paths keep their tier] → its words say what
  keeps a path at a stricter tier. The piece in which Boom reads the policy
  file can sharpen them.
- [An agent amends a context and forgets a tier] → the page names each glob
  with the tier that it had before the person accepts.
- [An older boom on another machine, or the cloud's judge, meets a tier that
  it does not know] → a boom that writes a tier goes to a computer only
  after `boom-builds-its-store-from-the-published-schemas` runs on every
  computer of the drive, and after the cloud's judge knows both tiers. A
  boom that holds that change stops before an event that it does not read,
  and never counts one for nothing.
- [The cloud's page runs an older judge] → it shows no tier until the
  cloud's pin of boom's judge moves.

## Migration Plan

No table changes its columns, and no log holds an event of version 8. A
store reads its log as before. To go back is to revert the change before any
store holds a `v8.Proposed`; after that, an older boom stops at the event.
