# Proposal

## Why

An accepted rule that no longer serves can leave force only where another
claim supersedes it. Some rules have nothing that takes their place. The
person decided that a signed act takes them out of force
(`boom-supersede-retires-an-accepted-claim@251c67318837`), and version 8 of
boom's store holds its form, `v8.Deprecated`.

## What Changes

- **`boom deprecate <name>@<version>... --reason <text>`**: a person takes
  one or more accepted claims of any kind out of force with one signed act,
  all of them or none. Each is `deprecated`, a word of
  `the-status-words@dfc7530acf3b`, has no accepted version and binds nothing
  (`only-an-accepted-version-binds-work@bc33c8fea036`).
- **The person reads first** each claim, its statement, the reason and each
  version that still names it. Boom refuses nothing for a narrative, a
  source or a cause that names a claim that leaves. Its link is out of date
  (`a-claims-links-form-a-graph-and-a-link-behind-its-targets-newest-version-is-out-of-date@4f670215f2e9`).
- **A context goes with each relationship and each term that names it**, in
  the same act, since a relationship joins two accepted contexts
  (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind@d73d9582fc87`).
- **`boom show` and `boom page` say who took it out, when and why.**
- **The judge reads `v8.Deprecated`**, within rule set 16. An older boom
  stops at it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `persons-acts`: the act, what the person reads, a context, and who did it.
- `claim-versions`: the status `deprecated`.
- `claim-edges`: a link to a deprecated claim.
- `ledger-events`: the events that stop.
- `ledger-examples`: a deprecation.

## Impact

- `crates/judge` and `crates/boom`. No event, no table and no column changes.
- `examples/deprecations.json`, which `write_examples` makes.
- `README.md`, `CLAUDE.md`, the site's `commands.md`, and the skills
  `proposing-claims` and `using-boom`.
- No host of a drive writes a deprecation before the cloud that keeps the
  drive runs a judge that reads it.

## Left out, and what holds each part

| Part | What holds it |
|---|---|
| An agent's proposal of a deprecation | no form of the set holds it: an agent names the rule and its reason in its words to the person |
| A button for it on `boom page` and on the cloud's page | nothing yet |
| A claim's example, a claim of the kind `example` that names it | the judge reads no claim of that kind |
