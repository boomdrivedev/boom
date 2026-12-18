# nix:test: timber's policy for boom, .config/timber.toml, read as TOML,
# holds what the spec versioning says of boom's component, its paths, its
# bump and its signer: one component, boom, of no output, with the prefix
# v, whose paths hold each file that a version of boom is made from and no
# file that no host takes, and the bump that cliff.toml's [bump] gave
# (`a-version-belongs-to-a-declared-component`); and the signer main, the
# workflow release on main, whose provenance accepts a version
# (`timber-signs-in-a-ci-job-by-its-workflow-identity`). One function,
# `findingsBeside`, gives a line for each break, each naming its table or
# its key and, for a path, the file; the cases run it on the tree's policy
# beside the tree's workflows, and on copies that each case breaks. timber
# reads the policy only at a landed revision
# (`the-policy-is-read-from-a-landed-revision`); this case reads the
# worktree's file and is no publish. Boomdrive's nix/tests/publish.nix at
# boomdrivedev/boomdrive 987edfcb, for boom's policy, whose component
# packs no output.
t:
let
  inherit (t) lib;

  policy = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);

  # The names of the tree's workflows, the files of .github/workflows/.
  workflows = builtins.attrNames (
    lib.filterAttrs (_: kind: kind == "regular") (builtins.readDir ../../.github/workflows)
  );

  # The listing of the signer main: the workflow release on main.
  listing = "https://github.com/boomdrivedev/boom/.github/workflows/release.yml@refs/heads/main";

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

  # A line for each break of the versioning requirements `timber's policy
  # declares boom as one component of no output`, `The component's paths
  # are what a host takes of boom at its tag`, `timber's policy gives
  # boom's bump` and `timber's policy lists the workflow release as its
  # signer main` in `policy`, beside the workflows `beside`, the names of
  # the files of .github/workflows/.
  findingsBeside =
    beside: policy:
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
      signer = (policy.signers or { }).main or null;
      kinds = signer.kinds or [ ];
      # The file of .github/workflows/ that the signer's listing names, on
      # any ref.
      listed = builtins.match "https://github\\.com/boomdrivedev/boom/\\.github/workflows/([^/@]+)@.*" (
        toString (signer.workflow or "")
      );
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
        }, not false: a breaking change makes boom 1.0.0"
    # Its signer, the workflow release on main, and its acceptance.
    ++
      t.expect (signer != null)
        "[signers.main] is not declared: no signer lists the workflow release, so nothing its job signs verifies"
    ++ lib.optionals (signer != null) (
      t.expect ((signer.workflow or null) == listing)
        "[signers.main] workflow is ${json (signer.workflow or null)}, not the workflow release on refs/heads/main, ${listing}"
      ++
        lib.concatMap
          (
            kind:
            t.expect (lib.elem kind kinds) "[signers.main] kinds is ${json (signer.kinds or null)}, without ${kind}, which main signs"
          )
          [
            "provenance"
            "promotion"
          ]
      ++ lib.optionals (listed != null) (
        t.expect (lib.elem (builtins.head listed) beside) "[signers.main] workflow names .github/workflows/${builtins.head listed}, which the tree does not hold"
      )
    )
    ++
      t.expect
        (lib.any (
          require: (require.kind or null) == "provenance" && lib.elem "main" (require.signers or [ ])
        ) ((policy.acceptance or { }).require or [ ]))
        "[acceptance] requires no provenance of main: ${
          json (policy.acceptance or null)
        }, so a version that main published is not accepted";

  # The findings of `policy` beside the tree's workflows.
  findings = findingsBeside workflows;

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

  inherit (t) named;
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

  "No signer" = named [ "[signers.main]" ] (findings (
    removeAttrs policy [ "signers" ]
  )) "where the policy declares no [signers.main]";

  "A signer that lists pages.yml" = named [ "[signers.main]" "workflow" ] (findings (copy {
    signers.main.workflow = "https://github.com/boomdrivedev/boom/.github/workflows/pages.yml@refs/heads/main";
  })) "where the signer lists pages.yml";

  "A signer on refs/heads/release" = named [ "[signers.main]" "workflow" ] (findings (copy {
    signers.main.workflow = "https://github.com/boomdrivedev/boom/.github/workflows/release.yml@refs/heads/release";
  })) "where the signer lists the workflow on refs/heads/release";

  "Kinds with no promotion" = named [ "[signers.main]" "kinds" "promotion" ] (findings (copy {
    signers.main.kinds = [ "provenance" ];
  })) "where the signer's kinds leave out promotion";

  "No acceptance" = named [ "[acceptance]" ] (findings (
    removeAttrs policy [ "acceptance" ]
  )) "where the policy declares no [acceptance]";

  "No workflow at the signer's listing" =
    named [ "[signers.main]" ".github/workflows/release.yml" ]
      (findingsBeside (lib.remove "release.yml" workflows) policy)
      "where the tree holds no .github/workflows/release.yml";
}
