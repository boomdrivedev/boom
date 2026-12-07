## Why

No event of Boom carries a file. An event lists each file that its
entry names first, and a machine keeps the file in `files.sqlite` in
the store's folder
(`booms-event-holds-the-signed-part-as-written-and-its-new-blobs`,
`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`).
The drive's `BoomStore` in Boomdrive Cloud takes a pushed event only
once R2 holds each file that the event lists, and a file goes to R2 by
a presigned URL (`files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host`).
Today `boom host` sends no file. So the object refuses each push of an
event that lists a file, and the events behind it wait on the machine
for good (`a-refused-push-waits-on-its-copy-and-is-shown`).

The cloud now gives a host an upload for each file that R2 does not
hold, on the store's sync token: `POST /host/v1/file-uploads`, which
weir's `file_uploads` asks. Once boom host sends each file before the
event that lists it is pushed, a drive's entries reach the cloud with
their files.

## What Changes

- **boom host sends an entry's files before it commits the event.**
  For a drive that a `host.toml` names, `boom host` asks the cloud for
  an upload of each file that a commit's events list, on a sync token
  of the drive's boom store. It puts each file that R2 does not hold
  by its presigned URL, with the headers that the cloud gives, the
  bytes read from `files.sqlite`. Then it commits the events, so
  LiveStore pushes each event after its files are in R2.
- **A commit never waits on the cloud for long.** The sends of one
  commit stop after 15 seconds, and a send that fails stops them at
  once. boom host then commits the events and answers the command as
  it does now. Where the last send for a drive failed less than a
  minute before, a commit sends nothing.
- **boom host sends the files of each event that waits to push.**
  While an event of a store waits to push and lists a file that boom
  host has not sent, boom host sends it, and tries again each minute
  until the cloud holds it. This covers a commit whose sends stopped,
  and an event that waited while boom host was down. A push that the
  object refused meanwhile goes through once R2 holds the files.
- **A refused token waits an hour.** Where the cloud refuses the ask
  for a sync token, boom host asks for no token for that drive's
  sends for an hour.
- **No change without the cloud.** A machine with no `host.toml` that
  names the drive, and the drive `local`, send nothing and make no
  call, and keep their files as now.
- **weir at `dda81e6`.** boom takes `weir-resident`, `weir-attach` and
  `weir-schema` at `dda81e6`, the revision of weir that holds
  `file_uploads`, and names `CallLabels` where it named `Words`.
  LiveStore's crates stay at the revision that weir names there. weir's
  revisions from `50be9c3` on refuse a schema's whole number that has
  no maximum, which boom's schema `v1` holds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: boom host sends each file of a commit's events to the
  cloud before it commits them, within 15 seconds; sends the files of
  each event that waits to push, each minute until the cloud holds
  them; and sends nothing for a drive with no cloud.

## Impact

- `crates/boom/Cargo.toml` and `Cargo.lock`: `weir-resident`,
  `weir-attach` and `weir-schema` at weir's `dda81e6`; `weir-bounded` for a
  call's halt; `reqwest`, `rustls` and `webpki-roots` at the releases
  that weir-attach takes, so the build holds one copy of each.
- `crates/boom/src/host.rs`: `CallLabels` in place of `Words`; the
  `Attached` of each drive kept beside its store; the sends at a
  commit, and the sends of the events that wait to push.
- A new `crates/boom/src/send.rs`: the put of a file's bytes by its
  presigned URL.
- `crates/boom/src/tests/`: a stand-in of the cloud's calls and of
  R2's put on 127.0.0.1, and the tests of each scenario.
- `README.md` and `CLAUDE.md`: boom host sends a drive's files to the
  cloud.
- No change to the schema, the events, the judge or a command's
  output. The cloud and weir are unchanged.
