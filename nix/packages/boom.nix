# boom's binary, built by cargo from the flake's own tree with the Rust
# .prototools pins
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision).
# It carries the flake's revision and no version, and its build takes
# nothing from outside its tree but that revision, as BOOM_REVISION
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree;
# no-file-of-a-tree-carries-a-version).
{
  lib,
  stdenv,
  makeRustPlatform,
  rust,
  src,
  lockFile,
  revision,
}:
let
  platform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
platform.buildRustPackage {
  name = "boom";
  inherit src;
  # Each git package of Cargo.lock at the revision the lock names, by the
  # hash git-crates.nix holds beside that revision, which boom-judge-wasm
  # builds from too (a-tools-flake-takes-each-git-dependency-from-its-lock).
  cargoLock = {
    inherit lockFile;
    outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./git-crates.nix);
  };
  # bindgen's libclang and C headers, on Linux alone: LiveStore's crates
  # turn on rusqlite's `session` feature, which turns on libsqlite3-sys's
  # `buildtime_bindgen`, so bindgen runs at each build, and in the sandbox
  # on Linux it finds no libclang without the hook.
  nativeBuildInputs = lib.optionals stdenv.hostPlatform.isLinux [ platform.bindgenHook ];
  # SQLite and AWS-LC built from their crates' own sources, as a cargo build
  # in the devenv shell and in CI builds them: libsqlite3-sys its bundled
  # SQLite, which rusqlite's `bundled` feature asks for, and aws-lc-sys its
  # own AWS-LC. nixpkgs' cargoSetupHook sets both variables to 1 before
  # configure, to take a system SQLite and AWS-LC that this package does
  # not give, so they are set to 0 after it.
  postConfigure = ''
    export LIBSQLITE3_SYS_USE_PKG_CONFIG=0
    export AWS_LC_SYS_USE_SYSTEM=0
  '';
  cargoBuildFlags = [
    "-p"
    "boom"
  ];
  # The tests run in the devenv shell, through moon, in the gate.
  doCheck = false;
  # The flake's revision, which the binary's build reads.
  env.BOOM_REVISION = revision;
  passthru = { inherit revision; };
  meta = {
    description = "A ledger of what a project has claimed about itself";
    homepage = "https://github.com/boomdrivedev/boom";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
    mainProgram = "boom";
  };
}
