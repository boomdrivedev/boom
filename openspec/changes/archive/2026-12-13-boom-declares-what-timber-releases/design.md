# Design

## Context

See proposal.md for why. Since `boom-is-versioned-by-timbers-publish`,
no file of boom's tree carries a version, the binary names its revision
and its build, a running boom reads `boom.version` beside its executable,
and nothing of boom's makes a version, a tag or a release. `cliff.toml`
holds the template of boom's notes and no bump.

timber's policy profile alone reads `.config/timber.toml`, at a landed
revision of the branch that it governs
(`the-policy-is-read-from-a-landed-revision@eb34397cb996`). It answers
the repository's declarations: each `[[component]]` with its `name`,
`outputs`, `paths` and `prefix`, each output's projection and build
task, and the rule `[version]`
(`a-version-belongs-to-a-declared-component@599ce9146994`). A version is
derived for one component, over the commits since its last release tag
that touch its paths, against the tags that carry its prefix and that
the landed revision reaches. timber matches each path as a glob whose
`*` matches `/` too. With no `[[component]]`, the tree is one component,
`repository`, over `**`, and `[version]` gives each key its default:
both bump settings `true`.

The other tools of the family declare themselves the same way. crew
packs no output: a host takes crew through its flake at the version's
tag, so a version is a name and a tag. flume does the same, its paths
the inputs of its package's build
(`flume-is-one-timber-component-over-what-its-package-is-built-from@a0deb3a51559`,
proposed). sluice packs three archives as `file` packages, each built
by a moon task whose verdict its Actions pool signs, and its paths are
the inputs of those tasks
(`sluices-component-paths-are-its-archives-inputs@eac7109bef79`,
proposed). Boomdrive's flake holds its own policy with a case of its
`nix:test`, `nix/tests/publish.nix`, which reads the file as TOML.

Every host of the family takes boom through Boomdrive's flake, which
takes boom's own flake at a release tag, and its packages `boom` and
`boom-claude-plugin` from it unchanged
(`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`,
`plugins-come-from-the-tools-flake@78305fd0bae0`). boom's flake builds
from `self`, the whole tree, and reads:

- `.prototools`, for the Rust release, and `flake.lock`;
- `nix/packages/*.nix`, and `nix/modules/boom.nix` with
  `nix/modules/plugin-dirs.sh`;
- `Cargo.toml`, `Cargo.lock` and `crates/**`, for `boom` and
  `boom-judge-wasm`, the latter by `crates/judge/build-wasm.sh`;
- `schema/v1/` and `schema/v2/`, which `crates/judge/src/entry.rs` takes
  in with `include_str!`;
- `plugins/claude-code`, which `boom-claude-plugin` copies whole.

No build reads `examples/`: boom's tests replay it. boomdrive-cloud
takes boom's schema and judge by a revision that its `devenv.yaml` pins,
never by a version.

boom's tags run from `v0.1.0` to `v0.43.3`. `main` reaches `v0.43.3`
since the merge `chore(merge): main reaches v0.43.3, boom's newest
release tag` landed with the bolt `boom-is-released-by-timbers-publish`,
so this change writes no history.

The claims that bind this change:

- `no-file-of-a-tree-carries-a-version@18dd08b92756`
- `the-policy-is-read-from-a-landed-revision@eb34397cb996`
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `a-version-belongs-to-a-declared-component@599ce9146994`
- `a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`,
  from which decision 1 departs in part
- `boom-release-binaries-need-no-nix@90e8e9e8b05f`
- `the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`
- `plugins-come-from-the-tools-flake@78305fd0bae0`
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for decision 5

## Goals / Non-Goals

**Goals:**

- timber's publish names, tags and records each version of boom from a
  policy that the tree declares, and from nothing a publisher supplies.
- A landing makes a version of boom where it changes what a host takes
  at boom's tag, and no other landing makes one.
- The first version that timber names counts on from `v0.43.3`, under
  the bump that each version before it took.

**Non-Goals:**

- The signer of main's job, `[signers.main]`, and `[acceptance]`. The
  signer is the workflow identity of the job that runs `timber publish`
  and `timber follow`
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).
  That job's change writes the job and names its identity.
- An installation, such as a GitHub release that follows a channel, and
  any channel's policy.
- Archives of boom for a host outside Nix, and the moon tasks and the
  pool that would build them.
- A change to the flake or to what it builds.

## Decisions

### 1. One component, `boom`, that packs no output

`.config/timber.toml` declares one `[[component]]`, named `boom`, with
`outputs = []`, and no `projections` and no `[build.outputs]`. A version
of boom is a name and a tag, as a version of crew and of flume is. Each
host takes the tagged tree through Boomdrive's flake, which builds boom
and its plugin from boom's flake at the tag.

This departs in part from
`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`,
whose fourth point says that the gate builds boom's release binaries for
the landed commit. No gate of boom's builds anything: `.config/sluice.toml`
requires `#check-static` alone, by the person's ruling of 2026-12-03
that no cargo, nix or site build runs in any gate. Main's publish job
runs no step of a build
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`), and
a publish takes each output from the cache entry that a passing verdict
names (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`).
So an archive needs a build task on its own system and a signer of its
verdict, such as sluice's Actions pool, and boom has neither. A version
of boom carries no binary. `boom-release-binaries-need-no-nix@90e8e9e8b05f` still holds: a
release has no binary that Nix builds. A later policy can add archives,
and the versions keep their names.

- Not taken: three archives, `boom-<system>.tar.gz`, packed as `file`,
  as sluice's are. Each needs a moon task that builds it on its own
  system and a verdict of that task signed by a pool on that system, and
  boom has neither. No host of the family installs an archive of boom.
- Not taken: no `[[component]]`. timber would take the whole tree as
  `repository`, so a landing of the site or the specs alone would make a
  version, and a breaking change would make boom 1.0.0.

### 2. The paths are what the flake builds from and what a host takes at the tag

```toml
paths = [
  ".claude-plugin/**",
  ".prototools",
  "Cargo.lock",
  "Cargo.toml",
  "crates/**",
  "flake.lock",
  "flake.nix",
  "nix/**",
  "plugins/**",
  "schema/**",
]
```

These are what boom's flake reads, from the list in Context, with the
marketplace in `.claude-plugin/`, which a person adds at a tag with
Claude Code's own command. So each landing that changes what a version
of boom is made from, or what a host takes at its tag, moves the version,
and no other landing makes one. A path names a folder whole where the
flake reads a folder: a file that the flake comes to read in it, such as
a new package under `nix/`, is held with no change to the policy.

The paths leave out:

- `examples/**`. Boom's tests replay the examples, and no build reads
  them. The cloud takes them by a revision, not by a version.
- `rust-toolchain.toml`, `devenv.nix` and `devenv.lock`. They give the
  shell its tools. The flake takes its Rust release from `.prototools`.
- The site, the specs, the design, the docs, the models, the checks'
  scripts, the moon configuration, `.github/`, `cliff.toml`, the policy
  itself, `deny.toml`, the licenses and the pages at the root.

- Not taken: `nix/packages/**`, `nix/modules/**` and
  `plugins/claude-code/**` in place of `nix/**` and `plugins/**`. A
  landing of the flake's cases or of a plugin's check script alone would
  make no version. But a file that the flake comes to read elsewhere
  under `nix/` would fall outside the component, and the set would never
  take the change. A version that changes nothing a host runs costs a
  prerelease, which waits for the next release. sluice and flume name
  `nix/**` and `plugins/**` too.
- Not taken: every path but the site's, as Boomdrive's flake names. A
  landing of the specs, the examples or the models would make a version
  of boom that changes nothing a host runs.

### 3. The prefix is `v`

`prefix = "v"`, as each of boom's tags from `v0.1.0` has been, and as
the old `tag_pattern` read them. timber's derivation then finds
`v0.43.3` among the tags that carry the prefix and that `main` reaches.

### 4. The bump is the one that `cliff.toml`'s `[bump]` gave

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

A feature bumps the minor version, and a breaking change bumps the minor
version while the major version is 0, as `cliff.toml`'s `[bump]` gave
each version up to `v0.43.3`. The table gives no `initial`: the
component has a release tag, and timber's given `0.1.0` is the old
`initial_tag` anyway. It gives no `prerelease`, so a prerelease is
timber's given `pre`. It gives no `prefix`, which only the one component
of a policy with no `[[component]]` takes.

- Not taken: timber's given rule. A breaking change would make boom
  1.0.0, which no one has decided.

### 5. A case of `nix:test` holds the policy

`nix/tests/policy.nix` reads `../../.config/timber.toml` with
`builtins.fromTOML`, as Boomdrive's `nix/tests/publish.nix` reads its
own. One function, `findings policy`, gives a line for each break of the
three requirements that this change adds to `versioning`, each naming
its table or its key and, for a path, the file:

- one `[[component]]`, `name = "boom"`, `outputs = []`, no
  `projections`, `prefix = "v"`, and no `[build.outputs]`;
- each file of the list of what a version is made from under a path, and
  no file of the list of what no host takes under one, each list as the
  spec's scenarios give it;
- `[version]` with the two bump settings.

A glob becomes a regular expression for `builtins.match`: each character
of the pattern escaped, `*` and `**` read as `.*`, and `?` as `.`,
since timber's `*` matches `/` too. The cases are `findings` of the
tree's policy, which must be empty, and of a copy of the policy for each
break of the spec's scenarios, which must name that break.
`nix/tests/default.nix` adds `./policy.nix` to `test`, and `nix/moon.yml`
adds `/.config/timber.toml` to `test`'s inputs. Each case gives
`nix: <case>: <what>`, as the other cases do. It reads the file in the
worktree, not at a landed revision: it is not timber, and it reads no
policy for a publish.

The case holds what the policy declares: which landings make a version
of boom, under which name and which bump. It checks no pattern of the
code, so `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a` does
not rule it out, and it runs in `check-fast`, not in a gate. boom's
specs ask a moon task to prove each scenario.

- Not taken: `root:release`, a shell script, as sluice's and flume's
  are. boom removed its `check-release.sh` in
  `boom-is-versioned-by-timbers-publish`, nix reads TOML with no other
  tool, and the flake's cases are where boom holds what its flake gives.
- Not taken: the files read from `git ls-files`. The cases run with no
  store and no program, so they take the lists that the spec gives.
- Not taken: the files read from the flake's inputs. The flake builds
  from `self`, the whole tree, so nix cannot tell which files it reads.

### 6. The words of the tree name the policy

- `cliff.toml`'s opening comment says that timber's policy,
  `.config/timber.toml`, gives the bump and the prefix of the tag, so
  this file names neither.
- The README's Install section says, in its first paragraph, that a
  landing makes a version of boom where it changes what boom's flake
  builds, or the plugin or the marketplace that a host takes at the
  tag, as `.config/timber.toml` declares. Its table of the repository
  gains a row for `.config/timber.toml`.
- `CLAUDE.md`'s sentence on boom's release names `.config/timber.toml`
  as the policy that declares boom as one component with its paths, its
  prefix and its bump. Its `check-fast` row says that the flake's cases
  hold timber's policy for boom.
- The policy's comments say what each table declares and why, naming the
  claims by name, in the form of crew's and sluice's, and say that the
  signer, the acceptance and the installations come with main's job.

### 7. The claim

Decisions 1 to 5 are proposed to Boom as one decision that binds boom,
`boom-is-one-timber-component-over-what-a-host-takes-at-its-tag@b7a6b8e49366`,
with this design as its origin. It waits for the person's accept. It
names `a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`
as the claim that it changes, and says Before and Now.

## Risks / Trade-offs

- [A landing of the crates' tests, the flake's cases or a plugin's check
  script alone makes a version, though nothing a host runs changes] →
  It is a prerelease unless its commits are a feature or a fix, and a
  prerelease waits for the next release. sluice and flume take the same
  cost.
- [The flake comes to read a file outside the paths, such as a new file
  at the root] → The change that makes the flake read it adds it to the
  paths and to the case's list of what a version is made from. A folder
  that the flake reads is named whole, so a new file in it needs nothing.
- [The policy names no signer until main's job lands] → Nothing runs
  `timber publish` for boom before that job. The job's change adds
  `[signers.main]` and `[acceptance]`.
- [No version after `v0.43.3` carries an archive] → No host of the
  family installs an archive of boom. A person who installs boom alone
  takes it through boom's flake at the tag, as the README says.
- [The case reads the worktree's policy, which a submission can change
  with the case] → The case holds the spec, and the spec changes only
  through a change. timber reads the policy at a landed revision alone.

## Migration Plan

The policy binds only once it lands on `main`, and timber reads it from
there. The first landing on `main` after main's job exists is the first
that timber publishes, at the version that the commits since `v0.43.3`
that touch the component's paths call for. To roll back, a change
removes `.config/timber.toml` and its case.
