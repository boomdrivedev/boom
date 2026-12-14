## ADDED Requirements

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
