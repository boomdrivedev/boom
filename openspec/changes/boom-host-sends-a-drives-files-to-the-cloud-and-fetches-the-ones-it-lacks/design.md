## Context

See proposal.md, "Why". The code at the bolt's head:

- `boom host` (`crates/boom/src/host.rs`) opens the store of each drive
  that an ask names through `weir-resident`. Where a `host.toml` of
  flume's accounts names the drive, `Accounts::attached` gives the
  opening an `Attached`: the `host.toml`'s path and an `AttachedTokens`
  that asks weir-attach's `sync_token` on the host's key. The store's
  sync then pushes each committed event to the drive's object.
- `Host::commit` refuses an event that lists a file that `files.sqlite`
  does not keep, then commits the events at the command's base.
  LiveStore's leader pushes them once they are committed. A write to a
  drive that a `host.toml` names always commits through `boom host`,
  which it starts where none answers.
- `boom host` ends once no ask has come for ten minutes and no store
  holds an event that waits to sync. `serve_while` looks each second.
  A store's leader gives its sync state, whose `pending` holds each
  event that waits to push, with its name and its arguments, so with
  its `files`.
- `files.rs` keeps each file by its fingerprint and reads it back
  checked against it.
- boom pins weir at `d6e4094`. weir's `dda81e6` holds `file_uploads`,
  which asks `POST /host/v1/file-uploads` on a store's sync token for at
  most `FILES_PER_ASK`, 64, files, and answers each file as held or with
  an `Upload`: its URL, its two headers, `content-length` and
  `x-amz-checksum-sha256`, and its end, the token's end. weir sends no
  file's bytes and makes no request to an upload's URL; its caller puts
  the file. At `dda81e6`, weir names the calls' words `CallLabels`,
  where boom's pin names them `Words`; a store's sync whose token the
  cloud refuses asks for no token until the store is opened again; and
  weir names LiveStore's crates at `fc59cee`, as boom does.
- From `50be9c3` on, weir refuses a schema's whole number that has no
  maximum, and boom's schema `v1` holds 23 such numbers. So boom takes
  weir at `dda81e6`, and no later revision.
- The cloud's `BoomStore` takes a pushed event only once R2 holds each
  file that it lists, at its size and with its SHA-256, and refuses the
  batch whole otherwise. The upload's URL signs the size and the
  checksum, so R2 refuses other bytes. The family's design for a
  refused push: the copy keeps the events, sends them again with
  backoff, and they sync once the cause is fixed.

This design keeps these claims:

- `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`: an
  event lists its files; the drive's Boom store takes an event only
  once R2 holds each file that its entry names.
- `a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`:
  the bytes that boom host sends come from `files.sqlite`, checked
  against the fingerprint.
- `files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host`: a file's
  bytes go from the host to R2 by the presigned URL alone, never
  through the Worker, an object or a socket.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive`: only
  a drive that a `host.toml` names sends files; the token is the
  store's sync token.
- `a-refused-push-waits-on-its-copy-and-is-shown`: a push that the
  object refuses before the files reach R2 waits on the copy and goes
  through once they do. Its line "each tool checks before it commits an
  event what the object checks" is why boom host sends before it
  commits.
- `boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`:
  boom host alone sends, since each write to a drive of the cloud goes
  through it.
- `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins` and
  `weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy`:
  boom reaches the Worker only through weir-attach.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`:
  LiveStore's crates stay at the revision that weir names at `dda81e6`.
- `no-record-of-weirs-holds-a-secret` (weir's), held here by boom too:
  no answer, failure or line of boom's holds an upload's URL or a sync
  token.
- `logic-is-tested-as-units-and-few-tests-run-the-binary` and
  `a-fake-is-proved-by-its-seams-suite-alone`: the sends are proved on
  `Host`, `host::run` and `cli::run` against a stand-in of the cloud's
  HTTP, as weir proves its calls, and no test runs the binary.

The control plane: boom reaches the cloud's Worker through one
interface, weir-attach's calls (`sync_token`, `file_uploads`), and R2
only at the URL that the Worker gives. No code of boom's names a path
of the Worker. The claim that the config names for this,
`the-control-plane-is-reached-through-one-interface`, binds boomdrive's
runner and has no accepted version; this design holds its point for
boom through weir-attach.

## Goals / Non-Goals

**Goals:**

- Each event of a drive of the cloud reaches the object after R2 holds
  its files, where the cloud answers at the commit.
- A commit on a machine that cannot reach the cloud answers as fast as
  one with no cloud, give or take one failed connection.
- Each file of each event that waits to push reaches R2 once the cloud
  answers, with no command, whether its commit's send stopped or
  `boom host` was down.

**Non-Goals:**

- Fetching a file that the machine lacks. No call gives a host a
  download yet: the cloud's one download takes a member's session.
  The cloud and weir add a host's download, and boom fetches by it, in
  changes of their own.
- Opening, at start, each store that a `host.toml` names. `boom host`
  opens a store at its first ask, as now; an event that waits in a
  store that no ask opens waits until one does.
- Showing a refused push or a file not sent in a command's output or
  in a status. That is `a-refused-push-waits-on-its-copy-and-is-shown`'s
  work, with the store's sync state.
- A change to the schema, the events or the judge.

## Decisions

### 1. boom host sends a commit's files before it commits

`Host::commit`, after its checks of the base and of `files.sqlite` and
before `OpenStore::commit`, sends the files that the events list where
the drive's store has the cloud as its backend. It reads each file's
size from `files.sqlite`, drops each fingerprint that boom host has
sent since it started, cuts the rest into asks of `FILES_PER_ASK`,
asks weir's `file_uploads` for each, and puts each file that the cloud
does not hold. A file answered held, or put with a 2xx answer, is
added to the drive's set of files sent.

Sending before the commit, not after, is what keeps a push from
reaching the object before its files: LiveStore pushes a committed
event at once, and weir-resident gives a tool no hold on a push.

- Not taken: commit first and send after. The push races the send, and
  the object refuses and records most first pushes of an event with a
  file.
- Not taken: a hook in weir-resident that holds a store's push until
  its tool says the push may go. It changes weir and LiveStore's client
  for what one order of two calls in boom does.

### 2. A commit's sends are bounded, and a failure goes on to the commit

The sends of one commit run within 15 seconds, under
`tokio::time::timeout`, and stop at the first failure: the token's ask,
the uploads' ask, the read of a file, or a put. Then `Host::commit`
commits the events, and its answer is the same as where each file was
sent. A command waits 30 seconds for an answer of `boom host`, so 15
seconds leaves the commit itself room.

A drive's last failure is kept with its time. A commit within a minute
of it sends nothing, so a machine that cannot reach the cloud pays for
one failed connection a minute, not one for each commit.

- Not taken: refuse the commit where the files cannot be sent. A
  machine with no network could then write nothing to a drive of the
  cloud, which `a-store-syncs-with-its-object-while-host-toml-names-its-drive`
  never asks.
- Not taken: no bound. weir's token call tries up to five times, each
  within 30 seconds, so the command's wait could end before the
  answer.

### 3. boom host sends the files of each event that waits to push

`serve_while` looks each second already. At each look, for each store
with the cloud as its backend, boom host reads its leader's
`pending`, takes the fingerprints of each event's `files` that are not
in the drive's set of files sent, and, where the drive's last failure
is a minute old or more and no send of the drive runs, spawns a send
of them on the host's task tracker, under the host's stop. The send
does what a commit's send does, with no bound of 15 seconds, and
records its success or its failure for the drive when it ends.

The set of files sent and the last failure live in memory, for the run
of `boom host`. A new run asks the cloud again for each file of each
event that waits, and the cloud answers held for each that R2 holds,
so nothing is put twice.

- Not taken: a table of files sent in `files.sqlite`. The cloud's
  answer says which files R2 holds, and an ask of 64 files costs one
  call, so a kept list adds state that can drift from R2.
- Not taken: backon's backoff. One try a minute bounds the calls of a
  machine that cannot reach the cloud, and the push, which LiveStore
  sends again with its own backoff, goes through at the next push
  after the files reach R2.

### 4. A refused token holds the drive's sends for an hour

boom host keeps, for each drive, the `Attached` that it gave the
store's opening, and asks its `tokens` for a sync token of the store
`boom_<drive>`, passing the token it holds, which weir gives back until
five minutes before its end. Where the cloud refuses the ask (a
`CallError::Call` whose failure is `Failure::Refused`), boom host
records the refusal's time and asks the cloud nothing for that drive's
sends for one hour. A token that `file_uploads` finds refused is
dropped, so the next send asks for a new one.

At `dda81e6`, a store's sync whose token the cloud refuses asks for no
token until the store is opened again. weir's revisions from `af98636`
on keep the refusal for an hour, `REFUSAL_KEPT_FOR`. boom's sends hold
a refusal for one hour, a constant of `host.rs`, whatever weir's
revision.

- Not taken: stop the drive's sends until `boom host` ends, as the sync
  at `dda81e6` does. A host that the cloud admits again would send no
  file until the next run of `boom host`, and an event that waits to
  sync keeps that run from ending.

### 5. boom puts a file's bytes with reqwest, at weir's release

`crates/boom/src/send.rs` puts a file: a `PUT` of its bytes to the
upload's URL, with the upload's two headers, by reqwest at the release
that weir-attach takes, on rustls with ring and webpki's roots, as
weir's calls are configured, so the build holds one copy of each. One
try, within weir-bounded's `TRY_FOR`; a send that fails is tried again
by decision 3. A 2xx answer is a put; any other fails the send, its
words naming the fingerprint and the status, and never the URL.

weir leaves the put to its caller, since weir sends no file's bytes.
No other tool of the family puts a file yet. Where a second tool comes
to put one, the put moves to one owner in weir, the way the family
reconciles one thing that two tools do.

### 6. The tests stand in for the cloud on 127.0.0.1

`crates/boom/src/tests/cloud.rs` serves, on 127.0.0.1 on a thread, the
three requests that the sends make: `POST /host/v1/sync-token`, which
answers a token of the store asked; `POST /host/v1/file-uploads`, which
answers each file as the test sets it, held, an upload whose URL is the
stand-in's own `PUT /r2/<fingerprint>`, a failure or no answer; and
that `PUT`, which keeps the bytes and the headers of each put. It
answers each body in the form of weir's schema of calls, as weir's own
stand-in of the Worker does. It answers the store's `/sync` with 404,
so each event waits to push. The test's key store, in memory, keeps a
host key that `HostKey::make` makes, under the `KeyName` of the
`host.toml`, since the token's ask signs.

The three waits, the bound of a commit's sends, the minute between
sends and the hour of a refused token, are fields of `Host`, which
`Host::new` sets to 15 seconds, a minute and an hour, and
which a test sets to a second or two. The tests run on tokio's real
clock: a paused clock runs ahead while the runtime waits on the
stand-in's socket, so each try's limit would pass at once. "A file
that the cloud does not hold" and "A cloud that refuses every
connection" run `boom propose --drive <id>` through `cli::run`, against
a `boom host` served on a thread of the test with its keys in memory,
as `Serving` serves one; the others drive `Host` and `serve_while`.
The stand-in on 127.0.0.1 is the one network that the crate's own
tests touch, and `tests/mod.rs` says so.

This design proposes decisions 1 to 3 to Boom as one claim,
`boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits`.

## Risks / Trade-offs

- [A push goes before a file reaches R2, where the commit's send
  stopped and the cloud answers again before boom host's next look] →
  the object refuses the push and records it once, the copy keeps the
  event, and the push goes through after the next send, within a
  minute (`a-refused-push-waits-on-its-copy-and-is-shown`).
- [Tests on a real clock are slower and can be flaky] → each wait is a
  field that a test sets to a second or two, and a test waits for what
  the stand-in records, up to a bound, rather than for a fixed time.
- [An upload's URL ends while the bytes travel] → the put fails, and
  the next send asks again on a fresh token. A token lasts fifteen
  minutes, and a file of Boom is a few hundred kilobytes.
- [A file that `files.sqlite` keeps no longer matches its fingerprint]
  → the read refuses it, the send fails, and the event's push waits.
  The copy shows the refusal by the store's sync state.
- [A drive with many waiting files, such as a ledger just imported] →
  each send asks 64 files at a time and puts them one after another;
  the next look starts no second send for the drive while one runs.

## Migration Plan

None. A machine with no `host.toml` that names a drive sends nothing.
On an attached machine, the first `boom host` of this release sends
the files of each event that waits to push once its store is opened.
Rolling back is a release without the sends, under which those events
wait again.
