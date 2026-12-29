# site-pages Specification

## Purpose
How boom's site, its pages, is published and served: as the component `site` of timber's policy, whose archive each gate builds on the pool, and which timber deploys to the site's own Worker at `boom.boomdrive.dev`, with no workflow of the tree's own building or deploying it.

## Requirements

### Requirement: The site is a component of timber's policy

`.config/timber.toml` SHALL declare the `[[component]]` `site`, whose one output, `boom-site.tar.gz`, is projected as a `file`, with the prefix `site-v` and paths that hold `site/**` and `.prototools`. So a landing that changes the site makes a version of the site, tagged `site-v<version>`, and no version of boom (`a-site-is-a-component-that-timber-publishes-and-applies@745e48ce99fd`).

#### Scenario: The component as it lands

- **WHEN** `nix:test` reads `.config/timber.toml` as TOML
- **THEN** it finds the component `site` with the output, the projection, the prefix and the paths this requirement names, and the case reports nothing

#### Scenario: A site with another output

- **WHEN** the case reads, in place of the tree's policy, one whose site's output is `site.zip`
- **THEN** it reports a line naming `[[component]]`, `site` and `outputs`

### Requirement: site:archive builds the site's archive

`[build.outputs."boom-site.tar.gz"]` SHALL name the task `site:archive`, which installs `site/bun.lock`, builds the site and packs `dist/` as `site/archive/boom-site.tar.gz`, and no `[build.outputs]` SHALL name an output that no component packs. In the devenv shell the task installs as `site:install` does, with no network; on a machine that proto sets up alone it installs frozen from the registry (`a-site-installs-its-packages-with-no-network-from-its-lockfile@6924d30d5864`).

#### Scenario: The task as it lands

- **WHEN** `nix:test` reads `.config/timber.toml` and `site/moon.yml`
- **THEN** `boom-site.tar.gz` is built by `site:archive`, the task `archive` of `site/moon.yml` outputs `archive/boom-site.tar.gz`, and the case reports nothing

#### Scenario: An archive that is not site:archive's

- **WHEN** the case reads, each in place of the tree's policy, one whose `boom-site.tar.gz` is built by `site:build`, and one whose `[build.outputs]` names `boom.tar.gz`
- **THEN** it reports a line for each, naming the task and `site:build`, or `[build.outputs]` and `boom.tar.gz`

### Requirement: Main's gate builds the site's archive on the pool

The gate of `main` in `.config/sluice.toml` SHALL require `site:archive`. From 28 December 2026, until a sluice that gives the new address of moon's plugins runs in GitHub's jobs, the gate of `main` SHALL require none of the four archives, `site:archive` and `program:dist-<system>` for each system. After that it SHALL require all four again, and at no time some of them. The gate of a bolt need not, so a merge into a bolt waits for no archive. The gates of `main` and of each bolt SHALL name `linux-x64` alone for `site:archive`, which the pool `forge` runs on GitHub's runner, and SHALL trust the signer `forge`.

#### Scenario: The gates as they land

- **WHEN** `nix:test` reads `.config/sluice.toml`
- **THEN** `main` requires `site:archive`, or none of the four archives, `main` and `bolt/*` each name `linux-x64` for it and trust `forge`, `[pools.forge]` has a runner of `linux-x64`, and the case reports nothing

#### Scenario: A gate that does not build the archive on the pool

- **WHEN** the case reads, each in place of the tree's policy, one whose `main` requires the program's archives and not `site:archive`, and one whose main builds it on `macos-arm64`
- **THEN** it reports a line for each, naming the branch and `require` or `systems_for`

### Requirement: timber accepts the site on the pool's verdict

timber's policy SHALL list the signer `forge` as the workflow `sluice.yml` on `main`, claiming the verdict of `site:archive` beside those of the program's archives, and its `[acceptance]` SHALL require that verdict of `forge`. So timber's publish takes the archive from the cache entry that the pool's checks job pushed, and builds nothing (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`).

#### Scenario: The signer as it lands

- **WHEN** `nix:test` reads `.config/timber.toml`
- **THEN** `[signers.forge]` lists the workflow `sluice.yml` on `refs/heads/main` with the check `site:archive`, `[acceptance]` requires its verdict of `forge`, and the case reports nothing

#### Scenario: No verdict of the archive

- **WHEN** the case reads, in place of the tree's policy, one whose acceptance asks no verdict of `site:archive`
- **THEN** it reports a line naming `[acceptance]` and `verdict`

### Requirement: The pool and the shell take one bun

`.prototools` SHALL pin the bun that `devenv.nix` asserts of nixpkgs' bun, so the pool that builds the site's archive and timber's job that deploys it, each set up by proto alone, run the release of bun that wrote `site/bun.lock` (`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: The pins as they land

- **WHEN** `root:toolchain` runs in the devenv shell
- **THEN** it reports that bun is the version that `devenv.nix` asserts, which `.prototools` pins too, and passes

### Requirement: The site's Worker follows beta

`.config/timber.toml`'s `[installations.site.live]` SHALL follow `beta`, run in CI, `runs = { ci = "github-actions" }`, under `setup = "proto"`, and deploy through timber's `cloudflare_workers` from the folder `site` with the archive `boom-site.tar.gz` and the credential `cloudflare-sites` as `CLOUDFLARE_API_TOKEN`. No workflow of the tree SHALL build or deploy the site by steps of its own (`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`).

#### Scenario: The installation as it lands

- **WHEN** `nix:test` reads `.config/timber.toml`
- **THEN** `[installations.site.live]` is as this requirement says, and the case reports nothing

#### Scenario: A Worker that follows stable

- **WHEN** the case reads, in place of the tree's policy, one whose installation follows `stable`
- **THEN** it reports a line naming `[installations.site.live]` and `channel`

### Requirement: The Worker serves the site at boom.boomdrive.dev

`site/wrangler.jsonc` SHALL name the Worker `boom-site` and its one route, `boom.boomdrive.dev`, as a custom domain, and `site/astro.config.mjs` SHALL build the site for `https://boom.boomdrive.dev` under no base (`each-tools-site-is-served-at-its-own-name-under-boomdrive-dev@a300671a0927`).

#### Scenario: The Worker as it lands

- **WHEN** `nix:test` reads `site/wrangler.jsonc` with its comment lines left out, and `site/astro.config.mjs`
- **THEN** the Worker, its route and the site's address are as this requirement says, and the case reports nothing

#### Scenario: A Worker elsewhere

- **WHEN** the case reads, each in place of the tree's, a `wrangler.jsonc` whose route is `boomdrivedev.github.io`, and an `astro.config.mjs` with `base: "/boom"`
- **THEN** it reports a line for each, naming `site/wrangler.jsonc` and `routes`, or `site/astro.config.mjs` and `base`
