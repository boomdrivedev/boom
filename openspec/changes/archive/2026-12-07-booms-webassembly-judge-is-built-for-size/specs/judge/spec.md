## ADDED Requirements

### Requirement: The WebAssembly module is built for size

The script that builds the WebAssembly module SHALL build it with cargo's profile `wasm`, which is optimised for size, with link-time optimisation in one codegen unit and its debug data stripped. It SHALL then run the module through wasm-opt for size, which strips its names, its producers and its target features. The module SHALL hold no custom section.

#### Scenario: The module holds no custom section

- **WHEN** `judge:test` builds the WebAssembly module with the script and reads its sections
- **THEN** the module holds no custom section: no debug data, no names, no producers and no target features

#### Scenario: The reader of sections finds a custom section

- **WHEN** the WebAssembly test reads the sections of a module that holds a type section and the custom section `name`
- **THEN** it finds the custom section `name` alone

## MODIFIED Requirements

### Requirement: The flake gives the WebAssembly module as a package

boom's flake SHALL give, for each system that it gives, the package `boom-judge-wasm`: the WebAssembly module of `boom-judge` and its bindings for a JavaScript host, built from the flake's own tree at the `boom` package's version. Its build SHALL run the script that `judge:test` builds the module with, its wasm-bindgen CLI SHALL be the version that `Cargo.lock` locks, and its wasm-opt the binaryen release that `devenv.nix` asserts.

#### Scenario: Every system's module evaluates

- **WHEN** `nix:typecheck` evaluates the flake with no store
- **THEN** the package `boom-judge-wasm` of each system that the flake gives evaluates to a derivation

#### Scenario: The module at boom's version, by the crate's script

- **WHEN** `nix:test` evaluates the flake's `boom-judge-wasm` for each system
- **THEN** its version is that system's `boom` package's, its build runs the script that `judge:test` builds the module with, its wasm-bindgen CLI is the version that `Cargo.lock` locks for the crate wasm-bindgen, and its wasm-opt is the binaryen release that `devenv.nix` asserts

### Requirement: The toolchain pins the WebAssembly target and its bindings

The Rust that the tree pins SHALL be installed with the target `wasm32-unknown-unknown`. The wasm-bindgen CLI SHALL be the release that `devenv.nix` pins, which is the version of the crate wasm-bindgen that `Cargo.lock` locks. wasm-opt SHALL be the binaryen release that `devenv.nix` takes from the flake's nixpkgs and asserts. `root:toolchain` SHALL fail where any of these does not hold.

#### Scenario: The toolchain checked

- **WHEN** `root:toolchain` runs in boom's shell
- **THEN** it says that the pinned Rust has the target `wasm32-unknown-unknown`, that wasm-bindgen is the version that `Cargo.lock` locks and that wasm-opt is the binaryen release that `devenv.nix` asserts
