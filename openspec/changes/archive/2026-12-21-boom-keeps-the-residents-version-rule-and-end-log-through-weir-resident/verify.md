# Verify: boom-keeps-the-residents-version-rule-and-end-log-through-weir-resident

Verified on `change/boom-keeps-the-residents-version-rule-and-end-log-through-weir-resident`
at `1b4326d6`, against `bolt/boom-keeps-the-residents-version-rule`
at `28a9b0a1`, on 2026-12-21.

## Checks

`sluice exec bolt/boom-keeps-the-residents-version-rule`, run one time
with no command after it, passed: 15 tasks passed, and sluice recorded
15 results under their keys for `1b4326d`, exit 0. Among them,
`boom:test` passed: 1364 unit tests with 1 ignored, and 26 end-to-end
tests, among them `store::a_boom_host_after_a_run_that_left_no_line`,
`store::a_newer_packages_command_ends_an_older_packages_boom_host`,
`store::an_older_packages_boom_host_after_a_newer_one`,
`store::boom_host_started_as_its_own_process`,
`store::boom_host_writes_why_it_ends_at_a_signal` and
`mcp::a_boom_reads_its_version_beside_its_executable`.

## OpenSpec

- `openspec instructions apply --change boom-keeps-the-residents-version-rule-and-end-log-through-weir-resident --json`
  gives the state `all_done`: each of the 21 tasks, 1.1 to 6.3, is done.
- `sluice exec main -- openspec validate boom-keeps-the-residents-version-rule-and-end-log-through-weir-resident --strict`
  gives "Change 'boom-keeps-the-residents-version-rule-and-end-log-through-weir-resident' is valid".

## Requirements and scenarios

Each scenario of the delta specs has a test, and the gate's run passed
each test.

### boom-host

| Requirement | Scenario | Test |
|---|---|---|
| A command asks boom host where it answers | A read through boom host | `tests::host::a_read_through_boom_host` |
| | The hello | `tests::host::the_hello` |
| | The hello of a prerelease | `tests::resident::take_over::the_hello_of_a_prerelease` |
| | A boom host of another version | `tests::resident::take_over::a_boom_host_of_another_version` |
| | A newer boom host | `tests::resident::take_over::a_newer_boom_host` |
| | A command of no version | `tests::resident::take_over::a_command_of_no_version` |
| Only a write to a drive that host.toml names starts boom host | A write to a drive of the cloud | `tests::host::a_write_to_a_drive_of_the_cloud_starts_boom_host` |
| | A write from a boom older than the newest boom host | `tests::resident::start::a_write_from_a_boom_older_than_the_newest_boom_host` |
| | A read starts none | `tests::host::a_read_starts_no_boom_host` |
| | A write to the drive local | `tests::host::a_write_to_the_drive_local_starts_no_boom_host` |
| | A write to a drive that no account holds | `tests::host::a_write_to_a_drive_that_no_account_holds_starts_no_boom_host` |
| boom host ends when idle | Idle | `tests::host::boom_host_ends_when_idle` |
| | Events that wait to sync | `tests::host::boom_host_runs_on_while_an_event_waits_to_sync` |
| Each store lies in the folder that --store names | A store of a drive of the cloud | `tests::store::a_store_of_a_drive_of_the_cloud_lies_in_the_folder` |
| | A store that an earlier boom made | `tests::store::a_store_that_an_earlier_boom_made_opens_where_it_lies` |
| boom host keeps the newest version that has run | The record rises | `tests::resident::newest::the_record_rises` |
| | An older boom host starts none | `tests::resident::newest::an_older_boom_host_starts_none` |
| | A boom host of no version | `tests::resident::newest::a_boom_host_of_no_version` |
| | A boom host of no version where no record is there | `tests::resident::newest::a_boom_host_of_no_version_where_no_record_is_there` |
| | A record that a person removes | `tests::resident::newest::a_record_that_a_person_removes` |
| A newer command has boom host take over, and an older one uses it as it is | A bolt's prerelease | `tests::resident::take_over::a_bolts_prerelease` |
| | A boom host of no version | `tests::resident::take_over::a_boom_host_of_no_version` |
| | A boom host of the same version and another revision | `tests::resident::take_over::a_boom_host_of_the_same_version_and_another_revision` |
| boom host refuses an ask to end from an older command | An older command asks boom host to end | `tests::resident::refuses::an_older_command_asks_boom_host_to_end` |
| | A command of no version asks boom host to end | `tests::resident::refuses::a_command_of_no_version_asks_boom_host_to_end` |
| | An ask to end that names no version | `tests::resident::refuses::an_ask_to_end_that_names_no_version` |
| | A take-over by a command of the same version | `tests::resident::refuses::a_take_over_by_a_command_of_the_same_version` |
| | An older boom's verify | `tests::resident::refuses::an_older_booms_verify` |
| boom host writes why it ends | A take-over | `tests::resident::ends::a_take_over` |
| | A command's ask to end | `tests::resident::ends::a_commands_ask_to_end`, and the end-to-end `store::boom_host_started_as_its_own_process` |
| | A signal | end-to-end `store::boom_host_writes_why_it_ends_at_a_signal` |
| | A run that left no line | end-to-end `store::a_boom_host_after_a_run_that_left_no_line` |

### versioning

| Requirement | Scenario | Test |
|---|---|---|
| A running boom reads its version beside its executable | A version beside the binary | end-to-end `mcp::a_boom_reads_its_version_beside_its_executable`; `version::tests::a_version_beside_the_executable` |
| | A prerelease beside the binary | end-to-end `mcp::a_boom_reads_its_version_beside_its_executable` |
| | No version | `version::tests::no_version` |
| | Through a link | `version::tests::through_a_link`; end-to-end `mcp::a_boom_reads_its_version_beside_its_executable` |
| The flake's withVersion writes the version beside the binary | A version's tag | `nix/tests/packages.nix`, "withVersion writes the version beside the binary" |
| | A prerelease | `nix/tests/packages.nix`, "withVersion writes a prerelease beside the binary" |
| | Not a version | `nix/tests/packages.nix`, "withVersion writes the version beside the binary" (`0.88`, `v0.45.3`, `0.45.3+build.1`) |
| | The flake takes what boom reads | `nix/tests/packages.nix`, "withVersion takes what boom reads", and `version::tests::the_flakes_cases_are_what_boom_reads`, over the 31 cases of `nix/tests/versions.toml` |
| A package at a newer version ends an older package's boom host | A newer package's command ends an older package's boom host | end-to-end `store::a_newer_packages_command_ends_an_older_packages_boom_host` |
| | An older package's command uses a newer package's boom host | end-to-end `store::a_newer_packages_command_ends_an_older_packages_boom_host` |
| | An older package's boom host after a newer one | end-to-end `store::an_older_packages_boom_host_after_a_newer_one` |
| Versions are ordered by SemVer precedence, and no version is the oldest | The order | `version::tests::the_order` |
| | A prerelease | `version::tests::a_prerelease` |

## The work against the design

- `crates/boom/src/host.rs`: `Resident::start` starts weir-resident's
  `Run` in the folder that `--store` names, after `run_as` holds the
  folder's lock. A refused start fails not run, with weir-resident's
  words, and binds no socket. `connection` reads the client's process id
  from the socket's peer credentials. `end` judges an ask with no
  version by the version that its connection's `hello` named, through
  `Run::answer`. `serve_while` ends the run with its `Why`: idle, a
  signal, a passed ask, or an error. `Client::reached` asks a take-over
  one time where weir-resident's `reach` gives `TakeOver`, and uses the
  host as it is otherwise.
- `crates/boom/src/store.rs`: `held` writes `boom starts no boom host:`
  and weir-resident's words where `reach` gives `StartNone`, and opens
  the store alone.
- `nix/packages/boom.nix`: `withVersion` takes the SemVer pattern with
  no build metadata, and its refusal names the text.
- `README.md` and `CLAUDE.md` state the record of the newest version,
  the take-over, the refusals, the start that runs no host, and the end
  line.

## Outcome

The checks pass, each task is done, the change validates strictly, and
the work meets each requirement and scenario. The change is ready to
archive.
