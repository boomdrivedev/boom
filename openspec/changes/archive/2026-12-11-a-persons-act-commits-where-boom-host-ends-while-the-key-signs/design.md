# Design

## Context

See proposal.md, Why, for the failure of 2026-12-12.

A command reaches a drive's store in `store::held`: `boom host` on
`host.sock`, else the store alone, else, for a read, the command that
holds it alone on `reads.sock`
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`,
`a-command-that-holds-booms-store-alone-answers-its-reads`). A `Store`
keeps that access for its whole length. A person's act reads the
store, names what it read (`a-signed-act-links-only-what-is-fixed-when-it-is-signed`),
has the key sign, and then appends. The appends read again and commit
at the base that they read, through the same access.

`boom host` answers each ask to its end, and on `end` it closes each
connection at the next line. So a connection that waits between two
asks is closed under the command. The next write of the command fails
with `Broken pipe`.

Four paths sign with a person's key while the store is open:
`write_told` (`boom reject`, `boom key add`, `boom key remove`,
`boom repo add` and the other acts of `write`), `accept_versions`
(`boom accept`), `write_act` (the page's Accept, Send back and Drop),
and `write_note` (`boom note` and the page's notes). `boom init` signs
before it opens the store.

## How the residents keep a host up for a client

- `sluice host` ends when idle only where no connection is open, no
  child runs and no scheduler is busy, with no limit on how long a
  connection stays open. A client asks it to hand over only where
  `sluice host` is older than the client. The hand-over waits up to 60
  seconds for each request that it took, passes each `sluice exec`
  connection to the new process, and closes each subscription.
- `flume host` has no idle end, and ignores the client's version.
- `weir-resident` has no socket, hand-over or idle end yet. Its design
  gives them to a change of their own.

## Goals / Non-Goals

**Goals:**

- A person's act commits where `boom host` ends while the key signs,
  for each cause of the end.
- A test forces each order: it fails before the change with the words
  of the signal, and passes after it.

**Non-Goals:**

- When `boom host` ends. Its idle end, its end on `end` and its end on
  a stop stay as
  `boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`
  says.
- Who asks `boom host` to end. boom asks a host of any other version to
  end, and sluice asks only an older resident to hand over. The
  residents' hand-over belongs to `weir-resident`, which has none yet.
- A command that holds the store alone. It holds the store on while the
  key signs, as `a-session-starts-while-booms-store-is-held` left it,
  and other commands read through it.
- The time between two asks of a command that does not wait on a
  person.

## Decisions

### 1. The command closes its connection while the key signs

`Store::sign(signer, message)` closes the connection of a `Store` that
reads through `boom host` or through a holder, has the key sign, and
then sets the store's access to `store::held(location, true)`, as a
write opens it
(`a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`). The command then finds the host that answers, starts
one for a drive that a `host.toml` names, or opens the store alone. Its
append reads the store again and commits at the base that it reads.
Each of the four paths signs through `Store::sign`.

The person's wait has no bound: a passphrase program, a key that waits
for a touch, a person who reads first. A connection held through it
holds `boom host` to a command that asks nothing. With the connection
closed, `boom host` serves no command while the person signs. So every
end of `boom host`, idle, asked or stopped, leaves the act whole, and no
command keeps `boom host` up while it waits on a person.

The act stays valid where the store moves while the person signs: it
names what was fixed when it was signed, and `write_told` and
`write_act` sign again where the person signed another act meanwhile
(`a-signed-act-links-only-what-is-fixed-when-it-is-signed`).

Options not taken:

- **An open connection counts as an ask**, as `sluice host` counts it.
  This fixes the idle end alone. An `end` from a command of another
  version, the end on deneb, still closes the connection. A person who
  never touches the key keeps `boom host` up with no bound.
- **`boom host` defers an `end` until its connections close.** The
  command of another version then waits for the person's touch, and a
  bound on the wait breaks a slow touch again.
- **The command asks again where its connection broke.** This hides the
  end of `boom host` behind a retry of a failed write.
- **A longer idle.** It does not touch an asked end, and a slower touch
  breaks again.

### 2. A command that holds the store alone holds it on

`Store::sign` signs with no change where the command holds the store
alone. No other process ends that hold, and the reads of other
commands go through it on `reads.sock`.
