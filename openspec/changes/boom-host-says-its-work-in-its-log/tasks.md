No task adds a part of the repository or a file type: the work is in
the crate `boom`. Each scenario of the delta spec is one test, named by
its scenario. Each task names the moon task that proves it, run as
written.

## 1. boom host says its work

- [x] 1.1 `crates/boom/src/host_log.rs`, declared in `lib.rs`: `line` writes a line's time in UTC to the second and `boom host:` before its words, `on_stderr` says each line on the standard error, and `Heard` gives the lines that say what changed in a store's sync since the last look, and a failure again in the same words only after `SAID_AGAIN_AFTER`, an hour. `crates/boom/Cargo.toml` takes `time` with `formatting`, at the version weir's workspace takes. `tests::host_log` proves boom-host's "A line of the log", "A sync that loses its connection", "A refused push" and "A sync that fails each half minute". `devenv shell -- sluice exec main -- moon run boom:test` passes
- [x] 1.2 `crates/boom/src/host.rs`: `run_with_waits` says the host's start on the standard error; `Host::store` says each store it opens with its backend, or why it did not open; each look says what changed in each store's sync and each failed send or fetch of a drive's files, kept in the drive's `Kept` until the look; `serve_while` says why the host ends. `devenv shell -- sluice exec main -- moon run boom:typecheck` passes

## 2. A command gives the boom host it starts its log

- [x] 2.1 `host_log::take` keeps a log that holds anything as `host.log.1` where it takes the folder's lock, and opens `host.log` to append; `start_process_of` gives the process that log as its standard output and standard error. `tests::host_log` proves boom-host's "The log of the boom host before" and "A log that a boom host holds"; the end-to-end test `store::boom_host_started_as_its_own_process` proves "A started boom host writes its log" and "The log of the boom host before" with the built binary. `devenv shell -- sluice exec main -- moon run boom:test` passes

## 3. The pages

- [x] 3.1 `README.md` and `CLAUDE.md` say where boom host's log is and what it says. `devenv shell -- sluice exec main -- moon run root:terms` passes

## 4. The checks of the change

- [x] 4.1 The checks of the projects that the change touches pass: `devenv shell -- sluice exec main -- moon run boom:format`, `devenv shell -- sluice exec main -- moon run boom:lint`, `devenv shell -- sluice exec main -- moon run boom:typecheck`, `devenv shell -- sluice exec main -- moon run boom:test`, `devenv shell -- sluice exec main -- moon run root:changes` and `devenv shell -- sluice exec main -- moon run root:specs`
