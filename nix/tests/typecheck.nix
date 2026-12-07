# nix:typecheck: everything the flake gives evaluates, each system's boom,
# boom-claude-plugin and boom-judge-wasm to a derivation, and each module in a system of its
# platform
# (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version).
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
