# Verify

The work on `change/boom-keeps-each-drives-files-in-files-sqlite` at
`db3c1f3c` meets the change: every task done, the change valid, and
every requirement and scenario of its specs met.

## The checks

`sluice exec bolt/boom-keeps-each-drives-files-in-sqlite`, run once, ran
the checks that the head's changes affect since `435b7e0` on
`bolt/boom-keeps-each-drives-files-in-sqlite`, and passed 5 tasks of 5,
exit 0:

| Task | Outcome |
|---|---|
| `boom:format` | passed |
| `boom:lint` | passed (cargo-deny: licenses ok; the warnings name the git crates of livestore, which have no license field, as before) |
| `boom:typecheck` | passed |
| `nix:typecheck` | passed |
| `root:format` | passed |

No gate runs a test, and this stage ran none of its own; the tests are
read against the scenarios below.

## OpenSpec

- `openspec instructions apply --change boom-keeps-each-drives-files-in-files-sqlite --json`:
  state `all_done`, 9 tasks of 9 done.
- `openspec validate boom-keeps-each-drives-files-in-files-sqlite --strict`:
  the change is valid.

## The requirements and their scenarios

### boom-host

**boom host leads boom's stores.** `Accounts::naming`
(`crates/boom/src/host.rs`) answers none where weir-resident's
`DriveId::is_local` holds, and reads only the `host.toml` of each folder
under the accounts folder, so the host's own `host.toml` beside it
attaches nothing.

| Scenario | Test | Met |
|---|---|---|
| A second boom host | `tests::host::a_second_boom_host_exits_3` | yes, unchanged |
| A drive that host.toml names | `tests::host::boom_host_leads_booms_stores` (`d-1`, backend the cloud) | yes |
| A drive that no account holds | `tests::host::boom_host_leads_booms_stores` (`d-2`, `Backend::None`, `stores/boom_d-2/` a folder) | yes |
| A drive of the host's own host.toml | `tests::host::a_drive_of_the_hosts_own_host_toml` (`host_own` writes an attachment for `d-2` beside the accounts folder; `Backend::None`) | yes |
| The drive local | `tests::host::boom_host_leads_booms_stores` (`local`, `Backend::None`) | yes |

**Only a write to a drive that host.toml names starts boom host.**
`Location::attached` (`crates/boom/src/store.rs`) asks `Accounts::naming`.

| Scenario | Test | Met |
|---|---|---|
| A write to a drive of the cloud | `tests::host::a_write_to_a_drive_of_the_cloud_starts_boom_host` | yes, unchanged |
| A read starts none | `tests::host::a_read_starts_no_boom_host` | yes, unchanged |
| A write to the drive local | `tests::host::a_write_to_the_drive_local_starts_no_boom_host` | yes, unchanged |
| A write to a drive that no account holds | `tests::host::a_write_to_a_drive_that_no_account_holds_starts_no_boom_host` (place attached for `d-1`; the log of `d-2` holds `registered` and `proposed`, no `boom host` answers, the lock of `stores/boom_d-2` is free) | yes |

**boom host sends a commit's files before it commits.** Its scenarios
of a drive that syncs keep their tests in `tests::sends`; "A drive with
no cloud" is `tests::sends::at_a_commit::a_drive_with_no_cloud`,
unchanged.

**The files of a drive that no account holds stay on the machine.**
`boom host` builds its sender and fetcher only for a store whose
backend is the cloud.

| Scenario | Test | Met |
|---|---|---|
| A commit to a drive that no account holds | `tests::sends::at_a_commit::a_commit_to_a_drive_that_no_account_holds` (`Machine` attached for `d-1`; `Committed(1)`, no token ask, no upload ask, no put; `d-2`'s `files.sqlite` keeps the file) | yes |
| A drive that no account holds fetches nothing | `tests::fetches::lacking::a_drive_that_no_account_holds_fetches_nothing` (`pulled` lists the file in `d-2`'s table and deletes it from its `files.sqlite`; after three waits no token ask, no download ask, no get, nothing kept) | yes |
| A commit to a drive of the host's own host.toml | `tests::sends::at_a_commit::a_commit_to_a_drive_of_the_hosts_own_host_toml` (`Machine::host_own` writes `host.toml` beside `accounts/` naming `d-2` and the cloud's origin) | yes |

### ledger-events

**Each drive keeps its files in its own files.sqlite.** `Files::at`
opens `stores/boom_<drive>/files.sqlite` for the drive that a command
names; the comment of `crates/boom/src/files.rs` names
`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`.

| Scenario | Test | Met |
|---|---|---|
| Two drives that no account holds | `tests::store::two_drives_that_no_account_holds` (each `files.sqlite` at its drive's path keeps its own file and not the other's) | yes |
| A kept file of a drive that no account holds | `tests::store::a_kept_file_of_a_drive_that_no_account_holds` (`d-1` writes the bytes; `d-2` exits 2, "no artifact has the fingerprint") | yes |
| An image of a drive that no account holds | `tests::page::an_image_of_a_drive_that_no_account_holds` (`served` takes `--drive d-2`; the image answers 200 with its bytes) | yes |

## The words and the claims

`README.md` ("Files lie beside the store") and `CLAUDE.md` say that
each drive keeps its files in its own `files.sqlite`, that the files of
a drive that no account holds stay on the machine, and that only an
account's `host.toml` attaches a drive.

The work relies on these accepted claims:
`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder@ae018ec17216`,
`a-host-with-no-account-keeps-each-of-its-drives-on-the-host@dbd8356c7faa`,
`host-toml-lists-every-drive-the-host-keeps@bef4b853ab25` and
`a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`.
Its decision is proposed to Boom as
`boom-asks-weir-resident-which-drive-never-syncs@f3c3795acb88`, which
waits on a person.
