## Why

`boom accept --cause` refuses a batch as naming a claim twice where the
claim has an accepted version and a newer proposed version that both
name the cause. `boom accept --waiting` shows the same batch as not
refused, and its command accepts it. On 2026-12-08 the user's accept by
cause of the batch that holds
`a-channel-move-is-signed-by-whoever-makes-it@ca6fc90fd943` was refused
so, and the user accepted the batch's 11 versions by name.

The cause: the accept by cause puts in its entry each version whose
edge `cause` names the cause, the accepted ones among them. A claim with
an accepted version and a proposed one is then named twice, and the
check of an accept refuses it. `boom accept --waiting` signs the
proposed versions of the batch alone.

The design's answer: an accept by cause takes only the proposed versions
that name the cause, so each claim is named once
(`an-accept-by-cause-takes-only-its-proposed-versions@9e04ace28186`,
proposed).

## What Changes

- `boom accept --cause <name>@<version>` puts in its entry the proposed
  versions of the cause's batch, as `boom judge` computes it for
  `boom accept --waiting`: the cause, where it is proposed, and each
  proposed version that names it.
- A version that names the cause and is accepted stays as it is. The
  accept does not sign it and its answer does not list it.
- A cause that is accepted already is listed in the answer after the
  versions that the accept signs, as before.
- The refusal of an accept by name that names two versions of one claim
  does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `persons-acts`: the requirement "The accept of a cause takes its
  revision" takes only the proposed versions that name the cause, and
  gains the scenario "An accepted version that names the cause".

## Impact

- `crates/boom/src/cli.rs`: `accept_takes`, where the accept gathers a
  cause's versions.
- `crates/boom/src/tests/batches.rs`: the test of the scenario.
- No change to the judge, the batches that wait, an event or a
  signature.
