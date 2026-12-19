# host-module Specification

## Purpose
What boom's flake gives a host's configuration: the module
`services.boom`, which installs boom and its Claude Code plugin of one
revision when a host turns it on, and changes nothing else on the host.

## Requirements

### Requirement: The flake gives a module for each platform

boom's flake SHALL give `darwinModules.boom` and `nixosModules.boom`, each also `default`. Each SHALL declare `services.boom`, and SHALL carry a key of its own, `github:boomdrivedev/boom#darwinModules.boom` and `github:boomdrivedev/boom#nixosModules.boom`, so a configuration that imports a module twice, directly and through another flake's module, declares `services.boom` once.

#### Scenario: The modules given

- **WHEN** the flake's outputs are evaluated
- **THEN** `darwinModules` gives `boom` and `default`, `nixosModules` gives `boom` and `default`, and each `default` is its platform's `boom`

#### Scenario: A system of each platform evaluates

- **WHEN** a nix-darwin system of aarch64-darwin and a NixOS system of x86_64-linux each import their platform's module with `services.boom.enable = true`
- **THEN** each system evaluates to a derivation, with no failed assertion

#### Scenario: A module imported twice

- **WHEN** a system imports its platform's module directly, and again inside another module
- **THEN** the system evaluates, and declares `services.boom` once

### Requirement: One switch turns Boom on

`services.boom.enable` SHALL turn Boom on, and SHALL be off by default. With it off, the module SHALL add nothing to the system: no package, no folder linked in the system profile, and no line of the shell's start.

#### Scenario: Not turned on

- **WHEN** a system of each platform imports the module with `services.boom.enable` left off
- **THEN** its system profile's packages, the paths the profile links and the lines of the shell's start are those of the same system without the module

### Requirement: boom is in the system profile

Where Boom is on, `services.boom.package` SHALL be in the system profile. Its default SHALL be the flake's `boom` for the host's system. A host's own package SHALL be installed in its place, and `null` SHALL install none, for a host that installs boom its own way.

#### Scenario: The flake's boom

- **WHEN** Boom is on, with no package given, on each platform
- **THEN** the system profile holds the flake's `boom` package for that system

#### Scenario: The flake's boom at a version

- **WHEN** Boom is on, with `services.boom.package` the flake's `boom.withVersion "98.76.54"` and no plugin given, on each platform
- **THEN** the system profile holds that package and not the flake's `boom` of no version, and the module fails no assertion, since the package carries the plugin's revision

#### Scenario: A host's own boom

- **WHEN** Boom is on, and the host gives its own package
- **THEN** the system profile holds the host's package, and not the flake's `boom`

#### Scenario: No package

- **WHEN** Boom is on, with `services.boom.package = null`
- **THEN** the system profile holds no boom package, and the plugin is still linked

### Requirement: The plugin is in the system profile at one folder

Where Boom is on, `services.boom.plugin` SHALL be linked in the system profile at `share/boom/claude-code`, so `/run/current-system/sw/share/boom/claude-code` is the plugin of the system's current generation. Its default SHALL be the flake's `boom-claude-plugin` for the host's system. `null` SHALL link none, for a host whose Claude Code installs the plugin its own way.

#### Scenario: The flake's plugin

- **WHEN** Boom is on, with no plugin given, on each platform
- **THEN** the system profile holds a package that links `share/boom/claude-code` to the flake's `boom-claude-plugin` for that system, and the profile links `/share/boom`

#### Scenario: No plugin

- **WHEN** Boom is on, with `services.boom.plugin = null`
- **THEN** the system profile links no plugin, the shell's start has no line of the module's, and boom is still installed

### Requirement: Each login's sessions load the plugin

Where Boom is on with a plugin, the shell's start SHALL put `/run/current-system/sw/share/boom/claude-code` on `CLAUDE_CODE_PLUGIN_DIRS`, ahead of the folders already there, once, and export it. Where that folder is not on the host, the lines SHALL leave the environment as it is. The lines SHALL leave no variable of their own set.

#### Scenario: The lines in the shell's start

- **WHEN** Boom is on, with no plugin given, on each platform
- **THEN** the shell's start holds the module's lines, which name `/run/current-system/sw/share/boom/claude-code`

#### Scenario: No folders there

- **WHEN** the lines run for a folder that exists, with `CLAUDE_CODE_PLUGIN_DIRS` unset
- **THEN** `CLAUDE_CODE_PLUGIN_DIRS` is that folder alone, and is exported

#### Scenario: Other folders there

- **WHEN** the lines run for a folder that exists, with `CLAUDE_CODE_PLUGIN_DIRS` holding `/a:/b`
- **THEN** `CLAUDE_CODE_PLUGIN_DIRS` is the folder, then `/a`, then `/b`

#### Scenario: The folder already there

- **WHEN** the lines run with `CLAUDE_CODE_PLUGIN_DIRS` already holding the folder, after `/a`
- **THEN** `CLAUDE_CODE_PLUGIN_DIRS` is as it was

#### Scenario: No folder on the host

- **WHEN** the lines run for a folder that does not exist, with `CLAUDE_CODE_PLUGIN_DIRS` unset
- **THEN** `CLAUDE_CODE_PLUGIN_DIRS` stays unset, and no variable of the lines' is left set

### Requirement: The module runs nothing on the host

The module SHALL start no service, run no step at activation, write no file of boom's or of Claude Code's, and run no `claude`. boom makes its own store and state when it first runs, and a person writes boom's settings.

#### Scenario: No service and no activation

- **WHEN** Boom is on, on each platform
- **THEN** the system's activation scripts, its user activation scripts on NixOS, its launchd agents and daemons on nix-darwin, and its systemd services on NixOS are those of the same system with Boom off

### Requirement: boom and its plugin are of one revision

Where Boom is on and both the package and the plugin give a `revision`, the module SHALL refuse a system in which the two revisions differ, with a failed assertion that names both revisions and both options. A package or a plugin that gives no revision SHALL not be refused for it. The module SHALL compare no versions.

#### Scenario: A boom and a plugin of two revisions

- **WHEN** Boom is on, and the host gives a package whose revision is `aaaaaaa` and a plugin whose revision is `bbbbbbb`
- **THEN** the system fails an assertion that names `services.boom.package`, `aaaaaaa`, `services.boom.plugin` and `bbbbbbb`

#### Scenario: A host's boom with no revision

- **WHEN** Boom is on, and the host gives a package that has no revision
- **THEN** the system fails no assertion

#### Scenario: Two versions of one revision

- **WHEN** Boom is on, and the host gives a package of version `9.9.9` and a plugin of version `9.9.8`, both of revision `aaaaaaa`
- **THEN** the system fails no assertion
