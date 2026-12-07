# Design

## Context

See proposal.md for why. `boom-judge` computes the batches that wait
from the store's tables at each read, and keeps them nowhere
(`booms-judge-crate-computes-the-batches-that-wait-on-a-person`,
`views-computed-from-the-ledger`). `batch::batches` groups the proposed
versions of a `State`: each proposed narrative with the versions that it
includes, each cause that a proposed version names with the versions
that name it, and each other proposed version alone
(`proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`).
`host::waiting` gives them as JSON, and `wasm.rs` exports `waiting(accepter, read)`
(`booms-webassembly-judge-speaks-json-text-to-a-javascript-host`).

The tables already hold what an act decided. Each row of `versions`
gives `status`, `decided_by`, `decided_in` and `reason`. A counted
accept or reject sets `decided_in` to its own number on each version
that it names, and a later accept that supersedes the version changes
its `status` alone. Each row of `acts` gives the entry's number, its
`act`, whether it `counted`, its `signer` and its signed part, which
holds the entry's `at`. A claim's status is read from the events
(`status-read-from-events`), and only a person's key accepts or rejects
(`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`).

The rail shows the accept or the reject of a batch among its recently
done, and a withdrawn or superseded version only in history
(`claim-status-on-the-rail`, `a-waiting-proposal-is-a-card-on-the-rail`).
The page and the cloud run the judge as WebAssembly, and no other
language holds a copy of it
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`).

## Goals / Non-Goals

**Goals:**

- One function of `boom-judge` gives each batch that a person's accept
  or reject closed, from the tables, for the machine and for the module.
- A closed batch keeps its words after each later entry: a later accept
  that supersedes one of its versions changes nothing that it gives.
- Both builds are held to each example's `closed`.

**Non-Goals:**

- No command, `boom page` view or MCP tool gives the closed batches.
  The rail of the cloud's page reads them through the module.
- A closed batch gives no list of the versions that it took. The rail's
  line names the head, and the drawer reads the claim.
- No window of time: the judge gives every closed batch, and the caller
  shows the ones that its view keeps
  (`a-finished-item-stays-while-anything-of-it-is-live`).
- No table and no event change, so the store's tables are made as
  before and no store builds them again.

## Decisions

### 1. The judge groups the versions that one act decided, at each read

`batch::closed(db)` reads the `acts` rows that counted, whose `act` is
`accepted` or `rejected`, in the order of their numbers. For each, it
takes the versions whose `decided_in` is that number. It groups them as
`batch::batches` groups the proposed versions: each narrative of the
act's versions heads a batch with the versions of the act that it
includes, each cause that one of the act's versions names heads a batch
with the act's versions that name it, and each other version of the act
is a ruling. One grouping function serves both, given the versions to
group, so that a batch closes in the shape in which it waited. The
batches of one act come in the order of the batches that wait: the
oldest version proposed first, then the head's `<name>@<version>`.
A revision's head is its cause, whatever the cause's status at the act,
as the batch that waited named it.

The state that it reads holds each claim with a version that a counted
accept or reject decided, and each claim that one of those versions
includes or names as its cause, read through `tables::load_state_for`.
It judges nothing: a closed batch has no refusal.

Boom proposes this as the decision
`booms-judge-crate-gives-the-batches-that-each-accept-or-reject-closed`.

- Not taken: the materializer writes a table of closed batches for each
  event. A view kept as a table drifts from the grouping of the batches
  that wait (`views-computed-from-the-ledger`), and each store builds
  its tables again for the new shape.
- Not taken: the page groups the versions of an act in TypeScript. A
  second copy of the grouping drifts from the judge's
  (`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`).
- Not taken: the batches that waited just before the act, replayed from
  the log. It reads the whole log at each call, and a batch that waited
  gives the same head and shape as the act's own versions do.

### 2. Only a person's counted accept or reject closes a batch

An author's withdrawal, with no key
(`the-author-of-a-proposal-withdraws-it`), and a newer draft that
supersedes a draft (`a-new-draft-replaces-the-one-before`) take a card
off the rail, and the rail shows them only in history
(`claim-status-on-the-rail`). So neither closes a batch that the judge
gives. An entry that counts for nothing decides no version, and closes
nothing. An accept of an imported version with its history decides that
version, and closes its batch as an accept.

### 3. The form of a closed batch

Each closed batch is one JSON object:

| key | value |
|---|---|
| `shape` | `narrative`, `revision` or `ruling`, the batch's kind, as `waiting` names it |
| `claim`, `version`, `kind` | the head's name, version and kind, as `waiting` gives them |
| `title` | the head's statement |
| `act` | `accepted` or `rejected` |
| `number` | the number of the act's entry |
| `person` | the act's `signer` |
| `at` | the `at` of the act's signed part, in seconds since the Unix epoch |
| `reason` | the reason of a reject, from its signed part; null for an accept |

`act` names the act, so a reader never infers it from `reason`. `at` is
the number that the entry holds, since the judge has no clock and the
page says each moment in words by its one function
(`a-moment-is-said-in-words`). `person` is the signer that the judge
checked the signature of.

`host::closed(db)` gives a JSON array of these, the oldest first, and
`wasm.rs` exports `closed(read)` over it, throwing an `Error` with the
failure's words, as `waiting` does. `closed` takes no person: a closed
batch is not judged as anyone's accept.

### 4. The examples give `closed`, and one example closes each shape

Each example gains `closed`, written by `write_examples` from the replay
beside `tables` and `waiting`. No example that stands closes a
narrative or a revision, and its events stay as written
(`events-are-appended-never-changed`,
`boom-publishes-example-ledgers-that-its-tests-replay`). So a new
example, `accepts-and-rejects`, written from its own scenario, holds:
a narrative accepted with the two versions that it includes; a cause
and two new versions that name it, accepted together; two rulings
rejected in one entry with a reason; a ruling accepted alone; a version
that its author withdraws; and a draft that a newer draft supersedes.
`not_held` adds a closed batch of each shape and of each act. boom's
`tests::examples` reads the native build's closed batches through
`boom_judge::host::closed`, as it reads `waiting`, and
`examples.test.mjs` reads the module's `closed`
(`booms-webassembly-judge-is-held-to-the-examples-by-bun`).

Boom proposes a new version of
`boom-publishes-example-ledgers-that-its-tests-replay` that names
`closed` among what an example holds.

### 5. The behaviors are proved in boom's batches test

`tests::batches` runs each behavior of the closed batches through a
place's commands and reads `boom_judge::host::closed` on its store: a
narrative accepted, a revision accepted, two rulings rejected in one
entry, a ruling accepted, and the acts that close nothing. An accept by
a key that the store does not register is appended by hand, as the
example `refused` appends it.

## Risks / Trade-offs

- [The read loads each claim that a person decided, near every claim
  of a store, at each call] → It reads only `acts`, `versions` and the
  rows of those claims, with no body of a file, as `waiting` reads. A
  caller that shows a window takes the newest batches of the array.
- [A reader of `examples/` that holds the keys of an example to a fixed
  list refuses `closed`] → `closed` is one more key of each file, and
  no key leaves. boom's own check of the folder takes it in this
  change, and a reader in another repository meets it when it moves its
  pin of boom.
- [An act decides a version that a narrative of the same act includes
  and that names a cause] → The version falls in both batches, as it
  does among the batches that wait, so both cards close.
