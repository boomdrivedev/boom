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
  alone, and Boom refuses a version that takes a term of another, naming
  that relationship and the term. Where two contexts have more than one
  accepted relationship, each names its terms, and Boom refuses an accept
  that would leave one that names none.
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
- Rule set 12 brings the kind. An older boom's tables stop before an
  entry of rule set 12, and it says that a newer boom judges it.
- Boom pins a set of the schemas that holds version 8 of its store, reads
  `v8.Proposed`, and writes a relationship as one. Its tables stop at a
  `v7.Proposed`, a `v8.Deprecated` and a `v8.RepositorySet`, which it does
  not read yet.

## Capabilities

### New Capabilities

- `context-relationships`: a relationship between two contexts: its form,
  what Boom refuses, its accept, how Boom shows it, finds it and gives it
  to an agent and to a person.

### Modified Capabilities

- `claim-versions`: the kinds of a claim gain `relationship`.
- `ledger-events`: a relationship is a `v8.Proposed`, which the judge
  reads, and the other two events of version 8, and `v7.Proposed`, stop
  the tables.
- `record-log`: the rule set becomes 12, which brings the kind.
- `record-store`: the tables stop before an entry of rule set 13.
- `ledger-examples`: the examples hold a relationship of each form, a
  `v8.Proposed` and rule sets 11 and 12.
- `agent-tools`: the tool `propose` takes the fields of a relationship.
- `repository-rules`: `boom query` gives relationships after contexts.
- `session-context`: the first edit in a context gives its
  relationships.

## Impact

- The pin of `schemas` in `devenv.yaml` and `crates/judge/src/events/`;
  `crates/judge` (`claim.rs`, a new `relationship.rs`, `entry.rs`,
  `judge.rs`, `tables.rs`, `batch_rows.rs`, `page.rs`); `crates/boom`
  (`ledger.rs`, `cli.rs`, `hook.rs`, `search.rs`, `store.rs`,
  `page/claims.rs`);
  `examples/`; `README.md`, `CLAUDE.md` and
  `site/src/content/docs/commands.md`.
- Boomdrive Cloud runs Boom's judge. The tables of a judge of rule set 10
  stop before an entry of rule set 12, of any kind, so the cloud and each
  host take this judge before a boom of rule set 12 writes to a drive that
  they serve.
- The pinned set marks version 8 `beta`, so the bolt lands on main once the
  branch `stable` of `boomdrivedev/schemas` holds the set
  (`each-pin-on-main-is-on-its-dependency-channel`).

Left out, each with the work that holds it:

- **The whole map from the judge, for the page:** the next unit of this
  bolt. Here the judge gives one relationship at a time.
- **A context's responsibility and its words:** the unit after it. A term
  binds a repository or the whole system today, so Boom does not check
  that a term that crosses is a term of the context that defines it.
- **The guide for agents,** the plugin's skills among it: the last unit
  that writes for agents. Here the help of the command and of the tool
  gives the fields.
- **The pin of a stable set:** the last piece of this bolt moves the pin to
  a commit of the branch `stable`.
- **The rest of version 8,** which this Boom refuses by name or stops at:
  - the correlation id of a proposal:
    `boom-records-the-proposing-places-correlation-id`;
  - the kind `example`: `boom-proposes-and-checks-an-example`;
  - a context's testing tier and planning tier:
    `a-context-holds-its-testing-tier-and-its-planning-tier`;
  - a list of superseded claims:
    `boom-supersedes-several-claims-with-one-version`;
  - `v8.RepositorySet`: its team that accepts,
    `a-repository-names-the-team-that-accepts-its-design`, and its library
    of mockups,
    `boom-draws-a-mockup-with-the-library-that-its-repository-sets`.
- **Taking an accepted relationship out of force:** `boom deprecate`, one
  signed act of a person for every kind, a `v8.Deprecated`, planned as a
  piece of its own.
  `boom supersede` takes an invariant, a decision or an assumption alone.
