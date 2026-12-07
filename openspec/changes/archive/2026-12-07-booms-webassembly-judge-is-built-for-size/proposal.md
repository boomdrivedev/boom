## Why

The page and the cloud load Boom's judge as WebAssembly
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly@ffba457dd6e9`),
and boom's flake gives it as the package `boom-judge-wasm`
(`booms-flake-gives-booms-webassembly-judge-as-a-package@8eb34909ceed`,
proposed). Today the script builds it with cargo's release profile,
which is optimised for speed, and leaves it as wasm-bindgen writes it:
7,220,148 bytes, 1,816,157 compressed with gzip, of which 2,437,842 are
the names of its functions.

The chore's brief: "Boom's flake builds its WebAssembly judge for size:
optimised for size, stripped of debug data and run through wasm-opt, and
Boom's example ledgers still give the same tables in both builds."

## What Changes

- The workspace's `Cargo.toml` gives the profile `wasm`: the release
  profile, optimised for size (`opt-level = "z"`), with link-time
  optimisation in one codegen unit, no debug data and its debug data
  stripped.
- `crates/judge/build-wasm.sh` builds the module with that profile,
  then runs wasm-opt for size over the module that wasm-bindgen writes,
  which strips its names, its producers and its target features. The
  module is 2,844,935 bytes, 1,021,050 compressed with gzip, and holds no
  custom section.
- wasm-opt is binaryen's: the shell takes binaryen from the flake's
  nixpkgs, as `flake.lock` locks it, and asserts its release, so
  `judge:test` and the flake's package run one wasm-opt. `root:toolchain`
  holds the wasm-opt on `PATH` to that release, and `nix:test` holds the
  package's.
- The WebAssembly test reads the module's sections and holds that it
  holds no custom section. It replays the example ledgers through the
  module built for size, as before, and boom's own suite replays them
  through the machine's build, which does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `judge`: a new requirement, "The WebAssembly module is built for
  size"; the flake's package builds with the shell's wasm-opt; the
  toolchain pins wasm-opt.

## Impact

- `Cargo.toml`: the profile `wasm`.
- `crates/judge/build-wasm.sh`, `crates/judge/test-wasm.sh` and
  `crates/judge/tests/wasm/examples.test.mjs`.
- `devenv.nix`, `check-toolchain.sh` and `moon.yml`'s `toolchain`.
- `nix/packages/boom-judge-wasm.nix`, `flake.nix`'s comment and
  `nix/tests/packages.nix`.
- `README.md` and `CLAUDE.md`.
- No change to the judge's source, the machine's build, an event or a
  table.
