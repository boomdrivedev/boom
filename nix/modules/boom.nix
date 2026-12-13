# services.boom, the nix-darwin and NixOS module, darwinModules.boom and
# nixosModules.boom, given the flake's own `packages`, installs boom and its
# plugin of one revision
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision).
# One switch, off by default, turns Boom on, and with it off the module adds
# nothing (each-tool-of-the-set-has-a-switch-of-its-own). With it on, boom
# is in the system profile, and its plugin, the flake's at boom's revision
# (plugins-come-from-the-tools-flake), is linked in the profile at
# share/boom/claude-code, which the shell's start puts on each login's
# CLAUDE_CODE_PLUGIN_DIRS (plugin-dirs.sh). The profile's folder is the
# current generation's, so a process that started before a switch gets the
# new plugin beside the new boom. Every option it sets is the same on both
# platforms, so one file serves both. It starts no service, runs nothing at
# activation and writes no file: boom makes its own store and state when it
# first runs, and a person writes boom's settings
# (boom-keeps-the-persons-key-in-its-own-settings). It holds no key and no
# path to one (no-credential-in-the-repository). timber's
# nix/modules/options.nix at boomdrivedev/timber d76c28e8, for boom's
# package and plugin.
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.boom;

  inherit (pkgs.stdenv.hostPlatform) system;
  given =
    packages.${system}
      or (throw "boom's flake gives no package for ${system}: it gives ${lib.concatStringsSep ", " (builtins.attrNames packages)}");

  # The plugin's folder in the system profile, the current generation's.
  folder = "/run/current-system/sw/share/boom/claude-code";

  # The plugin linked at share/boom/claude-code, carrying the plugin it
  # links.
  link =
    plugin:
    pkgs.runCommand "boom-claude-code"
      {
        passthru = { inherit plugin; };
      }
      ''
        mkdir -p "$out/share/boom"
        ln -s ${plugin} "$out/share/boom/claude-code"
      '';

  # A package's revision, or null where it gives none. Versions are not
  # compared: two packages of one revision are one build, whatever version
  # an installer writes beside each.
  revisionOf = package: if package == null then null else package.revision or null;
  boomRevision = revisionOf cfg.package;
  pluginRevision = revisionOf cfg.plugin;
in
{
  options.services.boom = {
    enable = lib.mkEnableOption "boom in the system profile, and its Claude Code plugin in each login's sessions";

    package = mkOption {
      type = types.nullOr types.package;
      default = given.boom;
      defaultText = lib.literalExpression "boom.packages.\${pkgs.stdenv.hostPlatform.system}.boom";
      description = "The boom the system profile holds: boom's flake's for the host's system. `null` installs none, for a host that installs boom its own way.";
    };

    plugin = mkOption {
      type = types.nullOr types.package;
      default = given.boom-claude-plugin;
      defaultText = lib.literalExpression "boom.packages.\${pkgs.stdenv.hostPlatform.system}.boom-claude-plugin";
      description = "boom's Claude Code plugin, linked in the system profile at `share/boom/claude-code` and put on each login's `CLAUDE_CODE_PLUGIN_DIRS`: boom's flake's for the host's system. `null` links none, for a host whose Claude Code installs the plugin its own way.";
    };
  };

  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        environment.systemPackages = lib.optional (cfg.package != null) cfg.package;

        assertions = [
          {
            assertion = boomRevision == null || pluginRevision == null || boomRevision == pluginRevision;
            message = "services.boom.package is boom of revision ${toString boomRevision}, and services.boom.plugin is boom's plugin of revision ${toString pluginRevision}: give both from one revision of boom.";
          }
        ];
      }
      (lib.mkIf (cfg.plugin != null) {
        environment = {
          systemPackages = [ (link cfg.plugin) ];
          pathsToLink = [ "/share/boom" ];
          # The folder named, then the lines that put it on the variable.
          extraInit = ''
            boom_plugin=${folder}
          ''
          + builtins.readFile ./plugin-dirs.sh;
        };
      })
    ]
  );
}
