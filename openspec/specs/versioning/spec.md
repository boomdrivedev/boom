# versioning Specification

## Purpose
What boom's tree, its binary and a running boom say of boom's version:
the tree carries none and makes none, the binary names its revision and
its build, a running boom reads its version from the package that
installed it, and only git-cliff, in timber's publish, names a version
(no-file-of-a-tree-carries-a-version;
a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it).

## Requirements

### Requirement: No manifest names boom's version

`Cargo.toml`'s `[workspace.package]`, the `[package]` of each crate and the plugin's `plugin.json` SHALL name no version. `Cargo.lock` SHALL keep the `0.0.0` that cargo records for a crate whose manifest names none, which no person and no script writes and nothing reads as boom's version.

#### Scenario: The manifests

- **WHEN** cargo checks the crates on the tree
- **THEN** both crates build, no manifest holds a `version` key, and `Cargo.lock` gives `boom` and `boom-judge` `0.0.0`, as cargo writes it

### Requirement: The binary names its revision and its build

`boom --version` and `boom -V` SHALL print `boom revision <revision>, built by <compiler> for <target>` and exit 0, and name no version. The revision SHALL be `BOOM_REVISION` where the build is given one that is not empty, else the commit at HEAD of the build's checkout, else `unknown`. The compiler SHALL be the words of `rustc -V`.

#### Scenario: The line

- **WHEN** `boom --version` runs
- **THEN** it prints `boom revision <revision>, built by rustc <x.y.z> (<hash> <date>) for <target>` and exits 0

#### Scenario: The revision given to the build

- **WHEN** the build's revision is read with `BOOM_REVISION` set to a commit, with it unset in a git checkout, and with neither
- **THEN** it is that commit, then the checkout's HEAD, then `unknown`

### Requirement: A running boom reads its version beside its executable

A running boom SHALL read its version from the file `boom.version` in the folder of its executable, found through every link: one line of three release numbers, a newline after it allowed. A boom SHALL have no version where the file is absent or holds anything else. No variable of the environment and no argument SHALL give it a version.

#### Scenario: A version beside the binary

- **WHEN** a copy of the built binary runs `boom mcp` with `boom.version` beside it holding `9.8.7` and a newline
- **THEN** the `serverInfo` of its answer to `initialize` gives the version `9.8.7`

#### Scenario: No version

- **WHEN** the file beside the binary is absent, holds `9.8`, or holds `9.8.7-pre.1`
- **THEN** boom has no version, and `serverInfo` gives the version as the empty string

#### Scenario: Through a link

- **WHEN** a link in another folder names a copy of the built binary that has `boom.version` beside it holding `9.8.7`, and boom runs through the link
- **THEN** its version is `9.8.7`

### Requirement: Versions are ordered by their release numbers, and no version is the oldest

boom SHALL order two versions by their release numbers, major first. A boom of no version SHALL be older than a boom of any version, and two booms of no version SHALL be of one age.

#### Scenario: The order

- **WHEN** `0.43.0` is compared with `0.44.0`, `0.43.0` with `0.43.0`, no version with `0.1.0`, and no version with no version
- **THEN** the first is older, the second are of one age, the third is older, and the fourth are of one age

### Requirement: The tree makes no version and no tag

No script, workflow or task of the tree SHALL reckon a version, write one into a file, commit a release, tag, push a tag or make a GitHub release. A version of boom SHALL be the name that git-cliff gives a landing of main in timber's publish, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows and the tasks

- **WHEN** the tree's workflows, scripts and moon tasks are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, `.github/workflows/` holds `pages.yml` alone, and the root project has no task `versions` and no task `release`

### Requirement: cliff.toml is the template of boom's notes

`cliff.toml` SHALL hold git-cliff's `[changelog]` and `[git]` tables: a group for each of breaking changes, features, fixes, performance, refactors and documentation, in that order, conventional commits alone, a `chore` skipped, each `Co-Authored-By` trailer taken out, and each commit's link to boom's repository. It SHALL hold no `[bump]` table and no `tag_pattern`.

#### Scenario: The notes of the commits since the last release

- **WHEN** git-cliff renders the commits since `v0.43.0` under `cliff.toml`
- **THEN** each line under a group names its commit's subject and its link `https://github.com/boomdrivedev/boom/commit/<id>`, and no `chore` commit and no `Co-Authored-By` line is among them

#### Scenario: No rule of the version in the template

- **WHEN** `cliff.toml` is read
- **THEN** it holds no `[bump]` table and no `tag_pattern`

### Requirement: boom takes no release commit

`cliff.toml` SHALL name no output, so that timber's publish makes no release commit for boom, and the tree SHALL keep no changelog file.

#### Scenario: No output

- **WHEN** `cliff.toml` is read
- **THEN** its `[changelog]` names no `output`, and the tree holds no `CHANGELOG.md`
