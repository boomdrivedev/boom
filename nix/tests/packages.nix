# nix:test: what the flake gives
# (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version):
# each system's boom at the tree's version, Cargo.toml's [workspace.package]
# and nothing else; its plugin at that same version, the tree's
# plugins/claude-code; its WebAssembly judge at that same version, built by
# the script that judge:test builds it with, with the wasm-bindgen CLI at
# the version Cargo.lock locks
# (booms-flake-gives-booms-webassembly-judge-as-a-package) and the wasm-opt
# of the binaryen release devenv.nix asserts
# (booms-webassembly-judge-is-built-for-size); and packages for the three
# systems alone.
t:
let
  inherit (t) lib outputs systems;
  workspace = (builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package;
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
in
{
  "The package's version is the tree's" = lib.concatMap (
    system:
    let
      version = (package system "boom").version or "none";
    in
    t.expect (version == workspace.version)
      "packages.${system}.boom names ${version}, not Cargo.toml's workspace version ${workspace.version}"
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
      ++ (
        let
          handed = (at.packages.${system}.boom or { }).BOOM_REVISION or "none";
        in
        t.expect (handed == revision.is)
          "packages.${system}.boom of a flake ${revision.as} hands its build BOOM_REVISION ${handed}, not ${revision.is}"
      )
    ) (lib.filter (system: at.packages ? ${system}) systems)
  ) revisions;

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
