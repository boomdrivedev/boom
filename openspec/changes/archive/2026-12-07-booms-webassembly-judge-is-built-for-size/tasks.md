# Tasks

Each scenario of the delta spec `judge` is proved by the moon task that
its task names, run as written. The judge's source and the machine's
build do not change, so boom's own suite replays the examples through
the machine's build with no change.

## 1. The build for size

- [x] 1.1 The workspace's `Cargo.toml` gives `[profile.wasm]`, which inherits `release` with `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `debug = false` and `strip = "debuginfo"`, its comment saying why the symbols stay (design, decisions 1 and 2). `crates/judge/build-wasm.sh` builds with `cargo build --profile wasm --locked -p boom-judge --target wasm32-unknown-unknown`, runs wasm-bindgen over `wasm32-unknown-unknown/wasm/boom_judge.wasm`, then `wasm-opt -Oz --strip-debug --strip-producers --strip-target-features` over `boom_judge_bg.wasm` in place (design, decision 3). `devenv shell -- moon run judge:test` passes, with the replay of each example among its tests (judge, "An example replayed by the WebAssembly judge"), and `devenv shell -- moon run boom:test` passes (judge, "An example replayed by the native judge")
- [x] 1.2 `devenv.nix` takes binaryen from the flake's nixpkgs through `nix/inputs.nix`, asserts `flakePkgs.binaryen.version == "133"` and adds it to `packages`, its comment naming the flake's package and `tools-at-their-pinned-versions`. `check-toolchain.sh` reads that release from `devenv.nix` and holds `wasm-opt --version` to it, and `moon.yml`'s comment on `toolchain` names wasm-opt (design, decision 4). `devenv shell -- moon run root:toolchain` passes and says that wasm-opt is 133 (judge, "The toolchain checked")
- [x] 1.3 `crates/judge/tests/wasm/examples.test.mjs` gives one function `customSections`, which reads a module's sections and gives the name of each custom section in order. One test holds that the module that the script built gives none (judge, "The module holds no custom section"), and one that a module of a type section and the custom section `name` gives `["name"]` (judge, "The reader of sections finds a custom section") (design, decision 5). `devenv shell -- moon run judge:test`, `devenv shell -- moon run judge:format` and `devenv shell -- moon run judge:lint` pass

## 2. The flake's package

- [x] 2.1 `nix/packages/boom-judge-wasm.nix` takes `binaryen`, has it among `nativeBuildInputs` with a comment naming the shell's assertion, and gives it as `passthru.wasmOpt`; its first comment and `flake.nix`'s say that the module is built for size. `nix/tests/packages.nix` reads the release that `devenv.nix` asserts of binaryen and holds, for each system, that `passthru.wasmOpt.version` is it, in a case whose failure names the system and both values (design, decision 4). `devenv shell -- moon run nix:test` passes (judge, "The module at boom's version, by the crate's script"), and `devenv shell -- moon run nix:typecheck` (judge, "Every system's module evaluates") and `devenv shell -- moon run nix:lint` pass

## 3. The pages

- [x] 3.1 `README.md` and `CLAUDE.md` say, in Plain, that boom's flake gives the module built for size. `devenv shell -- moon run root:format` and `devenv shell -- moon run root:terms` pass

## 4. The checks

- [x] 4.1 Run `judge:format`, `judge:lint`, `judge:typecheck`, `judge:test`, `boom:test`, `nix:lint`, `nix:typecheck`, `nix:test`, `root:format`, `root:toolchain`, `root:specs`, `root:changes` and `root:terms` through `sluice exec main`
