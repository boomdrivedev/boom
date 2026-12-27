# boom's binary, built by cargo from the flake's own tree with the Rust
# .prototools pins
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision).
# The program names the tree of the files that it was built from, which its
# build works out from the flake's source, and never a commit or a version,
# so two commits of the same files are one package
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree;
# no-file-of-a-tree-carries-a-version). The flake's revision is beside the
# package, as `revision`, and no input of its build. `withVersion "<version>"` gives
# the same files at that version, with `bin/boom.version` beside the
# binary, which a running boom reads, for an installer that takes a
# version's tag or a bolt's prerelease
# (a-tool-reads-its-version-from-the-package-that-installed-it). So a
# command of a newer version has an older `boom host` take over, and an
# older command uses a newer one as it is
# (an-older-client-never-ends-a-newer-resident).
{
  lib,
  stdenv,
  stdenvNoCC,
  makeRustPlatform,
  gitMinimal,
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
  # A SemVer version with no build metadata, as weir-resident reads a
  # tool's version and a running boom reads `boom.version`, in the POSIX
  # pattern that builtins.match takes: three release numbers, each `0` or
  # at most 19 digits that start with no `0`, so each fits the u64 that
  # SemVer's reading takes, and, after a `-`, a prerelease of identifiers
  # split by `.`, each a number that starts with no `0` or a word of
  # letters, digits and `-` (a-tool-reads-its-version-from-the-package-that-installed-it).
  # nix/tests/versions.toml holds it to what boom reads.
  release = "(0|[1-9][0-9]{0,18})";
  identifier = "(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)";
  semver = "${release}\\.${release}\\.${release}(-${identifier}(\\.${identifier})*)?";
in
platform.buildRustPackage (finalAttrs: {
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
  # on Linux it finds no libclang without the hook. And git, which works the
  # tree id out.
  nativeBuildInputs = [
    gitMinimal
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [ platform.bindgenHook ];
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
  # The tree id of the flake's source, which has no git folder to ask, by the
  # script of the crate that names a checkout's build
  # (a-rule-two-tools-apply-has-one-owner).
  preBuild = ''
    BOOM_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${src})
    export BOOM_TREE
  '';
  cargoBuildFlags = [
    "-p"
    "boom-program"
  ];
  # The tests run in the devenv shell, through moon, in the gate.
  doCheck = false;
  passthru = {
    inherit revision;
    # The package at `version`, a SemVer version with no build metadata, a
    # bolt's prerelease among them: its files copied whole, so bin/boom is
    # the same bytes and no link into a package of no version, since a
    # running boom finds its executable through every link before it reads
    # the version beside it, and bin/boom.version beside it. It compiles
    # nothing, and carries the package's revision, which services.boom
    # holds to its plugin's. It refuses a text that boom reads as no
    # version, naming it.
    withVersion =
      version:
      if builtins.match semver version == null then
        throw "boom's withVersion takes a SemVer version with no build metadata, as a running boom reads boom.version, and \"${version}\" is not one"
      else
        stdenvNoCC.mkDerivation {
          pname = "boom";
          inherit version;
          inherit (finalAttrs) src meta;
          passthru = { inherit revision; };
          buildCommand = ''
            cp -R ${finalAttrs.finalPackage}/. "$out"
            chmod -R u+w "$out"
            printf '%s\n' ${version} > "$out/bin/boom.version"
          '';
        };
  };
  meta = {
    description = "A ledger of what a project has claimed about itself";
    homepage = "https://github.com/boomdrivedev/boom";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
    mainProgram = "boom";
  };
})
