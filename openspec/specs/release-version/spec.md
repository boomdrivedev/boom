# release-version Specification

## Purpose
What a boom release is and how a machine gets one: a tag naming a tree
that says its version, made from a landing on main, whose binaries run
anywhere and whose flake gives boom and its plugin at one revision
(blueprints principles 14 and 17; boomdrive record 0023; record 0010).

## Requirements

### Requirement: A build takes its version from its tree alone

boom's version SHALL come from the tree it is built from and nothing else: no environment variable, argument or impure evaluation names it. A build of main says `0.0.0`, and a build of a release's tag says the release's version, by cargo and by boom's flake alike.

#### Scenario: The flake's package

- **WHEN** the flake's `boom` package is evaluated for each system
- **THEN** it hands its build no version: no `BOOM_VERSION` among the variables of its build, and no `version` of its own

#### Scenario: Nothing handed to the build

- **WHEN** the release workflow is checked
- **THEN** it holds no `--impure` and no `BOOM_VERSION`

### Requirement: The flake takes each git crate from the lock's revision

boom's flake SHALL fetch each git crate at the revision that `Cargo.lock` names, by the hash that `nix/packages/git-crates.nix` holds beside that revision. The gate SHALL hold each entry to the lock and each hash to the crate's tree at that revision with sluice's check, fetching and building nothing, so a moved pin fails in the change that moves it.

#### Scenario: Each git crate's hash is its tree's

- **WHEN** `nix:typecheck` runs sluice's check on `Cargo.lock`, `nix/packages/git-crates.nix` and the trees that the devenv shell fetched
- **THEN** each git crate has an entry, each entry is of a git crate, each entry's revision is the lock's, and each hash is that of the crate's tree at that revision

#### Scenario: A moved pin and a hash left behind

- **WHEN** `Cargo.lock` names a revision of a git crate that is not the revision of its entry, or an entry's hash is not its tree's
- **THEN** `nix:typecheck` fails with a line that names the crate, and for a hash, the command that gives the tree's hash

### Requirement: The flake gives boom and its plugin at one revision

boom's flake SHALL give, for each of aarch64-darwin, aarch64-linux and x86_64-linux, the package `boom`, also its default, and `boom-claude-plugin`, the plugin's folder of the same tree, both from the flake's one revision, so a machine installs boom and its plugin from one commit. Neither SHALL give a `version`. Each SHALL carry the flake's revision as `revision`, which no build SHALL take. `boom` SHALL hand its build the tree id of the flake's files as `BOOM_TREE`, so two commits of the same files are one package. It SHALL give no other system.

#### Scenario: Every system evaluates

- **WHEN** the flake is evaluated with no store
- **THEN** both packages of each of the three systems evaluate to a derivation, and no other system is given

#### Scenario: No version

- **WHEN** the flake's `boom` and `boom-claude-plugin` are evaluated for each system
- **THEN** neither gives a `version`, and `boom` hands its build the tree id of the flake's source, no `BOOM_REVISION` and no `BOOM_VERSION`

#### Scenario: The flake's revision

- **WHEN** the flake is evaluated as the commit `C`, and again as a tree with changes whose dirty revision is `D`
- **THEN** the `revision` of each system's `boom` and `boom-claude-plugin` is `C`, and then `D`, and each system's `boom` is one derivation at both

#### Scenario: The plugin at boom's revision

- **WHEN** the flake's `boom-claude-plugin` is evaluated for each system
- **THEN** its `revision` is that system's `boom` package's, and its source is the tree's `plugins/claude-code`
