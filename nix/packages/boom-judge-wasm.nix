# boom's judge as a WebAssembly module and its bindings for a JavaScript
# host, built for size by cargo from the flake's own tree with the Rust
# .prototools pins and run through wasm-opt
# (booms-webassembly-judge-is-built-for-size), by the module's one recipe,
# crates/judge/build-wasm.sh, which the
# module's test builds it with too, so the module that the cloud runs is
# the one that boom's test replays
# (booms-flake-gives-booms-webassembly-judge-as-a-package). It carries the
# boom package's revision and no version
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision;
# a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
{
  lib,
  stdenv,
  makeRustPlatform,
  jq,
  wasm-bindgen-cli_0_2_127,
  binaryen,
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
stdenv.mkDerivation {
  name = "boom-judge-wasm";
  inherit src;
  # Cargo.lock's crates, each git package at the revision the lock names by
  # the hash git-crates.nix holds beside it, vendored so that cargo builds
  # offline (a-tools-flake-takes-each-git-dependency-from-its-lock).
  cargoDeps = platform.importCargoLock {
    inherit lockFile;
    outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./git-crates.nix);
  };
  nativeBuildInputs = [
    rust
    platform.cargoSetupHook
    jq
    # The wasm-bindgen CLI at the release that boom-judge pins the crate
    # wasm-bindgen to, `=0.2.127`, which nix:test holds to Cargo.lock
    # (tools-at-their-pinned-versions).
    wasm-bindgen-cli_0_2_127
    # wasm-opt, which builds the module for size: binaryen of the flake's
    # nixpkgs, which devenv.nix takes too and asserts the release of, so
    # judge:test runs the same wasm-opt, and which nix:test holds to that
    # release (booms-webassembly-judge-is-built-for-size).
    binaryen
  ];
  buildPhase = ''
    runHook preBuild
    sh crates/judge/build-wasm.sh module
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    cp -R module "$out"
    runHook postInstall
  '';
  # The tests run in the devenv shell, through moon.
  doCheck = false;
  passthru = {
    # The wasm-bindgen CLI that it builds with, whose version nix:test reads.
    wasmBindgen = wasm-bindgen-cli_0_2_127;
    # The binaryen that it builds with, whose version nix:test reads.
    wasmOpt = binaryen;
    # The boom package's revision.
    inherit revision;
  };
  meta = {
    description = "boom's judge as a WebAssembly module, with its bindings for a JavaScript host";
    homepage = "https://github.com/boomdrivedev/boom";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
  };
}
