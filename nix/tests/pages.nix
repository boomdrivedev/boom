# nix:test: the workflow pages, .github/workflows/pages.yml, holds what the
# spec site-pages says of it. The job build installs no Nix and enters no
# devenv shell
# (nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages;
# booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix).
# It takes bun by oven-sh/setup-bun@v2 at the version devenv.nix asserts of
# nixpkgs' bun, so the two pins never differ
# (tools-at-their-pinned-versions). It installs site/bun.lock with
# --frozen-lockfile and runs the command of the task build of
# site/moon.yml, so it builds what site:build proves. It is held by its
# text, read line by line as yamlfmt lays it out, as nix/tests/release.nix
# holds the workflow release. Three functions, `noNix`, `bunPin` and
# `siteBuild`, one for each requirement, give a line for each break; the
# cases run each on the tree and on copies that each case breaks. GitHub
# runs the workflow; this case holds what it says.
t:
let
  inherit (t) lib;
  inherit (lib.lists) findFirstIndex;
  json = builtins.toJSON;

  # The tree's pages.yml, empty where the tree has none, which
  # nix/tests/release.nix reports.
  pagesFile = ../../.github/workflows/pages.yml;
  tree = if builtins.pathExists pagesFile then builtins.readFile pagesFile else "";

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

  # The first group that `pattern` captures in a line of `lines`, null
  # where no line matches.
  firstMatch =
    pattern: lines:
    let
      found = lib.concatMap (
        l:
        let
          m = builtins.match pattern l;
        in
        lib.optionals (m != null) m
      ) lines;
    in
    if found == [ ] then null else builtins.head found;

  # A YAML scalar with its quotes, single or double, taken off.
  unquote =
    value:
    let
      inner = builtins.match "'(.*)'|\"(.*)\"" value;
    in
    if inner == null then value else lib.findFirst (s: s != null) value inner;

  # The version devenv.nix asserts of nixpkgs' bun, from its line
  # `assert pkgs.bun.version == "<version>";`.
  version = firstMatch " *assert pkgs\\.bun\\.version == \"([^\"]*)\";" (
    lib.splitString "\n" (builtins.readFile ../../devenv.nix)
  );

  # The command of the task build of site/moon.yml.
  command =
    let
      found = firstMatch "    command: (.*)" (
        blockAfter "  " "build:" (blockAfter "" "tasks:" (said (builtins.readFile ../../site/moon.yml)))
      );
    in
    if found == null then null else unquote found;

  # The steps of the job build of `text`, each the list of its lines.
  steps =
    text:
    lib.foldl' (
      acc: line:
      if lib.hasPrefix "      - " line || acc == [ ] then
        acc ++ [ [ line ] ]
      else
        lib.init acc ++ [ (lib.last acc ++ [ line ]) ]
    ) [ ] (blockAfter "    " "steps:" (blockAfter "  " "build:" (blockAfter "" "jobs:" (said text))));

  setupBun = "      - uses: oven-sh/setup-bun@v2";

  # A line for each break of the site-pages requirement `The pages job
  # installs no Nix` in `text`: each line that is not a comment and holds
  # nix, cachix or devenv, in any case.
  noNix =
    text:
    lib.concatMap (
      line:
      let
        held = builtins.filter (word: lib.hasInfix word (lib.toLower line)) [
          "nix"
          "cachix"
          "devenv"
        ];
      in
      lib.optional (held != [ ])
        "pages.yml: a line that is not a comment holds ${lib.concatStringsSep " and " held}: ${lib.trim line}"
    ) (said text);

  # A line for each break of the site-pages requirement `The pages job takes
  # the bun that devenv.nix asserts` in `text`: a step of the job build
  # that uses oven-sh/setup-bun@v2, each such step's bun-version the
  # version devenv.nix asserts.
  bunPin =
    text:
    let
      setups = builtins.filter (step: builtins.head step == setupBun) (steps text);
      given =
        step:
        let
          found = firstMatch "          bun-version: (.*)" step;
        in
        if found == null then null else unquote found;
    in
    t.expect (version != null) "devenv.nix has no line assert pkgs.bun.version == \"<version>\";"
    ++ t.expect (setups != [ ]) "the job build has no step that uses oven-sh/setup-bun@v2"
    ++ lib.concatMap (
      step:
      t.expect (given step == version)
        "the step of oven-sh/setup-bun@v2 in the job build gives bun-version ${json (given step)}, not ${json version}, the version devenv.nix asserts of bun"
    ) setups;

  # A line for each break of the site-pages requirement `The pages job
  # builds the site as site:build does` in `text`: the steps of the job
  # build, in order, and no line that runs moon or bun run. The step of
  # oven-sh/setup-bun@v2 is held by its first line here, and its
  # bun-version by bunPin.
  siteBuild =
    text:
    let
      shown = map (step: if builtins.head step == setupBun then [ setupBun ] else step) (steps text);
      expected = [
        [ "      - uses: actions/checkout@v5" ]
        [ setupBun ]
        [
          "      - run: bun install --frozen-lockfile"
          "        working-directory: site"
        ]
        [
          "      - run: ${toString command}"
          "        working-directory: site"
          "        env:"
          "          ASTRO_TELEMETRY_DISABLED: '1'"
        ]
        [
          "      - uses: actions/upload-pages-artifact@v3"
          "        with:"
          "          path: site/dist"
        ]
      ];
      runs = builtins.filter (
        l:
        lib.hasInfix "run:" l
        && (
          builtins.match ".*(^|[^A-Za-z0-9_-])moon([^A-Za-z0-9_-]|$).*" l != null || lib.hasInfix "bun run" l
        )
      ) (said text);
    in
    t.expect (command != null) "site/moon.yml gives the task build no command"
    ++
      t.expect (shown == expected)
        "the steps of the job build are ${json shown}, not checkout, setup-bun, bun install --frozen-lockfile in site, ${json command} in site with ASTRO_TELEMETRY_DISABLED '1', and upload-pages-artifact of site/dist"
    ++ map (l: "pages.yml: a step runs moon or bun run: ${lib.trim l}") runs;

  # The tree's pages.yml with `from` replaced by `to`. A copy that the
  # replacement leaves as it was has no break, so its case fails.
  pagesWith = from: to: lib.replaceStrings [ from ] [ to ] tree;
  checkout = "      - uses: actions/checkout@v5\n";
  build = "      - run: ${toString command}\n";
in
{
  "The workflow pages installs no Nix" = noNix tree;

  "The workflow pages takes the bun devenv.nix asserts" = bunPin tree;

  "The workflow pages builds as site:build does" = siteBuild tree;

  "A step of cachix/install-nix-action" =
    t.named [ "cachix" "uses: cachix/install-nix-action@v31" ]
      (noNix (pagesWith checkout "${checkout}      - uses: cachix/install-nix-action@v31\n"))
      "where pages.yml installs Nix";

  "A step of cachix/cachix-action" = t.named [ "cachix" "uses: cachix/cachix-action@v16" ] (noNix (
    pagesWith checkout "${checkout}      - uses: cachix/cachix-action@v16\n"
  )) "where pages.yml takes a cache of cachix";

  "A step in a devenv shell" =
    t.named [ "devenv" "run: devenv shell -- moon run site:build" ]
      (noNix (pagesWith build "      - run: devenv shell -- moon run site:build\n"))
      "where pages.yml builds in a devenv shell";

  "A bun-version that devenv.nix does not assert" = t.named [ "bun-version" ] (bunPin (
    pagesWith "bun-version: ${toString version}\n" "bun-version: 1.0.0\n"
  )) "where pages.yml takes bun 1.0.0";

  "No step of oven-sh/setup-bun" = t.named [ "oven-sh/setup-bun@v2" ] (bunPin (
    pagesWith "${setupBun}\n        with:\n          bun-version: ${toString version}\n" ""
  )) "where pages.yml has no step of oven-sh/setup-bun@v2";

  "A build by bun run build" = t.named [ "steps" "build" ] (siteBuild (
    pagesWith build "      - run: bun run build\n"
  )) "where pages.yml builds with bun run build";

  "An install with no frozen lockfile" = t.named [ "steps" "build" ] (siteBuild (
    pagesWith "      - run: bun install --frozen-lockfile\n" "      - run: bun install\n"
  )) "where pages.yml installs with no --frozen-lockfile";
}
