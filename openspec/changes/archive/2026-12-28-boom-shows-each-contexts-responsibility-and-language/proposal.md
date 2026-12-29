# Proposal

## Why

An agent that designs reasons over what each context is responsible for
and in which words, and Boom gives it neither in one place: a context's
body is a command to run, and a term binds a repository or the whole
system and never a context. A context's statement says what it is
responsible for, and its body what it offers its neighbours and leaves
to them (`a-context-states-what-it-is-responsible-for`), and its
language is the terms that bind it
(`a-contexts-language-is-the-terms-that-bind-it`).

## What Changes

- `boom propose term <word> <meaning> --context <name>` binds a term to
  the one context that defines it. One word can have a term in each of
  several contexts. An aggregate or an event is a term, with no mark.
- Boom refuses a version of a term that binds two contexts. It names both
  and says to draw a context for the words that they share.
- An amendment moves an accepted term from a repository or the whole
  system to one context. A person's accept of it takes the wider term
  out of force.
- Each accepted term already in the log stays accepted, shown and given,
  with its fingerprint. A new version of it may still bind its
  repository or the whole system.
- For a file, the narrowest term of a word stands: a context's, then the
  repository's, then the whole system's. `boom query --path`, the first
  edit's hook and `boom terms check` follow it.
- `boom query` gives each context whole: its responsibility, what it
  offers and leaves, and its language.
- The page of a context gives the same three parts.
- The skill `proposing-claims` asks what a context is responsible for,
  what it offers and what it leaves, for a first version of a context
  and for each new one, and says how a term binds its context.
- Boom writes rule set 13. A boom that knows rule set 12 at most stops
  its tables at the first entry of it, as at each rule set before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `term-claims`: a term binds one context, one repository or the whole
  system, moves to a context, and the narrowest stands for a file.
- `claim-versions`: a term's context is part of its content, by name, and
  `boom show` gives a word's term of each context.
- `context-claims`: a term binds a context, and the page of a context
  gives its responsibility and its language.
- `repository-rules`: `boom query` gives each context whole.
- `session-context`: the first edit in a context gives its terms.
- `term-check`: the check of a file reads the terms of its contexts.
- `context-relationships`: a term that crosses is the defining context's
  own, where it has one.
- `context-map`: a context's row counts the terms that bind it.
- `record-log`: rule set 13.
- `record-store`: the rule set that this boom does not know is 14.
- `ledger-examples`: the examples hold rule set 13 and terms of contexts.

## Impact

- `crates/judge`: the rule set, a term's binding, its key and its
  fingerprint, the checks of a proposal and of an accept, the tables and
  the batches that wait. The module for the cloud is built from it.
- `crates/boom`: `propose`, `show`, `query`, `search`, `terms check`, the
  hooks, the resolving of a relationship's terms and `boom page`.
- `plugins/claude-code`: the skills `proposing-claims` and `using-boom`.
- `examples/`, `README.md`, `CLAUDE.md` and the site's page of commands.
- No schema moves: the published events let any claim bind a context.
- Each host of a drive, and the cloud, takes this boom before anyone
  writes to the drive with it.

What the skill asks is in the tasks and in no requirement, since no task
reads the words of a skill.

Left out, each with who holds it:

- New versions of the accepted contexts, whose statements say their
  responsibility: contexts of each repository wait in Boom on a person
  already.
- Moving each accepted term to its context: claims that agents propose
  and a person accepts, once this boom runs on each host.
