# The gate requires check-static alone

## Why

The user's word on 2026-12-03, through afterthought-design and
boomdrive-design's ruling: no test runs in any gate of any boomdrive
kit ("We still want Crew, Flume, and Sluice running but we do not want
the slow tests running anywhere"). Each kit tags exactly its format,
lint and typecheck tasks with the moon tag `check-static`, the same name
in every kit, and every branch policy in its `.config/sluice.toml`
requires `"#check-static"` alone, for the projects a candidate affects.
No test task, no cargo, nix or site build, and no `check-fast` is in any
gate. A flake evaluation stays only where it builds nothing. The tasks
themselves stay, for agents and people to run by hand.

boom's policy requires `"#check-fast"` of `main` and of every bolt,
which runs the crate's tests, the plugin's hook tests, the flake's
cases, the site's build and the root's terms task, which builds boom
with cargo, on every candidate.

## What Changes

- **Each format, lint and typecheck task carries the tag
  `check-static`** beside `check-fast`: `boom:format`, `boom:lint`,
  `boom:typecheck`, `claude-code:format`, `claude-code:lint`,
  `claude-code:typecheck`, `nix:lint`, `nix:typecheck`, `site:format`,
  `site:lint`, `site:typecheck`, `models:typecheck` and `root:format`.
  `nix:typecheck` evaluates the flake against a dummy store and builds
  nothing.
- **`bolt/*` and `main` each require `"#check-static"` alone** in
  `.config/sluice.toml`. Their signer, trust, parallelism, batching,
  `flaky`, timeout and remote stay as they are.
- **The layer stays.** Every task keeps the tag `check-fast`, for agents
  and people to run by hand.
- The comments of `.config/sluice.toml`, `.moon/workspace.yml` and
  `check-terms.sh`, CLAUDE.md's table of layers, the README and
  `openspec/config.yaml` say that the gate requires `check-static` alone
  and runs no test.
- **The terms task leaves the gate.** `root:terms` builds boom with
  cargo, so no gate requires it. The requirement that a gate task runs
  `boom terms check` on the files that a change touches says the terms
  task, `root:terms`, instead.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `term-check`: the terms task, not a gate task, checks the files that a
  change touches.

## Impact

- `.config/sluice.toml`, the `moon.yml` of each project,
  `.moon/workspace.yml`, CLAUDE.md, README.md, `check-terms.sh`'s header
  and `openspec/config.yaml`.
- The module comment of `crates/boom/tests/end_to_end/terms.rs`.
- No code of boom changes, and no moon project is added.
- Departs from
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`,
  `the-gate-validates-specs-strictly@d8e057526e31`,
  `open-changes-archive-cleanly@de24a2987568` and
  `tools-at-their-pinned-versions@274efe1244ff` where each has a gate run
  a test, the specs' validation or the toolchain's check: the user's
  word of 2026-12-03 is newer than each.
