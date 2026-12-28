# Design

## Context

See proposal.md for why. `.config/timber.toml` declares boom as one
component of no output, and gives its bump and its prefix
(`boom-declares-what-timber-releases`). It names no signer: its last
comment says that the signer of main's job, the acceptance of a version
and the installations come with that job.

timber-action v1 runs on a `workflow_dispatch`, which the cloud starts
to apply an environment, and on a `push` of the repository's default
branch, which it publishes and follows. It refuses any other event, and
a push of another branch or of a tag, before it downloads or runs
anything. On a push it installs timber, checks out the repository with
its tags, writes timber's settings, logs in to the registry with the
job's own token, and runs:

```console
timber publish <head> --branch <default branch> --drive <drive> --json
timber follow <version> --component <component> --branch <default branch> --drive <drive> --json
```

once for the publish, and once for each component that the publish gave
a version. Its inputs name the registry and the drive. Its README gives
main's publish job as one step, in a job granted `contents: write`,
`id-token: write` and `packages: write`, in the concurrency group
`timber-publish`, with `cancel-in-progress: false`.

The other tools of the family run the same publish in a job of their
own. crew's `release.yml` and Boomdrive's `publish.yml` each do it by 35
to 50 lines of shell that install timber, write its settings and run the
publish and each follow. Each reads the drive and the registry from the
organization's variables `TIMBER_DRIVE` and `TIMBER_REGISTRY`, and its
policy lists its workflow as the signer `main`. Each tool's chore
`<tool>-releases-through-timbers-action` moves it to the action; flume's
`release.yml` is the first, and boom's takes its form.

boom's component packs no output, so timber's build seam runs no moon
task for it, and the publish needs no tool beside timber.
`.github/workflows/` holds `pages.yml` alone, which builds the site and
publishes it to GitHub Pages, and no task of boom's reads a workflow.

The claims that bind this change:

- `mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`
  (proposed; it amends `@5271b38ab406`, which is accepted)
- `timber-action-publishes-and-follows-a-push-of-the-default-branch@97fbc40fe1fa`
  (proposed)
- `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`
- `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`
- `the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`
- `publish-refuses-a-revision-that-has-not-landed@329d2bd44846`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `a-repository-that-holds-an-action-others-use-keeps-its-name@52da89f4b70d`
- `timbers-action-is-a-github-marketplace-action@07cf4261eb5d`

No claim is new: each decision below applies one of these to boom, as
flume's chore applies them to flume.

## Goals / Non-Goals

**Goals:**

- Each landing on `main` is published by timber and followed, through
  the one step of timber's action, with no step of boom's own around it.
- timber's policy lists the job's identity as its signer `main`, so each
  claim that the job signs verifies under it.
- A case of `nix:test` holds the workflow and the signer, so a rename of
  one without the other fails before it lands.

**Non-Goals:**

- An installation of boom, such as a GitHub release that follows a
  channel, and any channel's policy. The policy declares none, so
  `timber follow` moves nothing until a change declares one. An
  installation needs a credential, which is the person's to give.
- The registration of boom's repository with the drive, which a
  connected host makes
  (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive@314bfa633e40`).
- A gate that runs the case. `nix:test` is in `check-fast`, run by hand,
  as `.config/sluice.toml` and the person's ruling of 2026-12-03 keep
  every test out of a gate.

## Decisions

### 1. A workflow of its own, `release`, with one job `publish`

`.github/workflows/release.yml`, named `release`, runs on each push to
`main` and on no other event. Its one job, `publish`, runs on
`ubuntu-latest`.

- A job of `pages.yml` would run under that workflow's identity, and
  `pages.yml` runs by hand too, on `workflow_dispatch`. timber's listing
  of a signer names one workflow on one ref
  (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`), so
  a workflow of its own keeps the signer's identity to the one job that
  publishes.
- The name is crew's and flume's, `release.yml`. Boomdrive's is
  `publish.yml`, as the action's README names it. The chore's words name
  boom's release workflow, so the name is `release`.
- The workflow's own `permissions` are `contents: read`, so a job added
  later is granted nothing unless it names it.

### 2. One step, `boomdrivedev/timber-action@v1`

The job's one step is `uses: boomdrivedev/timber-action@v1`, as the
person said. `v1` is the action's major tag, at `233f1f4` with `v1.0.0`.
`pages.yml` takes each action by its major tag too. timber-action is the
family's own, its name and its owner kept
(`a-repository-that-holds-an-action-others-use-keeps-its-name@52da89f4b70d`).

The job has no checkout, no Nix, no proto, no login and no `run:` step.
The action does each of these
(`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`).

### 3. The registry and the drive are the organization's variables

`registry: ${{ vars.TIMBER_REGISTRY }}` and
`drive: ${{ vars.TIMBER_DRIVE }}`. The organization `boomdrivedev` holds
both for every repository, `ghcr.io/boomdrivedev/timber` and the
family's drive, and boom's repository reads both. crew, Boomdrive and
flume read them so. The action's other inputs keep their defaults: the
signer `main`; the registry's login by `github.actor` and the job's
`GITHUB_TOKEN`; no credential, since the policy declares no
installation.

### 4. The job's permissions and its concurrency

- `contents: write` lets timber push each version's tag.
- `id-token: write` lets timber sign the publish and each move as `main`,
  and lets the cloud trade the token for a sync token of the drive's
  timber store
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
  `publish` is the only job of the workflow granted it.
- `packages: write` lets the job's own token push to GitHub's registry
  (`the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`).
- The concurrency group `timber-publish`, with
  `cancel-in-progress: false`, runs one publish at a time, so each
  version is named from the one before it. Where GitHub replaces a
  pending run with a later push's, that publish names a version from
  every commit since the newest tag.

### 5. The policy's signer and acceptance

`.config/timber.toml` gains:

```toml
[signers.main]
workflow = "https://github.com/boomdrivedev/boom/.github/workflows/release.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[acceptance]
require = [{ kind = "provenance", signers = ["main"] }]
```

The listing is one workflow on one ref
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).
`main` signs the provenance of each version that it publishes and each
move that the policy makes, and a version is accepted on its provenance
by `main`. crew's, Boomdrive's and flume's policies list their signer
and their acceptance the same way. The comment that said that the signer
comes with main's job now says who signs and what accepts a version.

### 6. The cases of `nix:test`

boom holds its release in the flake's cases, which read TOML and text
with no other tool (`boom-declares-what-timber-releases`, decision 5).
So the workflow's case is a case of `nix:test` too, and boom gains no
check script.

- `nix/tests/release.nix` reads `.github/workflows/` by
  `builtins.readDir`, and `release.yml` line by line, as yamlfmt lays it
  out, as flume's `nix/tests/release.nix` does. Two functions give a
  line for each break. `workflows` takes the folder's files and their
  text: the files are `pages.yml` and `release.yml` alone, and no line
  of either runs git-cliff, `git tag`, a push of `refs/tags/` or
  `gh release`, or names `set-version`. `release` takes the text of
  `release.yml`: the push to `main` alone, the workflow's
  `contents: read`, the one job `publish`, its three permissions, its
  concurrency, its one step with its two inputs, and no `run:` line. The
  cases run each on the tree, which must give nothing, and on copies
  that plant each break of the spec's scenarios, which must name it.
- `nix/tests/policy.nix`'s `findings` takes the workflows that the tree
  holds beside the policy, and gives a line for each break of the
  signer: no `[signers.main]`, another listing, kinds that leave out
  `provenance` or `promotion`, no `[acceptance]` that requires a
  `provenance` of `main`, and a listing whose file the tree does not
  hold. Its cases plant each break of the spec's scenarios.
- `nix/tests/default.nix` adds `./release.nix` to `test`, and
  `nix/moon.yml` adds `/.github/workflows/**/*` to `test`'s inputs.

- Not taken: a script `check-release.sh` in a root task, as flume's
  `root:release` is. boom removed its `check-release.sh` with
  `boom-is-versioned-by-timbers-publish`, and its policy's case is in
  `nix:test` already.
- Not taken: a YAML parser. nix reads no YAML, and the case would need a
  tool from the shell. yamlfmt lays out each workflow, so a line read
  holds what the workflow says.

### 7. The words of the tree

- The README's Install section says that the workflow `release` runs
  that publish through timber's action at each push to `main`. Its table
  of the repository gains a row for `.github/workflows/release.yml`.
- `CLAUDE.md`'s sentence on boom's release says that the workflow
  `release` publishes each landing through timber's one action, signed
  as `main`. Its `check-fast` row says that the flake's cases hold
  boom's workflows too.
- The workflow's comments say what the job does and why each
  permission, naming the claims by name, in the form of flume's.

## Risks / Trade-offs

- [boom is not registered with the drive that `TIMBER_DRIVE` names] →
  The cloud refuses the sync token, and the publish fails with timber's
  words. A connected host registers boom, as it does each repository of
  its drives.
- [`v1` moves to a later release of the action] → The person chose the
  major tag. A release of the action that breaks the publish fails the
  job, and timber's words name the failure.
- [A push of `main` that sluice did not land] → timber refuses the head,
  and the job fails with its words
  (`publish-refuses-a-revision-that-has-not-landed@329d2bd44846`).
- [The case reads the workflow's text, not its meaning] → A workflow
  laid out another way fails the case, and the change that lays it out
  so changes the case too. yamlfmt lays out each workflow one way.

## Migration Plan

The workflow runs once it lands on `main`. The first push to `main`
after it is timber's first publish of boom, at the version that the
commits since `v0.43.3` that touch the component's paths call for. To
roll back, a change removes `release.yml` and the policy's signer; the
tags that the job made stay.
