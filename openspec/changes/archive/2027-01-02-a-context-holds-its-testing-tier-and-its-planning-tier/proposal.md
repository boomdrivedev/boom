# Proposal

## Why

What a mistake costs in a context, and how well the claims cover it, are
two facts that a person knows. Boom has no place for either, so no gate and
no planner can read them. The accepted claims give each context two tiers of
its own, and version 8 of boom's store holds both
(`a-context-can-hold-its-own-planning-level@2749bbd6d2b1`,
`a-tier-changes-in-boom-for-a-context-and-in-the-file-for-a-path@39911b6d589c`,
`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts@b39d4c420a65`).

## What Changes

- **`boom propose context` takes `--testing-tier` and `--planning-tier`.** A
  version gives its testing tier, `low`, `standard` or `critical`, its
  planning tier, `none`, `auto` or `manual`, both or neither. The tool
  `propose` of `boom mcp` takes them too.
- **Neither tier gives the other, and only a person's accept changes
  either.** A version that names no tier gives none, also where the version
  that it amends gave one.
- **`boom show`, `boom query` and the context's page give both tiers**, and
  say "the policy file's" where the context gives none, so that no reader
  takes it for the planning tier `none`.
- **Before the accept, the page says which paths get a lighter tier.** The
  page of a waiting version of a context names each glob whose paths can get
  a lighter tier by it, with the tier before and after. The view "Waiting on
  you" says the same beside the batch's Accept, and so does the page of a
  waiting narrative that includes the version.
- **Boom refuses either tier on a claim of any other kind.**
- **Rule set 16.** A version of a context that gives a tier is a
  `v8.Proposed` of rule set 16. Each older entry keeps its form, its
  fingerprint and its judgment.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `context-claims`: a context's two tiers, their refusal on another kind,
  their accept, where boom gives them, and what the page says before the
  accept.
- `judge`: the page of a context's version gives its tiers and the globs
  whose paths can get a lighter one.
- `ledger-events`: the event of a version that gives a tier.
- `record-log` and `record-store`: rule set 16.
- `ledger-examples`: contexts with tiers.
- `agent-tools`: `propose` takes `testing_tier` and `planning_tier`.

## Impact

- `crates/judge`: a new module `tier.rs`, and `claim.rs`, `entry.rs`,
  `judge.rs`, `tables.rs` and `page.rs`. No table changes its columns.
- `crates/boom`: `store.rs`, `cli.rs`, `page.rs`, `page/claims.rs` and
  `page/waiting.rs`.
- `examples/`, with one new example, and `answers/`.
- `README.md`, `CLAUDE.md`, the site's `commands.md`, and the plugin's skill
  `proposing-claims`.
- The JSON formats of `boom show` and `boom query` gain fields and keep
  their numbers.

## Left out, and what holds each part

| Part | What holds it |
|---|---|
| The tiers that the repository's policy file gives, and the tier of each path from the file and its contexts together | `a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`, for the piece in which Boom reads the policy file |
| The tiers of a file before an agent's first edit | `the-first-edit-gives-the-files-tier-its-tests-and-the-commands` |
| The tiers on the context map | `the-context-map-shows-each-contexts-test-policy-as-an-overlay` |
| A list of superseded claims in version 8 | `boom-supersedes-several-claims-with-one-version` |
