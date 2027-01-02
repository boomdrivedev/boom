# Proposal

## Why

A round that finds the one truth behind many rules leaves fewer claims
than it found, but a version of boom supersedes one claim at most. Six old
rules then take six accepts, or stand beside the rule that replaces them.
The person accepted that one version can supersede any number of claims
(`boom-supersede-retires-an-accepted-claim@251c67318837`), and version 8
of boom's store holds the list.

## What Changes

- **`boom propose --supersedes <name>@<version>=<reason>`**, any number of
  times: a new version of an invariant, a decision or an assumption names
  each accepted claim that it supersedes, of any of those three kinds, with
  a reason for each. The tool `propose` of `boom mcp` takes it too.
- **One accept takes all of them or none.** Boom refuses the accept where
  one of the claims is no longer accepted at the version named, and names
  it. At most one version in an accept supersedes a claim, with no version
  of that claim beside it.
- **The person reads what leaves force before they sign.** `boom accept`,
  `boom accept --waiting`, `boom show` and `boom page` name each claim that
  the accept takes out of force, with its reason.
- **A link to a claim that left force reads as out of date**, with the
  version that superseded it, wherever boom marks a link.
- **The accept of a narrative refuses an include that it takes out of
  force.**
- **A name that left force comes back only as a first version.** Boom
  refuses an amendment of a claim that left force.
- **BREAKING**: `boom supersede` requires `--reason`, since version 8
  requires a reason for each superseded claim.
- **BREAKING**: `supersedes` is a list in the answers of `boom show`, now
  `boom-show/4`, and `boom accept`, now `boom-accept/3`.
- **Rule set 16.** Each version that supersedes is a `v8.Proposed` of rule
  set 16. Each older entry keeps its form, its fingerprint and its
  judgment. No computer gets this boom before the cloud that keeps its
  drive reads rule set 16: an older boom stops at the first entry of a
  rule set that it does not know.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `claim-versions`: a version supersedes several claims, their accept, what
  the person reads, and a name that comes back.
- `claim-edges`: a link to a claim that left force is out of date.
- `persons-acts`: the accept of a narrative refuses an include that it
  takes out of force.
- `narrative-page`: the page names each claim that leaves force, and marks
  each link to one that left.
- `judge`: a waiting batch gives the claims that its accept takes out of
  force.
- `ledger-events`: the event of a version that supersedes.
- `record-log`: what rule set 16 brings to a supersession.
- `ledger-examples`: an accept that retires several claims.
- `agent-tools`: `propose` takes `supersedes`.
- `command-line`: the format of `boom show`.

## Impact

- `crates/judge`: `claim.rs`, `entry.rs`, `judge.rs`, `batch.rs`,
  `batch_rows.rs`, `tables.rs`. No event and no table changes.
- `crates/boom`: `store.rs`, `cli.rs`, `mcp.rs`, `lineage.rs`,
  `page.rs`, `page/claims.rs`, `page/waiting.rs`.
- `examples/`, whose batches gain one field, and one new example, and
  `answers/`.
- `README.md`, `CLAUDE.md`, the site's `commands.md`, and the plugin's
  skill `proposing-claims`.
- A reader of `boom-waiting/1` keeps its format, which gains a field.
- The cloud's page decodes each batch of the module's `waiting` with no
  other field than it names (`decodeBatches` in
  `packages/store-tables/src/boom.ts`), so its form gains `leaves_force`
  when the cloud takes this judge.
- Flume reads `boom show` of any major and no `supersedes`, so it needs no
  change. Rollway reads `supersedes` as one object, in
  `crates/rollway-command/src/boom.rs`, and has to read a list before a
  computer that runs it gets this boom.

## Left out, and what holds each part

| Part | What holds it |
|---|---|
| `boom deprecate`, the event `v8.Deprecated`, and the links to a claim that it takes out of force | `boom-deprecates-an-accepted-claim` |
| The cloud's pin of boom's judge moves to one that reads rule set 16 | `the-cloud-runs-a-booms-judge-that-reads-each-version-it-accepts` |
| How a term moves to another repository or to a context | the accept that moves it, as it stands |
