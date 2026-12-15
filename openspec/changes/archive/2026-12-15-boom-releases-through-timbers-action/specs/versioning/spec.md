## MODIFIED Requirements

### Requirement: The tree makes no version and no tag

No script, workflow or task of the tree SHALL reckon a version, write one into a file, commit a release, tag, push a tag or make a GitHub release by a command of its own. A version of boom SHALL be the name that git-cliff gives a landing of main in timber's publish, which the workflow `release` runs through timber's action, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows and the tasks

- **WHEN** the tree's workflows, scripts and moon tasks are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, `.github/workflows/` holds `pages.yml` and `release.yml` alone, and the root project has no task `versions` and no task `release`

#### Scenario: The workflows as nix:test reads them

- **WHEN** `nix:test` reads the files of `.github/workflows/` and each line of them
- **THEN** it finds `pages.yml` and `release.yml` alone, no line runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, and none names `set-version`, and the case reports nothing

#### Scenario: A workflow that tags

- **WHEN** the case reads, each in place of the tree's workflows, the workflows with a third, `tag.yml`, and the workflows with `pages.yml` holding a line `run: git tag "v$VERSION"`
- **THEN** it reports a line for each, naming `tag.yml`, or naming `pages.yml` and `git tag`

## ADDED Requirements

### Requirement: The workflow release publishes each landing through timber's action

`.github/workflows/release.yml` SHALL run on each push to `main` alone, with its own permissions `contents: read` and one job, `publish`, granted `contents: write`, `id-token: write` and `packages: write`, one run at a time and none cancelled. Its one step SHALL be `boomdrivedev/timber-action@v1`, given `vars.TIMBER_REGISTRY` and `vars.TIMBER_DRIVE`, and no line SHALL run a command (`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/release.yml`
- **THEN** it runs on a push to `main` and on no other event, its own permissions are `contents: read`, its one job `publish` is granted the three permissions in the concurrency group `timber-publish` with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action@v1` with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, no line holds `run:`, and the case reports nothing

#### Scenario: A workflow that is not the action's one step

- **WHEN** the case reads, each in place of the tree's `release.yml`, one that also runs on `pull_request`, one whose job `publish` is granted no `id-token: write`, one with a second job `build`, one whose step uses `boomdrivedev/timber-action@main`, and one with a step `run: timber publish "$GITHUB_SHA"`
- **THEN** it reports a line for each, naming the events, the permissions, the jobs, the steps or the line that runs a command

### Requirement: timber's policy lists the workflow release as its signer main

`.config/timber.toml` SHALL list the signer `main` as `https://github.com/boomdrivedev/boom/.github/workflows/release.yml@refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL require a `provenance` claim of `main`. A case of `nix:test` SHALL report each break, naming the table and the key, and the workflow that the listing names where the tree holds no such file (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` and the files of `.github/workflows/`
- **THEN** `[signers.main]` lists the workflow `release` on `refs/heads/main` with both kinds, `[acceptance]` requires a `provenance` of `main`, the tree holds `release.yml`, and the case reports nothing

#### Scenario: Another signer, or no acceptance

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[signers.main]`, one that lists `pages.yml`, one that lists the workflow on `refs/heads/release`, one whose kinds leave out `promotion`, and one with no `[acceptance]`
- **THEN** it reports a line for each, naming `[signers.main]` and `workflow` or `kinds`, or naming `[acceptance]`

#### Scenario: No workflow at the signer's listing

- **WHEN** the case reads the tree's policy beside workflows that hold no `release.yml`
- **THEN** it reports a line naming `[signers.main]` and `.github/workflows/release.yml`
