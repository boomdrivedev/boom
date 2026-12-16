## Why

`.github/workflows/pages.yml` installs Nix on a GitHub-hosted runner, adds devenv and builds boom's site in the devenv shell. The site is no Nix package, and a GitHub-hosted runner gets Nix only in a job that builds Nix packages (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`). So the pages job gets bun, the site's packages and the build without Nix.

## What Changes

- The pages job installs no Nix and enters no devenv shell: no `cachix/install-nix-action`, no `cachix/cachix-action`, no `nix profile add` and no `devenv shell`.
- `oven-sh/setup-bun` gives the job bun at the version that `devenv.nix` asserts of nixpkgs' bun. `devenv.nix` asserts that version, as it asserts jq's, and `root:toolchain` holds the shell's bun to it.
- The job installs `site/bun.lock`'s packages with `bun install --frozen-lockfile` in `site/`, and builds the site with the command of `site:build`, with Astro's telemetry off. It uploads `site/dist` as before, and the job `deploy` does not change.
- The job runs on a push to `main` that touches `site/` or the workflow, and on `workflow_dispatch`. A change to `devenv.nix`, `devenv.yaml` or `devenv.lock` alone no longer starts it.
- A new `nix:test` case, `nix/tests/pages.nix`, holds `pages.yml` to this: no Nix and no devenv, the bun of `devenv.nix`'s assert, and the command of `site:build`.
- `site:install` in the gate does not change: it installs with no network from flume's cache (`the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix@a242eeeea5e2`).

## Capabilities

### New Capabilities

- `site-pages`: how `.github/workflows/pages.yml` builds boom's site for GitHub Pages: the tools it installs and the ones it does not, the bun it takes and the pin that holds it, and the packages and the command it builds with.

### Modified Capabilities

None.

## Impact

- `.github/workflows/pages.yml`: the job `build`'s steps, the workflow's paths and its header comment.
- `devenv.nix`: an assert of nixpkgs' bun's version, with `pkgs.bun` given through it.
- `check-toolchain.sh` and the root project's `toolchain` task's comment in `moon.yml`: bun held to `devenv.nix`'s assert.
- `nix/tests/pages.nix` (new), `nix/tests/default.nix`, and `nix/moon.yml`'s `test` task, whose inputs gain `/site/moon.yml`.
- Boom: the decision `booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix`, which this change proposes.
