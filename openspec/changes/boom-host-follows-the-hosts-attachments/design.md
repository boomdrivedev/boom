## Context

weir-resident decides a store's backend when the store opens, and keeps
it while the store stays open. Its token source reads `host.toml` at
each ask. A tool that holds a store across a change of `host.toml`
therefore syncs at the old address with tokens of the new cloud, unless
the tool opens the store again. flume host's lead does that at each run
(`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`),
and sluice does it at each call on a drive's store. `boom host` held
each store from its first ask to its end.

## Decisions

- **The rule is flume host's.** A store holds while the `host.toml` it
  opened with is the first that reads and names its drive, and the
  backend that the file gives is the store's. Otherwise `boom host`
  shuts the store and opens it again
  (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`,
  `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`).
- **At each look.** `boom host` already looks once a second for the
  sends and fetches of each drive. The look reads the accounts folder,
  a few small files. A command's ask opens no store again, so a read or
  a commit never waits on a reopening.
- **A file that does not read moves no store**, as in flume host: an
  attach that writes `host.toml` never closes the sync for a moment.
  sluice shuts the store there instead. The two differ, and boom takes
  flume host's, which keeps the events moving.
- **One owner.** sluice's own note says that this check moves into
  weir-resident once two tools meet the need, as one owner that each
  tool calls. Three tools now carry it, flume host, sluice and boom
  host, and millpond and timber open their stores through weir-resident
  too. boom carries the check in `boom host` until weir-resident gives
  it, and the need is told to the drive's ops.

## Risks / Trade-offs

- A reopening drops the drive's memory of the files it sent, so the
  next send asks the cloud again for each file of the events that wait.
  The cloud answers a file that it holds as held, and nothing is put
  twice.
