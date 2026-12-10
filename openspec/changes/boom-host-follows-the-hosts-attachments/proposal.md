## Why

On 2026-12-10 deneb's `boom host` lost its sync with the drive's object
and never held it again. It had opened the drive's store at 00:08Z,
when `host.toml` named the cloud at `https://staging.boomdrive.dev`.
At 04:44Z the host was attached again to production, at
`https://app.boomdrive.dev`, and production's first deploy took the
stores' objects from staging, so `staging.boomdrive.dev` stopped
serving `/sync`. weir-resident fixes a store's backend while the store
is open, and asks for each sync token at the origin that `host.toml`
names at the ask. So `boom host` asked production for its tokens and
opened its socket at staging's address each half minute, for hours.
Each upgrade was refused before production's door logged it, and the
events that it committed after entry 3990 waited on the host.

flume host and sluice already follow the host's attachments: each
compares an open store's `host.toml` and backend with the files as they
stand, and opens the store again where they differ
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).
`boom host` never did.

## What Changes

- **boom host follows the host's attachments.** At each look, once a
  second, `boom host` reads what attaches each store that it holds: the
  first `host.toml` of the accounts that reads and names the drive, and
  the backend that the file gives
  (`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`).
  Where the file or the backend is not the one the store opened with,
  it shuts the store and opens it again with the files' own, and says
  so in its log. The store then syncs with the cloud that the files
  name, and its events that wait to push go there.
- **A store that does not open again** is opened at each look until it
  does, and its failure is said once an hour in the same words.
- **A `host.toml` that does not read**, as one that an attach is
  writing, moves no store: the store stays as it is until the files
  read.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: boom host follows the host's attachments.

## Impact

- `crates/boom/src/host.rs`: `Accounts::attaching`, and
  `Host::follow_attachments` at each look.
- `crates/boom/src/tests/cloud.rs`: the stand-in records each upgrade
  of `/sync`.
- `README.md` and `CLAUDE.md`: boom host follows the host's
  attachments.
