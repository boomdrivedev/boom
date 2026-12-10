## Why

On 2026-12-10 deneb's `boom host` lost its sync with the drive's object
between 04:48Z and 05:04Z and never held it again: each half minute it
opened a connection to the cloud that was gone within a second, and the
events that it committed after entry 3990 waited on the host for hours
while the cloud's rail showed none of them. Nobody could see why. A
command starts `boom host` with its standard output and its standard
error on `/dev/null`, and `boom host` says nothing of its work, so the
store's sync health, which weir keeps in memory, reached no person and
no file.

The other residents of the family say their work: flume host writes
lines on its standard error, which its service manager keeps in
`~/Library/Logs/flume-host.log`, each line about the cloud starting with
its time in UTC
(`each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time`);
sluice's host process, which a command starts, writes `host/log` in its
folder and keeps the one before as `log.1`. boom host takes both ways
rather than a third (`boom-host-says-its-work-in-host-log`, proposed).

## What Changes

- **boom host says its work.** On its standard error, one line at a
  time, each starting with its time in UTC to the second and
  `boom host:`: its start with boom's version and the folder, each store
  it opens with its backend, each change of a store's sync with the
  cloud, each failed send or fetch of a drive's files, and its end with
  why. Of a sync it says its connection made or lost, each failure in its
  own words with its time and how many events wait to push, and the
  cloud's refusal of its token and of its push, read from weir's sync
  health at each look, once a second.
- **A failure once an hour.** A failure in the same words is said again
  only once an hour has passed since it was last said, so a sync that
  fails each half minute writes two dozen lines a day.
- **The log of a started boom host.** A command that starts `boom host`
  gives it `host.log` in the folder of boom's stores, opened to append,
  as its standard output and standard error. Where no `boom host` holds
  the folder's lock and the log holds anything, the command first keeps
  it as `host.log.1`. A `boom host` that a person or a service manager
  runs writes where that runner points its standard error.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: boom host says its work in its log, a failure once an
  hour, and a command gives the boom host it starts its log.

## Impact

- `crates/boom/src/host_log.rs`, new: the lines, what changed in a
  store's sync, and the log that a command gives the host it starts.
- `crates/boom/src/host.rs`: boom host says its start, its stores, its
  sync, its sends and fetches and its end; `start_process_of` gives the
  process its log.
- `crates/boom/Cargo.toml`: `time`, at the version weir's workspace
  takes, to write each line's time.
- `README.md` and `CLAUDE.md`: where boom host's log is.
