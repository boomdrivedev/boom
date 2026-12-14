# Verify

The verify stage of `boom-declares-what-timber-releases`, on
`change/boom-declares-what-timber-releases` at `f02500d4`, cut from
`bolt/boom-publishes-through-timbers-action` at `435b7e0a`.

The work holds: the checks pass, every task is done, the change is
valid, and the work meets each requirement and scenario of its spec.

## The checks

`sluice exec bolt/boom-publishes-through-timbers-action`, once, with no
command: the checks that the head's changes affect since `435b7e0`.
It passed, 3 tasks:

| task | outcome |
|---|---|
| `nix:lint` | passed |
| `nix:typecheck` | passed, `nix: typecheck: every case holds` |
| `root:format` | passed, 299 files formatted, 0 changed |

sluice recorded the 3 results under their keys for `f02500d`. The checks
are the gate's, `#check-static`; `nix:test`, which runs
`nix/tests/policy.nix`, is `check-fast` and no gate runs it, so this
stage read its cases against the spec rather than run a layer of its own.

## OpenSpec

- `openspec instructions apply --change boom-declares-what-timber-releases --json`:
  `state: all_done`, tasks 1.1, 1.2, 2.1, 2.2 and 2.3 each `done: true`.
- `openspec validate boom-declares-what-timber-releases --strict`:
  `Change 'boom-declares-what-timber-releases' is valid`.

## The spec `versioning`

### timber's policy declares boom as one component of no output

`.config/timber.toml` declares one `[[component]]`, `name = "boom"`,
`outputs = []`, no `projections`, `prefix = "v"`, and no
`[build.outputs]`.

- The component as it lands: the case "The policy has no finding" is
  `findings` of the tree's policy, which gives a line for each of these
  keys where it breaks.
- A policy that is not one component of no output: the cases "A second
  component", "A component named cli", "A component with an output", "A
  component with another prefix" and "A task that builds an output"
  each break a copy of the tree's policy as the scenario says and fail
  where no line names `[[component]]` with the component's name and the
  key, or `[build.outputs]`. `findings` gives those lines: for a second
  component, `[[component]] judge: name is "judge", not "boom"`; for a
  component named `cli`, its one component stands for boom, so its
  outputs, prefix and paths are still read.

### The component's paths are what a host takes of boom at its tag

The paths are the ten of design decision 2, in its order. boom's flake
reads `.prototools`, `Cargo.lock`, `nix/packages/*.nix`,
`nix/modules/boom.nix` with `nix/modules/plugin-dirs.sh`,
`plugins/claude-code` and `self` for the crates and the schema, each
under a path.

- The files that a version is made from: `madeFrom` is the scenario's
  thirteen files, each present in the tree, and `findings` gives a line
  for each one under no path.
- The files that no host takes: `noHost` is the scenario's nine files,
  and `findings` gives a line for each one under a path.
- A path matches as timber matches it: `regexOf` reads `**` and `*` as
  `.*`, `?` as `.`, and escapes each other character, and
  `builtins.match` matches the whole file name.
- Paths that leave out what a version is made from: the cases "Paths
  with no crates", "Paths with no schema", "Paths with no plugins" and
  "Paths with every file" fail where no line names `[[component]]`,
  `paths` and each file that the break moves to the wrong side.

### timber's policy gives boom's bump

`[version]` gives `features_always_bump_minor = true` and
`breaking_always_bump_major = false`, and no other key.

- The bump as it lands: `findings` of the tree's policy gives a line for
  either key that is not so.
- Another bump: the cases "No bump", "A breaking change that makes
  1.0.0" and "A feature that bumps the patch" fail where no line names
  `[version]` and the key.

## The tasks' words

- 1.1: the policy's comments name
  `the-policy-is-read-from-a-landed-revision`,
  `no-file-of-a-tree-carries-a-version`,
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`,
  `mains-ci-job-runs-timber-follow-after-its-publish`,
  `the-flakes-set-is-each-tool-at-a-release-tag` and
  `plugins-come-from-the-tools-flake`, say why the component packs no
  output, why its paths and its prefix are those, what the bump is, and
  that the signer, the acceptance and the installations come with
  main's job.
- 1.2: `nix/tests/policy.nix` names
  `a-version-belongs-to-a-declared-component`,
  `the-policy-is-read-from-a-landed-revision` and Boomdrive's
  `nix/tests/publish.nix`; `nix/tests/default.nix` adds `./policy.nix`
  to `test`, and `nix/moon.yml` adds `/.config/timber.toml` to `test`'s
  inputs with its comment.
- 2.1: `cliff.toml`'s opening comment names `.config/timber.toml` as
  what gives the bump and the prefix, and keeps the rest.
- 2.2: the README's Install section's first paragraph and its table's
  row after `cliff.toml` name `.config/timber.toml`.
- 2.3: `CLAUDE.md`'s sentence on boom's release names
  `.config/timber.toml` and `a-version-belongs-to-a-declared-component`,
  and its `check-fast` row says "timber's policy for boom".

## The claim

Design decision 7's claim,
`boom-is-one-timber-component-over-what-a-host-takes-at-its-tag@b7a6b8e49366`,
is in Boom, proposed, and waits for a person's accept.
