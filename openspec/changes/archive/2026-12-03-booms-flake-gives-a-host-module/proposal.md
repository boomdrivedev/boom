## Why

boom's flake gives `boom` and `boom-claude-plugin` from one tag at one
version, and gives no module
(`a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`).
So each host's configuration wires boom by hand: it installs the
package, and it puts the plugin's store path on `CLAUDE_CODE_PLUGIN_DIRS`
itself. A host that does this can install boom from one release and its
plugin from another, and a store path that a switch replaces stays in
the environment of each process that started before the switch.

Boomdrive's repository is the family's distribution, and its host
modules install each tool by that tool's own module
(`boomdrive-is-the-familys-distribution`). flume, sluice and timber each
give `services.<tool>` from their own flakes. boom gives none, so the
set has no switch that turns Boom on
(`each-tool-of-the-set-has-a-switch-of-its-own`), and the plugin is not
taken from boom's flake at boom's version by a module
(`plugins-come-from-the-tools-flake`).

## What Changes

- **A host module.** boom's flake gives `darwinModules.boom` and
  `nixosModules.boom`, each also `default`, keyed as timber's, flume's
  and sluice's are, so a configuration that imports it twice declares
  `services.boom` once.
- **One switch.** `services.boom.enable` turns Boom on. With it off,
  the module adds nothing to the system.
- **boom in the system profile.** `services.boom.package`, by default
  the flake's `boom` for the host's system, goes in the system profile.
  `null` installs none, for a host that installs boom its own way.
- **The plugin in every login's sessions.** `services.boom.plugin`, by
  default the flake's `boom-claude-plugin`, is linked in the system
  profile at `share/boom/claude-code`. Lines in the system's shell
  start put that folder ahead on each login's
  `CLAUDE_CODE_PLUGIN_DIRS`, once, so Claude Code loads the plugin in
  each session with no file of its own written and no `claude` run.
  The path does not change at a switch, so a process that started
  before a switch gets the new plugin beside the new boom. `null` loads
  none, for a host whose Claude Code installs the plugin its own way.
- **One release.** Where the package and the plugin each give a
  version, the module refuses the system where the two versions
  differ, and names both.
- **The flake's checks.** The `nix` project's cases evaluate the module
  in a nix-darwin system and a NixOS system, and run the shell lines in
  scratch folders. The flake takes nix-darwin as an input for its
  tests. The case that held the flake to no module goes.
- **The README.** It says how a host's configuration turns Boom on.

## Capabilities

### New Capabilities

- `host-module`: what boom's flake gives a host's configuration, the
  module `services.boom`, its switch, its package, its plugin, the one
  release of both, and what it leaves alone.

### Modified Capabilities

None. `release-version` keeps its requirement on the flake's packages,
which this change does not change.

## Impact

- `flake.nix`, `flake.lock`: the outputs `darwinModules` and
  `nixosModules`, and the input `nix-darwin` for the tests.
- `nix/modules/`: new, the module and its shell lines.
- `nix/tests/`, `nix/check.sh`: the module's cases and the shell
  lines' cases.
- `README.md`: the lines that turn Boom on.
- Boom: a new version of
  `a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`,
  whose point 6 gives the module.
- Boomdrive's set can take boom by its module, as it takes timber's.
  That is boomdrive's own change, and this change makes none of it.
