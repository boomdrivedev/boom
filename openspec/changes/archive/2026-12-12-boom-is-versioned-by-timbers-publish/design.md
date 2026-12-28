# Design

## Context

See proposal.md for why. Today boom's version is
`env!("CARGO_PKG_VERSION")`, the workspace's `0.0.0` on `main`. These
parts read it:

- clap's `version` on `Cli` in `crates/boom/src/cli.rs`, which prints
  `boom 0.0.0`.
- `host::VERSION` in `crates/boom/src/host.rs`. A command names it in
  its `hello`, and `boom host` and a command that holds a store alone
  answer with it. `Client::greet` compares it for equality:
  `Greeted::Answers` where the answer names the same version, and
  `Greeted::Another` otherwise. `Client::connect` asks a `boom host` of
  another version to end. `store.rs` asks nothing more of a holder on
  `reads.sock` of another version.
- `boom host`'s first log line, `boom host <version> leads the stores
  of <folder>`.
- `serverInfo.version` in `boom mcp`'s answer to `initialize`
  (`crates/boom/src/mcp.rs`).
- The tests: `tests::command_line::the_version`, `tests::mcp`,
  `tests::host`, `tests::store` and the end-to-end `store` and `host`
  tests read `CARGO_PKG_VERSION` or `host::VERSION`.

`release.yml` reckons a version with git-cliff on each landing, writes
it with `set-version.sh`, builds the binaries by cargo for three
systems, commits the files `set-version.sh --files` lists as
`chore(release): v<x.y.z>`, tags that commit, pushes the tag and
publishes a GitHub release. `root:versions` (`check-versions.sh`) holds
the tree to `0.0.0`, and `root:release` (`check-release.sh`) holds the
workflow to its steps. The plugin's strict validation,
`claude-code:typecheck` (tagged `check-static`) and `root:marketplace`,
reads the tree's manifest, which names `0.0.0`.

The claims that bind this change:

- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
- `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`
- `a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`
- `an-older-client-never-ends-a-newer-resident@354bd512a4c9`
- `timbers-binary-names-its-revision-and-its-build@0961172594e9`
- `a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`
  and `a-version-belongs-to-a-declared-component@599ce9146994`, for what
  timber reads of the tree
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for no check
  of the manifests
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  for the tests
- `boom-release-binaries-need-no-nix@90e8e9e8b05f`

This change makes
`a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`
hold for boom. That claim is the design agent's ruling of 2026-12-12,
for boom's, flume's, sluice's and weir's changes of this name. It is
proposed, and waits for the person's accept.

## Goals / Non-Goals

**Goals:**

- No file of boom's tree carries a version, and nothing in the tree
  makes one.
- `boom --version` names the revision and the build, in timber's form,
  as sluice, flume, weir and millpond do.
- A running boom reads its version from the package that installed it,
  in the form that sluice and flume read theirs, and only a newer boom
  ends `boom host`.
- `cliff.toml` gives timber's publish the template of boom's notes.

**Non-Goals:**

- The flake. Its packages, the revision that it hands the build, the
  plugin's and the judge's packages, the host module and their checks
  are the change `booms-flake-gives-boom-and-its-plugin-at-one-revision`,
  in the same bolt. Its requirements in `release-version`, `host-module`
  and `judge` are that change's, and so are the README's and CLAUDE.md's
  words on the flake and the module.
- The run of timber's publish for boom: `.config/timber.toml`, main's
  `publish` job, the archives that main's gate builds, and ops'
  registration of boom with the drive. It is a later change, which the
  planner orders after sluice's change of this name settles the
  family's pattern, as flume's, millpond's and headwater's changes of
  this name leave it.
- An installer that writes `boom.version`. This change reads the file.
  The flake's packages write none, and timber's file projection packs
  an archive's bytes unchanged.
- A record of the newest `boom host` that has run, so that an older boom
  starts none. weir-resident is to keep one for every tool
  (`weir-resident-keeps-a-residents-version-and-its-run-in-the-tools-state-folder@d94c1eeb8724`,
  proposed), and boom's socket code moves there.
- `boom host` refusing an `end` from an older command. A command of a
  release before this change still asks a `boom host` of another
  version to end, as its code does.

## Decisions

### 1. The version line is timber's

`boom --version` and `boom -V` print `boom revision <revision>, built by
<rustc -V> for <target>`. This is the line of timber's binary
(`timbers-binary-names-its-revision-and-its-build`), which sluice, flume,
weir and millpond print for themselves. boom copies timber's
`crates/timber/build.rs` and `crates/timber/build/revision.rs` (at
`boomdrivedev/timber` 75d7c033) into `crates/boom/build.rs` and
`crates/boom/build/revision.rs`:

- The build gives the crate `BOOM_REVISION`: the variable of that name
  where the build is given one that is not empty, else `git rev-parse
  HEAD` in the checkout, else `unknown`. It runs again when the variable
  changes, and when HEAD or the branch that HEAD names moves.
- It gives `BOOM_BUILD`, `<rustc -V> for <TARGET>`.
- It leaves out timber's `INSTA_WORKSPACE_ROOT`, since boom has no
  insta.
- A new module, `crates/boom/src/version.rs`, holds `REVISION`, `BUILD`
  and `LINE`, `revision <REVISION>, built by <BUILD>`. clap's `version`
  on `Cli` is `LINE`, so clap prints `boom ` and the line. Its unit
  tests include `build/revision.rs` by `#[path]`, as timber's do.

The flake gives `BOOM_REVISION` in the change
`booms-flake-gives-boom-and-its-plugin-at-one-revision`. Until the bolt
holds it, a nix build names `unknown`.

- Not taken: the shorter `boom 8d41b7c (rustc 1.91.0,
  aarch64-apple-darwin)` of the example in
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`.
  timber built the longer form first, and the family prints it.
- Not taken: the package's version in `--version`. The rule lists "a
  binary that prints a version" as a break.

### 2. A running boom reads `boom.version` beside its executable

`version::own()` reads the file `boom.version` once per process, in the
folder of `std::env::current_exe()`, resolved through every link with
`std::fs::canonicalize`. The file is one line of three release numbers,
and a newline after it is allowed. Any other text, or no file, is no
version: `Option<Version>` is `None`. `version::word()` gives the
version as text, or the empty string where there is none, for each
place that writes it. `Version` orders by its three numbers, major
first, and `None` orders before every `Some`, so the comparison is
`Option<Version>`'s own order.

This is the form of sluice's `sluice.version` and flume's
`flume.version`, so the set writes one kind of file for every tool.
flume's change of this name reads `boom.version` beside the `boom` that
it runs.

- Not taken: `../share/boom/version`. An archive unpacked flat into
  `~/.local/bin` has no `share/`.
- Not taken: a variable of the environment. Every process that boom's
  hooks start inherits it, and a boom of another build would take it.
- Not taken: a prerelease, `x.y.z-pre.N`, read as a version. No channel
  takes a prerelease, and sluice and flume read three numbers alone.

### 3. The hello names the version, the revision and the build

The ask and the answer of a `hello` each give `version`, the version as
text, empty where there is none, `revision` and `build`. A `boom host`
or a command of a release before this change reads `version` alone, as
before.

A new type, `host::Identity`, holds the three: `Identity::own()` is the
process's own, from `version.rs`. `Client::greet(socket, &Identity)`
and `Client::connect(socket, &Identity)` take the command's identity,
so a unit test gives one without a file beside its binary. The store's
callers in `store.rs` pass `Identity::own()`. `Greeted` becomes:

- `Answers(client)`: the answer names the command's version and
  revision.
- `Older(client)`: the answer names an older version than the
  command's, by decision 2's order.
- `Another(client)`: any other answer: a newer version, the same
  version and another revision, or two of no version with two
  revisions.

`Client::connect` on `host.sock` asks `boom host` to end on `Older`
alone, and goes on as where none answers. On `Answers` and `Another` it
reads and commits through `boom host`, as it is. A read on `reads.sock`
goes through the holder on `Answers` alone. On `Older` and `Another` it
asks the holder nothing more and waits for the store, since a holder is
a command and no resident.

- `boom host`'s first log line becomes `boom host <version>, revision
  <revision>, leads the stores of <folder>`, with `of no version` in
  place of `<version>` where there is none.
- `boom mcp`'s `serverInfo.version` is `version::word()`.

Two booms of no version use each other's `boom host`, whatever their
revisions. The ruling says so: a binary whose package carries no version
uses a resident as it is and never ends one, and two of no version are
of one age.

- Not taken: the revision as the identity for `boom host`. A build in a
  place, of a revision of its own, would end the released `boom host`,
  which `an-older-client-never-ends-a-newer-resident` refuses.
- Not taken: ordering by the commit time of the revision. The ruling
  refuses it: a build cut from an older main and committed later would
  replace a newer resident.

### 4. No manifest names a version

`Cargo.toml`'s `[workspace.package]` holds `edition` and `license`, and
each crate's `[package]` drops `version.workspace = true`. The plugin's
`plugin.json` drops `version`. The marketplace already names none.

With no version in a manifest, cargo writes `version = "0.0.0"` for each
of boom's crates in `Cargo.lock`. That line is cargo's record: no one
sets it, it names no release, and nothing reads it as boom's version.
This is how `no-file-of-a-tree-carries-a-version` reads for weir's,
millpond's, sluice's and flume's locks. The flake reads the version
from `Cargo.toml` today. So the manifests change only once the bolt
holds the change `booms-flake-gives-boom-and-its-plugin-at-one-revision`,
whose flake reads none: the apply stage merges the bolt into this
branch for that task, and stops short where the bolt does not hold it.

- Not taken: untracking `Cargo.lock`. `--locked` builds and the flake's
  `cargoLock` need it.
- Not taken: this change edits the flake's read of the version. The
  sibling change rewrites those lines, and the two would collide.

### 5. The plugin's strict validation reads a packed copy

The pinned Claude Code's `plugin validate --strict` fails a manifest
with no version ("No version specified"), for a plugin and for a
marketplace's entry. A new `plugins/validate.sh <folder>`, flume's of
its change of this name:

1. copies the folder into a scratch folder under `SLUICE_TMP`, else
   `TMPDIR`: the plugin's folder, or, for the tree's root, the
   marketplace's `.claude-plugin/` with each plugin folder that it lists
   by a `./` source;
2. writes `"version": "0.1.0"` into each copied `plugin.json` that names
   none, as a package's manifest names its version;
3. runs `plugins/claude.sh plugin validate --strict` on the copy, and
   exits with its code.

`claude-code:typecheck` runs `../validate.sh .`, and `root:marketplace`
runs `bash plugins/validate.sh .`. Each task's inputs gain the script.

- Not taken: `validate` without `--strict`. A new warning would pass
  unseen.
- Not taken: reading the warnings' words to let one through. They are
  no interface of Claude Code's.

### 6. boom releases nothing itself

`.github/workflows/release.yml`, `set-version.sh`, `check-versions.sh`
and `check-release.sh` are removed. `moon.yml` loses the tasks
`versions` and `release`. No task checks the manifests or the
workflows in their place (`a-pattern-lives-in-code-that-agents-call`),
as weir's and millpond's changes of this name decide. The shell
formatters stay, for the root's other scripts.

- Not taken: `root:versions` written again to fail a version in a
  manifest, as sluice's and flume's changes keep. The person refused
  code that checks that a pattern was followed, in the gate or not.

### 7. cliff.toml is the template of the notes

`cliff.toml` keeps its `[changelog]` and `[git]` tables, which timber's
publish renders boom's notes under
(`a-versions-notes-are-rendered-by-the-version-rules-tool`). It drops
its `[bump]` table and its `tag_pattern`: timber's version rule gives
the bump, the initial version and the prefix
(`a-version-belongs-to-a-declared-component`). It names no `output`, so
timber's publish makes no release commit for boom, and the tree keeps
no `CHANGELOG.md`
(`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`).
Its opening comment says this, and names no workflow.

- Not taken: a `CHANGELOG.md` as the output. Each version would wait one
  more landing for its tag, for a file that timber's notes and the
  GitHub release already give.

### 8. The words of the tree

- README's Install section: its first paragraph says that a version of
  boom is the name that git-cliff gives a landing of main in timber's
  publish, which tags the landed commit, that no file of the tree
  carries a version, and that `boom --version` names the revision and
  the build. Its "Without Nix" paragraph says that the archives on a
  release's GitHub page are those of the releases up to `v0.43.0`.
  Its table loses the row of `release.yml`, and gains one for
  `cliff.toml`. Its paragraphs on the flake and the module are the
  sibling change's.
- CLAUDE.md's sentence on boom's release says the same as the README's
  first paragraph. Its check table drops "versions" and "release
  workflow" from the root's row.
- The site's roadmap shows `boom --version` with the revision line.
- Each comment that this change writes names the claims it rests on, and
  none names `0.0.0`, `set-version.sh` or a release commit as boom's.

### 9. The claim

This design's own choices, decisions 1 to 8, are proposed to Boom as
one decision that binds boom,
`boom-names-no-version-in-its-tree-and-reads-its-version-beside-its-executable`,
with this design as its origin.

## Risks / Trade-offs

- [No installer writes `boom.version` yet, so every boom on a host has
  no version] → Each uses the `boom host` that runs and ends none, so a
  new boom takes over only once `boom host` ends idle, ten minutes after
  its last ask, or is stopped. Nothing breaks, and no older boom ends a
  newer one. The writer comes with the set's or the flake's install by
  a version's tag.
- [A boom of no version reads through a `boom host` of another revision,
  whose tables may differ] → The ruling accepts it for a build in a
  place. An agent who tests a `boom host` of its build ends the old one
  by hand, as the ruling's consequences say. Tests start their own hosts
  in their own folders.
- [A command of a release before this change asks a newer `boom host`
  to end] → Its code is as it was. Hosts move to the new release
  together, by the set.
- [No landing of boom takes a version until timber's publish runs for
  it] → The proposal names the gap and the change it waits on. `v0.43.0`
  stays the newest release, and its tag, its binaries and the flake at
  its tag stay.
- [timber's given rule differs from boom's old `[bump]` table: a
  breaking change bumps the major version, and a landing with no feature
  or fix is a prerelease of the next patch] → Both are timber's given
  rule. The later change's `[version]` table sets them for boom.
- [The task that removes the manifests' versions waits on the sibling
  change] → It comes late in the tasks, after the code, so the apply
  stage does the rest first. Where the bolt does not hold the sibling's
  flake, the stage stops short and names it.
- [`build.rs` runs again on each commit] → Each commit links the `boom`
  crate again in a checkout. timber, sluice and flume accept the same
  cost.
- [A build with neither `.git` nor `BOOM_REVISION` names `unknown`] →
  The line says so, and names no false commit.

## Migration Plan

- The change lands with its bolt, after the sibling change's flake.
- A host moves when the set takes a boom of this change. Its `boom host`
  gives way at its next idle end.
- `boom.version` needs no migration: a boom with none has no version.
- The rollback is a revert of the change.
