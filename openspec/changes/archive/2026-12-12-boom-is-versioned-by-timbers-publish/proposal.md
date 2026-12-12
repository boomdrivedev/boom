# Proposal

## Why

boom still makes its own versions. `main`'s tree names `0.0.0`, and
`release.yml` writes each version into a commit off `main` with
`set-version.sh`, tags it and builds the binaries again from it.
`boom --version` prints the version that cargo compiled in. The rules
that design.md lists forbid each step: no file of a tree carries a
version, a version's tag names a commit that `main` landed, a binary
names its revision and its build, git-cliff names each version in
timber's publish, and a release commit holds only git-cliff's outputs.

A running boom still needs a version for its `hello` to `boom host`,
and only a newer client may end a resident
(`an-older-client-never-ends-a-newer-resident@354bd512a4c9`). Today a
command ends any `boom host` of another version. The design agent's
ruling of 2026-12-12 says that a running tool reads its version from its
package
(`a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`,
proposed).

## What Changes

- **No manifest names boom's version.** `Cargo.toml`'s
  `[workspace.package]`, each crate's `[package]` and the plugin's
  `plugin.json` name none. `Cargo.lock` keeps the `0.0.0` that cargo
  writes for a crate with no version.
- **BREAKING** `boom --version` prints `boom revision <revision>, built by
  <compiler> for <target>`, timber's form, and no version.
- **A running boom reads its version from its package**: the file
  `boom.version` beside its executable. A boom whose package names none
  has no version.
- **The hello names the version, the revision and the build.** A command
  asks `boom host` to end only where its own version is newer. A command
  of no version, or of an older version, uses `boom host` as it is. A
  command reads through a command that holds the store alone only where
  both have the same version and revision. `boom host`'s first log line
  and the `serverInfo` of `boom mcp` give the package's version.
- **The plugin's strict validation reads a packed copy.** The copy's
  manifest names a version, as a package's does, since Claude Code warns
  of a manifest with no version.
- **BREAKING** boom releases nothing itself. `release.yml`,
  `set-version.sh`, `check-versions.sh` and `check-release.sh` go, with
  the tasks `root:versions` and `root:release`. No task checks the
  manifests in their place.
- **`cliff.toml` is the template of boom's notes** for timber's publish.
  It holds no bump settings and no tag pattern, and names no output, so
  boom takes no release commit.

## Capabilities

### New Capabilities

- `versioning`: what boom's tree, its binary and a running boom say of
  boom's version. The tree carries none and makes none, the binary names
  its revision and its build, a running boom reads its version from its
  package, and `cliff.toml` gives the notes and no release commit.

### Modified Capabilities

- `release-version`: the requirements of the release that boom's own
  workflow made are removed: main's `0.0.0`, the writer, the release of
  a landing, the release commit and the workflow's binaries. Its
  requirements of the flake and of a build's version stay, for the
  change `booms-flake-gives-boom-and-its-plugin-at-one-revision`.
- `boom-host`: the hello names the version, the revision and the build.
  Only a newer command ends `boom host`. A holder of the store is read
  through only by a command of its own version and revision.
- `command-line`: `boom --version` names the revision and the build.
- `claude-code-plugin`: the manifest names no version, and the strict
  validation reads a packed copy.
- `agent-tools`: `serverInfo` gives the version that boom's package
  gives, empty where it gives none.

## Impact

- Code: `crates/boom` (a new `build.rs` and `build/revision.rs`, a
  module that gives the version, the revision and the build, `--version`,
  the hello and its comparison, the first log line of `boom host`, the
  `serverInfo` of `boom mcp`, and their tests); both crates'
  `Cargo.toml` and the workspace's; the plugin's manifest; a new
  `plugins/validate.sh` and the tasks `claude-code:typecheck` and
  `root:marketplace`; `moon.yml`; `cliff.toml`; `README.md`,
  `CLAUDE.md` and the site's roadmap.
- Removed: `.github/workflows/release.yml`, `set-version.sh`,
  `check-versions.sh` and `check-release.sh`.
- Clients: a `boom host` of a release before this change answers the
  new hello as it answers any hello. A command of a release before this
  change still asks a `boom host` of another version to end, since its
  code is as it was.
- The bolt `boom-is-released-by-timbers-publish`: the flake is the
  change `booms-flake-gives-boom-and-its-plugin-at-one-revision`. Its
  packages name no version, and `boom`'s build gets the revision as
  `BOOM_REVISION`. This change removes `Cargo.toml`'s version only once
  the bolt holds that flake, since the flake reads the version from
  `Cargo.toml` today.
- Hosts: no installer writes `boom.version` yet, so each boom on a host
  has no version until one does. Such a boom uses the `boom host` that
  runs, of any version, and ends none; a `boom host` gives way to
  another only when it ends idle or is stopped.
- Releases: boom's tags up to `v0.43.0`, and their GitHub releases,
  stay. They name release commits made before these rules, which
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
  allows.
- Other repositories: flume reads `boom.version` beside the `boom` that
  it runs, in flume's change of this name.

Out of scope: the run of timber's publish on each landing of `main`.
That is boom's `.config/timber.toml`, with its component, outputs,
signers, acceptance and version rule; main's job that runs `timber
publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`); the
archives that main's gate builds for timber to pack; and ops'
registration of boom with the drive. It is a later change of boom's,
which the planner orders after sluice's change of this name settles the
family's pattern. Until it lands, no landing of boom takes a version,
and `v0.43.0` stays boom's newest release.
