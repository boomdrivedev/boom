# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root. Each
comment that this change writes says its point or names the claims it
rests on, by the names design.md gives.

## 1. The workflow and its case

- [ ] 1.1 `.github/workflows/release.yml` is the workflow of design
  decisions 1 to 4: named `release`, on a push to `main` alone, its own
  `permissions` `contents: read`, one job `publish` on `ubuntu-latest`
  granted `contents: write`, `id-token: write` and `packages: write`, in
  the concurrency group `timber-publish` with
  `cancel-in-progress: false`, whose one step is
  `uses: boomdrivedev/timber-action@v1` with
  `registry: ${{ vars.TIMBER_REGISTRY }}` and
  `drive: ${{ vars.TIMBER_DRIVE }}`. Its comments say what the job does
  and why each permission, naming the claims by name. True when
  `sluice exec main -- moon run root:format` passes.
- [ ] 1.2 A new `nix/tests/release.nix` holds the requirement "The
  workflow release publishes each landing through timber's action" and
  the scenarios of "The tree makes no version and no tag" that
  `nix:test` reads, as design decision 6 says: its functions
  `workflows` and `release` give one line for each break; its cases run
  each on the tree, and on a copy for each break of the scenarios "A
  workflow that tags" and "A workflow that is not the action's one
  step", each reporting a line where no finding names the break.
  `nix/tests/default.nix` adds `./release.nix` to `test`, and
  `nix/moon.yml` adds `/.github/workflows/**/*` to `test`'s inputs,
  its comment naming the workflows. True when
  `sluice exec main -- moon run nix:lint nix:test root:format` passes.

## 2. The policy's signer and its case

- [ ] 2.1 `.config/timber.toml` gains the `[signers.main]` and
  `[acceptance]` of design decision 5, and its comments say who signs
  and what accepts a version, in place of the comment that nothing
  publishes boom until main's job runs. True when
  `sluice exec main -- moon run root:format` passes.
- [ ] 2.2 `nix/tests/policy.nix`'s `findings` takes the workflows beside
  the policy and holds the requirement "timber's policy lists the
  workflow release as its signer main", with a case for each break of
  the scenarios "Another signer, or no acceptance" and "No workflow at
  the signer's listing" (design decision 6). True when
  `sluice exec main -- moon run nix:lint nix:test root:format` passes.

## 3. The words of the tree

- [ ] 3.1 The README's Install section says that the workflow `release`
  runs timber's publish through timber's action at each push to `main`,
  and its table of the repository gains a row for
  `.github/workflows/release.yml` (design decision 7). True when
  `git grep -nF 'release.yml' -- README.md` prints the paragraph's line
  and the table's row.
- [ ] 3.2 `CLAUDE.md`'s sentence on boom's release names the workflow
  `release` and timber's action, and its `check-fast` row says that the
  flake's cases hold boom's workflows (design decision 7). True when
  `git grep -nF 'release.yml' -- CLAUDE.md` prints the sentence's line
  and `git grep -nF "boom's workflows" -- CLAUDE.md` prints the row.

## 4. The change

- [ ] 4.1 The change validates and archives into the spec `versioning`.
  True when `sluice exec main -- moon run root:changes root:specs`
  passes before and after `openspec archive`.
