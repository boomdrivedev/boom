# Design

## Context

See proposal.md for why. The design rests on these claims:

- `booms-judge-is-one-crate-that-the-page-runs-as-webassembly`: the page
  and the cloud run Boom's judge as WebAssembly, and Boom's tests replay
  its example ledgers against both builds.
- `booms-flake-gives-booms-webassembly-judge-as-a-package` (proposed):
  one script builds the module, for the test and for the flake's package,
  so the module that the cloud builds is the one that the test replays.
- `booms-webassembly-judge-is-held-to-the-examples-by-bun` (proposed):
  bun replays each example through the module.
- `tools-at-their-pinned-versions`: each tool that a task runs is the
  version that the tree pins.

The measures below are of the module of this tree, built on
aarch64-darwin with Rust 1.99.1, wasm-bindgen 0.2.127 and binaryen 133.

## Decisions

### 1. A profile of its own, optimised for size

The workspace's `Cargo.toml` gives the profile `wasm`, which inherits
`release` and sets `opt-level = "z"`, `lto = true`,
`codegen-units = 1`, `debug = false` and `strip = "debuginfo"`.
`build-wasm.sh` builds with `--profile wasm`. The machine's build, the
release profile, does not change.

| opt-level | after wasm-bindgen | after wasm-opt -Oz |
|---|---|---|
| `3`, the release profile, no LTO | 7,220,148 | |
| `s`, with LTO | 5,306,679 | 3,275,978 |
| `z`, with LTO | 5,575,058 | 2,844,935 |

Options:

- The release profile's own settings. Not taken: boom's binary builds
  with them, and is built for speed.
- `opt-level = "s"`. Not taken: 15% larger after wasm-opt, and the
  example ledgers replay in the same time with `"z"`, about 180 ms for
  the suite in bun with either module.
- `opt-level = "z"` (chosen).

### 2. Debug data stripped, the target features kept for wasm-opt

The profile strips the debug data alone, `strip = "debuginfo"`, and
keeps the symbols. A module stripped of its symbols, `strip = true`, also
loses its section `target_features`, where rustc names the features of
WebAssembly that it used, bulk memory among them. wasm-opt reads that
section, and without it refuses the module:
`memory.copy operations require bulk memory operations`. wasm-bindgen
drops the debug data that remains, and wasm-opt strips the rest:
`--strip-debug` its names, `--strip-producers` its producers and
`--strip-target-features` the features once it has read them. The module
holds no custom section.

Options:

- `strip = true` and the features named to wasm-opt by hand. Not
  taken: a list in the script that a new Rust can outgrow.
- `strip = "debuginfo"`, and wasm-opt reads the features from the
  module (chosen).

### 3. wasm-opt for size, over the module that wasm-bindgen writes

`build-wasm.sh` runs
`wasm-opt -Oz --strip-debug --strip-producers --strip-target-features`
over `boom_judge_bg.wasm` in place, after wasm-bindgen, as wasm-pack
does. wasm-bindgen reads its own section `__wasm_bindgen_unstable` from
the module that rustc writes, so wasm-opt runs after it.

### 4. One wasm-opt for the test and the flake

wasm-opt is binaryen's, which nixpkgs gives under no name of a release.
The shell's nixpkgs, devenv's, gives binaryen 132, and the flake's gives
133. So `devenv.nix` takes binaryen from the flake's nixpkgs, as
`flake.lock` locks it, through `nix/inputs.nix`, and asserts its
release, `133`. The flake's package takes binaryen from the same
nixpkgs. `root:toolchain` holds `wasm-opt --version` to the release that
`devenv.nix` asserts, and `nix:test` holds the package's
`passthru.wasmOpt.version` to it. A move of `flake.lock` that changes
binaryen fails the shell's assertion until `devenv.nix` names the new
release.

Options:

- The shell's own binaryen. Not taken: the test and the flake's package
  run two releases of wasm-opt.
- binaryen built at a release that `devenv.nix` names, from its source.
  Not taken: each host and the flake build binaryen from source, which
  no cache holds.
- The flake's binaryen in the shell (chosen).

### 5. The test holds the module to no custom section

`examples.test.mjs` reads the module's sections, each a byte of its id
and its size, and holds that the module that the script built holds no
custom section, the section of id 0: no debug data, names, producers or
target features. It holds the reader to a module of two sections that
holds one custom section, `name`. The replay of each example, which
`judge:test` runs on the module that the script builds, holds that the
module built for size gives each example's rows and batches.

## Risks

- `opt-level = "z"` can make a page's replay slower than `"3"` on a long
  log. The example ledgers show no difference. A page whose replay is
  slow is measured before the profile changes.
