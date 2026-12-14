# Proposal

## Why

A host now keeps any number of drives, with or without the cloud, and
no drive is special (`a-drive-is-the-same-with-or-without-the-cloud`,
`a-host-with-no-account-keeps-each-of-its-drives-on-the-host`). The
decision on boom's files says the same: a machine keeps each file of
each drive's Boom store, a drive that no account holds among them, in
`files.sqlite` in the store's folder, and sends no file of such a drive
anywhere
(`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder@ae018ec17216`).
boom's specs, tests and pages still speak of one drive with no cloud,
the drive `local`, and say "a `host.toml` of the host" where the host's
own `host.toml` now lists the drives that no account holds
(`host-toml-lists-every-drive-the-host-keeps`). boom also keeps its own
copy of weir's rule that the drive `local` never syncs.

## What Changes

- **Every drive that no account holds.** boom keeps the files of each
  such drive, whatever its id, in its own `stores/boom_<drive>/files.sqlite`,
  serves and writes each from there, and sends and fetches none. The
  specs and the tests prove it for a drive other than `local`, and for
  two such drives on one host.
- **An account's `host.toml` alone attaches a drive.** A drive syncs,
  and `boom host` sends and fetches its files, only where an account's
  `host.toml` names it. The host's own `host.toml`, which lists each
  drive that no account holds, attaches none.
- **weir owns the drive that never syncs.** boom asks weir-resident
  whether a drive is one whose stores never sync, in place of its own
  comparison with `local`, so it drops that exception when weir does.
- **The words.** `README.md`, `CLAUDE.md` and boom's comments say "a
  drive that no account holds" where they said "the drive `local`" or
  "a machine with no cloud".
- The drive that a command takes where none is named stays `local`
  here (`boom-takes-the-named-drive-else-its-repositorys-else-the-default`
  is a change of its own).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: a drive syncs, and boom host sends and fetches its
  files, only where an account's `host.toml` names it; a drive that no
  account holds, whatever its id, and a drive that the host's own
  `host.toml` lists, has no backend and sends and fetches no file.
- `ledger-events`: each drive keeps its files in its own
  `files.sqlite`, the only home of the files of a drive that no account
  holds.

## Impact

- `crates/boom/src/host.rs`: `Accounts::naming` asks weir-resident's
  `DriveId::is_local`, and its comments and those of the module speak
  of an account's `host.toml` and a drive that no account holds.
- `crates/boom/src/store.rs` and `crates/boom/src/files.rs`: comments
  that name the decision on boom's files.
- The tests in `crates/boom/src/tests/` (`host.rs`, `sends.rs`,
  `fetches.rs` and `images.rs` or `page.rs`).
- `README.md` and `CLAUDE.md`.
- No change to the schema, the events, the judge, the tables, the
  plugin or the site. No change to weir.
