# Proposal

## Why

`.config/timber.toml` declares what timber releases of boom, and `main`
reaches `v0.43.3`, so timber's first publish counts from it
(`boom-declares-what-timber-releases`). Nothing runs that publish yet:
boom's workflows make no version, and the policy names no signer.

Main's workflow runs `timber publish` and then `timber follow` by one
step of timber's own GitHub Action, in a job of its own, the only job of
the workflow granted the forge's identity token
(`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`,
proposed). The person, 2026-12-13, of main's hand-written publish job:
"We built a timber GitHub action for the whole purpose of not having to
… have duplicated actions like this all over the place and workflows all
like this all over the place." timber-action v1.0.0 carries the publish:
on a push of the default branch it publishes the pushed head to the
drive that its input `drive` names, and follows each version that the
publish named
(`timber-action-publishes-and-follows-a-push-of-the-default-branch@97fbc40fe1fa`,
proposed). The person, 2026-12-15: "timber-action v1.0.0 is released and
on the Marketplace, and its major tag v1 points at 233f1f4, as v1.0.0
does. It carries the publish mode: a push of the default branch
publishes and follows a landing. Use boomdrivedev/timber-action@v1 in
the workflow, and go on with the chore."

## What Changes

- **A workflow `release` publishes each landing on `main`.**
  `.github/workflows/release.yml` runs on each push to `main`. Its one
  job, `publish`, is granted `contents: write`, `id-token: write` and
  `packages: write`, runs one at a time with none cancelled, and is one
  step, `boomdrivedev/timber-action@v1`, given the registry and the
  drive by the organization's variables `TIMBER_REGISTRY` and
  `TIMBER_DRIVE`. It holds no step that installs timber, writes timber's
  settings, or runs timber's publish or follow: the action does each.
- **timber's policy lists that workflow as its signer `main`.**
  `.config/timber.toml` gains `[signers.main]`, the workflow `release` on
  `refs/heads/main`, of the kinds `provenance` and `promotion`, and
  `[acceptance]`, which requires a `provenance` claim of `main`.
- **No workflow makes a version by a command of its own.** The spec
  `versioning` says that `.github/workflows/` holds `pages.yml` and
  `release.yml`, and that timber's publish, run through timber's action,
  alone names and tags a version.
- **`nix:test` holds the workflows and the signer.** A new case,
  `nix/tests/release.nix`, reads `.github/workflows/` and `release.yml`;
  `nix/tests/policy.nix` reads the signer and the acceptance, and the
  workflow that the signer names. Each plants the breaks that the spec's
  scenarios name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: the workflow `release` publishes each landing through
  timber's action, `.github/workflows/` holds it beside `pages.yml`, and
  timber's policy lists it as its signer `main`.

## Impact

- Files: a new `.github/workflows/release.yml` and
  `nix/tests/release.nix`; `.config/timber.toml`;
  `nix/tests/policy.nix`, `nix/tests/default.nix` and `nix/moon.yml`;
  `README.md`; `CLAUDE.md`.
- GitHub: the publish reaches the drive's timber store only where boom
  is registered with the drive that `TIMBER_DRIVE` names
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
  The first push to `main` after this lands is timber's first publish of
  boom.
- Out of scope: an installation of boom, such as a GitHub release that
  follows a channel, and any channel's policy. The policy declares none,
  so `timber follow` moves nothing.
