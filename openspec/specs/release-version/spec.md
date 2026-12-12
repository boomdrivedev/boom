# release-version Specification

## Purpose
What a boom release is and how a machine gets one: a tag naming a tree
that says its version, made from a landing on main, whose binaries run
anywhere and whose flake gives boom and its plugin at one revision
(blueprints principles 14 and 17; boomdrive record 0023; record 0010).

## Requirements

### Requirement: main's tree names no release

Every file of the tree that carries boom's version SHALL give `0.0.0`: the workspace's version in `Cargo.toml`, the lock's entry for `boom`, and the Claude Code plugin's manifest. Every plugin manifest under `plugins/` SHALL be among them, and the marketplace SHALL name no version for a plugin, so each plugin's version is said once.

#### Scenario: main's files

- **WHEN** the versions check runs on main's tree
- **THEN** it passes, each of the three files giving `0.0.0`

#### Scenario: A file that gives another version

- **WHEN** the plugin's manifest gives `0.1.0` while the workspace gives `0.0.0`
- **THEN** the versions check fails naming the manifest, what it gives and the workspace's version

#### Scenario: A version in the marketplace

- **WHEN** the marketplace names a version for the plugin `boom`
- **THEN** the versions check fails naming the marketplace

### Requirement: One writer writes a release's version, all or none

`set-version.sh <major.minor.patch>` SHALL write the version into every file that carries boom's version and change nothing else, and `set-version.sh --files` SHALL list those files. It SHALL refuse a version that is not `major.minor.patch`, and a file in which it finds no version, naming it, and on a refusal SHALL leave every file as it was.

#### Scenario: A version written

- **WHEN** `set-version.sh 98.76.54` runs on a copy of the tree
- **THEN** each file `--files` lists gives `98.76.54`, and differs from the tree's only in the lines that give the version

#### Scenario: Not a version

- **WHEN** `set-version.sh 0.98` runs on a copy of the tree
- **THEN** it exits non-zero saying `0.98` is not a version, and no file is changed and no scratch file is left

#### Scenario: A file with no version

- **WHEN** `set-version.sh 98.76.54` runs on a copy whose plugin manifest holds no `version`
- **THEN** it exits non-zero naming the manifest, and no file is changed and no scratch file is left

### Requirement: A landing with a new version is released

Each push to main that is a sluice landing SHALL be released when git-cliff finds a version that no tag names. The landing has `Sluice-Tested` on its head. git-cliff reads the Conventional Commits after the newest `v*` tag by version. The first version is `v0.1.0`. Each run SHALL reckon its tag only after the run before it ends. A push that no landing made, or a landing with no new version, SHALL release nothing. A later landing SHALL release its commits.

#### Scenario: Only a landing

- **WHEN** `root:release` checks the release workflow
- **THEN** the version job runs only where it reads the `Sluice-Tested` trailer of the head. It reckons the tag with `git-cliff --unreleased --bumped-version`, and it hands on no tag that exists

#### Scenario: One run at a time

- **WHEN** `root:release` checks the release workflow
- **THEN** the workflow has the concurrency group `release` at its top level, with `cancel-in-progress: false`, and no job has a concurrency group of its own

#### Scenario: Two landings close together

- **WHEN** sluice lands two changes on main less than five minutes apart, and each has a new version
- **THEN** the run of the second landing reckons its tag after the run of the first landing pushes its tag. The two runs push two different tags

### Requirement: A release's tag names a release commit off main

A release SHALL be the tag `v<x.y.z>` on a commit whose one parent is the landing released and whose only change is the files the writer lists, written with the release's version and committed by path as `chore(release): v<x.y.z>`. The tag SHALL be pushed alone and the GitHub release published verified against it; nothing SHALL be committed to main or pushed to a branch.

#### Scenario: The release job

- **WHEN** the release workflow is checked
- **THEN** its release job runs the writer with the release's version, commits the files `--files` lists by path as `chore(release): <tag>`, tags that commit, pushes `refs/tags/<tag>` alone and publishes with `gh release create --verify-tag`, and the workflow pushes no branch

### Requirement: A build takes its version from its tree alone

boom's version SHALL come from the tree it is built from and nothing else: no environment variable, argument or impure evaluation names it. A build of main says `0.0.0`, and a build of a release's tag says the release's version, by cargo and by boom's flake alike.

#### Scenario: The flake's package

- **WHEN** the flake's `boom` package is evaluated for each system
- **THEN** it hands its build no version: no `BOOM_VERSION` among the variables of its build, and no `version` of its own

#### Scenario: Nothing handed to the build

- **WHEN** the release workflow is checked
- **THEN** it holds no `--impure` and no `BOOM_VERSION`

### Requirement: A release's binaries run with no Nix

A release's binaries SHALL be built by cargo, `--locked`, with the Rust the tree pins, from the landing with the release's version written: x86_64 and aarch64 Linux static against musl, and aarch64 macOS. Each SHALL be run where it was built, on a runner holding no Nix, and SHALL say `boom <x.y.z>` before the tag is pushed.

#### Scenario: The binaries job

- **WHEN** the release workflow is checked
- **THEN** its binaries job names only `-linux-musl` Linux targets, runs the writer before `cargo build --release --locked -p boom --target`, runs the built binary's `--version` against the tag, and installs no Nix and runs no `nix` command

### Requirement: The flake takes each git crate from the lock's revision

boom's flake SHALL fetch each git crate at the revision that `Cargo.lock` names, by the hash that `nix/packages/git-crates.nix` holds beside that revision. The gate SHALL hold each entry to the lock and each hash to the crate's tree at that revision with sluice's check, fetching and building nothing, so a moved pin fails in the change that moves it.

#### Scenario: Each git crate's hash is its tree's

- **WHEN** `nix:typecheck` runs sluice's check on `Cargo.lock`, `nix/packages/git-crates.nix` and the trees that the devenv shell fetched
- **THEN** each git crate has an entry, each entry is of a git crate, each entry's revision is the lock's, and each hash is that of the crate's tree at that revision

#### Scenario: A moved pin and a hash left behind

- **WHEN** `Cargo.lock` names a revision of a git crate that is not the revision of its entry, or an entry's hash is not its tree's
- **THEN** `nix:typecheck` fails with a line that names the crate, and for a hash, the command that gives the tree's hash

### Requirement: The flake gives boom and its plugin at one revision

boom's flake SHALL give, for each of aarch64-darwin, aarch64-linux and x86_64-linux, the package `boom`, also its default, and `boom-claude-plugin`, the plugin's folder of the same tree, both from the flake's one revision, so a machine installs boom and its plugin from one commit. Neither SHALL give a `version`. Each SHALL carry the flake's revision as `revision`, and `boom` SHALL hand its build that revision as `BOOM_REVISION`. It SHALL give no other system.

#### Scenario: Every system evaluates

- **WHEN** the flake is evaluated with no store
- **THEN** both packages of each of the three systems evaluate to a derivation, and no other system is given

#### Scenario: No version

- **WHEN** the flake's `boom` and `boom-claude-plugin` are evaluated for each system
- **THEN** neither gives a `version`, and `boom` hands its build `BOOM_REVISION` and no `BOOM_VERSION`

#### Scenario: The flake's revision

- **WHEN** the flake is evaluated as the commit `C`, and again as a tree with changes whose dirty revision is `D`
- **THEN** the `revision` of each system's `boom` and `boom-claude-plugin`, and the `BOOM_REVISION` that `boom` hands its build, are `C`, and then `D`

#### Scenario: The plugin at boom's revision

- **WHEN** the flake's `boom-claude-plugin` is evaluated for each system
- **THEN** its `revision` is that system's `boom` package's, and its source is the tree's `plugins/claude-code`
