## Why

On 2026-12-11 at 00:46Z a Claude session started in a worktree of
boomdrive, and its start failed. Claude Code showed
`SessionStart:startup hook failed` and
`boom: not run: the store at /Users/chuck/.local/share/boom/stores/boom_32eaa027-ca86-8bc8-aaa8-f77481c0a7c1 is held by another process, and boom waited 30 seconds…`.
The session began with none of the repository's Boom rules.

Where no `boom host` answers, a command opens the drive's store alone,
for its own length, and each other command waits for the store
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).
Only `boom host` answers the reads of other commands. So a read waits
for each command that holds the store, however long that command takes:
`boom accept` and the acts of `boom page` hold it while the person's key
signs, and a long read holds it while it reads. After 30 seconds
`boom hook session-start` exits 3, and Claude Code shows a failed start.
No entry was written between 00:30Z and 00:46Z, so the holder at 00:46Z
was a command that read, or a write that did not end. The family's
residents answer the reads of their clients from the state that they
hold (`reads-go-through-the-resident`); a command that holds boom's
store alone answers none.

## What Changes

- **The holder answers reads.** While a command holds a drive's store
  alone, it answers on `reads.sock` in the store's folder as `boom host`
  answers: a `hello` with boom's version, and each `read` from the
  store's tables. It refuses every other ask, and removes the socket
  before it lets the store go.
- **A read goes through the holder.** A command that reads, and finds
  the store held, asks `boom host` on `host.sock` and then the holder on
  `reads.sock`. It reads through the one that answers with its version.
  It never asks a holder of another version to end. A write still waits
  for the store, up to 30 seconds, and a command that read through a
  holder and then writes opens the store as a write opens it.
- **Session start never fails because of the store.**
  `boom hook session-start` gives the rules through the holder. Where it
  cannot read the store, it exits 0, gives the person one line,
  `Boom: no claims given: <cause>`, and tells the agent the cause and
  that `boom query` gives the claims. `boom hook pre-tool-use` still
  exits 3 and names the cause.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: a read asks the command that holds the store alone, and
  reads through it; a command that holds the store alone answers the
  reads of others on `reads.sock`.
- `session-context`: session start gives the rules while another
  process holds the store, and exits 0 with one line where it cannot
  read the store.

## Impact

- `crates/boom/src/store.rs`: the holder's answers while `Alone` holds
  the store, a read's way through a holder, and a write after such a
  read, which opens the store as a write opens it.
- `crates/boom/src/host.rs`: the `hello` and `read` answers, which
  `boom host` and a holder share, and the client of `reads.sock`.
- `crates/boom/src/hook.rs`: the answer of session start where it
  cannot read the store.
- `crates/boom/src/tests/`: one test for each scenario of the delta
  specs.
- `README.md` and `CLAUDE.md`: a command that holds the store alone
  answers the reads of others.

No dependency, part of the repository, file type or version of the
store's schema is added.
