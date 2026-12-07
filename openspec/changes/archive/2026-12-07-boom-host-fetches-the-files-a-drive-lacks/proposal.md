# Proposal

## Why

No event of Boom carries a file. An event lists each file that its
entry names first, by its fingerprint and size, and a machine keeps the
file's bytes in `files.sqlite` in the store's folder
(`booms-event-holds-the-signed-part-as-written-and-its-new-blobs`,
`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`).
`boom host` sends each file of a drive of the cloud to R2 before it
commits the event that lists it
(`boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits`).
A second machine on the same drive then pulls the event and lacks the
file, so its `boom page` answers 404 for the image and its
`boom show --artifact` says that it does not keep the file, for good.

The cloud now gives a host a download of each file of its store that R2
holds, on the store's sync token, `POST /host/v1/file-downloads`, and
weir's `file_downloads` asks it (weir at `7660469`). A file goes from R2
to the host by a presigned URL
(`files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host`). Once boom
host gets each file that its store lists and the machine lacks, every
machine on a drive shows each image and writes each file that an entry
names.

## What Changes

- **boom host fetches each file that a drive lacks.** For each store
  that it holds whose backend is the cloud, `boom host` finds each file
  that the store's table `files` lists and `files.sqlite` does not keep.
  It asks the cloud for a download of each, on a sync token of the
  drive's store, 64 files at a time, and gets each file that the cloud
  holds by its download's URL, with no command.
- **It checks the bytes before it keeps them.** boom host keeps a
  fetched file in `files.sqlite` only once its bytes are the listed size
  and hash to its fingerprint. It reads no more than the listed size and
  one byte, and keeps nothing of bytes that do not match.
- **A fetch spends no command's time.** A fetch runs on boom host's
  tasks, apart from the commands, which boom host reads and commits as
  it does now while a fetch runs.
- **A fetch that leaves a file lacking waits a minute.** A file that the
  cloud does not hold, a failed ask or get, or bytes that do not match,
  end the drive's fetch, and boom host asks again a minute later. A
  refused sync token holds the drive's fetches for an hour, as it holds
  its sends.
- **No change without the cloud.** A drive that no `host.toml` names,
  the drive `local` among them, fetches nothing and makes no call.
- **weir at `7660469`.** boom takes `weir-resident`, `weir-attach`,
  `weir-bounded` and `weir-schema` at `7660469`, the revision of weir that
  holds `file_downloads`, and the judge takes `weir-instance` there, which
  the Rust that weir writes from boom's schema calls. Each opening of
  boom's store gives the store as the cloud speaks it: version 1, the
  check that weir writes, and no event that names its maker. LiveStore's
  crates stay at `fc59cee`, the revision that weir names there.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: boom host fetches each file that a store of the cloud
  lists and the machine lacks, checks its bytes before it keeps them,
  waits a minute after a fetch that leaves a file lacking, and fetches
  nothing for a drive with no cloud; a refused sync token holds a
  drive's fetches for an hour, as it holds its sends.

## Impact

- `Cargo.toml`, `crates/boom/Cargo.toml`, `crates/judge/Cargo.toml` and
  `Cargo.lock`: weir's crates at `7660469`, and `weir-instance` for the
  judge.
- `crates/judge/src/events/`: what weir's generator writes from
  `schema/` at `7660469`.
- `crates/boom/src/ledger.rs`, `store.rs` and `host.rs`: the store as
  the cloud speaks it, given at each opening, and a commit that weir
  refuses.
- `crates/boom/src/host.rs`: the fetches of each drive of the cloud,
  beside its sends.
- `crates/boom/src/send.rs`, its client and its words shared with a new
  `crates/boom/src/fetch.rs`, the get of a file's bytes by its
  download's URL; `crates/boom/src/files.rs`, the files of a list that
  the machine does not keep.
- `crates/boom/src/tests/`: the stand-in of the cloud answers the ask
  for downloads and serves R2's get, and a new `fetches.rs`.
- `README.md` and `CLAUDE.md`: boom host fetches the files that a drive
  lacks.
- No change to the schema, the events, the judge's reading or a
  command's output. The cloud and weir are unchanged.
