No task adds a part of the repository, a tool or a file type: the work
is in the crate `boom` and its pages. Each scenario of the delta spec is
one test, named in the task that proves it. Each test runs on its own
through boom's `test-files`, as the task writes it.

## 1. The forced order of the signal

- [x] 1.1 `crates/boom/src/tests/host.rs`: a key that runs a touch before it signs, `SlowKeys`; a command of another version that asks `boom host` to end and waits for it to go, `ended_by_another_version`; and a `boom host` on a thread of the test that ends after an idle time that the test gives, `serving_idle`
- [x] 1.2 `tests::host::an_accept_commits_where_a_command_of_another_version_ends_boom_host_while_the_key_signs` proves boom-host's "A command of another version ends boom host while the key signs". Before the code of this change it fails with exit 3 and `boom: not run: boom host did not answer: Broken pipe (os error 32)`: `devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- tests::host::an_accept_commits_where_a_command_of_another_version_ends_boom_host_while_the_key_signs` fails, and its output holds those words
- [x] 1.3 `tests::host::an_accept_commits_where_boom_host_ends_idle_while_the_key_signs` proves boom-host's "boom host ends idle while the key signs", with an idle time of 1 second and a key that signs once `boom host` has gone. Before the code of this change it fails with the same words: `devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- tests::host::an_accept_commits_where_boom_host_ends_idle_while_the_key_signs` fails, and its output holds them
- [x] 1.4 `tests::host::a_reject_and_a_note_commit_where_boom_host_ends_while_the_key_signs` proves boom-host's "A note and a reject while boom host ends". Before the code of this change it fails with the same words: `devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- tests::host::a_reject_and_a_note_commit_where_boom_host_ends_while_the_key_signs` fails, and its output holds them

## 2. A command lets go of boom host while the key signs

- [x] 2.1 `crates/boom/src/host.rs`: `Client::let_go` shuts the connection and marks it lost, and `Hosted::let_go` calls it
- [x] 2.2 `crates/boom/src/store.rs`: `Store::sign` lets go of a connection to `boom host` or to a holder, has the key sign, and opens the store again with `held(location, true)`; where the command holds the store alone, it only signs
- [x] 2.3 `crates/boom/src/cli.rs` and `crates/boom/src/page.rs`: `write_told`, `accept_versions`, `write_act` and `write_note` sign through `Store::sign`, each signature and each signature again
- [x] 2.4 The forced orders of 1.2, 1.3 and 1.4 pass with the code of this change, and each other test of boom host holds: `devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- tests::host::` passes

## 3. The pages

- [x] 3.1 `README.md`, where it says how a command reaches `boom host`, and `CLAUDE.md`, where it says the same, say that a command closes its connection to `boom host` before a person's key signs and opens the store again once it has signed. `devenv shell -- sluice exec main -- moon run root:terms` passes
