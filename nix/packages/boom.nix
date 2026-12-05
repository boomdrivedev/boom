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
  # Each git package of Cargo.lock, by `<name>-<version>`, to the hash of
  # fetchgit's tree at the revision Cargo.lock names: LiveStore's crates
  # at livestore-contrib's fc59ceea, and weir's at d6e40942. A revision
  # moves with its hashes, in one commit. A hash is the one
  # `nix hash path` gives of `git archive <rev>`'s tree, which is the
  # tree fetchgit fetches.
  cargoLock = {
    inherit lockFile;
    outputHashes = {
      "livestore-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      "livestore-core-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      "livestore-macros-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      "livestore-schema-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      "livestore-sqlite-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      "livestore-sync-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      "livestore-sync-cf-0.0.0" = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
      "weir-attach-0.0.0" = "sha256-f3CM1jeUkWBL8mdlvOcSMBZ0GoK84haD8Qb5KzVoNfE=";
      "weir-bounded-0.0.0" = "sha256-f3CM1jeUkWBL8mdlvOcSMBZ0GoK84haD8Qb5KzVoNfE=";
      "weir-resident-0.0.0" = "sha256-f3CM1jeUkWBL8mdlvOcSMBZ0GoK84haD8Qb5KzVoNfE=";
      "weir-schema-0.0.0" = "sha256-f3CM1jeUkWBL8mdlvOcSMBZ0GoK84haD8Qb5KzVoNfE=";
    };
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
