# Verify: booms-flake-gives-a-host-module

Verified on 2026-12-03 on `change/booms-flake-gives-a-host-module` at
`5e0ed36`, cut from `bolt/boom-installs-on-a-host-from-its-flake`. Verdict:
the whole checks pass, every task is done, the change validates strictly,
and the work meets every requirement and scenario of its spec. The change
is ready to archive.

## The whole checks

`sluice exec main -- moon run :#check-fast`, one run, exit 0:
`Tasks: 27 completed (20 cached)`.

| project | tasks |
|---|---|
| `boom` | `format`, `lint`, `typecheck`, `test` (all cached) |
| `claude-code` | `format`, `lint`, `typecheck`, `test` (all cached) |
| `nix` | `lint`, `typecheck`, `test` (cached) |
| `site` | `install`, `format`, `lint`, `typecheck`, `test`, `build` (all but `install` cached) |
| `models` | `typecheck` (cached) |
| `root` | `format`, `toolchain`, `terms`, `specs` (cached), `changes`, `changes-cases` (cached), `versions` (cached), `release` (cached), `marketplace` (cached) |

A cached task is a replay of a run that passed on this host with the same
inputs. `nix:typecheck` printed `nix: typecheck: every case holds` and
`nix:test` printed `nix: test: every case holds`. That line includes the
evaluated cases of `nix/tests/modules.nix` and the shell lines' cases of
`nix/tests/plugin-dirs.sh`, which `nix/check.sh test` runs after them.
`boom:test` gave `747 passed; 0 failed` in its main binary, and
`root:specs` gave `Totals: 25 passed, 0 failed`.

moon warned that it could not write blobs to the shared cache or task
outputs to `.moon/cache/outputs` from the sandbox. The warnings concern
the replay cache only and change no task's verdict.

## OpenSpec

- `openspec instructions apply --change booms-flake-gives-a-host-module --json`:
  `"state": "all_done"`, `"progress": {"total": 9, "complete": 9, "remaining": 0}`.
- `openspec validate booms-flake-gives-a-host-module --strict`:
  `Change 'booms-flake-gives-a-host-module' is valid`.

## Requirements and scenarios

`nix/modules/boom.nix` is the module, given by `flake.nix` through
`moduleOf` as `darwinModules` and `nixosModules`, each `boom` and
`default`. Each evaluated case of `nix/tests/modules.nix` runs on a
nix-darwin system of aarch64-darwin and a NixOS system of x86_64-linux,
both from `nix/tests/lib.nix`, as `<case> on nix-darwin` and
`<case> on NixOS`. The shell lines' cases are in `nix/tests/plugin-dirs.sh`.

| requirement | scenario | case | holds |
|---|---|---|---|
| The flake gives a module for each platform | The modules given | `modules.nix` "The modules given" | each platform's modules are `boom` and `default`, and each has the key `github:boomdrivedev/boom#<platform>Modules.boom` |
| | A system of each platform evaluates | `typecheck.nix` "The nix-darwin module" and "The NixOS module"; `modules.nix` "The flake's boom" | each system's derivation evaluates, and the system fails no assertion |
| | A module imported twice | `modules.nix` "A module imported twice" | the system that imports the module again inside another module evaluates, and `services.boom.enable` has one declaration |
| One switch turns Boom on | Not turned on | `modules.nix` "Not turned on" | with `enable` forced off, the profile's packages, `environment.pathsToLink` and `environment.extraInit` equal those of the system without the module |
| boom is in the system profile | The flake's boom | `modules.nix` "The flake's boom" | the profile holds `packages.<host>.boom` |
| | A host's own boom | `modules.nix` "A host's own boom" | the profile holds the host's `writeTextDir "bin/boom"` and not the flake's `boom` |
| | No package | `modules.nix` "No package" | no flake `boom` in the profile; the module adds only the plugin's link, which links the flake's plugin |
| The plugin is in the system profile at one folder | The flake's plugin | `modules.nix` "The flake's plugin" | one `boom-claude-code` package whose `plugin` is `packages.<host>.boom-claude-plugin`, whose build links it at `share/boom/claude-code`, and `/share/boom` in `environment.pathsToLink` |
| | No plugin | `modules.nix` "No plugin" | no `boom-claude-code` package, `environment.extraInit` equal to the system without the module, and the flake's `boom` installed |
| Each login's sessions load the plugin | The lines in the shell's start | `modules.nix` "The lines in the shell's start" | `environment.extraInit` holds `boom_plugin=/run/current-system/sw/share/boom/claude-code` followed by `plugin-dirs.sh` |
| | No folders there | `plugin-dirs.sh` "No folders there" | a child `sh` sees the folder alone, so it is exported; `boom_plugin` is unset |
| | Other folders there | `plugin-dirs.sh` "Other folders there" | `<folder>:/a:/b`; `boom_plugin` is unset |
| | The folder already there | `plugin-dirs.sh` "The folder already there" | `/a:<folder>` as it was; `boom_plugin` is unset |
| | No folder on the host | `plugin-dirs.sh` "No folder on the host" | the variable stays unset; `boom_plugin` is unset |
| boom and its plugin are of one release | A host's boom of another release | `modules.nix` "A host's boom of another release" | a failure names `services.boom.package`, `9.9.9`, `services.boom.plugin` and the plugin's version |
| | A host's boom with no version | `modules.nix` "A host's boom with no version" | no failure |
| The module runs nothing on the host | No service and no activation | `modules.nix` "No service and no activation" | the names under `system.activationScripts`, `launchd.agents`, `launchd.daemons` and `launchd.user.agents` on nix-darwin, and `system.activationScripts`, `system.userActivationScripts`, `systemd.services` and `systemd.user.services` on NixOS, are the same with Boom on and off |

The module sets no option beyond `environment.systemPackages`,
`environment.pathsToLink`, `environment.extraInit` and `assertions`, so it
starts no service, runs no step at activation, writes no file and runs no
`claude`.

## Boom

The proposal's new version of
`a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`,
whose point 6 gives the module, is in the store as `b8182e236ba9`,
proposed and amending the accepted `d5cc0dd0df16`. It waits for a
person to accept it.
