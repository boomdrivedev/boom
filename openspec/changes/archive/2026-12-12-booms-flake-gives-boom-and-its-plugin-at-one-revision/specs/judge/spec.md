## ADDED Requirements

### Requirement: The flake gives the WebAssembly module at boom's revision

boom's flake SHALL give, for each system that it gives, the package `boom-judge-wasm`: the WebAssembly module of `boom-judge` and its bindings for a JavaScript host, built from the flake's own tree at the `boom` package's revision, and giving no `version`. Its build SHALL run the script that `judge:test` builds the module with, its wasm-bindgen CLI SHALL be the version that `Cargo.lock` locks, and its wasm-opt the binaryen release that `devenv.nix` asserts.

#### Scenario: Every system's module evaluates

- **WHEN** `nix:typecheck` evaluates the flake with no store
- **THEN** the package `boom-judge-wasm` of each system that the flake gives evaluates to a derivation

#### Scenario: The module at boom's revision, by the crate's script

- **WHEN** `nix:test` evaluates the flake's `boom-judge-wasm` for each system
- **THEN** it gives no `version`, its `revision` is that system's `boom` package's, its build runs the script that `judge:test` builds the module with, its wasm-bindgen CLI is the version that `Cargo.lock` locks for the crate wasm-bindgen, and its wasm-opt is the binaryen release that `devenv.nix` asserts

## REMOVED Requirements

### Requirement: The flake gives the WebAssembly module as a package

**Reason**: The flake reads no version from the tree, so the module is at the `boom` package's revision, not its version (`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`).
**Migration**: "The flake gives the WebAssembly module at boom's revision". A reader of the package's `version` reads its `revision`.
