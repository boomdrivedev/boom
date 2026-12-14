# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root. Each
comment that this change writes says its point or names the claims it
rests on, by the names design.md gives.

## 1. timber's policy for boom and its case

- [x] 1.1 `.config/timber.toml` declares what design decisions 1 to 4
  give: one `[[component]]`, `name = "boom"`, `outputs = []`, the ten
  paths of decision 2 in that order and `prefix = "v"`, with no
  `projections`, no `[build.outputs]` and no top-level `outputs`; and
  `[version]` with `features_always_bump_minor = true` and
  `breaking_always_bump_major = false` and no other key. Its opening
  comment says that timber reads it at a landed revision, that timber's
  publish names, tags and records each version of boom from it and
  nothing of the tree does, and that main's job publishes each landing
  and then follows it, naming `the-policy-is-read-from-a-landed-revision`,
  `no-file-of-a-tree-carries-a-version`,
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`
  and `mains-ci-job-runs-timber-follow-after-its-publish`. The comment
  above `[[component]]` says why it packs no output, why its paths are
  those, and why its prefix is `v`, naming
  `the-flakes-set-is-each-tool-at-a-release-tag` and
  `plugins-come-from-the-tools-flake`; the comment above `[version]`
  says what the bump is and that `cliff.toml`'s `[bump]` gave it; and a
  last comment says that the signer, the acceptance and the
  installations come with main's job, in the form of the comments of
  crew's and sluice's `.config/timber.toml`. True when
  `devenv shell -- treefmt --ci .config/timber.toml` passes.
- [x] 1.2 A new `nix/tests/policy.nix` holds the spec `versioning`'s
  requirements "timber's policy declares boom as one component of no
  output", "The component's paths are what a host takes of boom at its
  tag" and "timber's policy gives boom's bump", as design decision 5
  says: it reads `../../.config/timber.toml` with `builtins.fromTOML`;
  its function `findings policy` gives one line for each break, naming
  the table or the key and, for a path, the file; its two lists of files
  are the spec's scenarios' "The files that a version is made from" and
  "The files that no host takes"; it matches a path as timber does, each
  character escaped for `builtins.match`, `*` and `**` read as `.*` and
  `?` as `.`. Its cases are `findings` of the tree's policy, which
  reports each line it gives, and one case for each break that the
  spec's scenarios "A policy that is not one component of no output",
  "Paths that leave out what a version is made from" and "Another bump"
  name, each `findings` of a copy of the tree's policy with that break,
  which reports a line where `findings` names no line of the break's
  table or key. Its opening comment says what it holds and names
  `a-version-belongs-to-a-declared-component`,
  `the-policy-is-read-from-a-landed-revision` (it reads the worktree's
  file and is no publish) and Boomdrive's `nix/tests/publish.nix` as its
  form. `nix/tests/default.nix` adds `./policy.nix` to `test`, and
  `nix/moon.yml` adds `/.config/timber.toml` to `test`'s inputs, its
  comment saying that the cases read timber's policy for boom. True when
  `devenv shell -- moon run nix:test` passes,
  `devenv shell -- moon run nix:lint` passes and
  `devenv shell -- treefmt --ci nix/tests/policy.nix nix/tests/default.nix nix/moon.yml`
  passes.

## 2. The words of the tree

- [x] 2.1 `cliff.toml`'s opening comment says that timber's policy,
  `.config/timber.toml`, gives the bump and the prefix of the tag, so
  this file names neither, and keeps the rest of what it says (design
  decision 6). True when `devenv shell -- treefmt --ci cliff.toml`
  passes and `git grep -nF '.config/timber.toml' -- cliff.toml` prints a
  line.
- [x] 2.2 The README's Install section says, in its first paragraph,
  that a landing makes a version of boom where it changes what boom's
  flake builds, or the plugin or the marketplace that a host takes at
  the tag, as `.config/timber.toml` declares. Its table of the
  repository gains a row for `.config/timber.toml`, after the row of
  `cliff.toml`: timber's policy for boom, one component of no output,
  its paths, its prefix `v` and its bump, which `nix:test` holds (design
  decision 6). True when `git grep -nF '.config/timber.toml' -- README.md`
  prints the paragraph's line and the table's row.
- [x] 2.3 `CLAUDE.md`'s sentence on boom's release says that
  `.config/timber.toml` declares boom to timber as one component of no
  output, with the paths that version it, the prefix `v` and its bump,
  naming `a-version-belongs-to-a-declared-component`. Its `check-fast`
  row says that the flake's cases hold timber's policy for boom (design
  decision 6). True when
  `git grep -nF '.config/timber.toml' -- CLAUDE.md` prints the sentence's
  line and `git grep -nF "timber's policy for boom" -- CLAUDE.md` prints
  the row.
