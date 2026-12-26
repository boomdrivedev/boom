# nix:test: what the flake gives
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision):
# each system's boom, carrying the flake's revision and no version, and
# giving its build the tree id of the flake's source and no commit
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree), and
# its withVersion, the same files with the version beside the binary
# (a-tool-reads-its-version-from-the-package-that-installed-it); its
# plugin at that same revision, the tree's plugins/claude-code; its
# WebAssembly judge at that same revision, built by the script that
# judge:test builds it with, with the wasm-bindgen CLI at
# the version Cargo.lock locks
# (booms-flake-gives-booms-webassembly-judge-as-a-package) and the wasm-opt
# of the binaryen release devenv.nix asserts
# (booms-webassembly-judge-is-built-for-size); and packages for the three
# systems alone.
t:
let
  inherit (t) lib outputs systems;
  # The version Cargo.lock locks for the crate wasm-bindgen.
  wasmBindgen =
    (lib.findFirst (locked: locked.name == "wasm-bindgen") {
      version = "none";
    } (builtins.fromTOML (builtins.readFile ../../Cargo.lock)).package).version;
  # The binaryen release devenv.nix asserts of the flake's nixpkgs, which
  # the shell's wasm-opt is.
  binaryen =
    let
      asserted = lib.findFirst (match: match != null) [ "none" ] (
        map (builtins.match " *assert flakePkgs\\.binaryen\\.version == \"(.*)\";") (
          lib.splitString "\n" (builtins.readFile ../../devenv.nix)
        )
      );
    in
    builtins.head asserted;

  # A flake evaluated as a commit, and as a tree with changes: the `self`
  # it is given, what that is, and the revision its packages carry.
  commit = "0123456789abcdef0123456789abcdef01234567";
  revisions = [
    {
      self.rev = commit;
      as = "at the commit ${commit}";
      is = commit;
    }
    {
      self.dirtyRev = "${commit}-dirty";
      as = "of a tree with changes, ${commit}-dirty";
      is = "${commit}-dirty";
    }
  ];

  # Each system the flake gives, with its packages.
  given = lib.filter (system: outputs.packages ? ${system}) systems;
  package = system: name: outputs.packages.${system}.${name} or { };

  # What fails of system's boom at `version` through withVersion: its
  # pname, its version, its revision, its copy of the package's files,
  # `version` written to bin/boom.version, nothing compiled; and a refusal
  # of each text of `refused`, which is no version.
  written =
    system: version: refused:
    let
      boom = package system "boom";
      name = "packages.${system}.boom.withVersion";
      versioned = boom.withVersion version;
      # Its build and the package's path as words, read with no store path
      # they refer to.
      inherit (builtins) unsafeDiscardStringContext;
      build = unsafeDiscardStringContext (versioned.buildCommand or "");
      copied = unsafeDiscardStringContext boom.outPath;
    in
    t.expect (versioned.pname == "boom") "${name}'s pname is ${versioned.pname}, not boom"
    ++ t.expect (
      versioned.version == version
    ) "${name} \"${version}\" gives the version ${versioned.version}"
    ++ t.expect (
      (versioned.revision or "none") == boom.revision
    ) "${name} carries the revision ${versioned.revision or "none"}, not its boom's ${boom.revision}"
    ++ t.expect (lib.hasInfix "cp -R ${copied}/. \"$out\"" build) "${name} copies no file of the package: ${build}"
    ++ t.expect (lib.hasInfix "printf '%s\\n' ${version} > \"$out/bin/boom.version\"" build) "${name} writes no bin/boom.version of ${version}: ${build}"
    ++ t.expect (
      !(versioned.drvAttrs ? cargoDeps) && !(lib.hasInfix "cargo" build)
    ) "${name} builds boom again: ${build}"
    ++ lib.concatMap (
      text:
      t.expect (
        !(builtins.tryEval (boom.withVersion text).drvPath).success
      ) "${name} \"${text}\" evaluates"
    ) refused;
in
{
  "The packages name no version" = lib.concatMap (
    system:
    lib.concatMap (
      name:
      let
        given = package system name;
      in
      t.expect (!given ? version) "packages.${system}.${name} names the version ${given.version or ""}"
    ) t.packages
    ++ (
      let
        boom = package system "boom";
      in
      t.expect (
        !boom ? BOOM_REVISION
      ) "packages.${system}.boom hands its build BOOM_REVISION ${boom.BOOM_REVISION or ""}"
      ++ t.expect (
        !boom ? BOOM_VERSION
      ) "packages.${system}.boom hands its build BOOM_VERSION ${boom.BOOM_VERSION or ""}"
    )
  ) given;

  "The packages carry the flake's revision" = lib.concatMap (
    revision:
    let
      at = t.outputsAt revision.self;
    in
    lib.concatMap (
      system:
      lib.concatMap (
        name:
        let
          given = (at.packages.${system}.${name} or { }).revision or "none";
        in
        t.expect (given == revision.is)
          "packages.${system}.${name} of a flake ${revision.as} carries the revision ${given}, not ${revision.is}"
      ) t.packages
    ) (lib.filter (system: at.packages ? ${system}) systems)
  ) revisions;

  # What boom's build runs before it compiles: weir's script, over the
  # flake's whole source.
  "The program is given the tree of the flake's files" = lib.concatMap (
    system:
    let
      words = builtins.unsafeDiscardStringContext;
      build = words ((package system "boom").preBuild or "");
      source = words "${t.self}";
    in
    t.expect (lib.hasInfix "BOOM_TREE=$(sh \"$cargoDeps/weir-git-tree-0.0.0/source-tree.sh\" ${source})" build) "packages.${system}.boom takes no tree id of the flake's source: ${build}"
  ) given;

  # The derivation, whose inputs are all that the package's bytes can depend
  # on, where the flake's files are the same and its commit is not.
  "Two commits of the same files are one package" = lib.concatMap (
    system:
    let
      at =
        revision:
        builtins.unsafeDiscardStringContext (t.outputsAt revision.self).packages.${system}.boom.drvPath;
      paths = map at revisions;
    in
    t.expect (lib.all (
      path: path == builtins.head paths
    ) paths) "packages.${system}.boom is ${toString paths} at two commits of the same files"
  ) given;

  # withVersion gives boom at a version's tag, or at a bolt's prerelease:
  # the package's files copied, bin/boom.version beside the binary, the
  # package's revision, nothing compiled again, and a refusal of each text
  # that a running boom reads as no version
  # (a-tool-reads-its-version-from-the-package-that-installed-it).
  "withVersion writes the version beside the binary" = lib.concatMap (
    system:
    written system "98.76.54" [
      "0.88"
      "v0.45.3"
      "0.45.3+build.1"
    ]
  ) given;

  "withVersion writes a prerelease beside the binary" = lib.concatMap (
    system: written system "0.45.3-pre.2" [ "0.45.3-pre.2+build.1" ]
  ) given;

  # Each case of nix/tests/versions.toml, which boom's own test holds
  # weir-resident's reading of boom.version to: withVersion takes each text
  # that the table marks a version and refuses each other, so it takes
  # exactly what a running boom reads.
  "withVersion takes what boom reads" = lib.concatMap (
    system:
    let
      boom = package system "boom";
      inherit ((builtins.fromTOML (builtins.readFile ./versions.toml))) cases;
    in
    t.expect (cases != [ ]) "nix/tests/versions.toml holds no case"
    ++ lib.concatMap (
      case:
      let
        taken = (builtins.tryEval (builtins.seq (boom.withVersion case.text) true)).success;
      in
      t.expect (taken == case.version) (
        if case.version then
          "packages.${system}.boom.withVersion refuses \"${case.text}\", which boom reads as a version"
        else
          "packages.${system}.boom.withVersion takes \"${case.text}\", which boom reads as no version"
      )
    ) cases
  ) given;

  "The plugin is at boom's revision" = lib.concatMap (
    system:
    let
      plugin = (package system "boom-claude-plugin").revision or "none";
      boom = (package system "boom").revision or "none";
    in
    t.expect (
      plugin == boom
    ) "packages.${system}.boom-claude-plugin carries the revision ${plugin}, not its boom's ${boom}"
  ) given;

  "The plugin is the tree's" = lib.concatMap (
    system:
    let
      src = (package system "boom-claude-plugin").src or null;
    in
    t.expect (src == ../../plugins/claude-code)
      "packages.${system}.boom-claude-plugin's source is ${toString src}, not the tree's plugins/claude-code"
  ) given;

  "The WebAssembly judge is at boom's revision" = lib.concatMap (
    system:
    let
      module = (package system "boom-judge-wasm").revision or "none";
      boom = (package system "boom").revision or "none";
    in
    t.expect (
      module == boom
    ) "packages.${system}.boom-judge-wasm carries the revision ${module}, not its boom's ${boom}"
  ) given;

  "The WebAssembly judge is built by the crate's script" = lib.concatMap (
    system:
    let
      buildPhase = (package system "boom-judge-wasm").buildPhase or "none";
    in
    t.expect (lib.hasInfix "crates/judge/build-wasm.sh" buildPhase) "packages.${system}.boom-judge-wasm's buildPhase runs ${builtins.toJSON buildPhase}, not crates/judge/build-wasm.sh"
  ) given;

  "The WebAssembly judge's wasm-bindgen is Cargo.lock's" = lib.concatMap (
    system:
    let
      cli = (package system "boom-judge-wasm").wasmBindgen.version or "none";
    in
    t.expect (cli == wasmBindgen)
      "packages.${system}.boom-judge-wasm builds with wasm-bindgen ${cli}, not Cargo.lock's ${wasmBindgen}"
  ) given;

  "The WebAssembly judge's wasm-opt is the shell's" = lib.concatMap (
    system:
    let
      wasmOpt = (package system "boom-judge-wasm").wasmOpt.version or "none";
    in
    t.expect (
      wasmOpt == binaryen
    ) "packages.${system}.boom-judge-wasm builds with binaryen ${wasmOpt}, not devenv.nix's ${binaryen}"
  ) given;

  "Three systems" = t.expect (
    builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
  ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}";
}
