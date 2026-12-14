# nix:test: timber's policy for boom, .config/timber.toml, read as TOML,
# holds what the spec versioning says of boom's component, its paths and
# its bump: one component, boom, of no output, with the prefix v, whose
# paths hold each file that a version of boom is made from and no file
# that no host takes, and the bump that cliff.toml's [bump] gave
# (`a-version-belongs-to-a-declared-component`). One function,
# `findings`, gives a line for each break, each naming its table or its
# key and, for a path, the file; the cases run it on the tree's policy and
# on copies that each case breaks. timber reads the policy only at a
# landed revision (`the-policy-is-read-from-a-landed-revision`); this case
# reads the worktree's file and is no publish. Boomdrive's
# nix/tests/publish.nix at boomdrivedev/boomdrive 987edfcb, for boom's
# policy, whose component packs no output and names no signer yet.
t:
let
  inherit (t) lib;

  policy = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);

  # The files that a version of boom is made from: what boom's flake
  # builds its packages and its module from, with the plugin and the
  # marketplace that a host takes at the tag.
  madeFrom = [
    "flake.nix"
    "flake.lock"
    "nix/packages/boom.nix"
    "nix/modules/plugin-dirs.sh"
    "Cargo.toml"
    "Cargo.lock"
    ".prototools"
    "crates/boom/src/main.rs"
    "crates/judge/src/lib.rs"
    "crates/judge/build-wasm.sh"
    "schema/v1/Proposed.schema.json"
    "plugins/claude-code/.claude-plugin/plugin.json"
    ".claude-plugin/marketplace.json"
  ];

  # The files that no host takes: the pages, the site, the specs, the
  # examples, the notes' template, the policy itself, the shell and the
  # checks' configuration.
  noHost = [
    "README.md"
    "CLAUDE.md"
    "site/package.json"
    "openspec/config.yaml"
    "examples/claims.json"
    "cliff.toml"
    ".config/timber.toml"
    "devenv.nix"
    "moon.yml"
  ];

  # A path as timber matches it: a glob whose `*` matches `/` too, so `*`
  # and `**` read as `.*`, `?` as `.`, and each other character as
  # itself.
  regexOf =
    glob:
    lib.concatMapStrings (
      c:
      if c == "*" then
        ".*"
      else if c == "?" then
        "."
      else
        lib.escapeRegex c
    ) (lib.stringToCharacters (lib.replaceStrings [ "**" ] [ "*" ] glob));
  # The paths of `paths` that `file` lies under.
  under = paths: file: builtins.filter (path: builtins.match (regexOf path) file != null) paths;

  # Whether `line` names `word`, standing on its own: a word's letters,
  # digits, `_` and `-` never run on into it.
  names =
    word: line:
    builtins.match ".*(^|[^A-Za-z0-9_-])${lib.escapeRegex word}([^A-Za-z0-9_-]|$).*" line != null;

  # A line for each break of the versioning requirements `timber's policy
  # declares boom as one component of no output`, `The component's paths
  # are what a host takes of boom at its tag` and `timber's policy gives
  # boom's bump` in `policy`.
  findings =
    policy:
    let
      components = policy.component or [ ];
      booms = builtins.filter (component: (component.name or null) == "boom") components;
      # The component that the policy declares for boom: the one named
      # boom, else its one component under another name.
      boom =
        if booms != [ ] then
          builtins.head booms
        else if builtins.length components == 1 then
          builtins.head components
        else
          null;
      name = toString (boom.name or "with no name");
      paths = boom.paths or [ ];
      version = policy.version or { };
      json = builtins.toJSON;
    in
    # The one component, boom.
    t.expect (
      builtins.length components == 1
    ) "[[component]] is declared ${toString (builtins.length components)} times, not once, as boom"
    ++ lib.concatMap (
      component:
      let
        other = toString (component.name or "with no name");
      in
      t.expect (
        (component.name or null) == "boom"
      ) "[[component]] ${other}: name is ${json (component.name or null)}, not \"boom\""
    ) components
    ++ lib.optionals (boom != null) (
      t.expect (
        (boom.outputs or null) == [ ]
      ) "[[component]] ${name}: outputs is ${json (boom.outputs or null)}, not []: boom packs no output"
      ++ t.expect (
        !(boom ? projections)
      ) "[[component]] ${name}: projections is ${json boom.projections}, where boom packs no output"
      ++ t.expect (
        (boom.prefix or null) == "v"
      ) "[[component]] ${name}: prefix is ${json (boom.prefix or null)}, not \"v\""
      # Its paths: each file that a version is made from under one, and
      # no file that no host takes.
      ++ lib.concatMap (
        file:
        t.expect (
          under paths file != [ ]
        ) "[[component]] ${name}: paths hold no path for ${file}, which a version of boom is made from"
      ) madeFrom
      ++ lib.concatMap (
        file:
        t.expect (
          under paths file == [ ]
        ) "[[component]] ${name}: paths hold ${file} under ${json (under paths file)}, which no host takes"
      ) noHost
    )
    # No task builds an output.
    ++
      t.expect (!(policy.build or { } ? outputs))
        "[build.outputs] is declared, ${json policy.build.outputs}, where boom packs no output for a task to build"
    # Its bump, the one cliff.toml's [bump] gave.
    ++
      t.expect ((version.features_always_bump_minor or null) == true)
        "[version] features_always_bump_minor is ${
          json (version.features_always_bump_minor or null)
        }, not true: a feature does not bump the minor version"
    ++
      t.expect ((version.breaking_always_bump_major or null) == false)
        "[version] breaking_always_bump_major is ${
          json (version.breaking_always_bump_major or null)
        }, not false: a breaking change makes boom 1.0.0";

  # A copy of the tree's policy with `changed` laid over its component
  # boom.
  copyBoom =
    changed:
    policy
    // {
      component = map (
        component:
        if (component.name or null) == "boom" then lib.recursiveUpdate component changed else component
      ) policy.component;
    };
  # A copy of the tree's policy with `changed` laid over it.
  copy = changed: lib.recursiveUpdate policy changed;
  # The tree's component boom.
  treeBoom = lib.findFirst (component: (component.name or null) == "boom") { } (
    policy.component or [ ]
  );
  # A copy of the tree's policy whose component boom has the paths `paths`.
  withPaths = paths: copyBoom { inherit paths; };

  # The lines of `found` that name each word of `words`.
  naming = words: found: builtins.filter (line: lib.all (word: names word line) words) found;
  # A failure, where no line of `found` names each word of `words`.
  named =
    words: found: what:
    t.expect (
      naming words found != [ ]
    ) "no finding names ${lib.concatStringsSep " and " words} ${what}";
  # A failure for each file of `files` that no line of `found` names with
  # [[component]] and paths.
  namedFiles =
    files: found: what:
    lib.concatMap (file: named [ "[[component]]" "paths" file ] found what) files;
in
{
  "The policy has no finding" = findings policy;

  "A second component" = named [ "[[component]]" "judge" ] (findings (copy {
    component = policy.component ++ [
      {
        name = "judge";
        outputs = [ ];
        paths = [ "crates/judge/**" ];
        prefix = "judge-v";
      }
    ];
  })) "where the policy declares a second [[component]], judge";

  "A component named cli" = named [ "[[component]]" "cli" "name" ] (findings (copyBoom {
    name = "cli";
  })) "where the component is named cli";

  "A component with an output" = named [ "[[component]]" "boom" "outputs" ] (findings (copyBoom {
    outputs = [ "boom.tar.gz" ];
  })) "where the component's outputs are boom.tar.gz";

  "A component with another prefix" = named [ "[[component]]" "boom" "prefix" ] (findings (copyBoom {
    prefix = "boom-v";
  })) "where the component's prefix is boom-v";

  "A task that builds an output" = named [ "[build.outputs]" ] (findings (copy {
    build.outputs."boom.tar.gz".task = "boom:dist";
  })) "where the policy declares [build.outputs]";

  "Paths with no crates" =
    namedFiles
      [
        "crates/boom/src/main.rs"
        "crates/judge/src/lib.rs"
        "crates/judge/build-wasm.sh"
      ]
      (findings (withPaths (lib.remove "crates/**" treeBoom.paths)))
      "where the paths leave out crates/**";

  "Paths with no schema" = namedFiles [ "schema/v1/Proposed.schema.json" ] (findings (
    withPaths (lib.remove "schema/**" treeBoom.paths)
  )) "where the paths leave out schema/**";

  "Paths with no plugins" =
    namedFiles [ "plugins/claude-code/.claude-plugin/plugin.json" ]
      (findings (withPaths (lib.remove "plugins/**" treeBoom.paths)))
      "where the paths leave out plugins/**";

  "Paths with every file" = namedFiles noHost (findings (
    withPaths (treeBoom.paths ++ [ "**" ])
  )) "where the paths hold **";

  "No bump" =
    named [ "[version]" "features_always_bump_minor" ] (findings (
      removeAttrs policy [ "version" ]
    )) "where the policy declares no [version]"
    ++ named [ "[version]" "breaking_always_bump_major" ] (findings (
      removeAttrs policy [ "version" ]
    )) "where the policy declares no [version]";

  "A breaking change that makes 1.0.0" = named [ "[version]" "breaking_always_bump_major" ] (findings
    (copy {
      version.breaking_always_bump_major = true;
    })
  ) "where breaking_always_bump_major is true";

  "A feature that bumps the patch" = named [ "[version]" "features_always_bump_minor" ] (findings
    (copy {
      version.features_always_bump_minor = false;
    })
  ) "where features_always_bump_minor is false";
}
