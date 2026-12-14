# Design

## Context

See proposal.md for why. boom already keeps each drive's files in that
drive's own store folder: `Files::at(location.store())` opens
`stores/boom_<drive>/files.sqlite` for whatever drive a command or
`boom host` names, and `boom page` and `boom show --artifact` read from
it. `boom host` builds its sender and its fetcher of files only for a
store whose backend weir-resident opened as the cloud
(`crates/boom/src/host.rs`, `Host::store`), so a store with no backend
sends and fetches nothing.

Which drive has a backend is decided in two places. boom's
`Accounts::naming` finds the account's `host.toml` that names the drive,
in each folder under `flume/accounts/`, and answers none for the drive
`local` by its own comparison. `Location::attached` uses that answer to
decide whether a write starts `boom host`, and `Host::store` gives it to
weir-resident as the opening's `attached`. weir-resident's `backend_of`
then gives no backend to a drive whose `DriveId::is_local` holds, before
it reads `attached`.

The design relies on these claims:

- `a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder@ae018ec17216`:
  each drive's files lie in its own `files.sqlite`, the only home of
  the files of a drive that no account holds, and no commit waits on
  the cloud.
- `a-drive-is-the-same-with-or-without-the-cloud` and
  `a-host-with-no-account-keeps-each-of-its-drives-on-the-host`: a
  host keeps any number of drives, and nothing of a drive that no
  account holds leaves the host.
- `host-toml-lists-every-drive-the-host-keeps`: the host's own
  `host.toml`, at the top of flume's configuration folder, lists each
  drive that no account holds.
- `a-hosts-attachment-lies-in-flumes-configuration-folder` and
  `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`:
  an attachment is an account's `host.toml`, under
  `flume/accounts/<account id>/`, and a store syncs while an account's
  `host.toml` names its drive.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident`: weir
  opens each store and gives it its backend.
- `boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits`
  and
  `boom-host-fetches-each-file-that-a-drive-lacks-and-keeps-it-once-its-bytes-match`:
  the sends and the fetches of a drive whose store syncs.
- `each-open-change-is-validated-as-it-would-archive-alone-against-the-trees-specs`:
  this change archives alone against the specs as they stand.

The change `boom-keeps-each-file-beside-the-events` is built and on
main, and not yet archived, so `openspec/specs/ledger-events` does not
yet hold its requirement "A machine keeps each file beside the store".
This change's deltas touch no requirement that change adds, modifies or
removes, so the two archive in either order.

The decision of this change is proposed to Boom as
`boom-asks-weir-resident-which-drive-never-syncs`.

## Goals / Non-Goals

**Goals:**

- Each drive that no account holds, whatever its id, keeps its files on
  the machine alone, and the tests prove it for a drive other than
  `local` and for two such drives on one host.
- An account's `host.toml` alone attaches a drive; the host's own
  `host.toml` attaches none.
- One owner of the rule on the drive that never syncs: weir-resident.

**Non-Goals:**

- The drive that a command takes where it names none. It stays
  `--drive`, else `BOOM_DRIVE`, else `local`
  (`boom-takes-the-named-drive-else-its-repositorys-else-the-default`
  is a change of its own, which reads the host's own `host.toml` for
  the default drive and the drive of a repository).
- weir's exception for the drive `local`. It is weir's to drop, under
  `a-drive-is-the-same-with-or-without-the-cloud`; boom follows it at
  the revision of weir that it pins.
- A drive of an account whose `stores` leaves out boom
  (`a-drive-that-gives-no-stores-holds-every-store`). weir-attach reads
  no `stores` at the revision that boom pins. Once weir gives such a
  store no backend, `boom host` sends and fetches nothing for it, since
  it builds its sender only for a store whose backend is the cloud.
- The join of a drive to the cloud
  (`a-drive-joins-the-cloud-by-turning-on-its-sync`). Once an account's
  `host.toml` names a drive that joined, its store syncs, each of its
  events waits to push, and `boom host` sends the files of each event
  that waits, as it does today. This change adds nothing for it.

## Decisions

### 1. An account's `host.toml` alone attaches a drive

`Accounts::naming` reads the `host.toml` of each folder under
`flume/accounts/`, and never the host's own `host.toml` at the top of
flume's configuration folder, even where that file holds a
`cloud_origin` and names the drive. The code does this already; the
specs and a test pin it, and the comments of `Accounts`, `naming`,
`Location::attached` and the module of `host.rs` say "an account's
`host.toml`" where they said "a `host.toml` of the host".

- Not taken: reading the host's own `host.toml` and syncing a drive of
  it that names an origin. That file lists the drives that no account
  holds, so a drive in it has no account to sync with.

### 2. boom asks weir-resident which drive never syncs

`Accounts::naming` answers none where
`weir_resident::store::DriveId::new(drive)` gives a drive whose
`is_local()` holds, in place of its comparison with
`crate::store::LOCAL`. An id that weir refuses goes on to the read of
the accounts, as now, and weir's opening refuses it by name.

- Not taken: dropping the exception in boom alone. A write to the drive
  `local`, where an account's `host.toml` named it, would start
  `boom host` for a store that weir opens with no backend.
- Not taken: keeping boom's own comparison. The rule would have two
  copies, and boom would keep `local` apart after weir drops it.

### 3. Each drive's files stay where they are

`files.sqlite` keeps its form, its folder and its table. No code of
the files changes. The comment of `crates/boom/src/files.rs` names
`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`
and says that the database is the only home of the files of a drive
that no account holds.

### 4. The tests

Each scenario of the delta specs is proved by a test named for it.
`boom_host_leads_booms_stores` in `crates/boom/src/tests/host.rs` opens
`d-1`, which an account's `host.toml` names, `d-2`, which none names,
and `local`. A helper beside `attach` writes the host's own `host.toml`
at `flume/host.toml` of the test's configuration folder, in the form
of an attachment, with a `cloud_origin`, so the test shows that the
file attaches nothing even where it reads as an attachment. The sends
and fetches of a drive that no account holds run on a `Machine`
attached for `d-1` at a cloud that answers, for the drive `d-2`, and
count the cloud's asks. The two drives of `ledger-events` are made with
`boom init --drive`, with no account's `host.toml`.

| Scenario | Test |
|---|---|
| boom-host "A drive that host.toml names", "A drive that no account holds", "The drive local" | `tests::host::boom_host_leads_booms_stores` |
| boom-host "A drive of the host's own host.toml" | `tests::host::a_drive_of_the_hosts_own_host_toml` |
| boom-host "A write to a drive that no account holds" | `tests::host::a_write_to_a_drive_that_no_account_holds_starts_no_boom_host` |
| boom-host "A write to the drive local" | `tests::host::a_write_to_the_drive_local_starts_no_boom_host` |
| boom-host "A drive with no cloud" | `tests::sends::at_a_commit::a_drive_with_no_cloud` |
| boom-host "A commit to a drive that no account holds" | `tests::sends::at_a_commit::a_commit_to_a_drive_that_no_account_holds` |
| boom-host "A commit to a drive of the host's own host.toml" | `tests::sends::at_a_commit::a_commit_to_a_drive_of_the_hosts_own_host_toml` |
| boom-host "A drive that no account holds fetches nothing" | `tests::fetches::lacking::a_drive_that_no_account_holds_fetches_nothing` |
| ledger-events "Two drives that no account holds" | `tests::store::two_drives_that_no_account_holds` |
| ledger-events "A kept file of a drive that no account holds" | `tests::store::a_kept_file_of_a_drive_that_no_account_holds` |
| ledger-events "An image of a drive that no account holds" | `tests::page::an_image_of_a_drive_that_no_account_holds` |

The other scenarios of the modified requirements keep their tests.

## Risks / Trade-offs

- [An account's `host.toml` that names the drive `local` still gives it
  no backend, as weir rules.] → The spec says so in "boom host leads
  boom's stores", and the rule goes with weir's at a bump of weir.
- [A test of the host's own `host.toml` pins a file whose form flume
  has not yet written.] → The test writes the file as an attachment,
  the form that would attach it if boom read it, so it holds for any
  form that flume gives the file.
