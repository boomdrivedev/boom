## Why

On deneb, on 2026-12-12 at 01:24:09Z, the person ran
`boom accept` of two versions. The key asked for the person's presence,
the person touched it, and boom printed
`boom: not run: boom host did not answer: Broken pipe (os error 32)` at
01:24:33Z. Nothing was accepted. The same accept, run again at
01:26:03Z, wrote entry 4372.

A signed act opens the store, reads through `boom host`, and keeps that
connection while the person's key signs. The commit after the key is
the next ask on the same connection. Where `boom host` ends while the
key signs, that ask's write fails with a broken pipe. `boom host` ends
for several causes: no ask for 10 minutes, an `end` from a command of
another version, `boom verify`, and a stop
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).

The accept took 24 seconds, and each ask resets the 10 minutes, so the
idle end did not end that host. Three Claude Code sessions on deneb run
the hooks of boom 0.37.0, while `boom` and `boom host` are 0.39.0. A
hook of another version asks `boom host` to end each time it runs.
deneb's `boom host` is 0.39.0, which writes no `host.log`, so no line
names the command that ended the host at 01:24.

## What Changes

- **A command lets go of `boom host` while a person's key signs.** Before
  the key asks for the person, a command closes its connection to
  `boom host`, or to the command that holds the store alone. Once the
  key has signed, it opens the store again as a write opens it, and
  commits at the base that it then reads.
- A command that holds the store alone holds it on while the key signs.
- `boom host` keeps its end: it ends once no ask has come for 10
  minutes and no event waits to sync, when a command asks it to end, and
  when it is stopped.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: a command holds no connection to `boom host` while a
  person's key signs.

## Impact

- `crates/boom/src/host.rs`: `Client::let_go` and `Hosted::let_go`
  close a command's connection.
- `crates/boom/src/store.rs`: `Store::sign` has a person's key sign
  with no connection open, and opens the store again after it.
- `crates/boom/src/cli.rs` and `crates/boom/src/page.rs`: each act that
  a person's key signs on an open store signs through `Store::sign`.
- `crates/boom/src/tests/host.rs`: one test for each scenario of the
  delta spec.
- `README.md` and `CLAUDE.md`: a command closes its connection to
  `boom host` while a person's key signs.

No dependency, part of the repository, file type or version of the
store's schema is added.
