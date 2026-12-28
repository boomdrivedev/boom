# nix:test: boom's workflows, .github/workflows/, hold what the spec
# versioning says of them. The folder holds sluice's pool, sluice.yml and
# sluice-pr.yml (sluice-runs-in-a-workflow-by-its-own-action), and
# timber's one workflow, timber.yml
# (every-merge-and-each-deploy-runs-one-timber-workflow), alone. No line of
# them tags, releases or runs git-cliff, since timber's publish alone names
# and tags a version (a-versions-tag-names-the-commit-that-main-landed), and
# none installs Nix
# (nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages).
# The workflow timber runs on a push to main and on the cloud's dispatch,
# with one job, timber, granted the forge's identity token, of one step,
# timber's own action at v1 or at a full commit hash, given the registry
# and the drive, and no step that runs a command of its own. Each step of
# sluice's action names the commit that the pool's `action` names in
# .config/sluice.toml, or v1 where it names none
# (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).
# They are held by their text, read line by line, timber.yml as yamlfmt
# lays it out and the pool's two as sluice writes them.
# Three functions, `workflows`, `timber` and `pool`, give a line for each
# break; the cases run each on the tree and on copies that each case
# breaks. GitHub runs the workflows; this case holds what they say.
# flume's nix/tests/release.nix at boomdrivedev/flume d4a55971, for boom's
# workflows.
t:
let
  inherit (t) lib;
  inherit (lib.lists) findFirstIndex;
  json = builtins.toJSON;

  # The tree's workflows: each file of the folder by its name, with its
  # text.
  folder = ../../.github/workflows;
  tree = lib.mapAttrs (name: _: builtins.readFile (folder + "/${name}")) (
    lib.filterAttrs (_: kind: kind == "regular") (builtins.readDir folder)
  );

  # The commit of sluice's action that the pool names, null where it names
  # none.
  poolAction =
    (((builtins.fromTOML (builtins.readFile ../../.config/sluice.toml)).pools or { }).forge or { })
    .github.action or null;

  # The lines of `text` that are neither empty nor a comment.
  said =
    text:
    builtins.filter (l: builtins.match " *" l == null && builtins.match " *#.*" l == null) (
      lib.splitString "\n" text
    );

  # The lines after the line `head`, up to the next at its own indent or
  # less, of `from`, which holds no empty line and no comment.
  blockAfter =
    indent: head: from:
    let
      at = findFirstIndex (l: l == "${indent}${head}") null from;
      after = lib.drop (at + 1) from;
      end = findFirstIndex (l: builtins.match "${indent} .*" l == null) (builtins.length after) after;
    in
    if at == null then [ ] else lib.take end after;

  # The keys of `block` at `indent`, each without its colon.
  keysAt =
    indent: block:
    map (l: builtins.head (builtins.match "${indent}([A-Za-z0-9_-]+):.*" l)) (
      builtins.filter (l: builtins.match "${indent}[A-Za-z0-9_-]+:.*" l != null) block
    );

  # What a workflow's line may not do: what tags, releases or names a
  # version by a command of the tree's own, or installs Nix.
  forbidden = [
    "git-cliff"
    "git tag"
    "refs/tags/"
    "gh release"
    "set-version"
    "install-nix-action"
    "cachix"
  ];

  kept = [
    "sluice-pr.yml"
    "sluice.yml"
    "timber.yml"
  ];

  # A line for each break of the versioning scenarios of `.github/workflows/`
  # in `files`, each workflow's name to its text.
  workflows =
    files:
    let
      names = builtins.attrNames files;
    in
    lib.concatMap (
      name:
      t.expect (lib.elem name kept) ".github/workflows/${name} is a workflow beside sluice-pr.yml, sluice.yml and timber.yml"
    ) names
    ++ lib.concatMap (
      name: t.expect (lib.elem name names) ".github/workflows/${name} is not in the tree"
    ) kept
    ++ lib.concatMap (
      name:
      lib.concatMap (
        line:
        map (word: ".github/workflows/${name}: a line runs or names ${word}: ${lib.trim line}") (
          builtins.filter (word: lib.hasInfix word line) forbidden
        )
      ) (said files.${name})
    ) names;

  # A line for each break of the versioning requirement `The workflow
  # timber publishes each landing through timber's action` in `text`, the
  # text of timber.yml.
  timber =
    text:
    let
      lines = said text;
      on = keysAt "  " (blockAfter "" "on:" lines);
      push = blockAfter "  " "push:" (blockAfter "" "on:" lines);
      jobs = blockAfter "" "jobs:" lines;
      job = blockAfter "  " "timber:" jobs;
      granted = blockAfter "    " "permissions:" job;
      steps = blockAfter "    " "steps:" job;
      starts = builtins.filter (lib.hasPrefix "      - ") steps;
      names = keysAt "  " jobs;
    in
    t.expect (
      on == [
        "push"
        "workflow_dispatch"
      ]
    ) "the workflow's events are ${json on}, not a push and the cloud's dispatch"
    ++ t.expect (
      push == [ "    branches: [main]" ]
    ) "the workflow's push is ${json push}, not of main alone"
    ++ t.expect (lib.elem "permissions: {}" lines) "the workflow's own permissions are not {}"
    ++ t.expect (names == [ "timber" ]) "the workflow's jobs are ${json names}, not timber alone"
    ++
      t.expect
        (
          granted == [
            "      contents: write"
            "      deployments: write"
            "      id-token: write"
            "      packages: write"
          ]
        )
        "the job timber's permissions are ${json granted}, not contents, deployments, id-token and packages: write"
    # The action by its major version, or by the full hash of a fix build's
    # commit while the version is stuck
    # (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb).
    # The rule's owner is timber check, so this is a copy, which goes once
    # timber check refuses the break
    # (each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it@adeff1638602).
    ++ t.expect (
      builtins.length starts == 1
      &&
        builtins.match "      - uses: boomdrivedev/timber-action@(v1|[0-9a-f]{40})" (builtins.head starts)
        != null
    ) "the job timber's steps are ${json starts}, not timber-action alone, at v1 or a full commit hash"
    ++
      lib.concatMap
        (
          line:
          t.expect (lib.elem line steps) "the job timber's step is given no line ${lib.trim line}: ${json steps}"
        )
        [
          "          registry: \${{ vars.TIMBER_REGISTRY }}"
          "          drive: \${{ vars.TIMBER_DRIVE }}"
        ]
    ++ map (line: "a line of the workflow runs a command of its own: ${lib.trim line}") (
      builtins.filter (lib.hasInfix "run:") lines
    );

  # A line for each step of sluice's action in `files` that names another
  # commit than the one the pool names, or another ref than v1 where the
  # pool names none.
  pool =
    files:
    let
      ref = if poolAction == null then "v1" else poolAction;
      uses = "uses: boomdrivedev/sluice-action";
    in
    lib.concatMap
      (
        name:
        map
          (line: ".github/workflows/${name}: a step of sluice's action is not at ${ref}: ${lib.trim line}")
          (
            builtins.filter (
              line:
              lib.hasInfix uses line
              && !(lib.hasSuffix "${uses}@${ref}" line || lib.hasInfix "${uses}/sign@${ref}" line)
            ) (said (files.${name} or ""))
          )
      )
      [
        "sluice.yml"
        "sluice-pr.yml"
      ];

  # The tree's workflow `name` with `from` replaced by `to`. A copy that
  # the replacement leaves as it was has no break, so its case fails.
  replaced =
    name: from: to:
    lib.replaceStrings [ from ] [ to ] tree.${name};
  timberWith = replaced "timber.yml";

  # The tree's timber.yml with its step of timber's action at `ref`,
  # whichever ref the tree names.
  timberAt =
    ref:
    let
      uses = "      - uses: boomdrivedev/timber-action@";
      step = lib.findFirst (lib.hasPrefix uses) "${uses}v1" (said tree."timber.yml");
    in
    timberWith "${step}\n" "${uses}${ref}\n";
in
{
  "The workflows have no finding" = workflows tree;

  "The workflow timber has no finding" = timber (tree."timber.yml" or "");

  "The pool's steps of sluice's action have no finding" = pool tree;

  "A fourth workflow" = t.named [ ".github/workflows/pages.yml" ] (workflows (
    tree // { "pages.yml" = "name: pages\n"; }
  )) "where the workflows hold pages.yml";

  "No timber workflow" = t.named [ ".github/workflows/timber.yml" ] (workflows (
    removeAttrs tree [ "timber.yml" ]
  )) "where the workflows hold no timber.yml";

  "A workflow that runs git tag" = t.named [ ".github/workflows/sluice.yml" "git tag" ] (workflows (
    tree
    // {
      "sluice.yml" = tree."sluice.yml" + "      - run: git tag \"v$VERSION\"\n";
    }
  )) "where sluice.yml runs git tag";

  "A workflow that installs Nix" =
    t.named [ ".github/workflows/sluice-pr.yml" "install-nix-action" ]
      (workflows (
        tree
        // {
          "sluice-pr.yml" = tree."sluice-pr.yml" + "      - uses: cachix/install-nix-action@v31\n";
        }
      ))
      "where sluice-pr.yml installs Nix";

  "A timber workflow on a pull request" = t.named [ "events" "pull_request" ] (timber (
    timberWith "  workflow_dispatch:\n" "  pull_request:\n  workflow_dispatch:\n"
  )) "where timber.yml also runs on pull_request";

  "A job with no identity token" = t.named [ "timber's" "permissions" ] (timber (
    timberWith "      id-token: write\n" ""
  )) "where the job timber is granted no id-token: write";

  "A second job" = t.named [ "jobs" "build" ] (timber (
    tree."timber.yml"
    + "  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v5\n"
  )) "where timber.yml has a second job build";

  "The action at main" = t.named [ "timber's" "steps" "boomdrivedev/timber-action@main" ] (timber (
    timberAt "main"
  )) "where the step uses boomdrivedev/timber-action@main";

  "The action at a short hash" = t.named [
    "timber's"
    "steps"
    "boomdrivedev/timber-action@80a7b3a"
  ] (timber (timberAt "80a7b3a")) "where the step uses boomdrivedev/timber-action@80a7b3a";

  "The action at its major version has no finding" = timber (timberAt "v1");

  "The action at a full hash has no finding" = timber (
    timberAt "0123456789abcdef0123456789abcdef01234567"
  );

  "A step that runs timber publish" = t.named [ "command" "timber publish" ] (timber (
    timberWith "    steps:\n" "    steps:\n      - run: timber publish \"$GITHUB_SHA\"\n"
  )) "where a step runs timber publish";

  "A pool's step at v1" =
    t.named [ ".github/workflows/sluice-pr.yml" "boomdrivedev/sluice-action@v1" ]
      (pool (
        tree
        // {
          "sluice-pr.yml" =
            replaced "sluice-pr.yml" "sluice-action@${toString poolAction}"
              "sluice-action@v1";
        }
      ))
      "where sluice-pr.yml names sluice-action@v1";
}
