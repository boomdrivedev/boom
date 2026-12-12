# Design

## Context

See proposal.md for why. Today:

- `flake.nix` reads `version` from `Cargo.toml`'s
  `[workspace.package]`. It gives that version to `boom`
  (`nix/packages/boom.nix`) and to `boom-judge-wasm`
  (`nix/packages/boom-judge-wasm.nix`).
- `boom-claude-plugin` (`nix/packages/claude-plugin.nix`) takes
  `boom`'s version.
- `services.boom` (`nix/modules/boom.nix`) asserts that the package's
  `version` and the plugin's `version` are one, where both give one.
- `nix:test` holds these with the cases in `nix/tests/packages.nix` and
  `nix/tests/modules.nix`, which `nix/check.sh` evaluates against no
  store. `nix/tests/lib.nix` calls the flake's outputs with a `self`
  that is the tree by its path, with no `rev`.
- boom's binary has no `build.rs`, and says `CARGO_PKG_VERSION`.

The claims that bind this change:

- `a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`,
  the brief's decision.
- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`.
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`.
- `plugins-come-from-the-tools-flake@78305fd0bae0`.
- `booms-flake-gives-booms-webassembly-judge-as-a-package@8eb34909ceed`.
- `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands@3606a9370223`,
  whose words say that boom's own module loads boom's plugin, at the
  plugin of the boom beside it.

The bolt `boom-is-released-by-timbers-publish` holds this change and the
open change `boom-is-versioned-by-timbers-publish`. That change takes
the version out of `Cargo.toml` and the plugin's manifest, has the
binary name its revision and its build, and publishes each landing
through timber's publish. This change is the flake's half of the same
decision, and it changes no file that the other change's brief names.

## Goals / Non-Goals

**Goals:**

- The flake reads no version from the tree, so it evaluates whether
  `Cargo.toml` gives a version or not.
- `boom`, `boom-claude-plugin` and `boom-judge-wasm` of each system are
  of one revision, and each says which.
- `boom`'s build gets the revision in the variable that the binary's
  build reads.
- `services.boom` holds boom and its plugin to one revision.

**Non-Goals:**

- The binary's `--version` and its `build.rs`. The other change reads
  `BOOM_REVISION` there, as timber's `crates/timber/build.rs` reads
  `TIMBER_REVISION`.
- A version written beside the binary, for a host that installs a
  version's tag. The proposed
  `a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`
  asks for one, and sluice's open change gives `withVersion` for it.
  It is not accepted, and the change that makes boom read its version
  owns the file and its writer. The module takes
  `services.boom.package` as it is given, so a package with a version
  written beside it installs through the module unchanged.
- Boomdrive's set, which reads the `version` of boom's packages. Its
  own change reads their `revision`.

## Decisions

### 1. The flake's revision is timber's expression

`flake.nix` computes `revision = self.rev or self.dirtyRev or
"unknown"`, as timber's flake does (boomdrivedev/timber main 75d7c033,
`revision`), and as millpond's and headwater's do. It is the commit the
flake is evaluated at, the dirty revision of a tree with changes, or
`unknown` for a tree that git does not hold.

- Not taken: `self.shortRev`. The full commit names one tree in any
  repository, and the family's flakes give it.
- Not taken: a version made of the date and the revision, such as
  `0-unstable-2026-12-12`. It is a version by another name, written
  into a file of the tree (`no-file-of-a-tree-carries-a-version`).

### 2. Each package gives no version and carries the revision

Each of `boom`, `boom-claude-plugin` and `boom-judge-wasm` takes `name`
in place of `pname` and `version`, since mkDerivation needs a version
beside a `pname`. Each gives `passthru.revision`. `boom` takes the
revision as an argument from `flake.nix`. The plugin and the judge take
`boom`'s `revision`, so one value names all three. sluice's open change
`sluice-is-versioned-by-timbers-publish` names its package the same way
(its decision 5).

`boom` hands its build the revision as `env.BOOM_REVISION`. The name
follows `TIMBER_REVISION`, `MILLPOND_REVISION` and `HEADWATER_REVISION`
in those tools' flakes. Until the other change's `build.rs` reads it,
the variable changes nothing in the binary, and `src = self` already
gives each commit a derivation of its own.

A probe against the flake's nixpkgs, through the pinned nix and a dummy
store, evaluated `buildRustPackage` with `name = "boom"`, no `version`,
`passthru.revision` and `env.BOOM_REVISION` to a derivation named
`boom`, with no `version` attribute.

- Not taken: a placeholder version such as `unversioned`. herdr needs
  one in its manifest. Nix does not need one, and a placeholder in a
  file of the tree is what `no-file-of-a-tree-carries-a-version` lists
  as a break.
- Not taken: the revision as the package's `version`. A reader of
  `version`, such as Boomdrive's set, would take a commit for a version
  and order it as one.

### 3. The module compares revisions alone

The assertion reads `revision or null` of `services.boom.package` and of
`services.boom.plugin`. It fails where both give one and they differ.
Its message names both options and both revisions:

```text
services.boom.package is boom of revision aaaaaaa, and services.boom.plugin is boom's plugin of revision bbbbbbb: give both from one revision of boom.
```

A package or a plugin with no `revision` is not refused, as a package
with no version was not refused before: a host's own build, or a boom
that another installer gives. The module compares no versions. Two
packages of one revision are one build, whatever version an installer
writes beside each.

- Not taken: compare versions too, where both give one. The flake's
  packages give none, and two versions of one revision name one build.
- Not taken: compare the plugin's store path with the flake's. A host's
  own plugin of the same commit is another derivation, and the module
  would refuse it.

### 4. The cases

- `nix/tests/lib.nix` gives `outputsAt`: the flake's outputs called with
  a `self` that also carries the attributes it is given, such as
  `rev` or `dirtyRev`. The `outputs` it gives already stay as they are.
- `nix/tests/packages.nix`:
  - "The packages name no version": no system's three packages give a
    `version`, and `boom` hands its build `BOOM_REVISION` and no
    `BOOM_VERSION`. It replaces "The package's version is the tree's".
  - "The packages carry the flake's revision": with `outputsAt { rev =
    <40 hex digits>; }`, and again with `outputsAt { dirtyRev =
    "<40 hex digits>-dirty"; }`, each system's three packages give that
    revision, and `boom` hands it as `BOOM_REVISION`.
  - "The plugin is at boom's revision" and "The WebAssembly judge is at
    boom's revision" replace the two cases of boom's version.
- `nix/tests/modules.nix` replaces "A host's boom of another release"
  and "A host's boom with no version" with three cases on each
  platform. Each gives its own packages, `runCommand` derivations with
  `passthru.revision` and, for the third, a `version`, so the cases do
  not depend on the flake's packages:
  - "A boom and a plugin of two revisions".
  - "A host's boom with no revision".
  - "Two versions of one revision".

### 5. The words in place

- The comments of `flake.nix`, `nix/packages/*.nix`,
  `nix/modules/boom.nix`, `nix/tests/*.nix`, `nix/check.sh`,
  `nix/inputs.nix` and `nix/moon.yml` cite
  `a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision`
  in place of the superseded
  `a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`,
  and `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`
  in place of `a-build-takes-its-version-from-its-tree` and
  `main-names-version-0-0-0`. So do the comments on the flake's checks
  in `devenv.nix` and `check-toolchain.sh`
  (`a-code-comment-says-its-point-or-names-a-claim`).
- The Purposes of `host-module` and `release-version` say "revision"
  where they said the flake's one release or one version. No delta
  carries a Purpose, so the change rewrites them in place
  (`a-change-rewrites-each-purpose-it-makes-false-in-its-branch`).
- `README.md`'s Install section says that the flake gives the plugin at
  boom's revision and that the module holds both to one revision. Its
  row of `flake.nix`, `nix/` says "at one revision". CLAUDE.md's
  sentence on boom's flake says the same.

`plugins-come-from-the-tools-flake` says "at the version of that tool".
This change keeps it: a version's tag names one commit, so the plugin
at boom's revision is the plugin at boom's version. No claim of this
change's is new. Each choice above applies an accepted claim, and is
recorded here.

## Risks / Trade-offs

- [The two open changes of the bolt both touch `release-version`] →
  This change adds "The flake gives boom and its plugin at one
  revision", removes "The flake gives a release's boom and plugin at one
  version", and modifies the scenario "The flake's package" of "A build
  takes its version from its tree alone". The other change rewrites the
  release's requirements, that one among them. Each validates alone
  against the tree's specs. The second to archive applies its delta to
  the specs that the first wrote, and its branch rewrites its delta
  where the first removed or rewrote that requirement.
- [The two changes both edit the README's Install section and
  CLAUDE.md's sentence on the release] → This change edits only the
  words on the flake and the module. A merge of the two branches keeps
  both edits.
- [Boomdrive's set reads `version` from `boom` and
  `boom-claude-plugin`] → The set pins boom at a tag. Its tests fail
  only once it pins a tag past this change, and its own change compares
  `revision`.
- [A flake of a tree that git does not hold gives `unknown`] → All
  three packages of that flake give `unknown`, and the module takes
  them as one revision. They come from that one tree.

## Migration Plan

No state moves. A host takes this change when its configuration pins a
tag of boom past it. The rollback is a revert of the change.
