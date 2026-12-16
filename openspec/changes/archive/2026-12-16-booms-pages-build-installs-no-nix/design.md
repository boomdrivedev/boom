# Design

## Context

The job `build` of `.github/workflows/pages.yml` runs on `ubuntu-latest`. It installs Nix with `cachix/install-nix-action`, takes devenv's cache with `cachix/cachix-action`, adds devenv with `nix profile add nixpkgs#devenv`, and runs `devenv shell -- moon run site:build`. In that shell, `site:install` installs the packages from the bun cache that flume's `site/packages.nix` builds, given as `BOOM_SITE_PACKAGES` (`the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix@a242eeeea5e2`). `site:build` then runs `bun ./node_modules/astro/bin/astro.mjs build` with `ASTRO_TELEMETRY_DISABLED=1`. The job `deploy` publishes the artifact that `build` uploads.

The bun of the devenv shell is `pkgs.bun` of the shell's nixpkgs, 1.4.2 at `devenv.lock`, and no line of the tree states its version. `site/bun.lock` is that bun's lock.

A GitHub-hosted runner gets Nix only in a job that builds Nix packages (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`). The site is no Nix package. A job that runs no family tool, such as a site's build with `oven-sh/setup-bun`, takes setup steps of its own (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@12e7e66d6bbd`, which names that case as one that does not break it).

`nix/tests/release.nix` already holds `.github/workflows/` by its text, line by line as yamlfmt lays it out, with one function for each requirement and cases that break a copy of the tree's file. `nix:test` runs it, and its inputs hold `/.github/workflows/**/*` and `/devenv.nix`.

## Goals / Non-Goals

**Goals:**

- The pages job builds the site that `site:build` proves, with the bun that wrote `site/bun.lock`, and with no Nix.
- One check fails where the job's bun and the shell's bun differ.

**Non-Goals:**

- `site:install`, `site:typecheck`, `site:test` and `site:build` in the gate and in the devenv shell do not change.
- The job `deploy`, the workflow's permissions and its concurrency do not change.
- The versions of `actions/checkout`, `actions/upload-pages-artifact` and `actions/deploy-pages` do not move.

## Decisions

### bun comes from `oven-sh/setup-bun` at the version that `devenv.nix` asserts

The job takes `oven-sh/setup-bun@v2` with `bun-version`. `devenv.nix` asserts `pkgs.bun.version`, as it asserts jq's and cargo-deny's, and gives `pkgs.bun` through that assert. So the tree states bun's pin in `devenv.nix`, and `pages.yml` states it again.

- `root:toolchain` holds the shell's `bun --version` to the assert, by the `asserted` and `release` functions of `check-toolchain.sh`.
- `nix/tests/pages.nix` holds the `bun-version` of `pages.yml` to the assert. Two files then pin bun, and a check fails where they differ (`tools-at-their-pinned-versions@274efe1244ff`).
- timber's pages job states its bun the same way, and its `site:toolchain` fails where the shell's bun differs (`timbers-shell-carries-buns-own-release-build@269c99b1a996`).

Alternatives:

- `moonrepo/setup-toolchain` with proto, then `moon run site:build`. proto installs every pin of `.prototools`, Rust among them, which the site does not use, and `site:install` refuses to run where the devenv shell did not set `BOOM_SITE_PACKAGES`.
- bun's pin in `.prototools`, which proto installs for the shell. bun would leave the shell's nixpkgs, and the change would move how every host's shell gets bun, which this change does not need.
- A `bun-version` with no check. Two files would pin one tool and no check would fail when they differ, which `tools-at-their-pinned-versions` forbids.

### The job installs `site/bun.lock` from the registry

The job runs `bun install --frozen-lockfile` in `site/`, with the runner's network. `bun.lock` fixes each package by its integrity, `@agentplot/site-theme` by its commit, and `--frozen-lockfile` fails the job where `package.json` and `bun.lock` disagree. timber's and flume's pages jobs install the same way.

`site:install`'s no-network install exists for the gate's sandbox, whose network reaches only localhost. A GitHub-hosted runner is no gate, and has no flume cache without Nix. So the gate keeps `site:install` as it is, and the pages job departs from the consequence of `the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix` that says the Pages workflow installs the same way.

### The job runs the command of `site:build`

The build step runs, in `site/`, the command that `site/moon.yml` gives the task `build`, `bun ./node_modules/astro/bin/astro.mjs build`, with `ASTRO_TELEMETRY_DISABLED: '1'`. So the job builds what `site:build` proves, and Astro runs under bun, as in the check. `nix/tests/pages.nix` reads the command from `site/moon.yml` and fails where the step runs another, so the two stay one command.

Alternatives:

- `bun run build`, the script of `package.json`, as timber's and flume's jobs run. Astro's bin starts `#!/usr/bin/env node`, and the runner has a Node.js, so Astro would run under a Node.js that no check of the tree runs.
- `package.json`'s `build` script as the owner of the command, with `site:build` running `bun run build`. `bun run` writes a `node` stand-in under `/tmp`, which the gate's sandbox refuses, as `site/moon.yml` says.

### The workflow's paths are the site and itself

The workflow runs on a push to `main` that touches `site/**` or `.github/workflows/pages.yml`, and on `workflow_dispatch`. The job reads nothing of devenv. A move of bun's assert in `devenv.nix` also moves `bun-version` in `pages.yml`, which `nix/tests/pages.nix` holds, so that push touches the workflow and starts it.

### A new case file holds the workflow

`nix/tests/pages.nix` holds the three requirements of the spec `site-pages`, as `nix/tests/release.nix` holds the workflow `release`: the tree's text read line by line, a function that gives a line for each break, and cases that run it on copies that each case breaks. `nix/tests/default.nix` lists it in `test`, and `nix:test`'s inputs gain `/site/moon.yml`. `nix/tests/release.nix` keeps what the spec `versioning` says of the folder, `pages.yml` among it.

### The decision goes to Boom

This design makes one decision for boom: `booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`, a decision bound to boom, caused by `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`, with sources `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action` and `tools-at-their-pinned-versions`, that changes `the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix`. It is proposed with this change, and waits on a person's accept.

## Risks / Trade-offs

- [A move of nixpkgs' bun at `devenv.lock` fails the shell's evaluation at the assert] → The commit that moves `devenv.lock` moves the assert and `bun-version` together, and `nix:test` fails where it moves only one.
- [The job reaches npm's registry and GitHub's API for `@agentplot/site-theme`, and fails when either does not answer] → A run of `workflow_dispatch` builds again. The gate does not depend on either.
- [A package of the registry that does not match its integrity in `bun.lock`] → bun fails the install, and nothing deploys.
- [A change to `site:build`'s environment beyond `ASTRO_TELEMETRY_DISABLED`] → `nix/tests/pages.nix` holds the command and that one variable. A new variable of the task needs the same step in `pages.yml`, which the case does not see.
