# Proposal

## Why

A boom version is timber's tag on a commit that main landed. boom's
flake gives boom and its Claude Code plugin at one revision, and a host
module that installs both
(`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`).
No file of the tree carries a version
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`), and a build takes
nothing from outside its tree
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
Today the flake reads `Cargo.toml`'s workspace version and gives it to
each package. The host module holds boom and its plugin to one version.
So the flake depends on a version in the tree, and the module compares
a value that the tree will no longer hold.

## What Changes

- **The flake reads no version.** `flake.nix` no longer reads
  `Cargo.toml`. Each system's `boom`, `boom-claude-plugin` and
  `boom-judge-wasm` give no `version`.
- **Each package carries the flake's revision.** The revision is the
  commit that the flake is evaluated at, its dirty revision for a tree
  with changes, or `unknown`. Each package gives it as `revision`.
  `boom`'s build gets it as `BOOM_REVISION`, and no version.
- **The plugin and the WebAssembly judge are at boom's revision.** Each
  comes from the same tree as `boom` and carries `boom`'s revision.
- **BREAKING** **The host module holds boom and its plugin to one
  revision.** `services.boom` refuses a system whose package and plugin
  give two revisions, and names both revisions and both options. It
  compares no versions. A package or a plugin that gives no revision is
  not refused for it.
- The comments of the flake's files, and the README's and CLAUDE.md's
  words on the flake and the module, say "revision" and cite the
  accepted decision.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-version`: the flake gives boom and its plugin at one
  revision, and no version. The flake's package hands its build no
  version. The Purpose's words on the flake change in place.
- `host-module`: boom and its plugin are of one revision, not of one
  release. The Purpose changes in place.
- `judge`: the flake's `boom-judge-wasm` is at the `boom` package's
  revision, and gives no version.

## Impact

- `flake.nix`, `nix/packages/boom.nix`, `nix/packages/claude-plugin.nix`,
  `nix/packages/boom-judge-wasm.nix`, `nix/modules/boom.nix`, and the
  cases in `nix/tests/lib.nix`, `nix/tests/packages.nix` and
  `nix/tests/modules.nix`. The moon project `nix` checks them.
- The comments on the flake's checks in `devenv.nix` and
  `check-toolchain.sh`, `README.md`'s Install section and its row of the
  tree, and CLAUDE.md's words on the flake.
- No binary, crate, plugin file or workflow changes. The open change
  `boom-is-versioned-by-timbers-publish` takes the version out of the
  tree, has the binary name its revision through `BOOM_REVISION`, and
  publishes each landing through timber.
- Boomdrive's set reads `version` from boom's `boom` and
  `boom-claude-plugin`. A pin of boom past this change needs the set's
  own change to compare revisions.
