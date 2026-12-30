{
  pkgs,
  lib,
  inputs,
  ...
}:

let
  # nixpkgs trails proto by minor versions or more, so this takes its release
  # build: the static musl one on Linux, which needs no patched loader.
  proto =
    let
      version = "0.63.1";
      system = pkgs.stdenv.hostPlatform.system;
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${system} or (throw "proto ${version}: no release build for ${system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # In the git common dir, so every worktree shares one proto home.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  # proto's bun puts ~/.bun/bin on PATH, whose global packages would shadow the
  # pinned tools, so it is dropped again.
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | ${pkgs.gawk}/bin/awk -v RS=: -v ORS=: -v off="$HOME/.bun/bin" '$0 != off' | ${pkgs.gnused}/bin/sed 's/:$//')"
    export PATH
  '';

  # A gate's sandbox has no network, so the shell fetches the site's packages.
  sitePackages = import "${inputs.flume}/site/packages.nix" {
    inherit pkgs lib;
    lock = ./site/bun.lock;
    manifest = ./site/package.json;
  };

  # To bump: the version, then each hash from the mismatch the build reports.
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # To bump: the version, and the four hashes from the release's checksums file.
  valeVersion = "3.24.0";
  valeAssets = {
    aarch64-darwin = {
      os = "macOS_arm64";
      sha256 = "87b513f26499f6657c15cf7175ba5b058a7c1ff2bb2d4e07265db2dd43451e44";
    };
    x86_64-darwin = {
      os = "macOS_64-bit";
      sha256 = "eeb39e86f1daac27cc2a77fef3af1824d50559bdc22329fb25fb921c80c79472";
    };
    aarch64-linux = {
      os = "Linux_arm64";
      sha256 = "104cbd349279e50c4cb40adb70adf345d93cc4a3a0191f9e68bdccb97086b582";
    };
    x86_64-linux = {
      os = "Linux_64-bit";
      sha256 = "867534ddb678abca7f214bc4706ead0922bd5252ffe8035fc227013f66c8b214";
    };
  };
  valeAsset = valeAssets.${pkgs.stdenv.hostPlatform.system};
  vale = pkgs.stdenvNoCC.mkDerivation {
    pname = "vale";
    version = valeVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/errata-ai/vale/releases/download/v${valeVersion}/vale_${valeVersion}_${valeAsset.os}.tar.gz";
      inherit (valeAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 vale $out/bin/vale";
  };

  # To bump: the version, and the four checksums from the release's
  # manifest.zst.json.
  claudeVersion = "2.1.327";
  claudeAssets = {
    aarch64-darwin = {
      platform = "darwin-arm64";
      sha256 = "bba95782cd2be6baa993d93fe35719eb7a168ce8cfb12b9967e84f2f31341abb";
    };
    x86_64-darwin = {
      platform = "darwin-x64";
      sha256 = "61e0618f147caa94eebfc4b3a5011c95f8ed355fc387fc7597ca58958d942567";
    };
    aarch64-linux = {
      platform = "linux-arm64";
      sha256 = "2f2201df61973fc0637e5e50c0c81c75884bec3ca7eed856e3242ab4cfb22e17";
    };
    x86_64-linux = {
      platform = "linux-x64";
      sha256 = "a7ba3640f5c656d697b743c20bcfa4470e8b4e88aa352be82dafe3041d5f8961";
    };
  };
  claudeAsset = claudeAssets.${pkgs.stdenv.hostPlatform.system};
  claude = pkgs.stdenvNoCC.mkDerivation {
    pname = "claude-code";
    version = claudeVersion;
    src = pkgs.fetchurl {
      url = "https://downloads.claude.ai/claude-code-releases/${claudeVersion}/${claudeAsset.platform}/claude.zst";
      inherit (claudeAsset) sha256;
    };
    dontUnpack = true;
    # The binary carries its program after the runtime; stripping drops it.
    dontStrip = true;
    nativeBuildInputs = [
      pkgs.zstd
      pkgs.makeBinaryWrapper
    ]
    ++ lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.autoPatchelfHook ];
    installPhase = ''
      mkdir -p $out/bin
      unzstd -q $src -o $out/bin/.claude
      chmod 755 $out/bin/.claude
      makeWrapper $out/bin/.claude $out/bin/claude \
        --set DISABLE_AUTOUPDATER 1 \
        --set DISABLE_INSTALLATION_CHECKS 1
    '';
  };

  jq =
    assert pkgs.jq.version == "1.8.2";
    pkgs.jq;

  bun =
    assert pkgs.bun.version == "1.4.2";
    pkgs.bun;

  cargoDeny =
    assert pkgs.cargo-deny.version == "0.20.2";
    pkgs.cargo-deny;

  # headwater asks GitHub through it.
  gh =
    assert pkgs.gh.version == "2.100.0";
    pkgs.gh;

  # Reached by BOOM_FLAKE_NIX and not on PATH, where the host's own nix stays.
  flakeNix =
    assert pkgs.nix.version == "2.34.8";
    pkgs.nix;
  statix =
    assert pkgs.statix.version == "0.5.8-unstable-2026-07-17";
    pkgs.statix;

  # The flake's binaryen, so judge:test and the flake's boom-judge-wasm run one
  # wasm-opt; this shell's nixpkgs gives another release.
  flakePkgs =
    (import ./nix/inputs.nix { }).inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
  binaryen =
    assert flakePkgs.binaryen.version == "133";
    flakePkgs.binaryen;

  # nixpkgs holds no Allium. To bump: the version, and the four hashes from the
  # release's assets' digests.
  alliumVersion = "3.7.2";
  alliumAssets = {
    aarch64-darwin = {
      target = "aarch64-apple-darwin";
      sha256 = "3de3acfbc7874d92c63ce4fbb92ff4333348743471b885ed15318e9401f6fc36";
    };
    x86_64-darwin = {
      target = "x86_64-apple-darwin";
      sha256 = "15bf4e8e46fb76634572a03b90b9ccb7c53bb3a05db8cbd5080634c783911393";
    };
    aarch64-linux = {
      target = "aarch64-unknown-linux-gnu";
      sha256 = "6a21afc1347bfcdb82e566ddf696e1e0b5aa56fe4acbc3428bd29f33c00a2465";
    };
    x86_64-linux = {
      target = "x86_64-unknown-linux-gnu";
      sha256 = "f299548d8401a761ea5059abd202d1918da4c4ec445dc6c62db287755bf961da";
    };
  };
  alliumAsset = alliumAssets.${pkgs.stdenv.hostPlatform.system};
  allium = pkgs.stdenvNoCC.mkDerivation {
    pname = "allium";
    version = alliumVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/juxt/allium-tools/releases/download/v${alliumVersion}/allium-${alliumAsset.target}.tar.gz";
      inherit (alliumAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 allium $out/bin/allium";
  };
in
{
  # LikeC4, its viewer and check-structure, which root:lint-structure runs.
  imports = [ "${inputs.boomdrive}/nix/devenv/structure.nix" ];

  packages = [
    allium
    pkgs.git
    proto
    openspec
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
    vale
    bun
    pkgs.biome
    pkgs.playwright-test
    claude
    jq
    # program:dist-cases reads its cases with it.
    pkgs.taplo
    statix
    cargoDeny
    inputs.headwater.packages.${pkgs.stdenv.hostPlatform.system}.headwater
    gh
    # The release that crates/judge/Cargo.toml pins: the CLI reads only a module
    # that the same release of the crate built.
    pkgs.wasm-bindgen-cli_0_2_127
    binaryen
  ];

  env.BOOM_FLAKE_NIX = "${flakeNix}/bin/nix";
  # The gate's sandbox reaches no network and no nix daemon, so the shell fetches
  # what the flake's checks read and gives it by store path.
  env.BOOM_FLAKE_INPUTS = builtins.toJSON (import ./nix/inputs.nix { }).paths;
  env.BOOM_GIT_TREES = builtins.toJSON (
    import "${inputs.sluice}/nix/git-trees.nix" {
      lock = builtins.fromTOML (builtins.readFile ./Cargo.lock);
    }
  );
  env.BOOM_GIT_CRATES_CHECK = "${inputs.sluice}/nix/tests/git-crates.nix";

  # What boom's tests hold the store's generated Rust to.
  env.BOOM_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  # By its path and not in `packages`, so the shell's ssh stays the host's.
  env.BOOM_SSH_KEYGEN = "${pkgs.openssh}/bin/ssh-keygen";

  env.BOOM_SITE_PACKAGES = "${sitePackages}";

  # moon's maker has a new name, and its plugins come from there.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # Only .moon/cache/outputs is shared between worktrees: the rest of .moon/cache
  # records the checkout's absolute paths.
  enterShell = ''
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH, so no moon of the user's
      # runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # SLUICE_JOBS is a sluice run's share of the host's cores.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # Only activates: sluice sources this where nothing may be installed.
    ${activate}
  '';

  # A task, not part of enterShell: `devenv print-dev-env`, which a check run
  # sources, prints enterShell and no task, so a check never installs. rustup
  # installs Rust first, since proto's own install leaves out the components that
  # rust-toolchain.toml names.
  tasks."boom:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    projectRootFile = "devenv.nix";
  };

  scripts.prose = {
    description = "Vale over the site's pages and the README, for their writers (.vale.ini)";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      vale site/src/content/docs README.md "$@"
    '';
  };
  scripts.site-build = {
    description = "The site, built into site/dist: moon run site:build";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      moon run site:build "$@" </dev/null
    '';
  };
  scripts.site-shots = {
    description = "Screenshots of the built site at phone and desktop widths, in both themes";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)/site"
      bun scripts/shots.mjs "$@"
    '';
  };
}
