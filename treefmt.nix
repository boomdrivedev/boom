{ pkgs, ... }:
let
  # treefmt's rustfmt: rustup's proxy, which runs the toolchain
  # rust-toolchain.toml names, the version .prototools pins, and installs
  # its rustfmt where a host's toolchain lacks it, so treefmt and the
  # crate's format task run one rustfmt (each-tracked-file-has-a-formatter;
  # tools-at-their-pinned-versions).
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    runtimeInputs = [ pkgs.rustup ];
    text = ''exec rustfmt "$@"'';
  };
in
{
  # A tracked file no formatter claims and no exclude names fails the check
  # (each-tracked-file-has-a-formatter): a new file type is decided in the
  # change that adds it.
  settings.on-unmatched = "fatal";

  # What no formatter owns, each with its reason
  # (each-tracked-file-has-a-formatter).
  settings.excludes = [
    # Markdown: the docs, the records, the README and the site's pages are
    # kept by their writers, and no task reads one for its words or its
    # form (no-task-reads-markdown;
    # booms-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says).
    "*.md"
    "*.mdx"
    # Written by cargo, devenv and bun in their own layouts.
    "*.lock"
    # Drawn marks and the README's diagram, which site:test holds to what
    # the site draws; no formatter keeps an SVG stable.
    "*.svg"
    # Each answer of boom's as boom prints it, byte for byte, which a test
    # holds to what boom answers.
    "answers/**"
    # Vale's own configuration and word list, for the writers' `prose`,
    # which no formatter reads.
    ".vale.ini"
    "styles/config/vocabularies/**"
    # Lists in gitignore syntax.
    ".gitignore"
    # The site's components: Biome formats only an .astro file's
    # frontmatter, and only experimentally; astro check reads them
    # (site:typecheck).
    "site/**/*.astro"
    # Mermaid's script and license, the files of its package byte for
    # byte, which boom holds in its binary; a test holds the script to its
    # SHA-256.
    "crates/boom/assets/mermaid/mermaid.min.js"
    "crates/boom/assets/mermaid/LICENSE"
    # boom's two licenses, each license's text as its steward gives it,
    # with MadSwan LLC's copyright line in LICENSE-MIT
    # (each-tool-is-licensed-mit-or-apache-2-0;
    # each-tools-copyright-line-names-madswan-llc).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # Empty markers that keep OpenSpec's empty directories in the tree.
    "**/.gitkeep"
    # OpenSpec's marker of the harness its skills were written for, one
    # word written by `openspec init`, which only OpenSpec reads.
    ".agents/skills/.openspec-target"
    # The pool's two workflows, kept as `sluice init actions` writes them:
    # yamlfmt moves the comments that open and close the room for the
    # repository's own steps, and sluice then reads the workflow as one it
    # does not write.
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
    # The answers of program:dist-cases, which it compares byte for byte with
    # what crates/boom-program/dist.sh answers over each case.
    "crates/boom-program/dist-cases/*/said.txt"
    # The cases of `boom policy check`: the arguments, the answer and a policy
    # that is no TOML, each of whose bytes the test reads as it is.
    "crates/boom/src/tests/policy_check/*/*.txt"
    # Build outputs and caches.
    "target/**"
    "crates/boom-program/dist/**"
    ".devenv/**"
    ".moon/cache/**"
    "site/node_modules/**"
    "site/dist/**"
    "site/.astro/**"
    "site/archive/**"
    "site/shots/**"
    # boom's events, in its judge, written by `weir schema gen` from the
    # pinned set in weir's own layout, which boom:test holds to what weir
    # writes byte for byte; rustfmt would lay them out otherwise.
    "crates/judge/src/events/**"
    # The design models, in Allium: Allium has no formatter;
    # models:typecheck runs its checker over each model.
    "*.allium"
    # The drawing, in LikeC4: root:lint-structure checks its format with
    # LikeC4's own formatter.
    "*.c4"
  ];

  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";
  programs.rustfmt.package = rustfmt;

  programs.deadnix.enable = true;
  programs.nixfmt.enable = true;
  settings.formatter.deadnix.pipeline = "nix";
  settings.formatter.deadnix.priority = 1;
  settings.formatter.nixfmt.pipeline = "nix";
  settings.formatter.nixfmt.priority = 2;

  # shellcheck lints the shell scripts, then shfmt lays them out.
  programs.shellcheck.enable = true;
  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  settings.formatter.shellcheck.pipeline = "shell";
  settings.formatter.shellcheck.priority = 1;
  settings.formatter.shfmt.pipeline = "shell";
  settings.formatter.shfmt.priority = 2;

  # .prototools is TOML under a name with no extension.
  # Biome lays out the site's TypeScript, JavaScript, CSS and JSON, the
  # plugin's JSON and the JavaScript of its tests, and the marketplace's
  # JSON, boom's example ledgers, the drawing's settings, the crate's page
  # script, its browser test and that test's key, and the judge's test of its WebAssembly
  # module with the calls that it holds to answers/, by the settings biome.json holds, the ones site:format,
  # claude-code:format, boom:format, judge:format and their lint tasks
  # check by, so the two never differ. Biome is the package devenv.nix
  # puts in the shell.
  settings.formatter.biome = {
    command = "${pkgs.biome}/bin/biome";
    options = [
      "format"
      "--write"
      "--no-errors-on-unmatched"
    ];
    # treefmt's * crosses directories: each names every such file under
    # site/, its dependencies and outputs excluded above, under plugins/,
    # in the marketplace's folder, under crates/boom/, Mermaid's script
    # excluded above, and under crates/judge/.
    includes = [
      "biome.json"
      "plugins/*.json"
      "plugins/*.mjs"
      ".claude-plugin/*.json"
      "site/*.ts"
      "site/*.mjs"
      "site/*.css"
      "site/*.json"
      "site/*.jsonc"
      "examples/*.json"
      "structure/*.json"
      "crates/boom/*.js"
      "crates/boom/*.cjs"
      "crates/boom/*.mjs"
      "crates/judge/*.mjs"
      "crates/judge/*.json"
    ];
  };

  programs.taplo.enable = true;
  settings.formatter.taplo.includes = [ ".prototools" ];
  programs.yamlfmt.enable = true;
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };
}
