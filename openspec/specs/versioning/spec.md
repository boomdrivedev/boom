# versioning Specification

## Purpose
What boom's tree, its binary and a running boom say of boom's version:
the tree carries none and makes none, the binary names its tree and
its build, a running boom reads its version from the package that
installed it, and only git-cliff, in timber's publish, names a version
(no-file-of-a-tree-carries-a-version;
a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it).

## Requirements

### Requirement: No manifest names boom's version

`Cargo.toml`'s `[workspace.package]`, the `[package]` of each crate and the plugin's `plugin.json` SHALL name no version. `Cargo.lock` SHALL keep the `0.0.0` that cargo records for a crate whose manifest names none, which no person and no script writes and nothing reads as boom's version.

#### Scenario: The manifests

- **WHEN** cargo checks the crates on the tree
- **THEN** the three crates build, no manifest holds a `version` key, and `Cargo.lock` gives `boom`, `boom-program` and `boom-judge` `0.0.0`, as cargo writes it

### Requirement: The binary names its version, its tree and its build

`boom --version` and `boom -V` SHALL print `boom <version>, tree <tree>, built by <compiler> for <target>` and exit 0, the version the one that `boom.version` beside the binary holds. Where the file is absent or holds no version, they SHALL print `boom tree <tree>, built by <compiler> for <target>`. They SHALL name no commit.

#### Scenario: The line

- **WHEN** `boom --version` runs with `boom.version` beside the binary holding `0.48.1` and a newline
- **THEN** it prints `boom 0.48.1, tree <tree>, built by rustc <x.y.z> (<hash> <date>) for <target>` and exits 0

#### Scenario: The line of a build that no installer placed

- **WHEN** `boom --version` runs with no `boom.version` beside the binary, or one that holds `dev`
- **THEN** it prints `boom tree <tree>, built by rustc <x.y.z> (<hash> <date>) for <target>` and exits 0

### Requirement: The tree and the build come from the build's own files

The tree SHALL be `BOOM_TREE` where the build is given one that is not empty, else the id that git gives the tracked files of the build's checkout as they are on disk, else `unknown`. The compiler SHALL be the words of `rustc -V`. The program's crate alone SHALL hold both, so a commit compiles no library again.

#### Scenario: Two commits of the same files

- **WHEN** the program is built in a checkout, a commit that changes no file is made, and it is built again
- **THEN** both programs are the same bytes

### Requirement: A running boom reads its version beside its executable

A running boom SHALL read its version from the file `boom.version` in the folder of its executable, found through every link: one line of a SemVer version with no build metadata, a prerelease among them, a newline after it allowed, as weir-resident reads a tool's version. A boom SHALL have no version where the file is absent or holds anything else. No variable of the environment and no argument SHALL give it a version.

#### Scenario: A version beside the binary

- **WHEN** a copy of the built binary runs `boom mcp` with `boom.version` beside it holding `9.8.7` and a newline
- **THEN** the `serverInfo` of its answer to `initialize` gives the version `9.8.7`

#### Scenario: A prerelease beside the binary

- **WHEN** a copy of the built binary runs `boom mcp` with `boom.version` beside it holding `0.45.3-pre.2` and a newline
- **THEN** the `serverInfo` of its answer to `initialize` gives the version `0.45.3-pre.2`

#### Scenario: No version

- **WHEN** the file beside the binary is absent, holds `9.8`, `v9.8.7`, `9.8.7+build.1` or `09.8.7`, or holds `9.8.7` with two newlines after it
- **THEN** boom has no version, and `serverInfo` gives the version as the empty string

#### Scenario: Through a link

- **WHEN** a link in another folder names a copy of the built binary that has `boom.version` beside it holding `9.8.7`, and boom runs through the link
- **THEN** its version is `9.8.7`

### Requirement: The flake's withVersion writes the version beside the binary

The flake's `boom` package of each system SHALL give `withVersion`, which takes a version as a running boom reads it, a prerelease among them, and gives the package `boom` at that version. It SHALL hold each file of the package, `bin/boom` as the same bytes, and `bin/boom.version` holding the version, and carry the package's `revision`. It SHALL build nothing of boom's. A text that boom reads as no version SHALL fail its evaluation, naming it.

#### Scenario: A version's tag

- **WHEN** `packages.<system>.boom.withVersion "98.76.54"` is evaluated
- **THEN** its `version` is `98.76.54`, its `revision` is the package's, its build copies the package's files and writes `98.76.54` to `bin/boom.version`, and it compiles nothing ("withVersion writes the version beside the binary" in `nix/tests/packages.nix`)

#### Scenario: A prerelease

- **WHEN** `packages.<system>.boom.withVersion "0.45.3-pre.2"` is evaluated
- **THEN** its `version` is `0.45.3-pre.2`, its `revision` is the package's, its build copies the package's files and writes `0.45.3-pre.2` to `bin/boom.version`, and it compiles nothing ("withVersion writes a prerelease beside the binary" in `nix/tests/packages.nix`)

#### Scenario: Not a version

- **WHEN** `packages.<system>.boom.withVersion "0.88"`, `"v0.45.3"` or `"0.45.3+build.1"` is evaluated
- **THEN** the evaluation fails, naming the text

#### Scenario: The flake takes what boom reads

- **WHEN** each text of `nix/tests/versions.toml` is given to `withVersion`, and to the reading of `boom.version`
- **THEN** `withVersion` evaluates for each text that the table marks a version and fails for each other ("withVersion takes what boom reads" in `nix/tests/packages.nix`), and boom reads as a version exactly the texts that the table marks so

### Requirement: A package at a newer version ends an older package's boom host

An installer that takes boom at a version's tag SHALL give that tag's version, with no `v`, to `withVersion`. A command of that package SHALL then have a `boom host` of an older package take over, and use a `boom host` of a newer package as it is. A `boom host` of a package older than the newest that has run as `boom host` SHALL start none.

#### Scenario: A newer package's command ends an older package's boom host

- **WHEN** a `boom host` runs from a package whose `boom.version` holds `0.44.0`, and a command of a package whose `boom.version` holds `0.45.0` reads the same folder's store
- **THEN** that `boom host` ends at the command's ask to take over, with no kill, the last line of its log says `ends: 0.45.0 takes over`, and the command reads the store alone

#### Scenario: An older package's command uses a newer package's boom host

- **WHEN** a `boom host` runs from a package whose `boom.version` holds `0.45.0`, and a command of a package whose `boom.version` holds `0.44.0` reads the same folder's store
- **THEN** the command reads through that `boom host`, which runs on, and its log says no end

#### Scenario: An older package's boom host after a newer one

- **WHEN** a `boom host` from a package whose `boom.version` holds `0.45.0` has run and ended, and `boom host` of a package whose `boom.version` holds `0.44.0` starts for the same folder
- **THEN** it exits 3, naming `0.45.0`

### Requirement: Versions are ordered by SemVer precedence, and no version is the oldest

boom SHALL order two versions by SemVer precedence, as weir-resident orders a tool's versions: release numbers major first, and a prerelease below its release. A boom of no version SHALL be older than a boom of any version, and two booms of no version SHALL be of one age.

#### Scenario: The order

- **WHEN** `0.43.0` is compared with `0.44.0`, `0.43.0` with `0.43.0`, no version with `0.1.0`, and no version with no version
- **THEN** the first is older, the second are of one age, the third is older, and the fourth are of one age

#### Scenario: A prerelease

- **WHEN** `0.45.3-pre.2` is compared with `0.45.2`, with `0.45.3` and with `0.45.3-pre.10`, and `0.31.0-bolt.flume-reads-its-store.2` with `0.30.2` and with `0.31.0`
- **THEN** `0.45.3-pre.2` is newer than `0.45.2` and older than `0.45.3` and than `0.45.3-pre.10`, and the bolt's prerelease is newer than `0.30.2` and older than `0.31.0`

### Requirement: The tree makes no version and no tag

No script, workflow or task of the tree SHALL reckon a version, write one into a file, commit a release, tag, push a tag or make a GitHub release by a command of its own. A version of boom SHALL be the name that git-cliff gives a landing of main in timber's publish, which the workflow `timber` runs through timber's action, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows and the tasks

- **WHEN** the tree's workflows, scripts and moon tasks are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, and the root project has no task `versions` and no task `release`

### Requirement: boom's workflows are sluice's pool and timber's one workflow

`.github/workflows/` SHALL hold sluice's pool, `sluice.yml` and `sluice-pr.yml`, and timber's one workflow, `timber.yml`, alone. No line of them SHALL tag, release or install Nix (`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`, `sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`, `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).

#### Scenario: The workflows as nix:test reads them

- **WHEN** `nix:test` reads the files of `.github/workflows/` and each line of them
- **THEN** it finds `sluice-pr.yml`, `sluice.yml` and `timber.yml` alone, no line runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, and none names `install-nix-action` or `cachix`, and the case reports nothing

#### Scenario: A workflow that tags, a fourth workflow, or one that installs Nix

- **WHEN** the case reads, each in place of the tree's workflows, the workflows with a fourth, `pages.yml`, the workflows with no `timber.yml`, the workflows with `sluice.yml` holding a line `run: git tag "v$VERSION"`, and the workflows with `sluice-pr.yml` holding a step `uses: cachix/install-nix-action@v31`
- **THEN** it reports a line for each, naming `pages.yml` or `timber.yml`, or naming `sluice.yml` and `git tag`, or naming `sluice-pr.yml` and `install-nix-action`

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

### Requirement: timber's policy declares boom as a component of three archives beside the site

`.config/timber.toml` SHALL declare two `[[component]]`s, `boom` and `site`, the site's as the spec site-pages says. The component `boom` SHALL have the prefix `v` and three outputs, each projected as a file: `boom-x86_64-linux.tar.gz`, `boom-aarch64-linux.tar.gz` and `boom-aarch64-darwin.tar.gz`. A case of `nix:test` SHALL name the table or the key of each break (`a-version-belongs-to-a-declared-component@599ce9146994`).

#### Scenario: The component as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` as TOML
- **THEN** it finds two `[[component]]`s, `boom` and `site`, and `boom` has the three archives as `outputs`, each `"file"` in `projections`, and `prefix = "v"`, and the case reports nothing

#### Scenario: A policy whose component boom is not one of three archives

- **WHEN** the case reads, each in place of the tree's policy, a policy with a third `[[component]]`, `judge`, the component `boom` named `cli`, its `outputs` without `boom-aarch64-darwin.tar.gz`, and its `prefix = "boom-v"`
- **THEN** it reports a line for each, naming `[[component]]` with the component's name and the key

### Requirement: The component's paths are what a host takes of boom at its tag

The paths of the component `boom` SHALL hold each file that boom's flake builds its packages and its module from, with boom's plugins and the marketplace that a host takes at the tag, and SHALL hold no file of the site, the specs, the examples or the docs, and neither `cliff.toml` nor the policy. A path matches as timber matches it, `*` matching `/` too. A case of `nix:test` SHALL report each file that falls on the wrong side.

#### Scenario: The files that a version is made from

- **WHEN** `nix:test` matches `flake.nix`, `flake.lock`, `nix/packages/boom.nix`, `nix/modules/plugin-dirs.sh`, `Cargo.toml`, `Cargo.lock`, `.prototools`, `rust-toolchain.toml`, `crates/boom/src/lib.rs`, `crates/boom-program/src/main.rs`, `crates/judge/src/lib.rs`, `crates/judge/build-wasm.sh`, `plugins/claude-code/.claude-plugin/plugin.json` and `.claude-plugin/marketplace.json` against the paths of the tree's policy
- **THEN** each lies under a path, and the case reports nothing

#### Scenario: The files that no host takes

- **WHEN** `nix:test` matches `README.md`, `CLAUDE.md`, `site/package.json`, `openspec/config.yaml`, `examples/claims.json`, `cliff.toml`, `.config/timber.toml`, `devenv.nix` and `moon.yml` against the paths of the tree's policy
- **THEN** none lies under a path, and the case reports nothing

#### Scenario: Paths that leave out what a version is made from

- **WHEN** the case reads, each in place of the tree's policy, the component's paths with `crates/**` left out, with `plugins/**` left out, and with `"**"` added
- **THEN** it reports a line for each, naming the file that lies under no path, or the file that lies under one

### Requirement: timber's policy gives boom's bump

`.config/timber.toml`'s `[version]` SHALL give `features_always_bump_minor = true` and `breaking_always_bump_major = false`, the bump that `cliff.toml`'s `[bump]` gave each version up to `v0.43.3`: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0, and the major version from 1.0.0 on. A case of `nix:test` SHALL report each key that the table does not give so.

#### Scenario: The bump as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml`
- **THEN** its `[version]` gives both keys as this requirement says, and the case reports nothing

#### Scenario: Another bump

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[version]`, one with `breaking_always_bump_major = true`, and one with `features_always_bump_minor = false`
- **THEN** it reports a line for each, naming `[version]` and the key

### Requirement: The workflow timber publishes each landing through timber's action

`.github/workflows/timber.yml` SHALL be what `timber init actions` writes from the policy, with the one line `registry: ${{ vars.TIMBER_REGISTRY }}` that timber-action's current major requires. It SHALL run on a push of `main` and on the cloud's dispatch, with one job, `timber`, whose one step is `boomdrivedev/timber-action`, given the registry and `vars.TIMBER_DRIVE`, and no line SHALL run a command (`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/timber.yml`
- **THEN** it runs on a push of `main` and on `workflow_dispatch` and on no other event, its own permissions are `{}`, its one job `timber` is granted the four permissions, its one step uses `boomdrivedev/timber-action` at `@v1` or at the full hash of its fix build's commit, with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, no line holds `run:`, and the case reports nothing

#### Scenario: A workflow that is not the action's one step

- **WHEN** the case reads, each in place of the tree's `timber.yml`, one that also runs on `pull_request`, one whose job `timber` is granted no `id-token: write`, one with a second job `build`, one whose step uses `boomdrivedev/timber-action@main`, and one with a step `run: timber publish "$GITHUB_SHA"`
- **THEN** it reports a line for each, naming the events, the permissions, the jobs, the steps or the line that runs a command

### Requirement: The workflow timber names timber's action by its major version or its fix build

The one step of `.github/workflows/timber.yml` SHALL name `boomdrivedev/timber-action` by its major version, `@v1`, or, in a workflow that a stuck version stops, by the full hash of its fix build's commit (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).

#### Scenario: A step at the major version or at a full hash

- **WHEN** the case of `nix:test` reads `timber.yml` with its step at `@v1`, and with its step at a commit hash of 40 hexadecimal digits
- **THEN** it reports nothing for either

#### Scenario: A step at a branch or a short hash

- **WHEN** the case reads `timber.yml` with its step at `@main`, and with its step at `@80a7b3a`
- **THEN** it reports a line for each, naming the step

### Requirement: The pool's steps name the commit of sluice's action that the pool names

Each step of `boomdrivedev/sluice-action` in `sluice.yml` and `sluice-pr.yml` SHALL name, by its full hash, the commit that `.config/sluice.toml`'s `[pools.forge]` names as its `action`, and `v1` where it names none (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).

#### Scenario: The steps as they land

- **WHEN** `nix:test` reads `sluice.yml`, `sluice-pr.yml` and `.config/sluice.toml`
- **THEN** each step of `boomdrivedev/sluice-action` names the pool's `action`, and the case reports nothing

#### Scenario: A step at v1 while the pool names a commit

- **WHEN** the case reads `sluice-pr.yml` with its step at `boomdrivedev/sluice-action@v1`
- **THEN** it reports a line naming `sluice-pr.yml` and `boomdrivedev/sluice-action@v1`

### Requirement: timber's policy lists the workflow timber as its signer main

`.config/timber.toml` SHALL list the signer `main` as `https://github.com/boomdrivedev/boom/.github/workflows/timber.yml@refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL require a `provenance` claim of `main`. A case of `nix:test` SHALL report each break, naming the table and the key, and the workflow that the listing names where the tree holds no such file (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` and the files of `.github/workflows/`
- **THEN** `[signers.main]` lists the workflow `timber` on `refs/heads/main` with both kinds, `[acceptance]` requires a `provenance` of `main`, the tree holds `timber.yml`, and the case reports nothing

#### Scenario: Another signer, or no acceptance

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[signers.main]`, one that lists `sluice.yml`, one that lists the workflow on `refs/heads/release`, one whose kinds leave out `promotion`, and one with no `[acceptance]`
- **THEN** it reports a line for each, naming `[signers.main]` and `workflow` or `kinds`, or naming `[acceptance]`

#### Scenario: No workflow at the signer's listing

- **WHEN** the case reads the tree's policy beside workflows that hold no `timber.yml`
- **THEN** it reports a line naming `[signers.main]` and `.github/workflows/timber.yml`

### Requirement: boom's GitHub release follows beta

`.config/timber.toml` SHALL declare `[installations.boom.github]`, which follows `beta`, runs in `github-actions`, and whose target is `github_release` with the credential `boom-releases` and the three archives as its assets. So each version that beta takes is released on GitHub by its tag with its notes, as boom's releases were up to `v0.43.3` (`a-github-release-target-runs-gh-with-a-token-read-at-use@da70db01bf2f`).

#### Scenario: The GitHub release as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml`
- **THEN** `[installations.boom.github]` follows `beta`, runs in `github-actions`, and its target is `github_release` with `credential = "boom-releases"` and the three archives as `assets`, and the case reports nothing

#### Scenario: No GitHub release, one that follows stable, or one without an archive

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[installations.boom.github]`, one whose `channel` is `stable`, and one whose `assets` hold no `boom-aarch64-darwin.tar.gz`
- **THEN** it reports a line for each, naming `[installations.boom.github]`, `channel` for the second and `assets` for the third

### Requirement: Main's gate builds the program's archive for each system

The gate of `main` in `.config/sluice.toml` SHALL require `program:dist-<system>` for x86_64-linux, aarch64-linux and aarch64-darwin where it requires any archive. The gate of a bolt need not, so a merge into a bolt waits for no archive. The gates of `main` and of each bolt SHALL name for each a runner of GitHub's of that system. `[place]` SHALL name the pool `forge` for each, so no computer of ours builds one.

#### Scenario: The gates as they land

- **WHEN** `nix:test` reads `.config/sluice.toml`
- **THEN** `main` requires each archive, or none of the four, `main` and `bolt/*` each name its system, each is placed on `forge`, whose runners are `ubuntu-24.04`, `ubuntu-24.04-arm` and `macos-15`, and the case reports nothing

#### Scenario: An archive that deneb would build

- **WHEN** the case reads, each in place of the tree's policy, one whose bolts build `program:dist-aarch64-darwin` on `macos-arm64`, one that places it on `hosts`, and one whose `main` requires each other archive and not it
- **THEN** it reports a line for each, naming the table and the task

### Requirement: Main's gate requires every archive or none

The four archives are `site:archive` and `program:dist-<system>` for each system. From 28 December 2026, until a sluice that gives the new address of moon's plugins runs in GitHub's jobs, the gate of `main` SHALL require none of them. After that it SHALL require all four, and at no time some of them.

#### Scenario: A gate with some of the archives

- **WHEN** `nix:test` reads, each in place of the tree's policy, one whose `main` requires each archive but `program:dist-aarch64-darwin`, and one whose `main` requires the program's archives and not `site:archive`
- **THEN** it reports a line for each, naming `[branches.main]`, `require` and the task that is missing

### Requirement: timber takes the program's archives on the pool's verdicts

timber's policy SHALL accept a version on the verdict of `forge` for each archive, so a publish builds none (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`). The inputs of the three tasks SHALL be the paths of the component `boom`, those that cargo does not read among them. So each landing that makes a version builds its own archives, and a version carries no archive of an earlier merge (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`).

#### Scenario: The policy as it lands

- **WHEN** `nix:test` reads `.config/timber.toml` and `crates/boom-program/moon.yml`
- **THEN** `[acceptance]` requires each verdict of `forge`, the tasks' inputs are the paths of the component, and the case reports nothing

#### Scenario: A path of the component that the archives' inputs lack

- **WHEN** the case reads the inputs of the tasks without `flake.lock`, and with `README.md`
- **THEN** it reports a line for each, naming that file and the component's paths

### Requirement: An archive holds the program alone, linked for any machine of its system

`crates/boom-program/dist.sh <system>` SHALL build the program with cargo-zigbuild, at the releases that `.prototools` lists, and pack `boom` alone as `boom-<system>.tar.gz` (`the-linux-archives-build-with-zig-from-the-trees-pins`). For Linux it SHALL be static, and for macOS it SHALL link no library outside `/usr/lib` and `/System`. Where it is linked otherwise or names no tree, on a host of another system, or with a tool of another release, `dist.sh` SHALL pack nothing and fail.

#### Scenario: Each kind of answer

- **WHEN** `program:dist-cases` runs a copy of `dist.sh` over each case of `crates/boom-program/dist-cases/`, with stand-ins for the tools that it calls
- **THEN** each answer is the case's `said.txt`, byte for byte: the three archives, and each refusal with nothing packed

### Requirement: The pinned Rust holds the target of each Linux archive

`rust-toolchain.toml` SHALL list the target of each Linux archive, since no tool of the build adds one (`the-linux-archives-build-with-zig-from-the-trees-pins`).

#### Scenario: The targets of the Linux archives

- **WHEN** `nix:test` reads `rust-toolchain.toml`
- **THEN** its `targets` hold `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, and the case reports nothing
