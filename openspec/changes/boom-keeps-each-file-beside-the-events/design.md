## Context

Each entry of Boom is one event of the drive's `boom` store
(`booms-ledger-is-the-drives-boom-store`). Its arguments hold the
signed part as one string, the signature, and `blobs`: each blob that
the entry names and that no event before it carries, in base64.
`Entry::blobs_named` gives what an entry names: a proposal's body, the
files of its origin and a narrative's images, and the files of a change
record. The materializer counts for nothing an entry that names a blob
that no event carries, and writes each carried blob into the table
`blobs`, from which every reader takes its bytes.

LiveStore's sync to Boomdrive Cloud carries at most 900 000 bytes in
one message. Boom refuses today an event whose arguments are more than
883 616 bytes (`EVENT_LIMIT`). A file in base64 is one third larger, so
an image of about 660 000 bytes fills an event.

The design ruled on 2026-12-06 that no event carries a file. The
accepted version of
`booms-event-holds-the-signed-part-as-written-and-its-new-blobs` still
has each blob in its event, and its newest draft has bodies alone in
`blobs`, each file listed in `files` and kept beside the store, with
the cloud reading an entry's files from `files`. This change builds
that newest draft, and the newest draft of
`a-narratives-images-are-blobs-signed-with-its-body`, both proposed to
the person. It withdraws
`boom-commits-no-event-larger-than-one-push-of-the-sync`, which no
person accepted.

The family: Boomdrive Cloud moves a file between its producer and R2 by
a presigned URL (`files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host`),
and the cloud's place for the drive's `boom` store reads `files` to
know which files an event needs. weir's resident opens a tool's store
and has no store of files, and no other tool of the family keeps files
on a machine, so boom keeps its own.

This design keeps these claims:

- `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`, at
  its newest draft: the four arguments, a body of 256 KiB or less, each
  file named by its fingerprint and listed in `files`, an event whose
  `files` differs counted for nothing, the files of a machine in boom's
  database.
- `a-narratives-images-are-blobs-signed-with-its-body`, at its newest
  draft: an image is a file named by its fingerprint, which the
  person's signature covers.
- `a-narratives-version-names-its-images`: the version names its
  images in `images`, and the event of the entry that names an image
  first lists it in `files`, at its newest draft.
- `an-entry-is-judged-by-the-rules-it-was-written-under` and
  `events-are-appended-never-changed`: each event that an older boom
  wrote still counts as it did.
- `views-computed-from-the-ledger`: the table `files` is made from the
  events, like every table.

## Goals / Non-Goals

**Goals:**

- No event carries a file, and no event is refused by its size.
- Each machine shows each file that it keeps: the page, `--artifact`,
  and a `blob:` image of a new version.
- Each event that an older boom wrote counts as it did.
- An old ledger with a large file moves whole into a store.

**Non-Goals:**

- Getting a file from R2 or from another copy. A copy that lacks a file
  answers that it does not keep it. The cloud's side of R2 is the
  cloud's.
- A new rule set. Where a file travels is the form of the event, not a
  rule of the entry, which names each file by its fingerprint either
  way.

## Decisions

### 1. An event carries bodies and lists files

`Event` holds `blobs`, the bodies, and `files`, a list of
`{fingerprint, size}`, or none for an older boom's event. Boom writes
`files` on each event, empty where the entry names no file first.
`Entry::bodies_named` gives the body of a proposal, and
`Entry::files_named` the files of its origin, its images and the files
of a change record, each once, in order.

The writer, `Store::append_at_base`, sorts the bytes that a command
gives by the entry: the bytes of a body that the store does not hold go
into `blobs`; the bytes of each file are kept. Each file that the entry
names and that neither the table `files`, the table `blobs` nor an
event before it in the commit names goes into `files`, with its size.
A file named first whose bytes the command did not give, and that the
machine does not keep, is refused.

Not taken: a file's bytes in an event of its own, which gives each
later entry a new number; the limit of an event, which refuses large
files.

### 2. The materializer checks what an event carries and lists

For an event with `files`, `Event::check` counts the entry for nothing,
before the materializer writes anything of it, where a blob is not the
body of the entry's version or is more than 262 144 bytes (256 KiB),
or where `files` lists a fingerprint twice or lists a file that the
entry does not name.

The materializer then compares `files` with the files that the entry
names and that no event before it names. Where they are the same, it
writes each listed file into the table `files`, its fingerprint and
size, whether or not the judge counts the entry, as it writes each
carried blob into `blobs`. After the judge, it counts for nothing an
entry whose `files` differs, and then an entry whose body neither its
event nor one before it carries, so the judge's reason comes first, as
before. An event with no `files` is an older boom's: the materializer
judges it as before, each blob that its entry names in its event or one
before it.

"Before it" for a file is the table `files` or the table `blobs`, since
an older boom's event carried files in `blobs`. This design proposes the
form of an event as what decides its rule as
`an-event-with-no-files-is-an-older-booms-and-carries-each-blob`.

Not taken: `files` required in the schema, which would count for
nothing every event that an older boom wrote; a check of a file's size
by the materializer, which has no bytes of the file.

### 3. A machine keeps its files in `files.sqlite` in the store's folder

`files.rs` keeps each file in a SQLite database of boom's own,
`stores/boom_<drive>/files.sqlite`, table `files (fingerprint TEXT
PRIMARY KEY, bytes BLOB)`, in write-ahead mode with a wait of 30
seconds for a lock. A command keeps each file before it commits the
event that lists it, whether it holds the store alone or commits
through `boom host`, which runs on the same machine and reads the same
folder. Before each commit, alone or in `boom host`, boom checks that
the database keeps each file that an event lists, and refuses
otherwise, so a machine's store never holds an event whose file it
lacks from its own writes.

A file read back is checked against its fingerprint. `Store::file`
reads the database, then the table `blobs` for a file that an older
boom's event carried. This design proposes the database as
`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`.

Not taken: a table of LiveStore's state, which LiveStore builds again
from the events, so a row that no event writes is lost; a file for each
blob on the disk, which gives a folder of many small files and no
transaction.

### 4. A body of 256 KiB or less

`entry::LARGEST_BODY` is 262 144. `write_naming` refuses a body that is
larger before a key signs, and `append_at_base` refuses it before a
commit, each naming its size. The largest body of the ledger is 60 222
bytes.

### 5. The readers of a file

`boom page`'s image route, `boom show --artifact` and `boom propose`'s
`blob:sha256-<hex>` image read through `Store::file`. Each reader of a
body stays on the table `blobs`.

### 6. The move of an old ledger

`ledger_file::events_of` gives each entry's event with the bodies that
it names first in `blobs` and its files in `files`, and the import keeps
each named file of the old ledger before its first batch. A file that
the old ledger does not keep is left out of `files`, so that entry
counts for nothing in the store as it did in the file, and the move
refuses as before.

### 7. The schema

`shared.schema.json` defines `files`, an array of `file`, each
`{fingerprint, size}` with `size` an integer of 0 or more. Each event's
file names `files` among its properties and not among its required
ones. `crates/boom/src/events/v1.rs` is written again by
`weir_schema::generate`, and the test of the generated Rust holds it.

## Risks / Trade-offs

- [A copy of the store that another machine synced lacks the files of
  that machine's entries.] → The entries count, since `files` names
  each one; the page answers 404 for such an image, and `--artifact`
  says that the machine does not keep the file. Getting a file from R2
  is the cloud's work and a later change of boom.
- [An older boom reads no new event: its schema has no `files`.] → Each
  new entry is of rule set 3 already, which an older boom does not
  judge. A machine runs one boom.
- [A file kept for an event that the store then refuses stays in the
  database.] → It is named by its fingerprint and is harmless; a later
  entry that names it uses it.
- [The table `files` changes the schema of LiveStore's tables.] →
  LiveStore builds the tables again from the events on the first open,
  as each change of a table does.

## Migration Plan

None of the data moves. Each event that an older boom wrote stays as it
is and counts as it did, its files read from the table `blobs`. Each new
event lists its files. A store moved from an old ledger again keeps its
files beside it.

## Open Questions

None.
