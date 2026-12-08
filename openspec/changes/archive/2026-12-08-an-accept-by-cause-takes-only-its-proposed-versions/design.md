## Context

Boom's judge computes the batches that wait on a person, a revision
among them, with its function `of_cause`
(`booms-judge-crate-computes-the-batches-that-wait-on-a-person@9c388952a120`).
A revision's batch holds the cause, then each version whose edge
`cause` names it, proposed or accepted, and leaves out a superseded
draft. It keeps the proposed versions, which an accept signs, apart from
the accepted ones, which it leaves as they are.

`boom accept --waiting` and `boom accept --cause` both read that one
function, so the batch is gathered in one place. They differ in what
they put in the entry. `boom accept --waiting` signs the proposed
versions of each batch. `boom accept --cause` put the proposed and the
accepted versions in its entry. Where one claim has an accepted version
and a proposed one that both name the cause, its entry names the claim
twice, and the check of an accept refuses it.

## Goals / Non-Goals

**Goals:**

- `boom accept --cause` signs what `boom accept --waiting` signs for
  the cause's batch
  (`an-accept-by-cause-takes-only-its-proposed-versions@9e04ace28186`,
  proposed).
- Each claim is named once in the entry of an accept by cause.

**Non-Goals:**

- The refusal of an accept by name that names two versions of one claim
  stays as it is.
- The batches that wait, and their JSON, do not change.

## Decisions

1. **The accept by cause takes the batch's proposed versions.** The
   entry holds the versions of the batch whose status is proposed: the
   cause, where it is proposed, and each proposed version that names
   it. This is the list that `boom accept --waiting` signs for the
   batch, so the two commands agree
   (`proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision@982ccd0a94c5`,
   `boom-gives-only-an-accept-command-that-the-judge-takes@121f489e0c0c`).
   The other option kept the accepted versions in the entry and left out
   only those whose claim has a draft in the batch. It still puts an
   accepted version in the entry, which the judge refuses where another
   person accepted it, and `boom accept --waiting` takes that batch.
2. **A cause accepted already is listed.** The answer lists the cause
   after the versions that the accept signs, where the cause is accepted
   already, as before. The accept signs nothing of it. Where a proposed
   version of the batch is of the cause's own claim, the cause is not
   listed, so the entry names that claim once.

## Risks / Trade-offs

- The answer of an accept by cause no longer lists an accepted version
  that names the cause, other than the cause. `boom show` and
  `boom accept --waiting` still give it.
