# Design

## Context

See proposal.md, Why, for the failure of 2026-12-11.

`weir-resident` lets one process hold a store, and refuses a second
opening at once with `OpenError::Held`
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`). boom's
commands reach a drive's store in `store::held`: the store that this
thread holds already, else `boom host` on `host.sock`, else the store
opened alone by `Alone::open`. `Alone::open` tries the opening every
25 milliseconds while another process holds the store, asks `host.sock`
at each try, and after `Location::wait`, 30 seconds by default, fails
with "the store at … is held by another process, and boom waited …
seconds for it"
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).

A command that holds the store alone answers nobody. It holds the store
for its own length, which includes each wait outside the store:
`boom accept` and the acts of `boom page` sign with the person's key
while they hold it. `boom hook session-start` reads through
`store::read_only`, and `cli::hook` turns its failure into exit 3, which
Claude Code shows as `SessionStart:startup hook failed`.

`boom host` answers JSON lines on `host.sock`: `hello` with boom's
version, `read` of SQL on a drive's tables with the newest event that
the store fixed, `commit` at a base, and `end`
(`residents-speak-json-lines-over-a-unix-socket`). `host::Client` and
`host::Hosted` are a command's side of those asks.

Each of the family's residents answers the reads of its clients from the
state that it holds (`reads-go-through-the-resident`). A failure that
shows under load is fixed in the code that fails, and a forced order of
events proves the fix (`code-behaves-correctly-under-load`).

## Goals / Non-Goals

**Goals:**

- A read never waits on a boom command that holds the store, where that
  command is of the reader's version.
- `boom hook session-start` gives the rules while a command holds the
  store, and never exits other than 0 because of the store.
- A test forces each case in the order that the load made, fails before
  the change with the words of the signal, and passes after it.

**Non-Goals:**

- Writes. A write still waits for the store, up to 30 seconds, and
  commits nothing after it. A holder commits only its own entries.
- How long a command holds the store. A person's act still signs while
  it holds the store; a read no longer waits for it.
- `boom hook pre-tool-use`. It reads through a holder as each read does,
  and still exits 3 where it cannot read the store, so Claude Code shows
  the error and lets the edit run.
- timber's commands, which open timber's store alone in the same way
  (`timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers`).

## Decisions

### 1. The command that holds the store alone answers its reads

While a command holds a drive's store alone, it answers the reads of
each other boom command of its version, on `reads.sock` in the store's
folder. A read that finds the store held asks `boom host` on
`host.sock`, then the holder on `reads.sock`, and reads through the one
that answers `hello` with its version. This decision is proposed to Boom
as `a-command-that-holds-booms-store-alone-answers-its-reads`. It
changes
`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`,
whose consequences say that commands that open the store alone take
turns, each for its own length: reads no longer take turns with a
holder of their version.

Alternatives considered:

- **A read opens LiveStore's state file with SQLite, read-only.** It
  needs no holder's help. It makes boom depend on LiveStore's files and
  on the name of the state file, which
  `boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`
  refused as its option 3. weir owns how a store is opened.
- **Each command starts `boom host` and goes through it.** A read then
  starts a process, which `the-service-manager-starts-each-resident`
  refuses, and `boom host` cannot open a store that a command holds.
- **A command lets the store go while it waits outside the store.** It
  shortens the hold of a person's act. A long read, and each hold not
  yet known, still makes a read wait.
- **Session start gives a copy of the rules that an earlier start
  wrote.** The copy is a written view that a program reads in place of
  the log, which
  `context-either-at-session-start-or-synced-into-the-repository`
  refuses, and `views-computed-from-the-ledger` keeps no view as the
  truth.

### 2. What the holder answers, and where

The socket is `reads.sock` in the store's folder,
`stores/boom_<drive>/reads.sock`, beside the store's locks. The store's
folder names its drive, so a reader finds the holder of its drive and
of no other. The holder speaks the JSON lines of `host.sock`:

| Ask | Answer |
|---|---|
| `{"ask":"hello","version":"<v>"}` | `{"answer":"hello","version":"<boom's version>"}` |
| `{"ask":"read","drive":"<d>","sql":"…","binds":[…]}` | `{"answer":"rows","rows":[…],"fixed":<last>}` |
| `commit`, `end` or any other ask | `{"answer":"refused","reason":"…"}` |

The `hello` and `read` arms are the ones that `boom host` answers, in
one function of `host.rs` that both call, so the two answers stay one.
A store held alone has no backend, so `fixed` is the log's last event,
as `Store::fixed` gives it for `Access::Alone`. A `read` that names
another drive is refused.

Before it binds, the holder removes a `reads.sock` that a holder before
it left. It holds the store's lock, so no live holder owns that file.

### 3. The holder answers from a thread of its own

`Alone`'s runtime is a current-thread runtime that runs only inside the
command's `block_on`. A command that waits on a key or reads at length
runs none of its tasks. So `Alone::open`, once it holds the store,
starts one thread that serves `reads.sock`. The thread runs a
current-thread tokio runtime of its own, with one task for each
connection, as `host::serve_while` serves `host.sock`, and tracks its
tasks with a `TaskTracker` and a `CancellationToken`
(`a-residents-core-stays-synchronous-behind-a-tokio-edge`,
`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`).
It holds a clone of LiveStore's `Leader`, and each read locks the
leader's database as the command's own reads do, so a read sees each
transaction whole.

`Alone`'s `Drop` cancels the token, joins the thread and removes the
socket before it shuts the store. The thread's clone of the leader is
gone before weir's shut waits for LiveStore to let the databases go.

### 4. A read goes through the holder, and a write waits

`store::held` gives `Alone::open` whether the command writes. Where the
opening is `Held`, and no `boom host` answers on `host.sock`, an opening
to read connects to `reads.sock` and asks `hello`. Where the version is
boom's, the store's access is the holder's, a new `Access::Holder` that
reads through a `host::Hosted` on that connection. Where the version
differs, the reader closes the connection, asks nothing more, and never
asks the holder to end: the holder is a command, not a resident. Where
no process answers, the reader waits as before.

Where the holder lets the store go while a reader reads through it, the
reader's next ask finds the connection lost. The reader then opens the
store again as a read opens it and reads on there, as a read that waited
for the store would, so a holder's end never fails a read that went
through it.

`host::Client::connect` takes the socket's path, so one client speaks to
`host.sock` and to `reads.sock`. Only a client of `host.sock` asks a
`boom host` of another version to end.

A command that opened the store to read, through a holder, and then
writes, as an act of `boom page` does, opens the store as a write opens
it, `held(location, true)`, and judges its entries again at the base
that it then reads. `Store::alone`, which `boom log` and `boom verify`
use, does the same where the access is a holder's. A store reached
through a holder is not kept in the thread's `HELD` map.

### 5. Session start never fails because of the store

`hook::session_start` turns a `Failure::NotRun` of the store into an
answer with exit 0:

```json
{
  "systemMessage": "Boom: no claims given: the store at /…/stores/boom_d-1 is held by another process, and boom waited 30 seconds for it",
  "hookSpecificOutput": {
    "hookEventName": "SessionStart",
    "additionalContext": "Boom gave no claims at this session's start: the store at /…/stores/boom_d-1 is held by another process, and boom waited 30 seconds for it. `boom query` gives the claims of this repository."
  }
}
```

The cause is the failure's words on one line, each line break made a
space (`each-hook-shows-the-person-one-line`). A `Failure::Refused`
keeps its exit 2, as where `BOOM_REPOSITORY` names a repository that the
store does not register. `boom hook pre-tool-use` keeps its exit 3. This
decision is proposed to Boom as
`boom-hook-session-start-never-fails-because-of-the-store`, with
`session-start-gives-rules-in-full-decisions-as-titles-and-a-menu` as
its source.

Alternatives considered:

- **Exit 3, as before.** Claude Code shows a failed start, and the agent
  gets nothing that says where its rules are.
- **A longer wait.** Claude Code's timeout of the hook bounds it, a
  person waits for each session, and a wait gives nothing more where no
  process answers.

### 6. The proof forces the hold

Each test holds the store from a thread of the test, as
`tests::host::a_store_held_past_the_limit` does: weir refuses a second
opening in one process as it refuses one in another. The test sets
`store_wait` to 300 milliseconds, and lets the holder go only after the
command under test has answered.

- A holder that answers is a `boom::store::Store::open` on the test's
  thread. Before the change, `boom hook session-start` exits 3 with "is
  held by another process, and boom waited", the words of the signal.
  After it, the hook exits 0 with the rules.
- A holder that answers no read is a raw weir opening of the store, as
  `Place::committed_unchecked` opens it, which serves no `reads.sock`.
  It stands for a store while LiveStore opens it, or a holder of another
  version.
- A holder of another version is a raw weir opening, and a listener on
  `reads.sock` that the test serves, which answers `hello` with another
  version and counts each ask after it.

Claims that this design relies on:
`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`,
`a-tool-opens-its-store-for-a-drive-through-weir-resident`,
`reads-go-through-the-resident`,
`residents-speak-json-lines-over-a-unix-socket`,
`the-service-manager-starts-each-resident`,
`code-behaves-correctly-under-load`,
`session-start-gives-rules-in-full-decisions-as-titles-and-a-menu`,
`each-hook-shows-the-person-one-line`,
`context-either-at-session-start-or-synced-into-the-repository`,
`views-computed-from-the-ledger`,
`a-residents-core-stays-synchronous-behind-a-tokio-edge`,
`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`
and `a-code-comment-says-its-point-or-names-a-claim`.

## Risks / Trade-offs

- [A socket's path holds at most 104 bytes on macOS] → At the default
  folder, `stores/boom_<drive>/reads.sock` of a drive's UUID is 89
  bytes. Where the bind fails, the holder answers no read and goes on,
  a reader waits as before, and session start still exits 0.
- [A holder that dies leaves `reads.sock`] → A reader's connect to it
  fails, and the reader waits for the store as before. The next holder
  removes the file before it binds.
- [A reader's asks read the tables at different moments, where the
  holder commits between them] → The same holds for reads through
  `boom host`. A holder commits only its own entries, each in one
  transaction.
- [A process that answers no read holds the store: LiveStore while it
  opens the store, or a holder of another version] → A read waits as
  before. Session start exits 0 with its line after the wait.
- [A thread of the holder answers while the command shuts the store] →
  `Drop` stops and joins the thread and removes the socket first.

## Migration Plan

No store, schema or setting changes. An older boom serves no
`reads.sock`, so a reader of this version finds no answer and waits as
before. A reader of an older boom never asks `reads.sock`. Reverting
the change takes the socket away, and reads wait again.

## Open Questions

- timber's commands open timber's store alone where its serving process
  does not answer, and wait for it in the same way. Whether timber takes
  the same answer is timber's to decide, in timber's repository.
