# Spec Delta

## MODIFIED Requirements

### Requirement: The component's paths are what a host takes of boom at its tag

The paths of the component `boom` SHALL hold each file that boom's flake builds its packages and its module from, with boom's plugins and the marketplace that a host takes at the tag, and SHALL hold no file of the site, the specs, the examples or the docs, and neither `cliff.toml` nor the policy. A path matches as timber matches it, `*` matching `/` too. A case of `nix:test` SHALL report each file that falls on the wrong side.

#### Scenario: The files that a version is made from

- **WHEN** `nix:test` matches `flake.nix`, `flake.lock`, `nix/packages/boom.nix`, `nix/modules/plugin-dirs.sh`, `Cargo.toml`, `Cargo.lock`, `.prototools`, `crates/boom/src/main.rs`, `crates/judge/src/lib.rs`, `crates/judge/build-wasm.sh`, `plugins/claude-code/.claude-plugin/plugin.json` and `.claude-plugin/marketplace.json` against the paths of the tree's policy
- **THEN** each lies under a path, and the case reports nothing

#### Scenario: The files that no host takes

- **WHEN** `nix:test` matches `README.md`, `CLAUDE.md`, `site/package.json`, `openspec/config.yaml`, `examples/claims.json`, `cliff.toml`, `.config/timber.toml`, `devenv.nix` and `moon.yml` against the paths of the tree's policy
- **THEN** none lies under a path, and the case reports nothing

#### Scenario: Paths that leave out what a version is made from

- **WHEN** the case reads, each in place of the tree's policy, the component's paths with `crates/**` left out, with `plugins/**` left out, and with `"**"` added
- **THEN** it reports a line for each, naming the file that lies under no path, or the file that lies under one
