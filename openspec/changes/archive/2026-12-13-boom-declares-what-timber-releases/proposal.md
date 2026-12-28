# Proposal

## Why

boom makes no version of its own. No file of its tree carries one, and
git-cliff, in timber's publish, names and tags each version of a landing
of `main` (`no-file-of-a-tree-carries-a-version@18dd08b92756`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
timber reads what it releases from `.config/timber.toml` at a landed
revision (`the-policy-is-read-from-a-landed-revision@eb34397cb996`), and
boom's tree holds no such file. With no file, timber takes the whole tree
as one component, `repository`, under its given rule: a landing of the
site, the specs or the examples alone makes a version, and a breaking
change makes boom 1.0.0. Main's job that runs `timber publish` and then
`timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`) needs
the policy to name boom first.

## What Changes

- **`.config/timber.toml` declares boom as one component.** Its name is
  `boom`. It packs no output: each host takes boom through Boomdrive's
  flake, which takes boom's own flake at the version's tag, so a version
  is a name and a tag. Its paths are what boom's flake builds its
  packages and its module from, with the plugins and the marketplace that
  a host takes at the tag. Its prefix is `v`, as each tag of boom's has
  been.
- **The policy gives boom's bump.** Its `[version]` gives the bump that
  `cliff.toml`'s `[bump]` gave each version up to `v0.43.3`: a feature
  bumps the minor version, and a breaking change bumps the minor version
  while the major version is 0.
- **A case of `nix:test` holds the policy.** It reads
  `.config/timber.toml` as TOML and fails, naming the table or the key,
  where the policy is not one component `boom` of no output with the
  prefix `v` and that bump, where a file that the flake builds from lies
  under no path, or where a file that no host takes lies under one.
- **The words of the tree name the policy.** `cliff.toml`'s opening
  comment, the README's Install section and its table of the repository,
  and `CLAUDE.md` say that `.config/timber.toml` declares what timber
  releases of boom.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: timber's policy declares boom as one component of no
  output, with the paths that version it, its prefix and its bump, and a
  case of `nix:test` holds the policy to them.

## Impact

- Files: a new `.config/timber.toml`; a new `nix/tests/policy.nix`, run
  by `nix/tests/default.nix`'s `test`, and `/.config/timber.toml` among
  `nix:test`'s inputs in `nix/moon.yml`; `cliff.toml`'s comment;
  `README.md`; `CLAUDE.md`.
- History: none. `main` already reaches `v0.43.3`, boom's newest release
  tag, so timber's first publish of boom counts from it.
- Other repositories: Boomdrive's flake takes boom at its tag, as before.
  timber reads the policy once it lands on `main`.
- Out of scope: the signer of main's job, the claims that accept a
  version, any channel's policy and any installation, such as a GitHub
  release that follows a channel. They come with the job that runs
  timber's publish through timber's action. Until that job runs, nothing
  publishes boom, and `v0.43.3` stays boom's newest release.
