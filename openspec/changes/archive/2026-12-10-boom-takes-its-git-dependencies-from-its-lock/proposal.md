## Why

boom's flake builds boom and its WebAssembly judge from `Cargo.lock`.
Cargo.lock names weir's crates and LiveStore's crates by git, each at a
revision. Nix fetches a git crate only by a hash, so the flake keeps a
hash for each git crate in `nix/packages/cargo-hashes.nix`. That file
holds no revision, and no gate checks it. A change that moves weir's
revision in the lock and not the hash leaves a flake that builds
nowhere, and no gate builds the flake. On 2026-12-08 and 2026-12-09 a
stale hash of weir broke sluice's flake and then flume's in this way.

The claim `a-tools-flake-takes-each-git-dependency-from-its-lock@39cf83003b1d`
says how each tool of the family keeps its git crates: the flake takes
each one from the revision that its lock names. Where Nix needs a hash,
sluice's one check, in each tool's gate, holds the hash to the source
that the shell fetched. sluice owns that check, and a tool calls it and
keeps no copy of it.

## What Changes

- `nix/packages/cargo-hashes.nix` becomes `nix/packages/git-crates.nix`,
  in sluice's form: each git crate of `Cargo.lock`, by
  `<name>-<version>`, to the revision its hash was taken at and the hash
  of its tree there. `boom` and `boom-judge-wasm` take their hashes from
  it.
- boom's devenv shell takes sluice's tree at a release, `v0.122.0`, as
  the input `sluice`, which is not a flake. The shell fetches each git
  source of `Cargo.lock` at the revision that the lock names, with
  sluice's `nix/git-trees.nix`, and gives the trees to the checks as
  `BOOM_GIT_TREES`. It gives sluice's check, `nix/tests/git-crates.nix`,
  as `BOOM_GIT_CRATES_CHECK`.
- `nix:typecheck`, which the gate runs, calls sluice's check on
  `Cargo.lock`, `nix/packages/git-crates.nix` and the trees. It fails
  where a git crate has no entry, an entry is of no git crate, an
  entry's revision is not the lock's, or a hash is not the hash of the
  tree at that revision. It fetches nothing and builds nothing. So a
  move of a pin in the lock fails in the change that makes it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-version`: the flake takes each git crate from the revision
  that `Cargo.lock` names, and the gate holds each hash to its tree.

## Impact

- `nix/packages/git-crates.nix`, `nix/packages/boom.nix`,
  `nix/packages/boom-judge-wasm.nix`: the hashes with their revisions.
- `devenv.yaml`, `devenv.lock`, `devenv.nix`: the input `sluice`, and
  `BOOM_GIT_TREES` and `BOOM_GIT_CRATES_CHECK`.
- `nix/check.sh`, `nix/tests/default.nix`, `nix/tests/lib.nix`,
  `nix/tests/typecheck.nix`, `nix/moon.yml`: the case of the check in
  `nix:typecheck`.
- No change to boom, its judge or its plugin. The flake's packages build
  the same tree from the same sources.
- sluice's flake does not give the check as an output yet. Until it
  does, boom reads the check from sluice's tree at a release, as it
  reads flume's `site/packages.nix`.
