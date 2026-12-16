# Verify: booms-pages-build-installs-no-nix

Verified on 2026-12-16 at `012511b`, on
`change/booms-pages-build-installs-no-nix`. The branch was cut from
`bolt/booms-pages-are-built-without-nix`, which sluice read at `82fa703`
from origin. That revision is an ancestor of the head, so the checks
below cover this change merged with what it lands into.

**Verdict: the work holds, so the change is archived.** The checks pass.
All 3 tasks are ticked and their conditions hold. `openspec validate
--strict` passes. The cases of `nix:test` and `root:toolchain` prove the
7 scenarios of the spec's 3 requirements.

## The checks

Run once, as the stage names it: `sluice exec
bolt/booms-pages-are-built-without-nix`, with no command. This runs the
checks the bolt requires, `#check-static` (`.config/sluice.toml`), in
sluice's sandbox, for what the head affects compared with the bolt.

| Task | Outcome |
|---|---|
| `root:format` | passed |
| `nix:lint` | passed |
| `nix:typecheck` | passed |
| `site:format` | passed |
| `site:lint` | passed |
| `site:typecheck` | passed, after `site:install` |
| `boom:format` | passed |
| `boom:lint` | passed |
| `boom:typecheck` | passed |
| `judge:format` | passed |
| `judge:lint` | passed |
| `judge:typecheck` | passed |
| `claude-code:format` | passed |
| `claude-code:lint` | passed |
| `claude-code:typecheck` | passed |
| `models:typecheck` | passed |

`Tasks: 17 completed`, `passed: 16 tasks`, exit 0. The 17th is
`site:install`, which `site:typecheck` depends on. sluice recorded the
16 results under their keys for `012511b`.

moon logged warnings, and none of them failed a task. It found no
network, so it skipped installing the Rust dependencies. cargo-deny
warned that the livestore crates name no license, and `judge:lint`
still says `licenses ok`. None of these comes from this change.

The bolt's gate runs no test, so the spec's scenarios were checked with
the two tasks that they name, run once each through sluice:
`sluice exec bolt/booms-pages-are-built-without-nix -- moon run nix:test
root:toolchain`.

| Task | Outcome |
|---|---|
| `nix:test` | passed: `nix: test: every case holds` |
| `root:toolchain` | passed: `bun is 1.4.2`, and every other tool at its pin |

moon couldn't write `nix:test`'s output archive to `.moon/cache/outputs`
from the sandbox. The task still passed.

## OpenSpec

- `openspec instructions apply --change booms-pages-build-installs-no-nix
  --json`: `state: all_done`, 3 tasks complete and 0 remaining.
- `openspec validate booms-pages-build-installs-no-nix --strict`:
  `Change 'booms-pages-build-installs-no-nix' is valid`.

## The tasks

- **1.1:** `devenv.nix` has the line `assert pkgs.bun.version ==
  "1.4.2";` in the `bun` binding. `packages` takes `bun` in place of
  `pkgs.bun`. The comment names `.github/workflows/pages.yml`'s
  `bun-version` and `tools-at-their-pinned-versions`.
  `check-toolchain.sh` runs `release bun "$(asserted bun)" bun
  --version`. Its header comment and the comment of `root:toolchain` in
  `moon.yml` name bun. `root:toolchain` prints `bun is 1.4.2`, and
  `root:format` passed on these files.
- **2.1:** The job `build` of `pages.yml` has these steps, in order:
  `actions/checkout@v5`, `oven-sh/setup-bun@v2` with `bun-version:
  1.4.2`, `bun install --frozen-lockfile` in `site`, `bun
  ./node_modules/astro/bin/astro.mjs build` in `site` with
  `ASTRO_TELEMETRY_DISABLED: '1'`, and `actions/upload-pages-artifact@v3`
  with `path: site/dist`. The push paths are `site/**` and
  `.github/workflows/pages.yml`, and `workflow_dispatch` stays.
  `permissions`, `concurrency` and `deploy` are unchanged. The header
  comment names the three claims. No line that is not a comment holds
  `nix`, `cachix` or `devenv`, which `grep` confirms.
- **2.2:** `nix/tests/pages.nix` has three functions, `noNix`, `bunPin`
  and `siteBuild`, one for each requirement. They read the version of
  `devenv.nix`'s assert and the `command` of `site/moon.yml`'s task
  `build`. It has three cases on the tree and seven break cases, one
  for each copy that the task names. `nix/tests/default.nix` lists it,
  and `nix:test`'s inputs hold `/site/moon.yml` with a comment that
  names `nix/tests/pages.nix`. `nix:test` and `nix:lint` passed, and so
  did `root:format`.

## The spec against the work

### site-pages

| Requirement | Scenario | Case or check | Work |
|---|---|---|---|
| The pages job installs no Nix | The workflow as it lands | `The workflow pages installs no Nix` (`noNix` on the tree) | No line of `pages.yml` outside a comment holds `nix`, `cachix` or `devenv` |
| | A workflow that installs Nix | `A step of cachix/install-nix-action`, `A step of cachix/cachix-action`, `A step in a devenv shell` | Each is `t.named` on `cachix` or `devenv` and on the line that holds it |
| The pages job takes the bun that devenv.nix asserts | The pin as it lands | `The workflow pages takes the bun devenv.nix asserts` (`bunPin` on the tree) | `bun-version: 1.4.2`, the version of `devenv.nix`'s assert |
| | A pin that differs | `A bun-version that devenv.nix does not assert` (named `bun-version`), `No step of oven-sh/setup-bun` (named `oven-sh/setup-bun@v2`) | |
| | The shell's bun | `root:toolchain` prints `bun is 1.4.2` and passes | `check-toolchain.sh`'s `release bun "$(asserted bun)"` |
| The pages job builds the site as site:build does | The steps as they land | `The workflow pages builds as site:build does` (`siteBuild` on the tree) | The five steps in order. The build step's `run:` is `site/moon.yml`'s `build` command, and no `run:` line runs `moon` or `bun run` |
| | A build that is not the task's | `A build by bun run build`, `An install with no frozen lockfile`, each named `steps` and `build` | |

`nix:test` passing means each case on the tree gives no line. It also
means each break case gives a line that names its words, because
`t.named` fails a case where no line does.

### Beyond the spec

- The design's decision is in Boom:
  `booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix@4a446cce897f`.
  It is proposed and waits on a person's accept. It binds boom and
  changes `the-sites-packages-are-installed-with-no-network-by-flumes-packages-nix@a242eeeea5e2`.
- `@agentplot/site-theme` comes from `github:boomdrivedev/site-theme`, a
  public repository, so `bun install` on the runner needs no token.
- `site:install` and `site/scripts/install.sh` are unchanged, which the
  proposal's Non-Goals require.
