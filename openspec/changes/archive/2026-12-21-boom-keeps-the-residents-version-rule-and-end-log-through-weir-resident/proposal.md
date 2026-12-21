## Why

On 2026-12-12 boom 0.37.0's hooks asked boom host 0.39.0 to end, a
person's `boom accept` lost its host while the key signed, and boom host
wrote no line of why it ended. One rule now holds for every resident
(`an-older-client-never-ends-a-newer-resident`,
`a-resident-writes-why-it-ends`), and weir-resident holds it in one
implementation (`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`).
boom keeps a copy of its own: three release numbers and no prerelease,
an end at any newer command's ask, no record of the newest version that
has run, and an end in words of its own; and its flake's `withVersion`
refuses the prerelease that a bolt's install gives
(`a-tool-reads-its-version-from-the-package-that-installed-it`).

## What Changes

- **boom takes weir at d9d6029e.** Every weir crate that boom and its
  judge take moves to weir main's revision d9d6029e, whose weir-resident
  takes SemVer prereleases, a prerelease below its release, and gives
  the resident's version rule and end line. boom opens its stores
  through that revision's opening, each store where it lies today.
- **A version is SemVer, read by weir-resident.** A running boom reads
  `boom.version` beside its executable with weir-resident's parse: a
  SemVer version with no build metadata, a prerelease among them, such
  as `0.45.3-pre.2`. Versions order by weir-resident's SemVer precedence,
  and boom keeps no order of its own.
- **boom host keeps the newest version that has run.** Its start raises
  weir-resident's record of the newest version in `resident/` of the
  folder that `--store` names, and a `boom host` older than the record,
  or of no version where a record is there, starts none, says why and
  exits 3.
- **A newer command has boom host hand over; an older one never ends
  it.** A command reaches boom host through weir-resident's reach: a
  newer command asks it to take over one time, and it ends; an older
  command, and one of no version, uses it as it is. boom host answers
  each ask to end or to take over through weir-resident's run, and
  refuses one from a client older than the newest version, or of no
  version, naming why.
- **A command older than the newest starts no boom host.** A write to a
  drive whose store syncs, from a boom older than the record, starts no
  `boom host`, says why on its standard error, and commits with the
  store opened alone.
- **boom host writes why it ends.** Its last line is weir-resident's:
  idle with its limit, a take-over with the version that takes over, a
  client's ask with the client's version and process id, a signal, or an
  error. A start after a run that left no line writes that the last run
  ended with no line.
- **withVersion takes a prerelease.** `nix/packages/boom.nix`'s
  `withVersion` takes each SemVer version with no build metadata that
  weir-resident's parse reads, and refuses the rest. One table of cases
  holds the flake's pattern to weir-resident's parse, and a case of
  `nix:test` evaluates the package at `0.45.3-pre.2`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `boom-host`: boom host opens each store where it lies, keeps the
  newest version that has run, refuses a start older than it, answers an
  ask to end or to take over by the version rule, and writes why it ends;
  a command reaches boom host and starts one by that rule.
- `versioning`: a running boom reads a SemVer version with a prerelease,
  versions order by SemVer precedence, `withVersion` takes a prerelease,
  and a newer package has an older package's boom host hand over.

## Impact

- `Cargo.toml`, `crates/boom/Cargo.toml`, `Cargo.lock` and
  `nix/packages/git-crates.nix`: weir's crates at d9d6029e, with
  weir-drive-id, and their trees' hashes.
- `crates/boom/src/version.rs`: weir-resident's `Version` in place of
  boom's own.
- `crates/boom/src/host.rs` and `crates/boom/src/store.rs`: the opening
  of a store, the client's reach, the start, the answers to `end` and
  its take-over, and the end of a run, through weir-resident.
- `nix/packages/boom.nix`, `nix/tests/packages.nix` and
  `nix/tests/versions.toml`, new: withVersion's pattern and its cases.
- `README.md` and `CLAUDE.md`: the record of the newest version and the
  end line.
