# boom's binary, built by cargo from the flake's own tree with the Rust
# .prototools pins
# (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version).
# Its version is the one the flake reads from Cargo.toml's
# [workspace.package] and nothing else, so a build of a release's tag says
# the release's version and a build of main says 0.0.0
# (a-build-takes-its-version-from-its-tree; main-names-version-0-0-0).
{
  lib,
  stdenv,
  makeRustPlatform,
  rust,
  src,
  lockFile,
  version,
}:
let
  platform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
platform.buildRustPackage {
  pname = "boom";
  inherit version src;
  # Each git package of Cargo.lock by its hash (cargo-hashes.nix), which
  # boom-judge-wasm builds from too.
  cargoLock = {
    inherit lockFile;
    outputHashes = import ./cargo-hashes.nix;
  };
  # bindgen's libclang and C headers, on Linux alone: LiveStore's crates
  # turn on rusqlite's `session` feature, which turns on libsqlite3-sys's
  # `buildtime_bindgen`, so bindgen runs at each build, and in the sandbox
  # on Linux it finds no libclang without the hook.
  nativeBuildInputs = lib.optionals stdenv.hostPlatform.isLinux [ platform.bindgenHook ];
  cargoBuildFlags = [
    "-p"
    "boom"
  ];
  # The tests run in the devenv shell, through moon, in the gate.
  doCheck = false;
  meta = {
    description = "A ledger of what a project has claimed about itself";
    homepage = "https://github.com/boomdrivedev/boom";
    license = lib.licenses.mit;
    mainProgram = "boom";
  };
}
