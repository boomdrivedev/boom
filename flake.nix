# boom as a nix package, for `nix profile install github:boomdrivedev/boom/v<x.y.z>`,
# and boom's Claude Code plugin from the same tree at the same version, for a
# host's configuration and Boomdrive's set to take from one tag
# (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version;
# plugins-come-from-the-tools-flake;
# the-flakes-set-is-each-tool-at-a-release-tag). The development shell is
# devenv's (devenv.nix); everything else of the flake's is under nix/, the
# moon project `nix`. Rust is the version .prototools names, so the package is
# built by the compiler the checks ran with. The release's binaries are
# cargo's, built by the release workflow to run on a host with no Nix, and not
# this package, which links against the store
# (boom-release-binaries-need-no-nix). The version is the tree's, Cargo.toml's
# workspace version: 0.0.0 on main, and the release's in the release commit
# its tag names (set-version.sh). A build is given nothing: `nix build
# github:boomdrivedev/boom/v<x.y.z>` says that release's version
# (a-build-takes-its-version-from-its-tree). services.boom, the nix-darwin and
# NixOS module, darwinModules.boom and nixosModules.boom, installs both on a
# host whose configuration turns Boom on, boom in the system profile and its
# plugin in each login's sessions, and writes no file (nix/modules/boom.nix).
# boom-judge-wasm is boom's judge as a WebAssembly module and its bindings for
# a JavaScript host, for each system, from the same tree at the same version,
# built for size by the script its test builds it with,
# crates/judge/build-wasm.sh, for the cloud's shell to build at the revision
# of its pin of boom (booms-flake-gives-booms-webassembly-judge-as-a-package;
# booms-webassembly-judge-is-built-for-size).
{
  description = "boom: a ledger of what a project has claimed about itself";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # The tests' nix-darwin; a host's configuration brings its own.
    nix-darwin = {
      url = "github:nix-darwin/nix-darwin";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      # The systems the family releases for: nixpkgs refuses x86_64-darwin
      # since 26.11.
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAll =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      rustVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;
      inherit ((builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package) version;
      # The commit the flake is evaluated at, the dirty revision of a tree
      # with changes, or `unknown` for a tree that git does not hold, as
      # timber's flake computes its own.
      revision = self.rev or self.dirtyRev or "unknown";
      packages = forAll (
        pkgs:
        let
          boom = pkgs.callPackage ./nix/packages/boom.nix {
            inherit version revision;
            rust = pkgs.rust-bin.stable.${rustVersion}.minimal;
            src = self;
            lockFile = ./Cargo.lock;
          };
        in
        {
          inherit boom;
          default = boom;
          boom-claude-plugin = pkgs.callPackage ./nix/packages/claude-plugin.nix {
            inherit boom;
            src = ./plugins/claude-code;
          };
          boom-judge-wasm = pkgs.callPackage ./nix/packages/boom-judge-wasm.nix {
            inherit version;
            inherit (boom) revision;
            rust = pkgs.rust-bin.stable.${rustVersion}.minimal.override {
              targets = [ "wasm32-unknown-unknown" ];
            };
            src = self;
            lockFile = ./Cargo.lock;
          };
        }
      );

      # A module of a platform, keyed as timber's, flume's and sluice's
      # flakes key their own, so a configuration that imports it twice,
      # directly and through Boomdrive's flake, declares services.boom once.
      # timber's moduleOf at boomdrivedev/timber d76c28e8, for boom's one
      # file.
      moduleOf = platform: file: {
        _file = file;
        key = "github:boomdrivedev/boom#${platform}Modules.boom";
        imports = [ (import file { inherit packages; }) ];
      };
    in
    {
      inherit packages;

      # services.boom: boom and its plugin on a host, from one release
      # (a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version).
      darwinModules = rec {
        boom = moduleOf "darwin" ./nix/modules/boom.nix;
        default = boom;
      };
      nixosModules = rec {
        boom = moduleOf "nixos" ./nix/modules/boom.nix;
        default = boom;
      };
    };
}
