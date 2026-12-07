# Verify

The change `boom-host-fetches-the-files-a-drive-lacks`, on
`change/boom-host-fetches-the-files-a-drive-lacks` at `40e9c4d`, which
holds its base, `bolt/a-machine-fetches-a-drives-boom-files-from-the-cloud`
at `32d66d9`.

**Outcome: the whole checks fail at `boom:lint`, so the change is not
archived.** OpenSpec's checks pass, and the code meets each requirement
and scenario of the delta spec. The change goes back to its code stage
to make `boom:lint` pass.

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`sluice exec main -- moon run :#check-fast`, the layer that holds each
project's format, lint and typecheck, the tasks that `#check-static`
names, and its tests. The run exited 1:

```
task_runner::run_failed

  × Task boom:lint failed to run.
  ╰─▶ Process cargo failed: exit code 101
```

### What fails

`boom:lint`, clippy with `-D warnings`, refuses the crate `boom`, for
the library and for its tests:

```
error: large size difference between variants
   --> crates/boom/src/store.rs:422:1
    |
422 | / enum Way {
423 | |     Alone(Alone),
    | |     ------------ the largest variant contains at least 360 bytes
424 | |     Host(crate::host::Client),
    | |     ------------------------- the second-largest variant contains at least 56 bytes
425 | | }
    | |_^ the entire enum is at least 360 bytes
    |
    = note: `-D clippy::large-enum-variant` implied by `-D warnings`
help: consider boxing the large fields or introducing indirection in some other way to reduce the total size of the enum
    |
423 -     Alone(Alone),
423 +     Alone(Box<Alone>),

error: could not compile `boom` (lib) due to 1 previous error
error: could not compile `boom` (lib test) due to 1 previous error
```

The change does not touch `enum Way` or `struct Alone`. `Alone` holds
weir-resident's `OpenStore`, and the change takes weir at `7660469`,
whose `OpenStore` is larger, so `Way` passes clippy's bound. `boom:lint`
is tagged `check-static`, so the gate of a bolt and of main refuses the
branch as it stands.

### What the run did not finish

moon stopped the run at the failure. Three tasks were cut short and
gave no verdict: `boom:test`, `judge:test` and `claude-code:test`.

- `boom:test` had passed 285 tests and failed none when it stopped,
  among them `tests::fetch::a_get_gives_the_files_bytes`,
  `tests::fetch::a_get_of_more_bytes_than_the_files_size_fails`,
  `tests::fetch::the_words_of_a_refused_get_hold_no_part_of_its_url`,
  `tests::fetches::apart::a_read_while_a_fetch_waits`,
  `tests::fetches::apart::a_commit_while_the_ask_for_downloads_waits`,
  `tests::fetches::bytes::bytes_that_do_not_hash_to_the_fingerprint`,
  `tests::fetches::bytes::more_bytes_than_the_files_size` and
  `tests::fetches::lacking::a_file_that_another_machine_made`. The
  other tests of `tests::fetches` had not run.
- `judge:test` had passed the crate's tests, `54 passed; 0 failed`, and
  was building the WebAssembly module when it stopped. Its replay in bun
  had not run.
- `claude-code:test` had passed the session hook's cases ("the session
  hook passes every case") and was building for the write hook when it
  stopped.

### What passed

Twenty-seven tasks finished and passed: `boom:format`, `boom:typecheck`,
`judge:format`, `judge:typecheck`, `root:format`, `root:terms`,
`root:toolchain`, `root:specs`, `root:changes`, `root:changes-cases`,
`root:versions`, `root:release`, `root:marketplace`, `nix:lint`,
`nix:typecheck`, `nix:test`, `site:install`, `site:test` and
`site:build`; and, from moon's cache, each a pass at the same inputs,
`judge:lint`, `claude-code:format`, `claude-code:lint`,
`claude-code:typecheck`, `models:typecheck`, `site:format`, `site:lint`
and `site:typecheck`.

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
  "all_done"`, each of the nine tasks `"done": true`.
- `openspec validate boom-host-fetches-the-files-a-drive-lacks
  --strict`: `Change 'boom-host-fetches-the-files-a-drive-lacks' is
  valid`.

## The work against the delta spec

Each requirement of `specs/boom-host/spec.md` is met by the code, and
each scenario has a test of its name in `crates/boom/src/tests/fetches.rs`.

### boom host fetches each file that a drive lacks

`Host::fetch_lacking` (`crates/boom/src/host.rs`), called at each look
of `serve_while` beside `send_waiting`, reads `SELECT fingerprint, size
FROM files` for each drive in `clouds`, which holds only a drive whose
store's backend is the cloud and which a `host.toml` attaches. It gives
the list to `Files::unkept`, and spawns `Cloud::fetch` on the host's
tasks, which asks `file_downloads` `FILES_PER_ASK` (64) at a time on the
drive's sync token and gets each download through `crate::fetch::get`.

- "A file that another machine made":
  `lacking::a_file_that_another_machine_made`, one ask and one get, and
  the image kept with no command. Passed in this run.
- "A file that the machine keeps": `lacking::a_file_that_the_machine_keeps`,
  no ask over three waits.
- "A file fetched once": `lacking::a_file_fetched_once`, one ask and one
  get after a second event lists the same file. `Files::unkept` gives
  nothing for a file that `files.sqlite` keeps.
- "More files than one ask for downloads":
  `lacking::more_files_than_one_ask_for_downloads`, asks of `[64, 1]`
  and each of the 65 kept.
- "A drive with no cloud fetches nothing":
  `lacking::a_drive_with_no_cloud_fetches_nothing`, no token ask, no ask
  for downloads and no get for the drive `local`.

### boom host keeps a fetched file only once its bytes match

`matches` keeps a file only where its length is the listed size and its
SHA-256 is its fingerprint. `fetch::get` reads a part at a time and
fails once the bytes pass the size.

- "Bytes that do not hash to the fingerprint":
  `bytes::bytes_that_do_not_hash_to_the_fingerprint`, nothing under the
  fingerprint or under the bytes' own SHA-256. Passed in this run.
- "More bytes than the file's size": `bytes::more_bytes_than_the_files_size`,
  10 MiB for a file of 5 bytes, nothing kept. Passed in this run.

### A fetch that leaves a file lacking waits a minute

`Cloud::fetched` records the time where a fetch ended with a file not
kept or failed, and forgets the look, so `may_fetch` holds the drive
for `Waits::between` (`SEND_AGAIN_AFTER`, a minute), then reads the
table again.

- "A file that the cloud does not hold":
  `waits::a_file_that_the_cloud_does_not_hold`, asks apart by the wait,
  no get.
- "A cloud that refuses every fetch":
  `waits::a_cloud_that_refuses_every_fetch`, asks apart by the wait.
  The test's cloud answers each ask for downloads 500, not an origin
  that refuses every connection as the scenario names. The code takes
  both on one path: a failed token ask and a failed ask for downloads
  each end the fetch with an error, which sets the wait. `tests::sends`
  proves its scenario of the same name at a refusing origin.

### A fetch spends no command's time

A fetch holds the drive's `Cloud` and never the host's lock.

- "A read while a fetch waits": `apart::a_read_while_a_fetch_waits`,
  `boom query --drive d-1 --repository shop` and a commit answered
  within five seconds while the get never answers. Passed in this run.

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
