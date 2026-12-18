# site-pages Specification

## Purpose
How `.github/workflows/pages.yml` builds boom's site for GitHub Pages on a GitHub-hosted runner: with no Nix, with the bun that the devenv shell pins, and from the packages and the command that the site's own checks use.

## Requirements

### Requirement: The pages job installs no Nix

`.github/workflows/pages.yml` SHALL build boom's site with no Nix. No line of it that is not a comment SHALL hold `nix`, `cachix` or `devenv`, so no step installs Nix, adds devenv, runs a command of Nix or enters a devenv shell (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/pages.yml` line by line
- **THEN** no line that is not a comment holds `nix`, `cachix` or `devenv`, and the case reports nothing

#### Scenario: A workflow that installs Nix

- **WHEN** the case reads, each in place of the tree's `pages.yml`, one with a step `uses: cachix/install-nix-action@v31`, one with a step `uses: cachix/cachix-action@v16`, and one with a step `run: devenv shell -- moon run site:build`
- **THEN** it reports a line for each, naming the line that holds the word

### Requirement: The pages job takes the bun that devenv.nix asserts

The job `build` of `pages.yml` SHALL get bun by a step `oven-sh/setup-bun@v2` whose `bun-version` is the version that `devenv.nix` asserts of nixpkgs' bun, and the devenv shell's bun SHALL be that version. So the job installs `site/bun.lock` with the release of bun that wrote it, and a check fails where the two pins differ (`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: The pin as it lands

- **WHEN** `nix:test` reads `pages.yml` and `devenv.nix`
- **THEN** the job `build` has a step that uses `oven-sh/setup-bun@v2` with `bun-version` the version of the line `assert pkgs.bun.version == "<version>";` of `devenv.nix`, and the case reports nothing

#### Scenario: A pin that differs

- **WHEN** the case reads, each in place of the tree's `pages.yml`, one whose `bun-version` is a version that `devenv.nix` does not assert, and one with no step that uses `oven-sh/setup-bun@v2`
- **THEN** it reports a line for each, naming `bun-version` or `oven-sh/setup-bun@v2`

#### Scenario: The shell's bun

- **WHEN** `root:toolchain` runs in the devenv shell
- **THEN** it reports that bun is the version that `devenv.nix` asserts, and passes

### Requirement: The pages job builds the site as site:build does

The job `build` SHALL install the packages of `site/bun.lock` with `bun install --frozen-lockfile` in `site/`. It SHALL then run in `site/` the command of the task `build` in `site/moon.yml`, with `ASTRO_TELEMETRY_DISABLED` set to `1`, and upload `site/dist`. No step SHALL run `moon` or `bun run`.

#### Scenario: The steps as they land

- **WHEN** `nix:test` reads `pages.yml` and `site/moon.yml`
- **THEN** the steps of the job `build` are, in order, `actions/checkout@v5`, `oven-sh/setup-bun@v2`, `run: bun install --frozen-lockfile` in `site`, a `run:` of the command of the task `build` of `site/moon.yml` in `site` with `ASTRO_TELEMETRY_DISABLED: '1'`, and `actions/upload-pages-artifact@v3` with `path: site/dist`, and the case reports nothing

#### Scenario: A build that is not the task's

- **WHEN** the case reads, each in place of the tree's `pages.yml`, one whose build step runs `bun run build`, and one whose install step runs `bun install` with no `--frozen-lockfile`
- **THEN** it reports a line for each, naming the steps of the job `build`
