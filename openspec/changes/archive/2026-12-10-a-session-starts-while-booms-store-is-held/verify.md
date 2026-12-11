# Verify: a-session-starts-while-booms-store-is-held

Verified on `change/a-session-starts-while-booms-store-is-held` at
`2bd00351`, on 2026-12-10.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-fast`, run once.
The layer `check-fast` holds every task of `check-static`, so this one
run covers both layers. It exited 0: 31 tasks completed, 11 of them
replayed from the cache, in 4 minutes 46 seconds.

| Project | Tasks | Outcome |
|---|---|---|
| `boom` | format, lint, typecheck, test | pass: 1158 unit tests passed, 1 ignored (`tests::examples::write_examples`, run by hand); 19 end-to-end tests passed |
| `judge` | format, lint, typecheck, test | pass: 86 tests passed, and the WebAssembly module's replay |
| `claude-code` | format, lint, typecheck, test | pass |
| `nix` | lint, typecheck, test | pass |
| `site` | install, format, lint, typecheck, test, build | pass |
| `models` | typecheck | pass |
| `root` | format, toolchain, terms, specs, changes, changes-cases, versions, release, marketplace | pass: `root:specs` 33 passed, 0 failed |

moon warned once that it could not write the output archive of
`boom:test` to `.moon/cache/outputs`, because each agent's cache is
read-only. The warning does not fail the task.

## OpenSpec

- `openspec instructions apply --change a-session-starts-while-booms-store-is-held --json`:
  state `all_done`, 13 of 13 tasks done.
- `openspec validate a-session-starts-while-booms-store-is-held --strict`:
  `Change 'a-session-starts-while-booms-store-is-held' is valid`.

## Requirements and scenarios

Each scenario of the delta specs has a test, and the check run above
passed each one.

### boom-host

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| A command opens the store alone where no boom host answers | A read with no boom host | `tests::host::a_read_with_no_boom_host` | ok |
| | A store held past the limit | `tests::host::a_store_held_past_the_limit` | ok |
| | A read while a command holds the store | `tests::store::a_read_while_a_command_holds_the_store` | ok |
| A command that holds the store alone answers its reads | A holder refuses a commit | `tests::store::a_holder_refuses_a_commit` | ok |
| | The socket goes with the store | `tests::store::a_holders_socket_goes_with_the_store` | ok |
| | A holder of another version | `tests::store::a_read_waits_for_a_holder_of_another_version` | ok |

### session-context

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| Each hook shows the person one line | The line at session start, The line at the edit | the tests of `// Session start` and `// The edit` in `tests::hooks`, unchanged | ok |
| | The line where session start cannot read the store | `tests::hooks::a_session_starts_while_the_store_is_held_past_the_wait` | ok |
| A hook names what it cannot read | A name not registered | `tests::hooks::a_launcher_name_not_registered` | ok |
| | A store that cannot be read | `tests::hooks::a_store_that_cannot_be_read`, now for `pre-tool-use` alone | ok |
| | A session starts on a store that cannot be read | `tests::hooks::a_session_starts_on_a_store_that_cannot_be_read` | ok |
| Session start gives the rules while another process holds the store | A session starts while a command holds the store | `tests::hooks::a_session_starts_while_a_command_holds_the_store` | ok |
| | A session starts while the store is held past the wait | `tests::hooks::a_session_starts_while_the_store_is_held_past_the_wait` | ok |

## The code against the design

- `host.rs`: `hello_or_read` and `read_tables` give the `hello` and
  `read` answers of both `boom host` and a holder (decision 2).
  `Client::connect` takes a socket's path. It asks a peer of another
  version to end only on `host.sock`.
- `store.rs`: after `Alone::open` holds the store, `Answering` removes
  a `reads.sock` that an earlier holder left, binds the socket, and
  serves it from its own thread. The thread runs a current-thread
  runtime with a `TaskTracker` and a `CancellationToken`, and reads
  through a clone of the leader. It refuses `commit`, `end`, any other
  ask, and a `read` of another drive. `Alone`'s `Drop` stops and joins
  the thread and removes the socket before it shuts the store
  (decision 3).
- A read that finds the store held asks `host.sock`, then
  `reads.sock`. A holder of the reader's version gives the read
  `Access::Holder`, which is not kept in `HELD`. After a `hello` of
  another version, the reader asks that holder nothing more. A write
  never asks the holder (decision 4).
- `Holder` opens the store again where the connection is lost.
  `append_all`, `commit_events` and `commit_at` call `writable` before
  they write, and `Store::alone` opens the store alone where the access
  is a holder's. Each `unreachable!` on `Access::Holder` is behind one
  of these calls.
- `hook.rs`: `session_start` turns `Failure::NotRun` into exit 0 with
  `Boom: no claims given: <cause>` on one line, and an
  `additionalContext` that gives the cause and names `boom query`.
  `Failure::Refused` still exits 2, and `pre-tool-use` still exits 3
  (decision 5).
- `README.md` and `CLAUDE.md` say that a holder answers reads on
  `reads.sock`, and that session start exits 0 with one line where it
  cannot read the store (task 5.1).

## Claims

The design's two decisions are proposed in Boom and wait for a person:
`a-command-that-holds-booms-store-alone-answers-its-reads@46c7779e64ed`
and
`boom-hook-session-start-never-fails-because-of-the-store@446b016b909b`.

## Outcome

The whole checks pass, OpenSpec reports every task done and the change
valid, and each requirement and scenario holds. The change is ready to
archive.
