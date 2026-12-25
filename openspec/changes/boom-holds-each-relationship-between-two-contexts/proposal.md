# Proposal

## Why

Boom holds contexts, each with the paths that it owns, and nothing of
how two contexts relate. So the context map has no lines, no agent
learns from Boom whose model it takes, and a rule about another
context's data has no relationship to name as its source
(`a-rule-about-another-contexts-data-binds-the-context-that-keeps-it`).
A relationship is a claim of its own kind
(`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`), and
version 8 of Boom's store, which Boomdrive Cloud defines, holds its
form.

## What Changes

- `boom propose relationship <name> "<why>"` proposes how two contexts
  relate. `--pattern` names one of seven patterns of domain-driven
  design. A partnership or a shared kernel joins two equals,
  `--between <context> --between <context>`. Each other pattern names
  `--upstream <context>` and `--downstream <context>`, each side with its
  roles. `--source` names the claims that hold the relationship, and
  `--term <term>=<context>` each term that crosses it, with the context
  that defines it.
- A relationship binds the repositories of its two contexts.
- Boom refuses a relationship whose contexts are not two contexts of the
  store, and a person's accept of one whose contexts are not both
  accepted, before it or with it.
- A relationship is about one model that crosses, and two contexts may
  share several. Between two contexts, a term crosses in one relationship
  alone, and where they have more than one, each names its terms. Boom
  refuses a version that breaks this, and names the relationship and the
  term, or the relationship that has to name its terms.
- `boom show` gives a relationship in one line, with its two sides, its
  pattern, its roles and the terms that cross it, and marks a context or
  a term of it out of date. `boom show <context>` gives the context's
  relationships. `boom query` and `boom search` find a relationship as
  they find any claim. `boom rules` does not change: a relationship is
  no rule.
- An agent's first edit in a context gives the relationships of that
  context beside its rules. `boom mcp`'s tool `propose` takes a
  relationship.
- `boom page` gives a relationship on its page and in the claims view,
  so a person reads what the accept takes.
- Rule set 11 brings the kind. An older boom says that a newer boom
  judges an entry of rule set 11.
- Boom reads version 8 of its store and writes a relationship as a
  `v8.Proposed`. It opens no store speaking version 8, so no store of a
  drive takes a relationship until a stable set of the schemas holds that
  version.

## Capabilities

### New Capabilities

- `context-relationships`: a relationship between two contexts: its form,
  what Boom refuses, its accept, how Boom shows it, finds it and gives it
  to an agent and to a person.

### Modified Capabilities

- `claim-versions`: the kinds of a claim gain `relationship`.
- `ledger-events`: the schema gains version 8, held and read and not
  spoken; a relationship is a `v8.Proposed`; the judge classes the two
  events of version 8.
- `record-log`: the rule set becomes 11, which brings the kind.
- `ledger-examples`: the examples hold a relationship of each form, each
  event of version 8 and rule set 11.
- `agent-tools`: the tool `propose` takes the fields of a relationship.
- `repository-rules`: `boom query` gives relationships after contexts.
- `session-context`: the first edit in a context gives its
  relationships.

## Impact

- `schema/v8/` and `crates/judge/src/events/`; `crates/judge`
  (`claim.rs`, a new `relationship.rs`, `entry.rs`, `judge.rs`,
  `tables.rs`, `page.rs`, `view.rs`); `crates/boom` (`ledger.rs`,
  `cli.rs`, `hook.rs`, `mcp.rs`, `store.rs`, `page/claims.rs`);
  `examples/`; `README.md`, `CLAUDE.md` and
  `site/src/content/docs/commands.md`.
- Boomdrive Cloud runs Boom's judge. A judge of rule set 10 counts no
  entry of rule set 11, of any kind, so the cloud takes this judge before
  a boom of rule set 11 writes to a drive that the cloud serves.

Left out, each with the work that holds it:

- **The whole map from the judge, for the page:** the next unit of this
  bolt. Here the judge gives one relationship at a time.
- **A context's responsibility and its words:** the unit after it. A term
  binds a repository or the whole system today, so Boom does not check
  that a term that crosses is a term of the context that defines it.
- **The guide for agents,** the plugin's skills among it: the last unit
  that writes for agents. Here the help of the command and of the tool
  gives the fields.
- **Speaking version 8:** the last piece of this bolt moves the pin to a
  stable set that holds the version, and Boom then speaks it.
- **The end of Boom's own `schema/`:** the unit
  `boom-builds-its-store-from-the-pinned-stable-set`.
- **The rest of version 8,** which this Boom refuses or does not read:
  - the correlation id of a proposal:
    `boom-records-the-proposing-places-correlation-id`;
  - the kind `example`: `boom-proposes-and-checks-an-example`;
  - a context's risk tier and planning level:
    `a-context-holds-its-risk-tier-and-its-planning-level`;
  - `v8.RepositorySet`: its team that accepts,
    `a-repository-names-the-team-that-accepts-its-design`, and its library
    of mockups,
    `boom-draws-a-mockup-with-the-library-that-its-repository-sets`.
- **Taking an accepted relationship out of force:** `boom deprecate`, one
  signed act of a person for every kind, planned as a piece of its own.
  `boom supersede` takes an invariant, a decision or an assumption alone.
