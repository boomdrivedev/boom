# nix:test: GitHub's machines build boom's program for each Linux system after
# a merge into main, and timber's policy takes the archives from there. No
# gate requires one, or main's requires each of them, and never some of them,
# and each branch names the same system for each
# (every-family-tool-has-a-command-line-for-each-system-and-a-site;
# each-file-is-built-once-and-taken-everywhere-by-its-digest). One function,
# `findings`, gives a line for each break of .config/sluice.toml, of
# .config/timber.toml and of the tasks of crates/boom-program/moon.yml, which
# it reads line by line. nix/tests/policy.nix holds the component's outputs
# and the release's assets. Nothing here builds an archive.
t:
let
  inherit (t) lib;
  json = builtins.toJSON;

  timber = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);
  sluice = builtins.fromTOML (builtins.readFile ../../.config/sluice.toml);
  rust = builtins.fromTOML (builtins.readFile ../../rust-toolchain.toml);
  moon = lib.splitString "\n" (builtins.readFile ../../crates/boom-program/moon.yml);

  # Each system of an archive, to the system of sluice's that builds it and
  # GitHub's runner of it. deneb is macos-arm64, so no archive names it.
  systems = {
    x86_64-linux = {
      on = "linux-x64";
      runner = "ubuntu-24.04";
    };
    aarch64-linux = {
      on = "linux-arm64";
      runner = "ubuntu-24.04-arm";
    };
    # Off: no Mac builds at GitHub, and packages go to registry.timber.dev.
    # aarch64-darwin = {
    #   on = "pool-macos-arm64";
    #   runner = "macos-15";
    # };
  };

  # The archives, which main's gate requires all together or not at all.
  archives = [ "site:archive" ] ++ map (system: "program:dist-${system}") (lib.attrNames systems);

  # What the tasks' one list of inputs holds: the paths of the component boom,
  # so each landing that makes a version builds its own archives.
  inputs =
    let
      line = lib.findFirst (l: lib.hasPrefix "    inputs: &dist [" l) "" moon;
      quoted = builtins.filter builtins.isList (builtins.split "'([^']*)'" line);
    in
    map (path: lib.replaceStrings [ "/**/*" ] [ "/**" ] (lib.removePrefix "/" path)) (
      builtins.filter (path: !(lib.hasPrefix "!" path)) (map builtins.head quoted)
    );

  findings =
    gates: policy: tasks: given:
    let
      boom = lib.findFirst (c: (c.name or null) == "boom") { } (policy.component or [ ]);
      pool = (gates.pools or { }).forge or { };
      accepted = (policy.acceptance or { }).require or [ ];
      required = ((gates.branches or { }).main or { }).require or null;
      off = required != null && lib.intersectLists archives required == [ ];
      archive =
        system: built:
        let
          task = "program:dist-${system}";
          file = "boom-${system}.tar.gz";
          gate =
            at:
            let
              on = (((gates.branches or { }).${at} or { }).systems_for or { }).${task} or null;
            in
            t.expect (
              on == [ built.on ]
            ) "[branches.\"${at}\".systems_for] ${task} is ${json on}, not [\"${built.on}\"]";
          runner = (pool.runners or { }).${built.on} or null;
          place = (gates.place or { }).${task} or null;
          builds = ((policy.build or { }).outputs or { }).${file}.task or null;
        in
        t.expect (
          off || lib.elem task (if required == null then [ ] else required)
        ) "[branches.main] require is ${json required}, without ${task}"
        ++ gate "main"
        ++ gate "bolt/*"
        ++ t.expect (
          place == [ "forge" ]
        ) "[place] ${task} is ${json place}, not [\"forge\"]: no archive is built on a computer of ours"
        ++ t.expect (
          runner == built.runner
        ) "[pools.forge] runners names ${json runner} for ${built.on}, not ${built.runner}"
        ++ t.expect (builds == task) "[build.outputs.\"${file}\"] task is ${json builds}, not ${task}"
        ++ t.expect (lib.elem task (
          ((policy.signers or { }).forge or { }).checks or [ ]
        )) "[signers.forge] checks lack ${task}"
        ++ t.expect (lib.any (
          r: (r.kind or null) == "verdict" && (r.check or null) == task && (r.signers or [ ]) == [ "forge" ]
        ) accepted) "[acceptance] requires no verdict of ${task} by forge"
        ++ t.expect (lib.elem "  dist-${system}:" tasks) "crates/boom-program/moon.yml has no task dist-${system}"
        ++ t.expect (lib.elem "    outputs: ['dist/${file}']" tasks) "crates/boom-program/moon.yml outputs no dist/${file}";
    in
    lib.concatLists (lib.mapAttrsToList archive systems)
    ++ lib.concatMap (
      path:
      t.expect (lib.elem path (
        boom.paths or [ ]
      )) "[[component]] boom: paths hold no ${path}, which the archives are built from"
    ) given
    ++ lib.concatMap (
      path:
      t.expect (lib.elem path given) "the archives' inputs lack ${path}, which [[component]] boom's paths hold"
    ) (boom.paths or [ ]);

  # A copy of sluice's policy with `changed` laid over the gate of bolts.
  bolts = changed: lib.recursiveUpdate sluice { branches."bolt/*" = changed; };
  linux = "program:dist-aarch64-linux";
in
{
  "Main's gate builds each archive on GitHub's machine of its system" =
    findings sluice timber moon
      inputs;

  "Main's gate without one of the archives" = t.named [ "[branches.main]" "require" linux ] (findings
    (lib.recursiveUpdate sluice {
      branches.main.require = lib.remove linux archives;
    })
    timber
    moon
    inputs
  ) "where main's gate requires each archive but ${linux}";

  "An archive built on deneb" = t.named [ "[branches" linux "macos-arm64" ] (findings (bolts {
    systems_for.${linux} = [ "macos-arm64" ];
  }) timber moon inputs) "where a bolt builds ${linux} on macos-arm64";

  "An archive placed on hosts" = t.named [ "[place]" linux "hosts" ] (findings (lib.recursiveUpdate
    sluice
    { place.${linux} = [ "hosts" ]; }
  ) timber moon inputs) "where hosts take ${linux}";

  "An acceptance without the archives" = t.named [ "[acceptance]" linux ] (findings sluice (
    timber // { acceptance.require = [ (builtins.head timber.acceptance.require) ]; }
  ) moon inputs) "where the acceptance asks no verdict of the archives";

  "An input that makes no version" = t.named [ "[[component]]" "paths" "README.md" ] (findings sluice
    timber
    moon
    (inputs ++ [ "README.md" ])
  ) "where the archives are built from README.md";

  "A version with the archives of an earlier merge" = t.named [ "inputs lack" "flake.lock" ] (findings
    sluice
    timber
    moon
    (lib.remove "flake.lock" inputs)
  ) "where the archives' inputs lack flake.lock";

  "The pinned Rust builds each Linux archive" =
    lib.concatMap
      (
        target:
        t.expect (lib.elem target rust.toolchain.targets) "rust-toolchain.toml: targets lack ${target}, which dist.sh builds an archive for"
      )
      (
        map (arch: "${arch}-unknown-linux-musl") [
          "x86_64"
          "aarch64"
        ]
      );
}
