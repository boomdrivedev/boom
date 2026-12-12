# Verify: booms-flake-gives-boom-and-its-plugin-at-one-revision

The branch `change/booms-flake-gives-boom-and-its-plugin-at-one-revision`
at `9ca8bce4`, cut from `bolt/boom-is-released-by-timbers-publish`.
The work holds and the checks pass. The change is ready to archive.

## Checks

`sluice exec bolt/boom-is-released-by-timbers-publish` with no command
ran the checks of the projects that the branch affects since `aeab020`
on the bolt. It exited 0: `passed: 16 tasks`, with results recorded for
`9ca8bce`.

| project | tasks |
|---|---|
| `boom` | format, lint, typecheck |
| `judge` | format, lint, typecheck |
| `claude-code` | format, lint, typecheck |
| `nix` | lint, typecheck |
| `site` | format, lint, typecheck (after `site:install`) |
| `models` | typecheck |
| `root` | format |

`nix:typecheck` evaluated the flake against a dummy store, so each
system's `boom`, `boom-claude-plugin` and `boom-judge-wasm`, and each
module, evaluated to a derivation. `judge:lint` printed cargo-deny's
`no-license-field` warning for `livestore-schema v0.0.0`, which it
prints on the bolt too, and passed.

`nix:test` is in the layer `check-fast`, which no gate runs, and this
stage ran no check beyond sluice's. The apply stage ticked tasks 1.1,
2.1 and 2.2 on it. Below, each scenario is checked against the case of
`nix:test` that holds it, read against the spec.

## OpenSpec

- `openspec instructions apply --change
  booms-flake-gives-boom-and-its-plugin-at-one-revision --json`:
  `state: all_done`, with all six tasks (1.1, 2.1, 2.2, 3.1, 3.2 and
  3.3) done.
- `openspec validate booms-flake-gives-boom-and-its-plugin-at-one-revision
  --strict`: `Change 'booms-flake-gives-boom-and-its-plugin-at-one-revision'
  is valid`.

## Claims

The claims that the change cites are accepted:
`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`,
`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`,
`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`
and `a-change-rewrites-each-purpose-it-makes-false-in-its-branch@7012cb0738ef`.

## Requirements and scenarios

### release-version

- **The flake gives boom and its plugin at one revision.**
  `flake.nix` computes `revision = self.rev or self.dirtyRev or
  "unknown"`, reads no version from `Cargo.toml`, and hands `revision`
  to `nix/packages/boom.nix`. That package takes `name = "boom"`, gives
  no `version`, gives `passthru.revision` and sets
  `env.BOOM_REVISION`. `nix/packages/claude-plugin.nix` takes
  `name = "boom-claude-plugin"` and `boom`'s `revision`.
  - *Every system evaluates*: `nix:typecheck` passed in sluice's run.
  - *No version*: "The packages name no version" in
    `nix/tests/packages.nix` holds each system's three packages to no
    `version`, and `boom` to `BOOM_REVISION` with no `BOOM_VERSION`.
  - *The flake's revision*: "The packages carry the flake's revision"
    evaluates the flake through `outputsAt` (`nix/tests/lib.nix`). It
    does so once with a `rev` of 40 hex digits and once with a
    `dirtyRev`. Each time, it holds each system's three packages'
    `revision` and `boom`'s `BOOM_REVISION` to that value.
  - *The plugin at boom's revision*: "The plugin is at boom's revision"
    and "The plugin is the tree's".
- **A build takes its version from its tree alone (modified).**
  - *The flake's package*: "The packages name no version".
  - *Nothing handed to the build*: unchanged by this change. The
    release workflow is not in its diff.
- **The flake gives a release's boom and plugin at one version
  (removed).** No package gives a `version`, and no case reads one.

### host-module

- **boom and its plugin are of one revision.** In
  `nix/modules/boom.nix`, the assertion reads `revision or null` of
  `services.boom.package` and of `services.boom.plugin`. It fails only
  where both give a revision and the two differ. Its message names both
  options and both revisions, and it compares no versions.
  - *A boom and a plugin of two revisions*: the case of that name in
    `nix/tests/modules.nix`, on each platform, gives `aaaaaaa` and
    `bbbbbbb`. It requires a failure that names
    `services.boom.package`, `aaaaaaa`, `services.boom.plugin` and
    `bbbbbbb`.
  - *A host's boom with no revision*: the case of that name requires
    no failure.
  - *Two versions of one revision*: the case of that name gives
    versions `9.9.9` and `9.9.8` at revision `aaaaaaa`, and requires no
    failure.
- **boom and its plugin are of one release (removed).** The module no
  longer reads `version`.

### judge

- **The flake gives the WebAssembly module at boom's revision.**
  `nix/packages/boom-judge-wasm.nix` takes `name = "boom-judge-wasm"`,
  gives no `version`, and gives `passthru.revision` from `boom`'s
  `revision`. It keeps `wasmBindgen` and `wasmOpt`.
  - *Every system's module evaluates*: `nix:typecheck` passed.
  - *The module at boom's revision, by the crate's script*: "The
    packages name no version", "The WebAssembly judge is at boom's
    revision", and the unchanged "The WebAssembly judge is built by the
    crate's script".
- **The flake gives the WebAssembly module as a package (removed).** It
  is replaced by the requirement above.

### The words in place

- The comments of `flake.nix`, `nix/packages/*.nix`,
  `nix/modules/boom.nix`, `nix/tests/*.nix`, `nix/check.sh`,
  `nix/inputs.nix` and `nix/moon.yml`, the two comments on the flake's
  checks in `devenv.nix`, and the one on the flake's checks' tools in
  `check-toolchain.sh` cite the accepted claims in place of the
  superseded ones.
- The Purposes of `openspec/specs/host-module/spec.md` and
  `openspec/specs/release-version/spec.md` say "revision", rewritten in
  place as task 3.2 and
  `a-change-rewrites-each-purpose-it-makes-false-in-its-branch` require.
- `README.md`'s Install section and its row of `flake.nix`, `nix/` say
  "revision". CLAUDE.md's sentence on boom's flake cites the accepted
  decision.

## Outside this change's tasks

`check-toolchain.sh:88`, the comment on the plugin's checks' tools,
still cites the superseded
`a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`.
Task 3.1 and design 5 name only the comment on the flake's checks'
tools in that file. The citation does not affect what this change
requires.
