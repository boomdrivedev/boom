## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: A build takes its version from its tree alone

boom's version SHALL come from the tree it is built from and nothing else: no environment variable, argument or impure evaluation names it. A build of main says `0.0.0`, and a build of a release's tag says the release's version, by cargo and by boom's flake alike.

#### Scenario: The flake's package

- **WHEN** the flake's `boom` package is evaluated for each system
- **THEN** it hands its build no version: no `BOOM_VERSION` among the variables of its build, and no `version` of its own

#### Scenario: Nothing handed to the build

- **WHEN** the release workflow is checked
- **THEN** it holds no `--impure` and no `BOOM_VERSION`

## REMOVED Requirements

### Requirement: The flake gives a release's boom and plugin at one version

**Reason**: No file of the tree carries a version, so the flake reads none from `Cargo.toml` and gives none to its packages (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`). boom's flake gives boom and its plugin at one revision (`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`).
**Migration**: "The flake gives boom and its plugin at one revision". A reader of a package's `version` reads its `revision`.
