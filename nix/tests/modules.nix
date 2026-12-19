# nix:test: the cases of the host module, evaluated on nix-darwin and on
# NixOS
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision):
# each case in a system of each platform with Boom on, against the same
# system with Boom off or without the module. A case reads the configuration a
# system evaluates and builds nothing. timber's nix/tests/darwin.nix and
# nix/tests/nixos.nix at boomdrivedev/timber d76c28e8, in one file for
# boom's one module.
t:
let
  inherit (t) lib outputs;

  # Each platform: its host's system, its systems, its modules, its
  # system's derivation, and the paths of its configuration that run
  # something on the host.
  platforms = {
    nix-darwin = {
      host = "aarch64-darwin";
      system = t.darwinSystem;
      without = t.darwinWithout;
      attr = "darwinModules";
      modules = outputs.darwinModules or { };
      drvPath = evaluated: evaluated.system.drvPath;
      running = [
        [
          "system"
          "activationScripts"
        ]
        [
          "launchd"
          "agents"
        ]
        [
          "launchd"
          "daemons"
        ]
        [
          "launchd"
          "user"
          "agents"
        ]
      ];
    };
    NixOS = {
      host = "x86_64-linux";
      system = t.nixosSystem;
      without = t.nixosWithout;
      attr = "nixosModules";
      modules = outputs.nixosModules or { };
      drvPath = evaluated: evaluated.config.system.build.toplevel.drvPath;
      running = [
        [
          "system"
          "activationScripts"
        ]
        [
          "system"
          "userActivationScripts"
        ]
        [
          "systemd"
          "services"
        ]
        [
          "systemd"
          "user"
          "services"
        ]
      ];
    };
  };

  # A case on each platform, `<name> on <platform>`, from `f platform p`.
  onEach =
    name: f:
    lib.mapAttrs' (platform: p: lib.nameValuePair "${name} on ${platform}" (f platform p)) platforms;

  # A platform's system with Boom off, the module still imported.
  offOf = p: p.system { services.boom.enable = lib.mkForce false; };

  # The flake's package `name` for the platform's host.
  flakes = p: name: outputs.packages.${p.host}.${name};

  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;
  installs =
    evaluated: name: package:
    t.expect (builtins.elem package.outPath (profileOf evaluated)) "the system profile does not hold ${name}";
  installsNo =
    evaluated: name: package:
    t.expect (!builtins.elem package.outPath (profileOf evaluated)) "the system profile holds ${name}";

  # The module's packages in the profile that link a plugin.
  linksOf =
    evaluated:
    builtins.filter (
      p: (p.name or null) == "boom-claude-code" && p ? plugin
    ) evaluated.config.environment.systemPackages;
  pluginsOf = evaluated: map (p: p.plugin.outPath) (linksOf evaluated);
  # The profile links `plugin` at share/boom/claude-code, and links
  # /share/boom.
  links =
    evaluated: name: plugin:
    t.expect (
      pluginsOf evaluated == [ plugin.outPath ]
    ) "the system profile links ${toString (pluginsOf evaluated)}, not ${name} alone"
    ++ t.expect (builtins.elem "/share/boom" (linkedOf evaluated)) "environment.pathsToLink is ${toString (linkedOf evaluated)}, with no /share/boom";
  linkedOf = evaluated: evaluated.config.environment.pathsToLink;
  # Compared as text.
  initOf = evaluated: builtins.unsafeDiscardStringContext evaluated.config.environment.extraInit;

  # The names under `path` of a system's configuration.
  namesOf = evaluated: path: builtins.attrNames (lib.attrByPath path { } evaluated.config);

  keyOf = module: module.key or null;

  # A host's own package `name`, an empty folder, with the attributes
  # `attrs`, so a case does not depend on the flake's packages.
  ownOf =
    pkgs: name: attrs:
    pkgs.runCommand name attrs ''
      mkdir -p "$out"
    '';
in
onEach "The modules given" (
  _: p:
  let
    key = "github:boomdrivedev/boom#${p.attr}.boom";
    given = builtins.attrNames p.modules;
  in
  t.expect (
    given == [
      "boom"
      "default"
    ]
  ) "${p.attr} gives ${toString given}, not boom and default"
  ++
    t.expect (keyOf (p.modules.boom or { }) == key)
      "${p.attr}.boom's key is ${toString (keyOf (p.modules.boom or { }))}, not ${key}"
  ++
    t.expect (keyOf (p.modules.default or { }) == key)
      "${p.attr}.default's key is ${toString (keyOf (p.modules.default or { }))}, not boom's, ${key}"
)
// onEach "A module imported twice" (
  _: p:
  let
    # Imported again under another module, as another flake's module that
    # imports it does.
    twice = p.system { imports = [ { imports = [ (p.modules.boom or { }) ]; } ]; };
    evaluates = (builtins.tryEval (p.drvPath twice)).success;
    declared = builtins.length twice.options.services.boom.enable.declarations;
  in
  t.expect evaluates "a system importing ${p.attr}.boom twice does not evaluate"
  ++ lib.optionals evaluates (
    t.expect (declared == 1) "services.boom.enable is declared ${toString declared} times"
  )
)
// onEach "Not turned on" (
  platform: p:
  let
    off = offOf p;
  in
  t.expect (
    profileOf off == profileOf p.without
  ) "the ${platform} system profile with Boom off is not the profile without the module"
  ++
    t.expect (linkedOf off == linkedOf p.without)
      "environment.pathsToLink with Boom off is ${toString (linkedOf off)}, and ${toString (linkedOf p.without)} without the module"
  ++ t.expect (
    initOf off == initOf p.without
  ) "environment.extraInit with Boom off is not that without the module: ${initOf off}"
)
// onEach "No service and no activation" (
  _: p:
  let
    on = p.system { };
    off = offOf p;
  in
  lib.concatMap (
    path:
    t.expect (namesOf on path == namesOf off path)
      "${lib.concatStringsSep "." path} names ${toString (namesOf on path)} with Boom on, and ${toString (namesOf off path)} with Boom off"
  ) p.running
)
// onEach "The flake's boom" (
  platform: p:
  let
    on = p.system { };
  in
  t.expect (t.failures on == [ ]) "the ${platform} system fails: ${toString (t.failures on)}"
  ++ installs on "the flake's boom for ${p.host}" (flakes p "boom")
)
// onEach "The flake's boom at a version" (
  # A host that takes boom at a version's tag gives the module the flake's
  # withVersion, which carries the package's revision, so the plugin of
  # the same revision passes beside it
  # (a-tool-reads-its-version-from-the-package-that-installed-it).
  platform: p:
  let
    versioned = (flakes p "boom").withVersion "98.76.54";
    at = p.system { services.boom.package = versioned; };
  in
  t.expect (t.failures at == [ ]) "the ${platform} system fails: ${toString (t.failures at)}"
  ++ installs at "the flake's boom 98.76.54 for ${p.host}" versioned
  ++ installsNo at "the flake's boom of no version" (flakes p "boom")
)
// onEach "A host's own boom" (
  platform: p:
  let
    own = p.system (
      { pkgs, ... }:
      {
        services.boom.package = pkgs.writeTextDir "bin/boom" "";
      }
    );
  in
  t.expect (t.failures own == [ ]) "the ${platform} system fails: ${toString (t.failures own)}"
  ++ installs own "the host's own boom" own.config.services.boom.package
  ++ installsNo own "the flake's boom" (flakes p "boom")
)
// onEach "No package" (
  platform: p:
  let
    none = p.system { services.boom.package = null; };
    # What the module adds to the profile without the module's.
    added = lib.subtractLists (profileOf p.without) (profileOf none);
  in
  t.expect (t.failures none == [ ]) "the ${platform} system fails: ${toString (t.failures none)}"
  ++ installsNo none "the flake's boom" (flakes p "boom")
  ++ t.expect (
    added == map (p: p.outPath) (linksOf none)
  ) "the system profile with no package adds ${toString added}, not the plugin's link alone"
  ++ links none "the flake's boom-claude-plugin" (flakes p "boom-claude-plugin")
)
// onEach "The flake's plugin" (
  platform: p:
  let
    on = p.system { };
    plugin = flakes p "boom-claude-plugin";
    # The link's build, as text.
    builds = map (link: builtins.unsafeDiscardStringContext link.buildCommand) (linksOf on);
    linkLine = builtins.unsafeDiscardStringContext ''ln -s ${plugin} "$out/share/boom/claude-code"'';
  in
  t.expect (t.failures on == [ ]) "the ${platform} system fails: ${toString (t.failures on)}"
  ++ links on "the flake's boom-claude-plugin for ${p.host}" plugin
  ++ t.expect (builtins.any (lib.hasInfix linkLine) builds) "the plugin's link does not link share/boom/claude-code to ${plugin}: ${toString builds}"
)
// onEach "No plugin" (
  platform: p:
  let
    none = p.system { services.boom.plugin = null; };
  in
  t.expect (t.failures none == [ ]) "the ${platform} system fails: ${toString (t.failures none)}"
  ++ t.expect (
    linksOf none == [ ]
  ) "the system profile with no plugin links ${toString (pluginsOf none)}"
  ++ t.expect (
    initOf none == initOf p.without
  ) "environment.extraInit with no plugin holds a line of the module's: ${initOf none}"
  ++ installs none "the flake's boom for ${p.host}" (flakes p "boom")
)
// onEach "The lines in the shell's start" (
  platform: p:
  let
    on = p.system { };
    lines = ''
      boom_plugin=/run/current-system/sw/share/boom/claude-code
    ''
    + builtins.readFile ../modules/plugin-dirs.sh;
  in
  t.expect (lib.hasInfix lines (initOf on)) "the ${platform} system's environment.extraInit does not hold boom_plugin=/run/current-system/sw/share/boom/claude-code and then plugin-dirs.sh: ${initOf on}"
)
// onEach "A boom and a plugin of two revisions" (
  platform: p:
  let
    two = p.system (
      { pkgs, ... }:
      {
        services.boom = {
          package = ownOf pkgs "boom" { passthru.revision = "aaaaaaa"; };
          plugin = ownOf pkgs "boom-claude-plugin" { passthru.revision = "bbbbbbb"; };
        };
      }
    );
    failed = t.failures two;
    # One failure that names each of `words`.
    names = words: builtins.any (message: builtins.all (word: lib.hasInfix word message) words) failed;
  in
  t.expect (failed != [ ])
    "the ${platform} system with boom of revision aaaaaaa and its plugin of revision bbbbbbb fails no assertion"
  ++ lib.optionals (failed != [ ]) (
    t.expect
      (names [
        "services.boom.package"
        "aaaaaaa"
        "services.boom.plugin"
        "bbbbbbb"
      ])
      "no failure names services.boom.package, aaaaaaa, services.boom.plugin and bbbbbbb: ${toString failed}"
  )
)
// onEach "A host's boom with no revision" (
  platform: p:
  let
    unrevised = p.system (
      { pkgs, ... }:
      {
        services.boom = {
          package = ownOf pkgs "boom" { };
          plugin = ownOf pkgs "boom-claude-plugin" { passthru.revision = "bbbbbbb"; };
        };
      }
    );
  in
  t.expect (
    t.failures unrevised == [ ]
  ) "the ${platform} system with a boom of no revision fails: ${toString (t.failures unrevised)}"
)
// onEach "Two versions of one revision" (
  platform: p:
  let
    one = p.system (
      { pkgs, ... }:
      {
        services.boom = {
          package = ownOf pkgs "boom" {
            version = "9.9.9";
            passthru.revision = "aaaaaaa";
          };
          plugin = ownOf pkgs "boom-claude-plugin" {
            version = "9.9.8";
            passthru.revision = "aaaaaaa";
          };
        };
      }
    );
  in
  t.expect (t.failures one == [ ])
    "the ${platform} system with boom 9.9.9 and its plugin 9.9.8, both of revision aaaaaaa, fails: ${toString (t.failures one)}"
)
