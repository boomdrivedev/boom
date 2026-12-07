# Verify

The change `boom-host-fetches-the-files-a-drive-lacks`, on
`change/boom-host-fetches-the-files-a-drive-lacks` at `afa268e`, which
holds its base, `bolt/a-machine-fetches-a-drives-boom-files-from-the-cloud`
at `32d66d9`.

**Outcome: the whole checks pass, OpenSpec's checks pass, and the code
meets each requirement and scenario of the delta spec. The change is
archived.**

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`sluice exec main -- moon run :#check-fast`. Every task tagged
`check-static`, which the gate of a bolt and of main requires, is
tagged `check-fast` too, so the layer holds each project's format, lint
and typecheck and its tests. The run exited 0:

```
Tasks: 31 completed (18 cached)
 Time: 3m 49s 862ms
```

Thirteen tasks ran: `boom:format`, `boom:lint`, `boom:typecheck`,
`boom:test`, `judge:typecheck`, `judge:test`, `claude-code:test`,
`nix:typecheck`, `root:format`, `root:toolchain`, `root:terms`,
`root:changes` and `site:install`. Eighteen replayed from moon's cache,
each a pass at the same inputs: `judge:format`, `judge:lint`,
`claude-code:format`, `claude-code:lint`, `claude-code:typecheck`,
`models:typecheck`, `nix:lint`, `nix:test`, `root:specs`,
`root:changes-cases`, `root:versions`, `root:release`,
`root:marketplace`, `site:format`, `site:lint`, `site:typecheck`,
`site:test` and `site:build`.

- `boom:lint`: clippy with `-D warnings` passes on the crate's library
  and its tests, with `Way::Alone(Box<Alone>)` (task 1.3).
- `boom:test`: the crate's tests, `897 passed; 0 failed; 1 ignored`,
  and the end-to-end tests, `18 passed; 0 failed`. The one ignored test
  is `tests::examples::write_examples`, which writes `examples/` and
  runs by hand. Each test of `tests::fetch` and `tests::fetches` passed,
  nineteen in all.
- `judge:test`: the crate's tests, `54 passed; 0 failed`, and the
  WebAssembly module in bun, `14 pass, 0 fail`.
- `claude-code:test`: "the session hook passes every case" and "the
  write hook passes every case".
- `root:specs`: `31 passed, 0 failed`.
- `root:changes`: `4 open, each valid under openspec validate --strict`.
- `root:changes-cases`, `nix:typecheck` and `nix:test`: `every case
  holds`.
- `root:terms`: `no store, so no term of boom is accepted, and nothing
  is checked`. The task found no store under sluice, so it checked no
  term.

## OpenSpec

- `openspec instructions apply --change
  boom-host-fetches-the-files-a-drive-lacks --json`: `"state":
  "all_done"`, `"total": 10, "complete": 10, "remaining": 0`, each task
  `"done": true`.
- `openspec validate boom-host-fetches-the-files-a-drive-lacks
  --strict`: `Change 'boom-host-fetches-the-files-a-drive-lacks' is
  valid`.

## The work against the delta spec

Each requirement of `specs/boom-host/spec.md` is met by the code, and
each scenario has a test of its name in `crates/boom/src/tests/fetches.rs`,
each of which passed in this run.

### boom host fetches each file that a drive lacks

`Host::fetch_lacking` (`crates/boom/src/host.rs`), called at each look
of `serve_while` beside `send_waiting`, reads `SELECT fingerprint, size
FROM files` for each drive in `clouds`, which holds only a drive whose
store's backend is the cloud and which a `host.toml` attaches. It reads
the table at the first look after the store opens and where the store's
last event has changed, gives the list to `Files::unkept`, and spawns
`Cloud::fetch` on the host's tasks under its stop. The fetch asks
`file_downloads` `FILES_PER_ASK` (64) at a time on the drive's sync
token and gets each download through `crate::fetch::get`.

- "A file that another machine made":
  `lacking::a_file_that_another_machine_made`, one ask and one get, and
  the image kept with no command.
- "A file that the machine keeps":
  `lacking::a_file_that_the_machine_keeps`, no ask and no get over
  three waits.
- "A file fetched once": `lacking::a_file_fetched_once`, no second ask
  once a later event lists the same file. `Files::unkept` gives nothing
  for a file that `files.sqlite` keeps.
- "More files than one ask for downloads":
  `lacking::more_files_than_one_ask_for_downloads`, asks of `[64, 1]`
  and each of the 65 kept.
- "A drive with no cloud fetches nothing":
  `lacking::a_drive_with_no_cloud_fetches_nothing`, no call to the cloud
  for the drive `local`.

### boom host keeps a fetched file only once its bytes match

`matches` keeps a file only where its length is the listed size and its
SHA-256 is its fingerprint. `fetch::get` reads the answer a part at a
time and fails once the bytes pass the size.

- "Bytes that do not hash to the fingerprint":
  `bytes::bytes_that_do_not_hash_to_the_fingerprint`, nothing under the
  fingerprint or under the bytes' own SHA-256.
- "More bytes than the file's size": `bytes::more_bytes_than_the_files_size`,
  10 MiB for a file of 5 bytes, nothing kept.

### A fetch that leaves a file lacking waits a minute

`Cloud::fetched` records the time where a fetch ended with a file not
kept or failed, and forgets the look, so `may_fetch` holds the drive
for `Waits::between` (`SEND_AGAIN_AFTER`, a minute), then the next look
reads the table again.

- "A file that the cloud does not hold":
  `waits::a_file_that_the_cloud_does_not_hold`, asks apart by the wait,
  no get.
- "A cloud that refuses every fetch":
  `waits::a_cloud_that_refuses_every_fetch`, asks apart by the wait.
  The test's cloud answers each ask for downloads 500, where the
  scenario names an origin that refuses every connection. The code
  takes both on one path: a failed token ask and a failed ask for
  downloads each end the fetch with an error, which sets the wait, and
  only the cloud's own refusal of a token, `Failure::Refused`, sets the
  hold of an hour. `tests::sends::a_failed_send::a_cloud_that_refuses_every_connection`
  passed at a refusing origin on the same `Cloud::token`.

### A fetch spends no command's time

A fetch holds the drive's `Cloud` and never the host's lock.

- "A read while a fetch waits": `apart::a_read_while_a_fetch_waits`,
  `boom query --drive d-1 --repository shop` and a commit answered
  while the get never answers.

### A refused token holds the fetches of its drive for an hour

The sends and the fetches of a drive share `Kept::token` and
`Kept::refused`; `Cloud::token` records the refusal, and `may_fetch`
holds the drive for `Waits::hold` (`REFUSAL_HELD_FOR`, an hour).

- "A refused token holds the fetches":
  `refused_token::a_refused_token_at_a_fetch_holds_the_fetches` and
  `refused_token::a_refused_token_at_a_send_holds_the_fetches`, no ask
  for downloads within the hold and one after it.

### Observation

`Host::fetch_lacking` records the store's last event as looked before
`Files::unkept` reads `files.sqlite`. Where that read fails, the drive
does not look again until a new event comes. No scenario covers a
failed read of `files.sqlite`.
