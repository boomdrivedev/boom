# nix:test: boom's workflows, .github/workflows/, hold what the spec
# versioning says of them. The folder holds pages.yml and release.yml
# alone, and no line of either tags, releases or runs git-cliff, since
# timber's publish alone names and tags a version
# (a-versions-tag-names-the-commit-that-main-landed). The workflow release
# runs on a push to main alone, with one job publish granted the forge's
# identity token, of one step, timber's own action, given the registry
# and the drive, and no step that runs a command of its own
# (mains-ci-job-runs-timber-follow-after-its-publish,
# timber-action-publishes-and-follows-a-push-of-the-default-branch). It is
# held by its text, read line by line as yamlfmt lays it out. Two
# functions, `workflows` and `release`, give a line for each break; the
# cases run each on the tree and on copies that each case breaks. GitHub
# runs the workflows; this case holds what they say. flume's
# nix/tests/release.nix at boomdrivedev/flume d4a55971, for boom's
# workflows beside its release.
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

  # What a workflow's line may not do: what tags, releases or names a
  # version by a command of the tree's own.
  versionWords = [
    "git-cliff"
    "git tag"
    "refs/tags/"
    "gh release"
    "set-version"
  ];

  # A line for each break of the versioning scenarios of `.github/workflows/`
  # in `files`, each workflow's name to its text.
  workflows =
    files:
    let
      kept = [
        "pages.yml"
        "release.yml"
      ];
      names = builtins.attrNames files;
    in
    lib.concatMap (
      name:
      t.expect (lib.elem name kept) ".github/workflows/${name} is a workflow beside pages.yml and release.yml"
    ) names
    ++ lib.concatMap (
      name: t.expect (lib.elem name names) ".github/workflows/${name} is not in the tree"
    ) kept
    ++ lib.concatMap (
      name:
      lib.concatMap (
        line:
        map (word: ".github/workflows/${name}: a line runs or names ${word}: ${lib.trim line}") (
          builtins.filter (word: lib.hasInfix word line) versionWords
        )
      ) (said files.${name})
    ) names;

  # A line for each break of the versioning requirement `The workflow
  # release publishes each landing through timber's action` in `text`, the
  # text of release.yml.
  release =
    text:
    let
      lines = said text;
      on = blockAfter "" "on:" lines;
      permissions = blockAfter "" "permissions:" lines;
      jobs = blockAfter "" "jobs:" lines;
      publish = blockAfter "  " "publish:" jobs;
      granted = blockAfter "    " "permissions:" publish;
      concurrency = blockAfter "    " "concurrency:" publish;
      steps = blockAfter "    " "steps:" publish;
      # The names of the workflow's jobs, each at two spaces under `jobs:`.
      names = map (l: lib.removeSuffix ":" (lib.removePrefix "  " l)) (
        builtins.filter (l: builtins.match "  [A-Za-z0-9_-]+:" l != null) jobs
      );
    in
    t.expect (
      on == [
        "  push:"
        "    branches: [main]"
      ]
    ) "the workflow's events are ${json on}, not a push to main alone"
    ++ t.expect (
      permissions == [ "  contents: read" ]
    ) "the workflow's own permissions are ${json permissions}, not contents: read alone"
    ++ t.expect (names == [ "publish" ]) "the workflow's jobs are ${json names}, not publish alone"
    ++ t.expect (
      granted == [
        "      contents: write"
        "      id-token: write"
        "      packages: write"
      ]
    ) "the job publish's permissions are ${json granted}, not contents, id-token and packages: write"
    ++
      t.expect
        (
          concurrency == [
            "      group: timber-publish"
            "      cancel-in-progress: false"
          ]
        )
        "the job publish's concurrency is ${json concurrency}, not the group timber-publish with none cancelled"
    ++
      t.expect
        (
          steps == [
            "      - uses: boomdrivedev/timber-action@v1"
            "        with:"
            "          registry: \${{ vars.TIMBER_REGISTRY }}"
            "          drive: \${{ vars.TIMBER_DRIVE }}"
          ]
        )
        "the job publish's steps are ${json steps}, not timber-action@v1 alone given the registry and the drive"
    ++ map (line: "a line of the workflow runs a command of its own: ${lib.trim line}") (
      builtins.filter (lib.hasInfix "run:") lines
    );

  # The tree's release.yml with `from` replaced by `to`. A copy that the
  # replacement leaves as it was has no break, so its case fails.
  releaseWith = from: to: lib.replaceStrings [ from ] [ to ] tree."release.yml";
in
{
  "The workflows have no finding" = workflows tree;

  "The workflow release has no finding" = release (tree."release.yml" or "");

  "A third workflow" = t.named [ ".github/workflows/tag.yml" ] (workflows (
    tree // { "tag.yml" = "name: tag\n"; }
  )) "where the workflows hold tag.yml";

  "A workflow that runs git tag" = t.named [ ".github/workflows/pages.yml" "git tag" ] (workflows (
    tree
    // {
      "pages.yml" = tree."pages.yml" + "      - run: git tag \"v$VERSION\"\n";
    }
  )) "where pages.yml runs git tag";

  "A release on a pull request" = t.named [ "events" "pull_request:" ] (release (
    releaseWith "    branches: [main]\n" "    branches: [main]\n  pull_request:\n"
  )) "where release.yml also runs on pull_request";

  "A job with no identity token" = t.named [ "publish's" "permissions" ] (release (
    releaseWith "      id-token: write\n" ""
  )) "where the job publish is granted no id-token: write";

  "A second job" = t.named [ "jobs" "build" ] (release (
    tree."release.yml"
    + "  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v5\n"
  )) "where release.yml has a second job build";

  "The action at main" = t.named [ "publish's" "steps" "boomdrivedev/timber-action@main" ] (release (
    releaseWith "timber-action@v1\n" "timber-action@main\n"
  )) "where the step uses boomdrivedev/timber-action@main";

  "A step that runs timber publish" = t.named [ "command" "timber publish" ] (release (
    releaseWith "    steps:\n" "    steps:\n      - run: timber publish \"$GITHUB_SHA\"\n"
  )) "where a step runs timber publish";
}
