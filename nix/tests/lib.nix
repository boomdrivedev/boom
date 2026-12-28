# What every case reads: flake.nix imported as an attribute set, and its
# outputs called with the lock's inputs and `self` as this tree, as
# flake-compat calls them, or as a tree that also carries a revision, whose
# packages carry it and no version
# (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision;
# a-build-names-its-revision-and-takes-nothing-from-outside-its-tree);
# and Cargo.lock's git crates, the trees of their sources where the devenv
# shell fetched them, and sluice's check of their hashes against those
# trees (a-tools-flake-takes-each-git-dependency-from-its-lock).
# timber's nix/tests/lib.nix at boomdrivedev/timber d76c28e8, for boom's
# flake, whose module needs no user, so its systems name none.
{
  paths,
  trees,
  gitCratesCheck,
}:
let
  inherit ((import ../inputs.nix { inherit paths; })) inputs;
  flake = import ../../flake.nix;
  # The flake as `self`, carrying `attrs` too, such as `rev` or `dirtyRev`,
  # and its outputs called with the lock's inputs and that `self`.
  selfAt =
    attrs:
    let
      outputs = flake.outputs (inputs // { inherit self; });
      # The tree by its path, never copied: the checks write nothing.
      self =
        outputs
        // {
          outPath = toString ../..;
          inherit inputs outputs;
          _type = "flake";
        }
        // attrs;
    in
    self;
  self = selfAt { };
  inherit (self) outputs;

  # A minimal nix-darwin system of aarch64-darwin, and the modules
  # `modules`.
  darwinOf =
    modules:
    inputs.nix-darwin.lib.darwinSystem {
      modules = [
        {
          nixpkgs.hostPlatform = "aarch64-darwin";
          system.stateVersion = 6;
        }
      ]
      ++ modules;
    };

  # A minimal NixOS system of x86_64-linux, and the modules `modules`.
  nixosOf =
    modules:
    inputs.nixpkgs.lib.nixosSystem {
      modules = [
        {
          nixpkgs.hostPlatform = "x86_64-linux";
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "/dev/disk/by-label/nixos";
            fsType = "ext4";
          };
          system.stateVersion = "26.11";
        }
      ]
      ++ modules;
    };

  # Whether `line` names `word`, standing on its own.
  names =
    word: line:
    builtins.match ".*(^|[^A-Za-z0-9_-])${inputs.nixpkgs.lib.escapeRegex word}([^A-Za-z0-9_-]|$).*" line
    != null;
  named =
    words: found: what:
    if builtins.any (line: builtins.all (word: names word line) words) found then
      [ ]
    else
      [ "no finding names ${builtins.concatStringsSep " and " words} ${what}" ];
in
{
  inherit
    flake
    inputs
    outputs
    self
    ;
  inherit (inputs.nixpkgs) lib;

  # Cargo.lock, the git crates the packages fetch by their hashes, and the
  # trees of the git sources by source, as the devenv shell fetched them.
  cargoLock = builtins.fromTOML (builtins.readFile ../../Cargo.lock);
  gitCrates = import ../packages/git-crates.nix;
  inherit trees;
  # sluice's check, called with this nixpkgs' lib: the file of hashes'
  # name, the lock, the crates and the trees to the list of what fails.
  checkGitCrates = import gitCratesCheck { inherit (inputs.nixpkgs) lib; };

  # The systems the flake gives: nixpkgs refuses x86_64-darwin since
  # 26.11.
  systems = [
    "aarch64-darwin"
    "aarch64-linux"
    "x86_64-linux"
  ];

  # The packages each system gives.
  packages = [
    "boom"
    "boom-claude-plugin"
    "boom-judge-wasm"
  ];

  # The flake's outputs called with a `self` that also carries `attrs`.
  outputsAt = attrs: (selfAt attrs).outputs;

  # A failure where `holds` is false, as a list of what fails.
  expect = holds: what: if holds then [ ] else [ what ];

  # A failure, where no line of `found` names each word of `words`, each
  # standing on its own: a word's letters, digits, `_` and `-` never run
  # on into it. A case that plants a break holds its findings to it so.
  inherit named;

  # A nix-darwin system of aarch64-darwin with the flake's module and Boom
  # on, and the module `given`.
  darwinSystem =
    given:
    darwinOf [
      outputs.darwinModules.default
      { services.boom.enable = true; }
      given
    ];

  # The same nix-darwin system without the flake's module.
  darwinWithout = darwinOf [ ];

  # A NixOS system of x86_64-linux with the flake's module and Boom on, and
  # the module `given`.
  nixosSystem =
    given:
    nixosOf [
      outputs.nixosModules.default
      { services.boom.enable = true; }
      given
    ];

  # The same NixOS system without the flake's module.
  nixosWithout = nixosOf [ ];

  # The messages of the assertions a system fails.
  failures =
    evaluated: map (a: a.message) (builtins.filter (a: !a.assertion) evaluated.config.assertions);
}
