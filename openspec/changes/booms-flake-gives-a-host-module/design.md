## Context

boom's flake gives `packages.<system>.boom`, also `default`, and
`packages.<system>.boom-claude-plugin`, the tree's `plugins/claude-code`
at the `boom` package's version, for aarch64-darwin, aarch64-linux and
x86_64-linux (`release-version`, "The flake gives a release's boom and
plugin at one version"). Point 6 of
`a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version@d5cc0dd0df16`
gives no module, and `nix/tests/packages.nix` holds the flake to none.
This design departs from that point. Its decisions are point 6 of the
new version
`a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version@b8182e236ba9`,
which amends `d5cc0dd0df16` and waits on a person.

A host turns Boom on by hand today. The package goes in a profile, and
the plugin's store path goes on `CLAUDE_CODE_PLUGIN_DIRS`, which Claude
Code reads as a list of plugin folders that it loads in each session,
`boom@inline`. The plugin's hooks call `boom` from `PATH`.

The family gives each tool's host module from that tool's flake, and
Boomdrive's set imports each one and turns it on by its own switch
(`boomdrive-is-the-familys-distribution`,
`each-tool-of-the-set-has-a-switch-of-its-own`,
`each-tools-module-writes-its-own-file-from-one-option-per-key`).
timber's flake is the closest form: `services.timber`, keyed per
platform, its package by default the flake's, `null` for a host's own,
and the `nix` project's cases evaluated in a nix-darwin and a NixOS
system (boomdrivedev/timber `flake.nix`, `nix/modules/`, `nix/tests/`
at d76c28e8). Boomdrive's module puts Pending You's wake mod on
`CLAUDE_CODE_PLUGIN_DIRS` with lines in `environment.extraInit`, ahead
of the folders there, once (boomdrivedev/boomdrive
`nix/modules/plugin-dirs.sh` at f947de93).

The claims this design relies on: `plugins-come-from-the-tools-flake`
(the plugin is the flake's, at boom's version),
`each-tool-of-the-set-has-a-switch-of-its-own` (one switch, nothing
installed with it off), `no-credential-in-the-repository` (the module
holds no key and no path to one), `tools-at-their-pinned-versions` (the
checks run the nix that `devenv.nix` pins), `one-task-per-check` and
`no-task-reads-markdown` (the cases are the `nix` project's `typecheck`
and `test`, and read no Markdown), and `each-tracked-file-has-a-formatter`
(each new file is `.nix` or `.sh`, which `treefmt.nix` already claims).
It reaches no control plane.

## Goals / Non-Goals

**Goals:**

- A host's configuration turns Boom on with `services.boom.enable`, and
  each session of each login then has boom on `PATH` and its plugin
  loaded, from one release.
- A module that Boomdrive's set can import and turn on, as it does
  timber's.

**Non-Goals:**

- boom's settings, `$XDG_CONFIG_HOME/boom/config.toml`. It names the
  person's key and the program that gives its passphrase, and a person
  writes it (`boom-keeps-the-persons-key-in-its-own-settings`). The
  module writes no file.
- Boomdrive's set taking boom: an input at boom's tag, `services.boom`
  imported and turned on, and boom's plugin in the set's marketplace or
  not. That is boomdrive's own change.
- A host with no Nix. The README's lines for the release's binaries and
  Claude Code's marketplace stay as they are.

## Decisions

### 1. One module file for both platforms, keyed per platform

`nix/modules/boom.nix`, called with the flake's `packages`, is the whole
module. Every option it sets, `environment.systemPackages`,
`environment.pathsToLink`, `environment.extraInit` and `assertions`,
is the same on nix-darwin and NixOS, and the module needs no user and no
activation. `flake.nix` gives it as `darwinModules.boom` and
`nixosModules.boom`, each also `default`, through timber's `moduleOf`:
`{ _file; key = "github:boomdrivedev/boom#<platform>Modules.boom";
imports = [ (import file { inherit packages; }) ]; }`.

- Not taken: a `darwin.nix` and a `nixos.nix` beside a shared
  `options.nix`, as timber has. timber's two files differ in how each
  links a file in a user's home. boom's module links nothing in a home,
  so two files repeat one.

### 2. The options

- `services.boom.enable`: `lib.mkEnableOption`, off by default.
- `services.boom.package`: `nullOr package`, by default
  `packages.${system}.boom`, with a `defaultText`; the throw where the
  flake gives no package for the host's system is timber's.
- `services.boom.plugin`: `nullOr package`, by default
  `packages.${system}.boom-claude-plugin`.

The names follow timber's, flume's and sluice's `services.<tool>`,
which Boomdrive's `tools.nix` reads by `enable` and `package`. A host
whose Claude Code installs the plugin another way, such as through the
set's marketplace, gives `plugin = null`, so a session loads boom's
plugin once.

### 3. The plugin at one path of the system profile

With a plugin, the module adds a package, `boom-claude-code`, made with
`pkgs.runCommand`, whose `$out/share/boom/claude-code` links to the
plugin, and which carries the plugin it links as `passthru.plugin`. It
adds `/share/boom` to `environment.pathsToLink`. So
`/run/current-system/sw/share/boom/claude-code` is the plugin of the
system's current generation, beside the `boom` of
`/run/current-system/sw/bin`.

- Not taken: the plugin's store path on `CLAUDE_CODE_PLUGIN_DIRS`. That
  path changes at each switch. A process that started before the switch,
  such as a terminal or flume's host, keeps the old path, and its
  sessions load the old plugin beside the new boom, or a folder that the
  store collected.
- Not taken: `boom-claude-plugin` itself laid out under
  `share/boom/claude-code`. Its output is the plugin's folder, which a
  host names today and which Boomdrive's marketplace copies whole.

### 4. Lines in the shell's start, ahead and once

`nix/modules/plugin-dirs.sh` holds the lines, Boomdrive's
`plugin-dirs.sh` for boom's folder. The module gives
`environment.extraInit` the line `boom_plugin=/run/current-system/sw/share/boom/claude-code`
and then the file. The lines do this:

- Where `$boom_plugin` is a folder and `CLAUDE_CODE_PLUGIN_DIRS` does
  not hold it, they set `CLAUDE_CODE_PLUGIN_DIRS` to the folder, then
  `:` and the value there, if any, and export it.
- Otherwise they leave the environment as it is.
- They end with `unset boom_plugin`.

The folder is a variable so the cases run the same lines on a scratch
folder. Each login shell runs `extraInit`, and flume reads each agent's
environment from a login shell.

- Not taken: `environment.variables.CLAUDE_CODE_PLUGIN_DIRS`. It sets
  the variable whole at the shell's start, and drops the folders that
  the environment gives, such as another tool's.
- Not taken: Claude Code's own commands, `claude plugin marketplace add`
  and `claude plugin install`, at activation. They write Claude Code's
  files in each home, which the module does not know. Boomdrive's set
  reads the homes from flume's status and installs the set's plugins by
  those commands
  (`the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands`).
  One owner installs into homes, and boom's module gives the folder.

### 5. One release, asserted

Where Boom is on and both `package` and `plugin` have a `version`, the
module asserts that they are equal. The message names
`services.boom.package`, its version, `services.boom.plugin` and its
version, and says to give both from one release. A package with no
`version` passes.

- Not taken: no assertion. A host that gives its own boom from another
  tag then loads a plugin whose hooks call commands that its boom does
  not have.

### 6. The cases

The `nix` project's cases take back timber's machinery for modules.

- `flake.nix` takes `nix-darwin` as an input, following `nixpkgs`, for
  the tests alone. `flake.lock` locks it, and `BOOM_FLAKE_INPUTS`,
  computed from the lock by `nix/inputs.nix`, holds it with no change to
  `devenv.nix`.
- `nix/tests/lib.nix` gives `darwinSystem` and `nixosSystem`, timber's
  for `services.boom`, each with Boom on and the module `given`, and
  `failures`.
- `nix/tests/typecheck.nix` adds "The nix-darwin module" and "The NixOS
  module": each system evaluates to a derivation.
- `nix/tests/modules.nix` holds the spec's evaluated scenarios on both
  platforms: the modules given and keyed, Boom off against the same
  system without the module, the flake's boom, a host's own boom, no
  package, the flake's plugin and its link, no plugin, the lines in
  `extraInit`, the one release, the module imported twice, and no
  service or activation.
- `nix/tests/packages.nix` drops the case that held the flake to no
  module, and keeps the three systems.
- `nix/tests/plugin-dirs.sh` runs `nix/modules/plugin-dirs.sh` by `sh`
  in a scratch folder for each case of "Each login's sessions load the
  plugin", and prints each failure as
  `nix: plugin-dirs: <case>: <what>`. `nix/check.sh test` runs it after
  the evaluated cases, as timber's runs `nix/tests/activate.sh`.

A case reads the configuration that a system evaluates, and builds
nothing: the profile's packages by `outPath`, the link package's
`passthru.plugin`, `environment.pathsToLink`, the text of
`environment.extraInit`, and the attribute names of the activation
scripts and the services.

## Risks / Trade-offs

- [A host's configuration that puts the plugin on
  `CLAUDE_CODE_PLUGIN_DIRS` by hand, such as in flume's account
  environment, keeps doing so beside the module] → Claude Code loads two
  boom plugins. The README says to drop the line by hand when the
  module is on.
- [flume's account environment sets `CLAUDE_CODE_PLUGIN_DIRS` whole for
  an agent] → That value wins over the shell's start. The account names
  the system profile's folder, which does not change at a switch.
- [`CLAUDE_CODE_PLUGIN_DIRS` is Claude Code's, and a release of Claude
  Code can change it] → The folder in the profile stays the plugin's,
  and a host or the set can load it another way, with `plugin = null`.
- [A flake that takes boom's flake gets nix-darwin in its lock] → It
  makes `boom.inputs.nix-darwin.follows` its own, as with timber's.

## Migration Plan

A host that wires boom by hand imports `darwinModules.boom` or
`nixosModules.boom` from the tag of a release, sets
`services.boom.enable = true`, and drops its own package and its own
`CLAUDE_CODE_PLUGIN_DIRS` line. To go back, it sets the switch off, and
the system holds nothing of the module's.
