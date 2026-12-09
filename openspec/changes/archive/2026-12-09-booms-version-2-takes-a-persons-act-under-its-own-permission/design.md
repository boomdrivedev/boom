# Design

## Context

See proposal.md, Why. The state that shapes the approach:

- `schema/v1/` is the tree `831bc9d9`, which boomdrive-cloud's pin on
  main marks spoken. Its eleven events, `Accepted` and `Rejected` among
  them, name `boomdrive.host.report`.
- `schema/v2/` holds `KeyAdded` and `KeyRemoved`, under
  `boomdrive.host.report`. No release of boom carries version 2:
  v0.40.0 carries only a changed version 1. So version 2 can still take
  new events (`a-released-schema-version-never-changes@c90fddc48e59`).
- `ledger::SPOKEN` names version 1 alone, so weir refuses a commit of
  any version 2 event on a machine
  (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`,
  `a-keys-add-and-removal-are-events-of-version-2-of-booms-store@820637ff6d42`,
  which waits on a person).
- The judge's `check` holds an event's name to `event_name(act)`, one
  event for each act. The judge refuses an accept by the version's
  author ("waits on another person"), and judges a reject by its author
  as any other reject.
- The module's `act` writes the signed part of a person's accept, send
  back or drop, and the bytes that a passkey signs over it
  (`booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch@931a20e38fe1`,
  which waits on a person). The drawer signs those bytes with the
  member's passkey
  (`the-book-and-the-drawer-take-notes-and-send-them@ac2b7924702e`).
- The signed part names its act, never its event. The event's name is
  outside the bytes that a signature covers
  (`booms-event-holds-the-signed-part-as-written-and-its-new-blobs@ac07d69d22bc`).

## Goals / Non-Goals

**Goals:**

- The cloud's typed method writes a member's signed act as a version 2
  event, whose permission it checks, and every boom judges and
  materializes that event as the act it is.
- The cloud gets the author of each version that a member's act names
  from Boom's judge, so the typed method holds no copy of the judge
  (`booms-judge-is-one-crate-that-the-page-runs-as-webassembly@ffba457dd6e9`).
- Version 1 keeps its tree.

**Non-Goals:**

- Version 2 spoken. `SPOKEN` stays version 1 alone until the cloud's
  pin on main marks version 2
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`,
  `each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`).
- A change to the judge's rules or a new rule set. A signed part of
  version 2 is a signed part of version 1, judged by the rules that it
  names
  (`an-entry-is-judged-by-the-rules-it-was-written-under@1bb8590cba0f`).
- The cloud's side: the typed method, its check of
  `boomdrive.record.accept`, the roles that carry it, its pin of
  version 2. This change does not reach the control plane: the cloud's
  typed method calls the module, and the module calls nothing.

## Decisions

### 1. Version 2 holds `Accepted` and `Rejected` with version 1's signed parts

`schema/v2/Accepted.schema.json` and `schema/v2/Rejected.schema.json`
are the files of version 1 with `x-permission`
`boomdrive.record.accept` and descriptions that name `v2.Accepted` and
`v2.Rejected`. `schema/v2/shared.schema.json` gains `named`,
`accepted_entry` and `rejected_entry`, the definitions of version 1
with descriptions that name version 2's events. An event's file refers
only to its own version's shared definitions
(`a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`),
so version 2 copies them and does not point to version 1.

This follows the ruling's option 1
(`a-members-act-on-a-batch-is-written-by-a-typed-method-under-their-own-permission@123a2e146251`),
and flume's precedent of one event in two versions, each written in its
own case
(`a-failed-command-run-ends-in-version-two-of-flumes-store@59e63f8cb605`).

- Not taken: new events with new names, `v2.MemberAccepted` and
  `v2.MemberRejected`. The act is the same act, and its name in the
  event is the act's name in the signed part.
- Not taken: new acts, `member_accepted` and `member_rejected`, under a
  new rule set. The drawer would sign a signed part that `act` does not
  write today, and every boom would judge two forms of one act.

### 2. One act, two events, and boom writes version 1

The judge reads an `accepted` entry from `v1.Accepted` or
`v2.Accepted`, and a `rejected` entry from `v1.Rejected` or
`v2.Rejected`. `check` holds an event's name to one of its act's
events, in place of the one event. `event_name` stays the event that
boom writes, so `boom accept`, `boom reject` and `boom page` write
version 1, which the host reports under `boomdrive.host.report`.
Nothing in boom writes `v2.Accepted` or `v2.Rejected`: only the
cloud's typed method does, under the member's
`boomdrive.record.accept`.

A host holds no `boomdrive.record.accept`, so a `v2.Accepted` that a
host pushes would be refused by the cloud. The ruling names the cloud's
typed method as the writer of a member's act, and a host as the
reporter of its own work, which a person's act on its machine is.

boom's LiveStore schema gains a materializer for `v2.Accepted` and
`v2.Rejected`, each through the judge, as for every other event. So a
machine reads them once they sync to it, whatever `SPOKEN` names: weir
checks a commit, never a pull.

- Not taken: boom writes every person's act as version 2 once version 2
  is spoken. The host's push of it would fail the cloud's permission
  check.

### 3. The judge gives the authors of a person's act

`boom-judge` gains a function that takes the signed part of a person's
accept or reject as written, and gives:

```json
{
  "person": "bo",
  "versions": [
    {
      "claim": "money-has-currency",
      "version": "5d1c3b2a9f8e",
      "author": { "agent": { "provenance": "run-1" } }
    }
  ],
  "by_author": false
}
```

Each version is one that the signed part names, by `name` and
`version` or in `versions`, in its order. Its author is the actor of
the entry that proposed it, in the form of an entry's actor, read from
the judge's state of the tables, as `act` loads it. The state is used,
and not the table `waiting`, because `waiting` holds proposed versions
alone. `by_author` is true where `person` is the author of a version
that the act names. The host module gives it as `host::authors`, and
the WebAssembly module exports it as `authors(signed, read)`, which
throws the judge's words where it refuses.

It takes the signed part, not the act asked for, because the typed
method checks the act that the member sends: the page could send a
signed part other than the one that `act` gave it.

- Not taken: `act` gives the authors beside `signed`. The typed method
  would check the act that the page asked for, not the act that it
  writes.
- Not taken: the authors alone, with the cloud comparing the member's
  name to each. `by_author` keeps the comparison of a person to an
  actor in the judge, its one owner.
- Not taken: the judge refuses a send back or a drop by the version's
  author. That is a new rule, under a new rule set, and the ruling puts
  the refusal in the cloud's typed method.

### 4. The examples

Each act of an example's `acts` gains `authors`, the judge's authors
of its `signed`. Both builds give it, and the test of each build
compares it, as they compare `signed` and `signed_data`.

A new example, `cloud-acts`: ada makes the store and registers bo with
a passkey's key; an agent proposes two rulings and a narrative; bo
writes a note on the narrative; the cloud writes bo's accept of one
ruling, bo's send back of the narrative and bo's drop of the other
ruling, each the signed part that `act::written` gives, signed by bo's
passkey as a browser signs, in a `v2.Accepted` or `v2.Rejected` event.
ada then proposes a ruling with her key, the cloud writes ada's accept
of it as `v2.Accepted`, which counts for nothing, and the ruling waits
on another person. `accepter` is ada, so the acts of that ruling's
batch are a send back and a drop with `by_author` true. The scenario
commits the version 2 events by hand, in a place whose store speaks
versions 1 and 2, as `refused` commits its events.

## Risks / Trade-offs

- [A release of boom carries version 2 before this change lands, and
  version 2 can no longer change] → The change lands on the bolt
  `booms-store-takes-a-persons-act-in-version-2`, before the next
  release. If a release comes first, `Accepted` and `Rejected` go in
  version 3.
- [The cloud pins version 2 at an older tree] → The cloud pins
  version 2 at the tree that this change gives, and marks it spoken
  only after that.
- [The cloud writes a `v2.Accepted` to a drive whose host runs a boom
  that has no materializer for it] → From this change, every release
  of boom reads version 2's acts, while `SPOKEN` names version 1 alone.
  The cloud's typed method writes them only to a drive whose hosts run
  such a release. That sequencing is the cloud's.
- [Two events for one act double the cases of the judge's check] → The
  judge holds both events to one definition, and the tests prove one
  act in each version.

## Migration Plan

No store holds a version 2 event, and version 1 does not change, so
no store changes. A later change of boom names version 2 in `SPOKEN`
once boomdrive-cloud's pin on main marks it spoken.
