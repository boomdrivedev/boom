## Why

Each act of Boom is one event of the drive's `boom` store, and boom
puts each blob that an entry names first in its event, in base64: the
body of a version, a file of its origin, a narrative's image and each
file of a change record. LiveStore's sync to Boomdrive Cloud carries at
most 900 000 bytes in one message, so an event that carries a large
file never reaches another copy of the store. Boom refuses such an
event today, so an image of more than about 660 000 bytes, or a few
smaller ones, cannot be proposed at all, and an old ledger that keeps
a file of 683 532 bytes cannot move into a store.

The design ruled that a narrative's image, and every other file that an
entry names, is kept by its fingerprint beside the store and named by
its entry, and that no event carries it. An event carries only the
body of each version that its entry names first, of 256 KiB or less,
and lists the fingerprint and size of each file that its entry names
first (`booms-event-holds-the-signed-part-as-written-and-its-new-blobs`,
`a-narratives-images-are-blobs-signed-with-its-body`). In Boomdrive
Cloud the files go to R2 by the cloud's rule for files
(`files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host`). The
limit of an event goes.

## What Changes

- **An event carries bodies and lists files.** An event's arguments are
  `signed`, `signature`, `blobs` and `files`. `blobs` holds the body of
  each version that the entry names first, of 256 KiB or less. `files`
  holds the fingerprint and size of each file that the entry names
  first: a file of an origin, a narrative's image or a file of a change
  record. An event whose `files` differs from the files that its entry
  names first, or whose `blobs` holds anything but such a body, counts
  for nothing.
- **A machine keeps the files beside the store.** Boom keeps each file
  in its own database of the files in the store's folder,
  `stores/boom_<drive>/files.sqlite`, by its fingerprint, before it
  commits the event that lists it, alone or through `boom host`. A
  commit of an event that lists a file that the machine does not keep is
  refused.
- **An older boom's event.** An event with no `files` is one that an
  older boom wrote. It carries each blob that its entry names first, as
  before, and boom judges it so.
- **A body of 256 KiB or less.** Boom refuses a body larger than
  256 KiB, names its size, and appends nothing.
- **No limit of an event.** Boom no longer refuses an event by its
  size, and no longer takes LiveStore's sync crate for its limit.
- **Each reader of a file reads the machine's files.** `boom page`
  serves an image, `boom show --artifact` writes a file, and
  `boom propose` reads a `blob:sha256-<hex>` image, from the files that
  the machine keeps, and from the blobs of an older boom's events.
  `boom page` answers 404 for an image that the machine does not keep.
- **`boom import ledger`** keeps each file of the old ledger beside the
  store and lists it in the event of the first entry that names it, so
  a ledger with a large file moves whole.
- **BREAKING:** an older boom reads no event of this boom: its schema
  has no `files`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-events`: an event carries the bodies that its entry names
  first and lists its files; a machine keeps each file beside the store
  before it commits the event that lists it; an older boom's event
  carries each blob; no limit of an event's size.
- `narratives`: a narrative's images are kept beside the store, and
  the event of the entry that names an image first lists it.
- `narrative-page`: boom serves an image from the files that the
  machine keeps, and 404 where it keeps none.
- `record-log`: the scenarios of rule set 3 name an image that the
  event lists.
- `record-store`: a body is 256 KiB or less.
- `change-records`: a change's files are kept beside the store.
- `ledger-move`: a moved ledger's files are kept beside the store.

## Impact

- `schema/v1/`: each event has the argument `files`, and
  `shared.schema.json` defines `files` and `file`;
  `crates/boom/src/events/v1.rs` is what weir writes from it.
- `crates/boom`: a new `files.rs` (the machine's database of files),
  `entry.rs` (the event's `files`, the bodies and files that an entry
  names, the largest body), `store.rs` (what an event carries and lists,
  the table `files`, the check of an event, the files read back),
  `ledger.rs` (the table `files`), `host.rs` and `ledger_file.rs` (each
  file kept before a commit), `cli.rs` and `page.rs` (each file read
  from the machine's files, and no limit of an event), `Cargo.toml` (no
  `livestore-sync-cf`), and the tests in `crates/boom/src/tests/`.
- `plugins/claude-code/skills/writing-narratives/SKILL.md`: no limit of
  the images of one version beyond 1 MiB each.
- `README.md` and `CLAUDE.md`: a narrative's images and the other files
  kept beside the store, and no limit of an event.
- Boomdrive Cloud reads an entry's files from `files`, and gets each
  file into R2 under the drive. This change makes no change there.
