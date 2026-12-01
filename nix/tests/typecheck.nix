# nix:typecheck: everything the flake gives evaluates, each system's boom
# and boom-claude-plugin to a derivation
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
}
