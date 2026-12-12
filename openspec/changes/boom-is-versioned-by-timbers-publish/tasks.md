# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Every command runs from the place's root. Each
comment that this change writes or rewrites says its point or names the
claims it rests on, by the names design.md gives, and none names `0.0.0`,
`set-version.sh` or a release commit as boom's. A test filter after
`boom:test-files --` runs only the tests it names.

## 1. The binary names its revision and its build

- [x] 1.1 `crates/boom/build/revision.rs` is timber's
  `crates/timber/build/revision.rs` at `boomdrivedev/timber` 75d7c033,
  with one more function, `chosen(given, checkout)`: `given` where it is
  not empty, else `head(checkout)`, else `unknown`. `crates/boom/build.rs`
  is timber's `crates/timber/build.rs` for boom: it gives the crate
  `BOOM_REVISION` from `chosen` with the variable `BOOM_REVISION`, and
  `BOOM_BUILD`, `<rustc -V> for <TARGET>`, runs again when
  `BOOM_REVISION` changes or HEAD or its branch moves, and gives no
  `INSTA_WORKSPACE_ROOT` (design decision 1). True when
  `devenv shell -- moon run boom:typecheck` passes.
- [x] 1.2 A new module, `crates/boom/src/version.rs`, declared in
  `lib.rs`, holds `REVISION`, `BUILD` and `LINE`, `revision <REVISION>,
  built by <BUILD>`, and its doc names
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`
  and `timbers-binary-names-its-revision-and-its-build`. clap's
  `version` on `Cli` in `cli.rs` is `version::LINE`. Its unit tests
  include `build/revision.rs` by `#[path]` and hold: `BUILD` begins
  `rustc ` and holds ` for `; `chosen` gives a given commit, then the
  HEAD of a scratch git checkout where none is given, then `unknown` in
  a scratch folder with no git (`versioning`'s "The revision given to
  the build"). `tests::command_line::the_version` holds that `boom
  --version` prints `boom revision <REVISION>, built by <BUILD>` and a
  newline, exits 0, and that `boom -V` prints the same (`versioning`'s
  "The line"; `command-line`'s "The version"). True when
  `devenv shell -- moon run boom:test-files -- --lib -- version:: tests::command_line::the_version`
  passes and `devenv shell -- moon run boom:lint` passes.

## 2. A running boom reads its version beside its executable

- [x] 2.1 `version.rs` gains `Version`, three release numbers ordered
  major first; `beside(executable)`, the version that the file
  `boom.version` in the folder of `executable`, resolved through every
  link with `std::fs::canonicalize`, holds as one line of three release
  numbers with an optional newline after it, and `None` for no file or
  any other text; `own()`, `beside(current_exe)` read once per process;
  and `word()`, the version as text or the empty string (design
  decision 2). Its doc names
  `a-tool-reads-its-version-from-the-package-that-installed-it`. Unit
  tests in a scratch folder hold: `9.8.7` and a newline gives `9.8.7`;
  `9.8`, `9.8.7-pre.1` and no file give none; an executable reached by
  a link in another folder gives the version beside the link's target;
  and `0.43.0` is older than `0.44.0`, `0.43.0` is as old as `0.43.0`,
  none is older than `0.1.0`, and none is as old as none
  (`versioning`'s "No version", "Through a link" and "The order"). True
  when `devenv shell -- moon run boom:test-files -- --lib version::`
  passes.
- [x] 2.2 `boom mcp` answers `initialize` with `serverInfo.version` as
  `version::word()` (design decision 3). `tests::mcp`'s test of
  `initialize` holds that `serverInfo.version` is `version::word()`. A
  new end-to-end test, `a_boom_reads_its_version_beside_its_executable`
  in `crates/boom/tests/end_to_end/mcp.rs`, copies the built binary into
  a scratch folder and runs the copy's `boom mcp`, sending
  `initialize`: with `boom.version` beside it holding `9.8.7` and a
  newline, `serverInfo.version` is `9.8.7`; with no file, the empty
  string; and through a link in another folder that names the copy with
  the file beside it, `9.8.7` (`versioning`'s "A version beside the
  binary", "No version" and "Through a link"; `agent-tools`'
  "Initialized"). True when
  `devenv shell -- moon run boom:test-files -- --lib tests::mcp::` and
  `devenv shell -- moon run boom:test-files -- --test end_to_end mcp::`
  pass.

## 3. The hello names the version, the revision and the build

- [x] 3.1 `host::Identity` holds a version, a revision and a build, and
  `Identity::own()` gives the process's own from `version.rs`. `Env` in
  `cli.rs` gains `identity`, which `Env::from_process()` sets to
  `Identity::own()` and the tests' `Place` sets as each test needs, and
  the store's callers pass it to `Client::greet` and `Client::connect`.
  The `hello` ask and the answer that `hello_or_read` gives name
  `version`, `version::word()`, `revision` and `build`. `Greeted` is
  `Answers` for the command's version and revision, `Older` for an
  older version by `version.rs`'s order, `Another` otherwise, and
  `Silent`. `Client::connect` on `host.sock` asks `boom host` to end on
  `Older` alone, and reads and commits through it on `Answers` and
  `Another`. A read on `reads.sock` goes through the holder on `Answers`
  alone, and asks it nothing more otherwise. `host::VERSION` goes
  (design decision 3; `an-older-client-never-ends-a-newer-resident`).
  True when `devenv shell -- moon run boom:typecheck` passes.
- [x] 3.2 The tests in `crates/boom/src/tests/host.rs` hold `boom-host`'s
  scenarios against a stand-in `boom host` on `host.sock`, each command
  run with the identity that the scenario names: "The hello", the ask
  naming `0.44.0`, the command's revision and its build, and the answer
  of a `boom host` on a thread of the test naming its own three; "A boom
  host of another version", a stand-in answering `0.43.0` to a command
  of `0.44.0`, which asks `hello` then `end` and commits the proposal
  alone; "A newer boom host", a stand-in answering `0.44.0` to a command
  of `0.43.0`, which is asked no `end`; and "A command of no version",
  stand-ins answering `0.43.0` and no version, neither asked to `end`.
  `ended_by_another_version` sends a `hello` naming `99.0.0` and is
  named for a newer version, and the test that uses it holds "A command
  of another version ends boom host while the key signs". True when
  `devenv shell -- moon run boom:test-files -- --lib tests::host::`
  passes.
- [x] 3.3 The tests in `crates/boom/src/tests/store.rs` hold
  `boom-host`'s "A holder of another version", with a holder answering
  `0.0.0-another`, and "A holder of another revision", with a holder
  answering the command's version and another revision: each read asks
  the holder nothing more, waits for the store, and answers once it is
  free. True when
  `devenv shell -- moon run boom:test-files -- --lib tests::store::`
  passes.
- [x] 3.4 `boom host`'s first log line is `boom host <version>, revision
  <revision>, leads the stores of <folder>`, with `of no version` in
  place of `<version>` where there is none, and the end-to-end test of
  `crates/boom/tests/end_to_end/store.rs` that reads `host.log` holds
  that line for the built binary, which has no version beside it (design
  decision 3). True when
  `devenv shell -- moon run boom:test-files -- --test end_to_end store::`
  passes and `devenv shell -- moon run boom:lint` passes.

## 4. The plugin's validation reads a packed copy

- [x] 4.1 A new `plugins/validate.sh <folder>` copies the plugin's
  folder, or for the tree's root the marketplace's `.claude-plugin/` and
  each plugin folder that it lists by a `./` source, into a scratch
  folder under `SLUICE_TMP`, else `TMPDIR`, removed on exit. It writes
  `"version": "0.1.0"` into each copied `plugin.json` that names none,
  runs `plugins/claude.sh plugin validate --strict` on the copy, and
  exits with its code. Its opening comment says why, naming
  `no-file-of-a-tree-carries-a-version`, and that it is flume's of its
  change of this name. `claude-code:typecheck` runs
  `bash ../validate.sh .` and `root:marketplace` runs
  `bash plugins/validate.sh .`, each with the
  script among its inputs, and their comments name
  `a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision`
  (design decision 5). True when
  `devenv shell -- moon run claude-code:typecheck` and
  `devenv shell -- moon run root:marketplace` pass on the tree as it is.
- [x] 4.2 `plugins/claude-code/.claude-plugin/plugin.json` holds no
  `version` (design decision 4; `claude-code-plugin`'s "The manifest
  names no version"). True when
  `devenv shell -- moon run claude-code:typecheck` and
  `devenv shell -- moon run root:marketplace` pass,
  `devenv shell -- jq -e 'has("version") | not' plugins/claude-code/.claude-plugin/plugin.json`
  prints `true`, and
  `devenv shell -- jq -e '[.plugins[] | has("version")] | any | not' .claude-plugin/marketplace.json`
  prints `true`.

## 5. boom releases nothing itself

- [x] 5.1 `.github/workflows/release.yml`, `set-version.sh`,
  `check-versions.sh` and `check-release.sh` are removed with `git rm`,
  and `moon.yml` loses the tasks `versions` and `release` and their
  comments (design decision 6; `versioning`'s "The tree makes no version
  and no tag"). True when
  `git ls-files .github/workflows` prints `.github/workflows/pages.yml`
  alone,
  `git grep -nE 'git-cliff|git tag|refs/tags/|gh release|set-version|check-versions|check-release' -- .github moon.yml '*.sh'`
  prints nothing,
  `devenv shell -- moon query tasks 'project=root' | jq -r '.tasks.root | keys | join(" ")'`
  prints `changes changes-cases format marketplace specs terms toolchain`,
  and
  `devenv shell -- moon run root:format` passes.
- [x] 5.2 `cliff.toml` keeps its `[changelog]` and `[git]` tables, drops
  its `[bump]` table and its `tag_pattern`, and names no `output`. Its
  opening comment says that timber's publish renders boom's notes under
  it, that timber's version rule gives the bump, the initial version and
  the prefix, and that boom takes no release commit since the file names
  no output, naming
  `a-versions-notes-are-rendered-by-the-version-rules-tool` and
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`
  (design decision 7; `versioning`'s "cliff.toml is the template of
  boom's notes" and "boom takes no release commit"). True when
  `devenv shell -- treefmt --ci cliff.toml` passes,
  `git grep -nE '^\[bump\]|tag_pattern|^output' -- cliff.toml` prints
  nothing, `git ls-files CHANGELOG.md` prints nothing, and
  `devenv shell -- nix shell --inputs-from . nixpkgs#git-cliff -c git-cliff --config cliff.toml v0.43.0..HEAD`
  prints groups whose lines each name a subject and a link
  `https://github.com/boomdrivedev/boom/commit/<id>`, with no `chore`
  subject and no `Co-Authored-By` line among them.

## 6. No manifest names a version

- [x] 6.1 This branch holds the flake of the change
  `booms-flake-gives-boom-and-its-plugin-at-one-revision`, which reads no
  version from `Cargo.toml` (design decision 4). Where
  `git grep -n workspace.package origin/bolt/boom-is-released-by-timbers-publish -- flake.nix`
  prints nothing after `git fetch origin`, `git merge --no-edit
  origin/bolt/boom-is-released-by-timbers-publish` takes the bolt in;
  where it prints a line, the stage stops short with
  `flume needs --found`, naming that change. True when
  `git grep -n workspace.package -- flake.nix nix` prints nothing.
- [ ] 6.2 `Cargo.toml`'s `[workspace.package]` holds `edition` and
  `license` and no `version`, and its comment says that no manifest
  names boom's version and that cargo records `0.0.0` in `Cargo.lock`
  for a crate with none, naming `no-file-of-a-tree-carries-a-version`.
  `crates/boom/Cargo.toml` and `crates/judge/Cargo.toml` hold no
  `version` key (design decision 4; `versioning`'s "The manifests").
  True when `devenv shell -- moon run boom:typecheck` and
  `devenv shell -- moon run judge:typecheck` pass,
  `git grep -nE '^version' -- Cargo.toml crates/boom/Cargo.toml crates/judge/Cargo.toml`
  prints nothing, `git diff --exit-code -- Cargo.lock` prints nothing,
  and `devenv shell -- moon run nix:typecheck` passes.

## 7. The words of the tree

- [ ] 7.1 The README's Install section says, in its first paragraph,
  that a version of boom is the name that git-cliff gives a landing of
  main in timber's publish, which tags the landed commit; that no file
  of the tree carries a version; and that `boom --version` names the
  revision and the build. Its "Without Nix" paragraph says that the
  archives on a release's GitHub page are those of the releases up to
  `v0.43.0`. Its table of the repository loses the row of
  `.github/workflows/release.yml`, and gains a row for `cliff.toml`, the
  template of boom's notes. Its paragraphs on the flake and the module
  stay as the bolt holds them (design decision 8). True when
  `git grep -nE 'set-version|check-versions|check-release|release commit|release\.yml|0\.0\.0' -- README.md`
  prints nothing and `devenv shell -- moon run root:format` passes.
- [ ] 7.2 `CLAUDE.md`'s sentence on boom's release says that each
  landing that changes boom is a version that git-cliff names in
  timber's publish, which tags the commit that main landed, that no file
  of the tree carries a version, and that `cliff.toml` is the template
  of the notes, naming
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`
  and `no-file-of-a-tree-carries-a-version`. Its check table's root row
  drops "versions" and "release workflow" (design decision 8). True when
  `git grep -nE 'set-version|release commit|release workflow|0\.0\.0|release\.yml|a-release-tags-a-release-commit-off-main' -- CLAUDE.md`
  prints nothing.
- [ ] 7.3 The site's roadmap shows `boom --version` printing `boom
  revision <revision>, built by <compiler> for <target>`, and says that
  boom's binary names its revision (design decision 8). True when
  `git grep -n 'boom 0.0.0' -- site` prints nothing and
  `devenv shell -- moon run site:lint` passes.
