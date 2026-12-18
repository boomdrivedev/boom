{
  pkgs,
  lib,
  inputs,
  ...
}:

let
  # proto from its own release build: nixpkgs trails it by minor versions or
  # more. Linux takes the static musl build, so no loader needs patching.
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

  # The application toolchain .prototools pins (moon, Rust and bun), on
  # PATH. proto's home is this repository's, in the git common dir so every
  # worktree shares it, and only this repository's pins are read. proto
  # puts bun's folder of global installs, ~/.bun/bin, beside the pinned
  # bun; a user's own global install there, such as another moon, would
  # stand before the pins, so the shell leaves that folder off PATH, as
  # timber's shell does.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | ${pkgs.gawk}/bin/awk -v RS=: -v ORS=: -v off="$HOME/.bun/bin" '$0 != off' | ${pkgs.gnused}/bin/sed 's/:$//')"
    export PATH
  '';

  # The site's packages as site/bun.lock locks them, fetched by this shell
  # outside the gate's sandbox into bun's cache, from which site:install
  # installs with no network
  # (the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix).
  # flume's function at the release devenv.yaml's input `flume` names,
  # which owns how a site's packages reach a sandboxed gate
  # (flumes-site-installs-its-packages-with-no-network); a release that
  # changes its arguments fails this shell's evaluation in the change that
  # moves it.
  sitePackages = import "${inputs.flume}/site/packages.nix" {
    inherit pkgs lib;
    lock = ./site/bun.lock;
    manifest = ./site/package.json;
  };

  # OpenSpec, which root:specs and root:changes validate with: flume's
  # release, built as nixpkgs builds its older one. Bump the version, then
  # each hash from the mismatch the build reports.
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

  # Vale, for the pages' writers to run on their prose (.vale.ini,
  # styles/Boom); no check runs it (no-task-reads-markdown;
  # booms-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says).
  # From its own release: nixpkgs trails it. Bump the version and the four
  # hashes from the release's checksums file.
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

  # Claude Code, run by the plugin's check (claude-code:typecheck) and the
  # marketplace's (root:marketplace), both through plugins/claude.sh: the
  # release the hosts run, deneb's, so the plugin is checked against the
  # engine its users run, every host against one engine, and never the
  # user's own `claude`, which may be a wrapper adding options of its own
  # (tools-at-their-pinned-versions). Derived as timber's devenv.nix
  # derives it, at the release timber pins (boomdrivedev/timber 36747be1).
  # Bump the version and the four checksums from the release's
  # manifest.zst.json, as timber's is bumped.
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

  # jq, which the plugin's test (claude-code:test) reads the hook's command
  # with: nixpkgs' build, pinned by devenv.lock and asserted to be this
  # version, so every host that runs the gate runs the same
  # (tools-at-their-pinned-versions).
  jq =
    assert pkgs.jq.version == "1.8.2";
    pkgs.jq;

  # bun, which runs the site's checks and wrote site/bun.lock: nixpkgs'
  # build, pinned by devenv.lock and asserted to be this version, which
  # root:toolchain reads. .prototools pins the same release for the pool
  # that builds the site's archive and timber's job that deploys it, and
  # root:toolchain holds the two pins to one version
  # (tools-at-their-pinned-versions).
  bun =
    assert pkgs.bun.version == "1.4.2";
    pkgs.bun;

  # cargo-deny, which the crates' lint tasks run over the licence of each
  # crate that the build resolves, by deny.toml
  # (a-tools-dependencies-leave-its-license-free;
  # the-gates-use-cargo-deny-ast-grep-and-gitleaks): nixpkgs' build, pinned
  # by devenv.lock and asserted to be this version, which root:toolchain
  # reads (tools-at-their-pinned-versions).
  cargoDeny =
    assert pkgs.cargo-deny.version == "0.20.2";
    pkgs.cargo-deny;

  # The flake's checks' tools
  # (a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision):
  # the nix nix:typecheck and nix:test evaluate with, and the statix
  # nix:lint runs, as timber's are pinned (boomdrivedev/timber 1adfecc7;
  # timbers-flake-gives-a-module-for-the-bindings-file). nixpkgs'
  # builds, pinned by devenv.lock and asserted to be these versions, so
  # every host that runs the gate runs the same
  # (tools-at-their-pinned-versions). treefmt.nix's nixfmt and deadnix are
  # from the same nixpkgs. The nix is reached by its path, BOOM_FLAKE_NIX,
  # and is not on PATH, where the host's own nix, which devenv runs on,
  # stays.
  flakeNix =
    assert pkgs.nix.version == "2.34.8";
    pkgs.nix;
  statix =
    assert pkgs.statix.version == "0.5.8-unstable-2026-07-17";
    pkgs.statix;

  # wasm-opt, which builds boom's judge as a WebAssembly module for size
  # (crates/judge/build-wasm.sh; booms-webassembly-judge-is-built-for-size):
  # binaryen of the flake's nixpkgs, as flake.lock locks it, the build the
  # flake's boom-judge-wasm runs, so judge:test and the flake's package run
  # one wasm-opt. nixpkgs names no binaryen by its release, and this
  # shell's nixpkgs gives another. Asserted to be this release, which
  # root:toolchain and nix:test read (tools-at-their-pinned-versions).
  flakePkgs =
    (import ./nix/inputs.nix { }).inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
  binaryen =
    assert flakePkgs.binaryen.version == "133";
    flakePkgs.binaryen;

  # Allium's checker, run by models:typecheck over the design models
  # (models/). From its own release: nixpkgs holds none. Bump the version
  # and the four hashes from the release's assets' digests.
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
  # The system tools are this file's, pinned by devenv.lock; moon and Rust
  # are .prototools', installed by the boom:proto:install task on
  # entering the shell and activated by enterShell. OpenSpec and Vale are
  # the releases pinned above, never the host's
  # (tools-at-their-pinned-versions). The site's tools are bun and Biome,
  # which treefmt runs too, and Playwright with the one browser it drives,
  # for the site's screenshots (site/scripts/shots.mjs).
  packages = [
    # Allium's checker (models:typecheck).
    allium
    pkgs.git
    proto
    openspec
    vale
    bun
    pkgs.biome
    pkgs.playwright-test
    # The plugin's checks: Claude Code validates the plugin and the
    # marketplace (claude-code:typecheck, root:marketplace), and jq reads
    # the hook's command in the plugin's test (claude-code:test).
    claude
    jq
    # The flake's lint (nix/moon.yml).
    statix
    # The licence of each crate that the build resolves (boom:lint,
    # judge:lint; deny.toml).
    cargoDeny
    # The bindings of boom's judge as a WebAssembly module
    # (crates/judge/test-wasm.sh): the release of the crate wasm-bindgen
    # that crates/judge/Cargo.toml pins with `=0.2.127`, which
    # root:toolchain holds to the version Cargo.lock locks.
    pkgs.wasm-bindgen-cli_0_2_127
    # wasm-opt, which builds that module for size, the flake's binaryen.
    binaryen
  ];

  # The flake's checks (nix/check.sh): the pinned nix by its path, and the
  # flake's inputs as flake.lock locks them (nix/inputs.nix), fetched by
  # this shell outside the gate's sandbox and given to nix:typecheck and
  # nix:test by their store paths, which they read with no network and no
  # nix daemon, so every host evaluates the flake against the inputs the
  # lock pins (tools-at-their-pinned-versions;
  # a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision).
  env.BOOM_FLAKE_NIX = "${flakeNix}/bin/nix";
  env.BOOM_FLAKE_INPUTS = builtins.toJSON (import ./nix/inputs.nix { }).paths;
  # And each git source of Cargo.lock at the revision it names, by its
  # tree's store path, fetched by sluice's nix/git-trees.nix at the release
  # devenv.yaml's input `sluice` names, with sluice's check of the git
  # crates' hashes against those trees, which nix:typecheck calls on
  # nix/packages/git-crates.nix
  # (a-tools-flake-takes-each-git-dependency-from-its-lock). A release
  # that changes either one's arguments fails nix:typecheck in the change
  # that moves it.
  env.BOOM_GIT_TREES = builtins.toJSON (
    import "${inputs.sluice}/nix/git-trees.nix" {
      lock = builtins.fromTOML (builtins.readFile ./Cargo.lock);
    }
  );
  env.BOOM_GIT_CRATES_CHECK = "${inputs.sluice}/nix/tests/git-crates.nix";

  # OpenSSH's ssh-keygen, which the test of a passkey's signature holds
  # boom's reading of the form to (crates/boom/tests/end_to_end/signatures.rs;
  # a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key): the
  # release of this shell's nixpkgs, pinned by devenv.lock, which reads the
  # security key forms. Given by its path and not in `packages`, so the
  # shell's ssh and ssh-keygen stay the host's.
  env.BOOM_SSH_KEYGEN = "${pkgs.openssh}/bin/ssh-keygen";

  # The site's packages, given to site:install by their store path
  # (site/scripts/install.sh;
  # the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix).
  env.BOOM_SITE_PACKAGES = "${sitePackages}";

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # moon's task archives (.moon/cache/outputs) are a link into the git common
  # dir, so every worktree shares them. The rest of .moon/cache records the
  # checkout's absolute paths and stays its own.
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
      # moon puts $MOON_HOME/bin on every task's PATH too: this repository's,
      # beside proto's, so no moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # A sluice run is handed its share of the host's cores (SLUICE_JOBS):
    # cargo builds and runs tests with that many, so the runs the host's
    # bound lets go at once share its cores rather than each taking them
    # all. A session's own shell, with no SLUICE_JOBS, keeps every core.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # Only activates: sluice sources this inside its executor, where
    # nothing may be installed.
    ${activate}
  '';

  # The versions .prototools lists, installed on entering the shell, before
  # enterShell activates them and before devenv's own treefmt run formats
  # with the pinned rustfmt. Rust is rustup's first, with the components
  # rust-toolchain.toml names: proto's own install of it leaves them out.
  # A task, not part of enterShell: the script `devenv print-dev-env` prints
  # holds enterShell and none of the tasks, so a check run sourcing it never
  # installs.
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
