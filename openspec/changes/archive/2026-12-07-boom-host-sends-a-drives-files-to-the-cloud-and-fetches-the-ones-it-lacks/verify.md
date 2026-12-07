# Verify: boom-host-sends-a-drives-files-to-the-cloud-and-fetches-the-ones-it-lacks

Verified on 2026-12-07, on the branch
`change/boom-host-sends-a-drives-files-to-the-cloud-and-fetches-the-ones-it-lacks`
at `c9fde14`, cut from `bolt/boom-shares-a-drives-files-through-the-cloud`.

**Outcome: the work holds.** The whole checks pass, every task is done,
the change is valid under `--strict`, and each requirement and scenario
of its delta spec is met by the code and proved by a test of the
scenario's name.

## The whole checks

`sluice exec main -- moon run :#check-fast`, run once, exited 0:
27 tasks completed, 7 of them replayed from the cache.

| project | tasks | outcome |
|---|---|---|
| `boom` | format, lint, typecheck, test | pass: 915 passed, 0 failed, 1 ignored (`tests::examples::write_examples`, which is run by hand where the examples change); `end_to_end` 18 passed |
| `claude-code` | format, lint, typecheck, test | pass |
| `nix` | lint, typecheck, test | pass |
| `site` | format, lint, typecheck, test, build | pass |
| `models` | typecheck | pass |
| `root` | format, toolchain, terms, specs, changes, changes-cases, versions, release, marketplace | pass: specs 30 passed, 0 failed; changes 4 open, each valid under `openspec validate --strict` |

moon warned that it could not write the archives of some tasks' outputs
into `.moon/cache/outputs`, under the read-only cache that the agents'
login sets. Those warnings fail no task.

## OpenSpec

- `openspec instructions apply --change boom-host-sends-a-drives-files-to-the-cloud-and-fetches-the-ones-it-lacks --json`:
  state `all_done`, 7 of 7 tasks done (1.1, 2.1, 3.1, 3.2, 4.1, 4.2,
  5.1).
- `openspec validate boom-host-sends-a-drives-files-to-the-cloud-and-fetches-the-ones-it-lacks --strict`:
  the change is valid.

## The requirements and their scenarios

The delta spec adds four requirements to `boom-host`, with 12
scenarios. Each scenario has its test in `crates/boom/src/tests/sends.rs`,
and each test passed in the whole checks.

### boom host sends a commit's files before it commits

`Host::commit` (`crates/boom/src/host.rs`) sends, after its checks and
before `OpenStore::commit`, the files that the events list where the
drive's store has the cloud as its backend and a `host.toml` names the
drive. It asks `file_uploads` in chunks of `FILES_PER_ASK` (64), and
puts each `FileUpload::Upload` through `send::put` with the upload's
headers and the bytes of `files.sqlite`.

| scenario | test | met |
|---|---|---|
| A file that the cloud does not hold | `at_a_commit::a_file_that_the_cloud_does_not_hold`, through `cli::run` against a served `boom host`: one put with the image's bytes, `content-length` and `x-amz-checksum-sha256`; the store's last event at the put is 1 and after it 2, so the event is committed after the put; exit 0 | yes |
| A file that the cloud holds | `at_a_commit::a_file_that_the_cloud_holds`: one ask, no put, committed | yes |
| More files than one ask | `at_a_commit::more_files_than_one_ask`: asks of 64 and 1; each unheld file put | yes |
| A drive with no cloud | `at_a_commit::a_drive_with_no_cloud`: no token ask, no upload ask, no put; committed | yes |

### A commit goes on where its files cannot be sent

The commit's sends run under `tokio::time::timeout` at `Waits::bound`
(15 seconds from `Host::new`), stop at the first failure, and the
commit then goes on. `Sender::may_send` refuses a send within
`Waits::between` (one minute) of the drive's last failure.

| scenario | test | met |
|---|---|---|
| A cloud that refuses every connection | `a_failed_send::a_cloud_that_refuses_every_connection`, through `cli::run`: exit 0; the store holds `registered` and `proposed`, the proposal not yet fixed | yes |
| A cloud that does not answer | `a_failed_send::a_cloud_that_does_not_answer`: committed after the bound and within 5 seconds of it | yes |
| A commit soon after a failed send | `a_failed_send::a_commit_soon_after_a_failed_send`: no second ask, no put | yes |

`a_failed_send::boom_host_bounds_its_sends_at_15_seconds_and_waits_a_minute`
proves the waits that `Host::new` sets.

### boom host sends the files of each event that waits to push

`serve_while` calls `Host::send_waiting` at each look where it can take
the host. For each drive of the cloud, it reads the leader's `pending`,
takes the files not yet answered held or put, and, where the drive may
send and no such send runs, spawns one on the host's task tracker under
its stop, with no bound.

| scenario | test | met |
|---|---|---|
| A send that failed at the commit | `waiting_events::a_send_that_failed_at_the_commit`: the file put with no command | yes |
| An event that waited while boom host was down | `waiting_events::an_event_that_waited_while_boom_host_was_down`: a new `Host` opens the store and puts the file with no commit | yes |
| A file sent once | `waiting_events::a_file_sent_once`: one ask for the file over three waits between sends | yes |

### A refused token holds the sends of its drive for an hour

`Sender::token` keeps the time where the cloud refuses the ask for a
sync token (`CallError` whose failure is `Failure::Refused`), and
`Sender::may_send` refuses each send within `Waits::hold` (one hour
from `Host::new`). A token that `file_uploads` finds refused is
dropped.

| scenario | test | met |
|---|---|---|
| A refused token | `refused_token::a_refused_token`: no token or upload ask by a commit or `send_waiting` in the hold; each commit goes on; one ask after the hold | yes |

`refused_token::a_token_that_the_ask_for_uploads_refuses_is_dropped`
and `refused_token::boom_host_holds_a_refused_token_an_hour` prove the
rest of task 4.2.

## The rest of the tasks

- 1.1: weir's `weir-resident`, `weir-attach`, `weir-schema` and
  `weir-bounded` at `dda81e6b16b7e02bfd4b2694e5a41795c1d8d304`;
  `CallLabels` in place of `Words` in `host.rs` and `tests/host.rs`.
- 2.1: `crates/boom/src/send.rs` puts one try within `TRY_FOR`; its
  words name the fingerprint and the status, never the URL
  (`tests::send::a_put_sends_the_bytes_and_both_headers`,
  `tests::send::the_words_of_a_refused_put_hold_no_part_of_its_url`);
  `tests/cloud.rs` stands in for the cloud on 127.0.0.1, and the first
  lines of `tests/mod.rs` name it as the one network of these tests.
- 5.1: `README.md` and `CLAUDE.md` say that boom host sends a drive's
  files to the cloud before it commits, and the files of each event that
  waits to push; `root:terms` passed.

## Observations

- The change's name says boom host fetches the files it lacks. The
  design puts fetching among its non-goals, since no call gives a host a
  download yet, and the spec holds no requirement of it. The work is
  the sending half that the proposal and the spec ask for.
- The design proposes its decisions 1 to 3 to Boom as
  `boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits`.
  Its newest version, `0bc7b7ec0a9e`, is proposed and waits on a
  person; no version is accepted.
