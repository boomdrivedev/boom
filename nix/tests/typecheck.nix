# nix:typecheck: everything the flake gives evaluates, each system's boom,
# boom-claude-plugin and boom-judge-wasm to a derivation, and each module in a system of its
# platform
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision);
# and each git crate the packages fetch is fetched at the revision
# Cargo.lock names by its tree's hash, by sluice's check
# (a-tools-flake-takes-each-git-dependency-from-its-lock).
t:
let
  inherit (t) lib outputs systems;

  # A system's package: a derivation whose path evaluates.
  evaluates =
    system: name:
    let
      package = outputs.packages.${system}.${name} or null;
      drvPath = builtins.tryEval (builtins.seq package.drvPath true);
    in
    if !lib.isDerivation package then
      [ "packages.${system}.${name} is not a derivation" ]
    else
      t.expect drvPath.success "packages.${system}.${name} does not evaluate to a derivation";
in
{
  "Every system's packages" =
    t.expect (
      builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
    ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}"
    ++ lib.concatMap (
      system:
      if outputs.packages ? ${system} then
        lib.concatMap (evaluates system) t.packages
      else
        [ "packages gives no ${system}" ]
    ) systems;

  # Each git package of Cargo.lock has the hash nix/packages/git-crates.nix
  # holds for it, taken at the revision Cargo.lock names, and the hash is
  # its tree's there: a package whose hash is not builds nowhere, and this
  # evaluation fetches nothing that would show it otherwise.
  "Each git crate's hash is its tree's" =
    t.checkGitCrates "nix/packages/git-crates.nix" t.cargoLock t.gitCrates
      t.trees;

  # The nix-darwin module in a minimal system of its platform, whose
  # derivation throws on a failed assertion.
  "The nix-darwin module" =
    t.expect (builtins.tryEval (t.darwinSystem { }).system.drvPath).success
      "a nix-darwin system with services.boom enabled does not evaluate";

  # The NixOS module in a minimal system of its platform, whose toplevel
  # throws on a failed assertion.
  "The NixOS module" =
    t.expect (builtins.tryEval (t.nixosSystem { }).config.system.build.toplevel.drvPath).success
      "a NixOS system with services.boom enabled does not evaluate";
}
