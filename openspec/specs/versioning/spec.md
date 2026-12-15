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

No script, workflow or task of the tree SHALL reckon a version, write one into a file, commit a release, tag, push a tag or make a GitHub release by a command of its own. A version of boom SHALL be the name that git-cliff gives a landing of main in timber's publish, which the workflow `release` runs through timber's action, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows and the tasks

- **WHEN** the tree's workflows, scripts and moon tasks are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, `.github/workflows/` holds `pages.yml` and `release.yml` alone, and the root project has no task `versions` and no task `release`

#### Scenario: The workflows as nix:test reads them

- **WHEN** `nix:test` reads the files of `.github/workflows/` and each line of them
- **THEN** it finds `pages.yml` and `release.yml` alone, no line runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, and none names `set-version`, and the case reports nothing

#### Scenario: A workflow that tags

- **WHEN** the case reads, each in place of the tree's workflows, the workflows with a third, `tag.yml`, and the workflows with `pages.yml` holding a line `run: git tag "v$VERSION"`
- **THEN** it reports a line for each, naming `tag.yml`, or naming `pages.yml` and `git tag`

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

### Requirement: timber's policy declares boom as one component of no output

`.config/timber.toml` SHALL declare one `[[component]]`, named `boom`, with no output, no projection and the prefix `v`, and SHALL declare no `[build.outputs]`, so that a version of boom is a name and a tag on the commit that main landed. A case of `nix:test` SHALL hold the policy to this, with a line that names the table or the key for each break (`a-version-belongs-to-a-declared-component@599ce9146994`).

#### Scenario: The component as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` as TOML
- **THEN** it finds one `[[component]]`, `boom`, with `outputs = []`, no `projections` and `prefix = "v"`, and no `[build.outputs]`, and the case reports nothing

#### Scenario: A policy that is not one component of no output

- **WHEN** the case reads, each in place of the tree's policy, a policy with a second `[[component]]`, the component named `cli`, `outputs = ["boom.tar.gz"]`, `prefix = "boom-v"`, and a `[build.outputs]` table
- **THEN** it reports a line for each, naming `[[component]]` with the component's name and the key, or naming `[build.outputs]`

### Requirement: The component's paths are what a host takes of boom at its tag

The paths of the component `boom` SHALL hold each file that boom's flake builds its packages and its module from, with boom's plugins and the marketplace that a host takes at the tag, and SHALL hold no file of the site, the specs, the examples or the docs, and neither `cliff.toml` nor the policy. A path matches as timber matches it, `*` matching `/` too. A case of `nix:test` SHALL report each file that falls on the wrong side.

#### Scenario: The files that a version is made from

- **WHEN** `nix:test` matches `flake.nix`, `flake.lock`, `nix/packages/boom.nix`, `nix/modules/plugin-dirs.sh`, `Cargo.toml`, `Cargo.lock`, `.prototools`, `crates/boom/src/main.rs`, `crates/judge/src/lib.rs`, `crates/judge/build-wasm.sh`, `schema/v1/Proposed.schema.json`, `plugins/claude-code/.claude-plugin/plugin.json` and `.claude-plugin/marketplace.json` against the paths of the tree's policy
- **THEN** each lies under a path, and the case reports nothing

#### Scenario: The files that no host takes

- **WHEN** `nix:test` matches `README.md`, `CLAUDE.md`, `site/package.json`, `openspec/config.yaml`, `examples/claims.json`, `cliff.toml`, `.config/timber.toml`, `devenv.nix` and `moon.yml` against the paths of the tree's policy
- **THEN** none lies under a path, and the case reports nothing

#### Scenario: Paths that leave out what a version is made from

- **WHEN** the case reads, each in place of the tree's policy, the component's paths with `crates/**` left out, with `schema/**` left out, with `plugins/**` left out, and with `"**"` added
- **THEN** it reports a line for each, naming the file that lies under no path, or the file that lies under one

### Requirement: timber's policy gives boom's bump

`.config/timber.toml`'s `[version]` SHALL give `features_always_bump_minor = true` and `breaking_always_bump_major = false`, the bump that `cliff.toml`'s `[bump]` gave each version up to `v0.43.3`: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0. A case of `nix:test` SHALL report each key that the table does not give so.

#### Scenario: The bump as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml`
- **THEN** its `[version]` gives both keys as this requirement says, and the case reports nothing

#### Scenario: Another bump

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[version]`, one with `breaking_always_bump_major = true`, and one with `features_always_bump_minor = false`
- **THEN** it reports a line for each, naming `[version]` and the key

### Requirement: The workflow release publishes each landing through timber's action

`.github/workflows/release.yml` SHALL run on each push to `main` alone, with its own permissions `contents: read` and one job, `publish`, granted `contents: write`, `id-token: write` and `packages: write`, one run at a time and none cancelled. Its one step SHALL be `boomdrivedev/timber-action@v1`, given `vars.TIMBER_REGISTRY` and `vars.TIMBER_DRIVE`, and no line SHALL run a command (`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/release.yml`
- **THEN** it runs on a push to `main` and on no other event, its own permissions are `contents: read`, its one job `publish` is granted the three permissions in the concurrency group `timber-publish` with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action@v1` with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, no line holds `run:`, and the case reports nothing

#### Scenario: A workflow that is not the action's one step

- **WHEN** the case reads, each in place of the tree's `release.yml`, one that also runs on `pull_request`, one whose job `publish` is granted no `id-token: write`, one with a second job `build`, one whose step uses `boomdrivedev/timber-action@main`, and one with a step `run: timber publish "$GITHUB_SHA"`
- **THEN** it reports a line for each, naming the events, the permissions, the jobs, the steps or the line that runs a command

### Requirement: timber's policy lists the workflow release as its signer main

`.config/timber.toml` SHALL list the signer `main` as `https://github.com/boomdrivedev/boom/.github/workflows/release.yml@refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL require a `provenance` claim of `main`. A case of `nix:test` SHALL report each break, naming the table and the key, and the workflow that the listing names where the tree holds no such file (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` and the files of `.github/workflows/`
- **THEN** `[signers.main]` lists the workflow `release` on `refs/heads/main` with both kinds, `[acceptance]` requires a `provenance` of `main`, the tree holds `release.yml`, and the case reports nothing

#### Scenario: Another signer, or no acceptance

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[signers.main]`, one that lists `pages.yml`, one that lists the workflow on `refs/heads/release`, one whose kinds leave out `promotion`, and one with no `[acceptance]`
- **THEN** it reports a line for each, naming `[signers.main]` and `workflow` or `kinds`, or naming `[acceptance]`

#### Scenario: No workflow at the signer's listing

- **WHEN** the case reads the tree's policy beside workflows that hold no `release.yml`
- **THEN** it reports a line naming `[signers.main]` and `.github/workflows/release.yml`
