# Design

## Context

See proposal.md, "Why". The tree as it stands:

- `boom host` (`crates/boom/src/host.rs`) keeps a `Sender` for each
  drive whose store has the cloud as its backend: the store's id, the
  `Attached` it gave the opening, the drive's `Files`, and what its
  sends keep in memory, the sync token it holds, the files sent, the
  time of the last failed send, the time of the cloud's last refusal of
  a token, and whether a send of the events that wait runs.
  `serve_while` looks each second and, where it can take the host's
  lock, calls `send_waiting`, which spawns a send on the host's task
  tracker under its stop. `Waits` holds the bound of a commit's sends,
  the wait between sends (a minute) and the hold of a refused token (an
  hour), which a test sets shorter.
- The store's table `files` holds the fingerprint and size of each file
  that an event lists, where the event's `files` are those that its
  entry names first (`crates/judge/src/tables.rs`). `files.sqlite`
  (`crates/boom/src/files.rs`) keeps the bytes; `Files::keep` keys each
  file by the SHA-256 of its bytes, and `Files::bytes` checks them when
  it reads. An older boom's event carries its blobs, which the table
  `blobs` holds, and lists no file.
- `crates/boom/src/send.rs` puts a file by its upload's URL with
  reqwest at weir-attach's release, on rustls with ring and webpki's
  roots, one try within weir-bounded's `TRY_FOR`, with words that never
  hold the URL.
- boom pins weir at `dda81e6`. weir's main, `7660469`, holds
  `weir_attach::file_downloads(path, token, files, halt)`: on a store's
  sync token it asks `POST /host/v1/file-downloads` for at most
  `FILES_PER_ASK`, 64, files, and answers each file asked, in order, as
  `FileDownload::Download`, with its URL and its end, or
  `FileDownload::NotHeld`. weir fetches no file's bytes; no debug form
  shows a URL, and `Download::url` is the one way to read it.
- Between `dda81e6` and `7660469`, weir-resident checks each event of a
  commit before LiveStore takes it, against the store as the cloud
  speaks it, `check::Spoken`: its size within one message of the sync,
  its version among those spoken and held by the store's check, and its
  maker. `Opening::new` and `Kit::store` take the `Spoken`, and
  `OpenStore::commit` refuses a commit whole with `CommitError::Unfit`.
  The Rust that weir-schema writes for a store gains `VERSIONS`,
  `NAMES`, `check` and an `Event` of every version, and calls the crate
  `weir-instance`, which takes `jsonschema` with no default feature and
  `serde_json`. `Backend::Cloud` names its host. LiveStore's crates stay
  at `fc59cee`.
- The cloud speaks version 1 of boom's store (`stores/boom/pin.json` of
  boomdrive-cloud), whose events name no maker, since a person's
  authority is the signature in `signed`
  (`src/boom-store/definition.ts`). Its `BoomStore` takes a pushed event
  only once R2 holds each file that the event lists, so each event that
  a machine pulls lists files that R2 holds. Its `file-downloads` call
  answers a held file with a presigned GET that ends with the sync
  token, and refuses a token not of the store, `token`, and a store
  whose events list no file, `store`.

This design keeps these claims:

- `booms-event-holds-the-signed-part-as-written-and-its-new-blobs@ac07d69d22bc`:
  a copy gets a file that it lacks by its fingerprint, and checks the
  bytes against the fingerprint.
- `a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder@bdbed679f1a2`:
  `files.sqlite` is the home of each file on the machine; where a
  `host.toml` attaches a drive, boom host fetches a file that the
  machine lacks and checks its bytes; until then the page answers 404
  for the image. No commit waits on the cloud, and a fetch holds none.
- `files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host@120fff8ac52a`,
  the cloud's: a file's bytes come from R2 by the presigned URL alone,
  never through the Worker, an object or a socket.
- `boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits`
  (proposed): the fetches keep the sends' token, their hold of a
  refused token, their wait of a minute and their tasks.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`:
  only a drive that a `host.toml` names fetches; the token is the
  store's sync token.
- `boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers@8b9ffcec7108`:
  boom host alone syncs a store, so it alone holds events whose files
  the machine lacks, and it alone fetches.
- `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`
  and `weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`:
  boom asks for downloads only through weir-attach.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`:
  LiveStore's crates stay at the revision that weir names at `7660469`.
- `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`,
  `an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`
  and weir's `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`
  (proposed): boom gives the store as the cloud speaks it at each
  opening.
- `booms-judge-crate-takes-no-sqlite-runtime-or-network` (proposed):
  `weir-instance` takes neither SQLite, a runtime nor a network client.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`, weir's, held here by
  boom too: no answer, failure or line of boom's holds a download's URL
  or a sync token.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`: the
  fetches are proved on `Host` and `serve_while` against the stand-in of
  the cloud on 127.0.0.1, and no test runs the binary.

The control plane: boom reaches the cloud's Worker through one
interface, weir-attach's calls (`sync_token`, `file_uploads`,
`file_downloads`), and R2 only at the URLs that the Worker gives. No
code of boom's names a path of the Worker. The claim that the config
names for this, `the-control-plane-is-reached-through-one-interface`,
binds boomdrive's runner and has no accepted version; this design holds
its point for boom through weir-attach.

## Goals / Non-Goals

**Goals:**

- Each machine on a drive of the cloud keeps each file that its store
  lists, within a few seconds of the event's pull, while boom host runs
  and the cloud answers.
- No file that `files.sqlite` keeps differs from its fingerprint, and
  no download's bytes past the file's size reach memory.
- A command through boom host answers as fast while a fetch runs as
  while none does.

**Non-Goals:**

- Starting boom host, or keeping it up, to fetch. boom host starts on a
  write to a drive of the cloud and ends when idle, as now; a file not
  fetched before it ends is fetched at the next run's first look.
- Fetching a file when a reader asks for it. `boom page` and
  `boom show --artifact` read `files.sqlite` and answer as now where it
  lacks the file.
- Fetching an older boom's blob. Its event carries it.
- Showing a file that a drive lacks in a command's output or a status.
- A change to the schema, the events, the judge's reading, weir or the
  cloud.

## Decisions

### 1. boom takes weir at `7660469`, and gives its store as the cloud speaks it

`crates/boom/Cargo.toml` names `weir-resident`, `weir-attach`,
`weir-bounded` and `weir-schema` at `7660469`, and
`crates/judge/Cargo.toml` takes `weir-instance` there, since the Rust
that weir writes from `schema/` now calls it. `crates/judge/src/events/`
is what weir-schema at `7660469` writes, which
`tests::events::the_generated_rust_is_what_weir_writes` holds. The
judge's other code reads the generated structs as before.

`crates/boom/src/ledger.rs` gives `SPOKEN`, beside `schema()`: the
versions `[1]`, the version that the cloud's pin of boom's schema marks
spoken; the `check` that weir writes; and no maker, as the cloud's
definition of boom's store names none. Each `Opening` of boom's store,
in `host.rs` and in `store.rs`'s opening alone, and each `Kit::store` of
the tests, gives it. `versions` names the cloud's pin and not the
generated `VERSIONS`, since a schema may hold a version that the cloud
does not speak yet.

boom checks each event against its schema before it commits it, and a
body is 256 KiB or less, so weir's check refuses no event that boom
writes. Where it does, the commit is refused, alone and through boom
host, with weir's words, and the store holds none of its events.

- Not taken: stay at `dda81e6` and fetch by a request of boom's own to
  the Worker. It names a path of the Worker outside weir's schema of
  calls, against `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins`.
- Not taken: a revision of weir that holds `file_downloads` without the
  check of a commit. weir lands on its main alone, and the call came
  after the check there.

### 2. What a drive lacks is the table `files` less `files.sqlite`

boom host reads `SELECT fingerprint, size FROM files` from the store's
tables, and `Files::unkept` gives those of them that `files.sqlite`
does not keep, by one connection. It looks at the first look after the
store opens, at each look where the store's last event is not the one
of its last look for files, and at the first look a minute after a
fetch that left a file lacking. A look between those reads nothing.

The table holds each listed file once, with its size, and only where
the judge found the event's `files` to be those that its entry names
first, so boom host fetches nothing that an event lists falsely.

- Not taken: the `files` of each event, read from the log or from each
  pull. The table already holds them once and checked, as the
  materializer wrote them.
- Not taken: a look each second at every row. The table changes only
  with a new event.

### 3. A fetch runs on boom host's tasks, beside the drive's sends

`Sender` becomes `Cloud`, what boom host holds for one drive of the
cloud: the sends' state as now, and the fetches' own: whether a fetch
runs, the time of the last fetch that left a file lacking, and the
store's last event at its last look for files. The sync token and the
time of the cloud's last refusal of a token are the drive's, so a token
that the cloud refuses for a send holds the fetches for the hour, and
the other way.

At each look of `serve_while`, beside `send_waiting`, `fetch_lacking`
finds, for each drive of the cloud where no fetch runs and no refusal
holds, the files that it lacks, and spawns a fetch of them on the
host's tasks under its stop, holding the drive's `Cloud` and not the
host. The fetch asks `file_downloads` for them `FILES_PER_ASK` at a
time, gets each download (decision 4), and keeps each whose bytes match
(decision 5). It goes on past a file not held and past bytes that do
not match, and stops at the first failed ask or get. Where it ends with
a file it did not keep, it records the time, and the drive fetches
nothing for `Waits::between`. A token that `file_downloads` finds
refused is dropped, as a send drops it.

- Not taken: a fetch under the host's lock, as a commit's sends are. A
  fetch may wait on the cloud for long, and each command of the host
  would wait with it.
- Not taken: the fetch's failure held with the sends' failure. A file
  that R2 does not hold would then stop a commit's sends for a minute.

### 4. boom gets a file's bytes with reqwest, as it puts them

A new `crates/boom/src/fetch.rs` gets a file: a `GET` of its download's
URL, with the client of `send.rs`, which it shares, one try within
weir-bounded's `TRY_FOR`, ended at once by its halt. A 2xx answer gives
the bytes. It reads the body a part at a time and fails once it passes
the file's size, so it holds no more than the size and one part. Any
other answer, or none, fails it, with words that name the fingerprint
and the status or the failure, and never the URL, by `send.rs`'s words
for a failure, which it shares too.

weir leaves the get to its caller, as it leaves the put. boom is still
the one tool that moves a file's bytes. Where a second tool comes to
get or put one, the transfer moves to one owner in weir.

### 5. boom keeps a fetched file only once its bytes match

A fetched file is kept with `Files::keep` only where its length is the
size that the table lists and its SHA-256 is its fingerprint. Bytes
that do not match are dropped, and the file stays lacking, so the next
fetch, a minute later, asks again.

This design proposes decisions 2 to 5 to Boom as one claim,
`boom-host-fetches-each-file-that-a-drive-lacks-and-keeps-it-once-its-bytes-match`.

### 6. The tests stand in for the cloud's downloads and R2's get

`crates/boom/src/tests/cloud.rs` also serves `POST
/host/v1/file-downloads`, which answers each file as the test sets it,
held with a download to the stand-in's own `GET /r2/<fingerprint>`, not
held, a failure, a refused token or no answer, and that `GET`, which
answers the bytes the test sets for the fingerprint, or never answers.
It records each ask for downloads and each get.

A test makes the store of a machine that pulled another's event: it
commits the event with its file kept, then takes the file out of
`files.sqlite`, so the table lists a file that the machine lacks. The
tests drive `Host` and `serve_while` with `Waits` of a second or two,
on tokio's real clock, as `tests::sends` does, in a new
`crates/boom/src/tests/fetches.rs`, one module for each requirement of
the delta. `tests::fetch` proves the get alone: its bytes, its limit of
the size, and words of a refused get that hold no part of its URL.

## Risks / Trade-offs

- [A file that R2 never got or lost] → the cloud answers it not held,
  boom host asks again each minute while it runs, and the page answers
  404 for it, as before this change.
- [A download's URL ends before the get] → R2 refuses the get, the
  fetch fails, and the next one asks on a fresh token. A token lasts
  fifteen minutes and weir renews it five minutes before its end.
- [A large file] → a get holds at most its size and one part, within
  `TRY_FOR`. Boom's files are images of 1 MiB or less and kept files of
  a few hundred kilobytes.
- [A store of many files] → boom host reads the table and
  `files.sqlite` once for each new event, not each second, and fetches
  64 files to an ask, one get after another.
- [The fetch and a command keep the same file at once] →
  `files.sqlite` is in write-ahead mode and keeps a fingerprint once,
  so the second keep changes nothing.
- [weir's commit check refuses an event that boom writes] → boom holds
  each event to its schema first and each body to 256 KiB, so no event
  of boom's nears the cap of a message; the refusal names the event and
  why, and nothing is committed.

## Migration Plan

None. A machine with no `host.toml` that names a drive fetches nothing.
On an attached machine, the first `boom host` of this release fetches
each file that its store lists and the machine lacks, once the store is
opened. Rolling back is a release without the fetches, under which the
files stay lacking, as before.
