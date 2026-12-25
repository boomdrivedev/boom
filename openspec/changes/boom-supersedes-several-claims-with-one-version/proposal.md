# Proposal

## Why

A round that finds the one truth behind many rules leaves fewer claims
than it found, but a version of boom supersedes one claim at most. Six old
rules then take six accepts, or stand beside the rule that replaces them.
The person accepted that one version can supersede any number of claims
(`boom-supersede-retires-an-accepted-claim@251c67318837`), and the cloud's
version 8 of boom's store holds the list.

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
- **Version 8 and rule set 11.** Each version that supersedes is a
  `v8.Proposed` of rule set 11. Boom holds `schema/v8/` as the cloud
  publishes it, and speaks version 8. Each older entry keeps its form, its
  fingerprint and its judgment.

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
- `ledger-events`: version 8, and the event of a version that supersedes.
- `record-log`: rule set 11.
- `ledger-examples`: an accept that retires several claims, and the events
  of version 8.
- `agent-tools`: `propose` takes `supersedes`.
- `command-line`: the format of `boom show`.

## Impact

- `schema/v8/`, and `crates/judge/src/events/v8.rs`, which weir writes.
- `crates/judge`: `claim.rs`, `entry.rs`, `judge.rs`, `batch.rs`,
  `tables.rs`. No table changes its columns.
- `crates/boom`: `ledger.rs`, `store.rs`, `cli.rs`, `mcp.rs`, `lineage.rs`,
  `page.rs`, `page/claims.rs`, `page/waiting.rs`.
- `examples/`, whose batches gain one field, and one new example.
- `README.md`, `CLAUDE.md`, the site's `commands.md`, and the plugin's
  skill `proposing-claims`.
- crew reads `boom-waiting/1`, which keeps its format and gains a field.

## Left out, and what holds each part

| Part | What holds it |
|---|---|
| `boom deprecate`, the event `v8.Deprecated`, and the links to a claim that it takes out of force | `boom-deprecates-an-accepted-claim` |
| The cloud's pin of boom's judge moves to one that reads version 8 | `the-cloud-runs-a-booms-judge-that-reads-each-version-it-accepts` |
| A version's `correlation`, a relationship, an example, and a context's tiers, which version 8 also holds | the piece that builds each; boom refuses each by name until then |
