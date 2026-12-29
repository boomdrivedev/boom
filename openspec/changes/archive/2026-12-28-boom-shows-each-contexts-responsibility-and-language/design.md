# Design

## Context

See proposal.md for why. What shapes the approach:

- A term's claim is keyed by its word and its repository, with no
  repository for the whole system. The tables keep that key in the column
  `term`, and a version's content holds the repository. `check_form`
  refuses a context on a term in every rule set.
- The attachment of a proposal, in versions 1, 5 and 8 of the schema,
  holds `repositories` and `contexts` for a claim of any kind.
- An entry is judged by the rule set that it names, and tables stop
  before an entry of a later one
  (`an-entry-is-judged-by-the-rules-it-was-written-under`).
- The first edit's hook gives the accepted terms that bind a context
  among its rules already, though none can bind one yet.
- The page of a context gives its statement, its body, its globs, its
  relationships and the claims that bind it.

## Goals / Non-Goals

**Goals:**

- One form of a context's responsibility and language, computed from the
  tables, that `boom query` and `boom page` share.
- No accepted version changes its force, its fingerprint or its place in
  an answer until a person accepts a version that replaces it.

**Non-Goals:**

- No mark for an aggregate or an event, and no field for a
  responsibility: the claims chose neither.
- No refusal of a new term that binds a repository or the whole system:
  `a-term-binds-one-repository` allows both.
- No check of what a context's statement or body says. The skill asks,
  and a person judges.
- No narrower context that takes paths from a default context
  (`each-repository-has-a-default-context`). A file falls in each context
  whose globs match it, as today, and terms follow that same function.

## Decisions

### 1. Rule set 13 brings a term that binds a context

`RULES` is 13, with the constant `CONTEXT_TERMS` for it. Under an earlier
rule set, a term with a context keeps its refusal, in words that name
rule set 13. The events stay `v1.Proposed` and `v5.Proposed`.

*Not taken:* allowing it in rule set 12. An older boom would count the
entry for nothing where a newer one counts it, and two hosts of a drive
would hold different tables.

### 2. A term's binding is one of three, in one type

`crates/judge/src/claim.rs` holds a `Binding`: the whole system, a
repository, or a context by name. `Claim` holds it in place of its
repository, and `Key` is the name with it. The column `term` holds
nothing for the whole system, the repository's name, or
`context:<name>`. No repository's name can hold a colon, so no two
bindings meet and no table changes its columns. One function writes the
column's text and one reads it.

`Content` gains `context`, the context's name, left out where absent, so
each older version keeps its fingerprint. The name and not the version of
the context is in it, as a binding is the same by name for each other
claim.

*Not taken:* a new column `context` in each table. Every reader that joins
on `name` and `term` would change, and the cloud's page with them.

### 3. What a term may bind

`check_form` counts the bindings of a term. Two contexts or more are
refused with both names and the way out: draw a context for the words
that they share, and bind the term to it. A context with a repository is
refused, as are two repositories. The command and the judge ask the same
function, so an entry of another program is held to the same words.

### 4. A move is a version of the context's term

An amendment that binds a context, whose base is the accepted version of
the word's term of a repository or of the whole system, is a move. It is
a version of the claim (word, context), with its base in the wider claim.

- `check_proposal` finds the base across the terms of the word. It
  refuses a base that is not accepted, a context that has an accepted
  term of the word, and each other change of binding.
- It holds the version to the open notes of the wider term, beside those
  of the context's. `answer_of` finds an answer to a note across the terms
  of its word, so a move that answers a note closes it.
- Later drafts amend the move inside the context's claim. The line of
  bases ends in the wider claim, and one function, `moved_from`, gives
  the version that a draft of the line moves, or none once a version of
  the context's term was accepted.

`check_accept` asks that the moved version still stands, and
`check_accepts` that the context is accepted, before it or with it, as it
does for a relationship, and that no other version of the accept takes
the place of the moved one. `apply_accept` takes the moved version out of
force as it does the claim that a version supersedes. The check runs
before the key signs, through `check_accepted`, which gives a batch its
command too.

*Not taken:* one claim whose binding changes. The claim's key would
change in the middle of its versions, and each table keyed by it with it.
*Not taken:* a move of a draft. Nothing is in force to retire: the author
withdraws the draft and proposes the term for its context.

### 5. The narrowest term stands where a file is named

One function takes the accepted terms and the contexts of a file, and
gives the terms that stand: for each word, those of the file's contexts,
else that of the repository, else that of the whole system. `boom query
--path`, `boom terms check`, its form `--hook` and `boom hook
pre-tool-use` call it. For several paths, `boom query` gives each term
that stands for one of them.

With no file, a context's term hides nothing. `boom rules`, `boom query
--repository` and `boom search` serve the whole repository, where the
wider term still stands outside that context. A term that binds only a
context is in no count of `boom rules`, whose text gives a context's
invariants alone
(`boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with`).

`boom terms check` reads each file's path from the root of its
repository, as the hook does, and a file in no repository falls in no
context. It drops an old word that is itself a term of a context of the
file: a context's own word is right in its own files.

### 6. One form of a context for its readers

`crates/judge` gives a context's language from the state: each accepted
term that binds it, by name. `boom query` writes it as `language` in the
context's object, with the body's text as `body_text`, and in words sets
both in under the context's line. `boom page` writes the same as three
headings: "What it is responsible for", "What it offers and leaves" and
"Its language". The list of claims that bind the context leaves the terms
out, since they are above it.

The format stays `boom-query/3`: fields are added, and no field changes
its meaning. `claims` keeps its rule that it holds no claim that binds
only contexts where no path is given, and `language` is where such a
term is given.

The module's levels place an accepted term at its context's level
already, with its meaning, so the cloud's page needs no new function.

The rows of the context map need no new code. A context's row counts
each accepted claim that binds the context, by its key and its version,
so a term of a context counts there, and the accept of a move changes the
rows of both the repository and the context.

*Not taken:* the body parsed into what is offered and what is left. No
claim fixes headings for the two, and a body with others would lose
words.

### 7. Where a word names several terms

`boom show <word>` gives the term of the whole system, then of each
repository, then of each context. One of them alone is
`boom show <word>@<version>`. `--term <term>=<context>` of a relationship
takes the context's own term first. A word crosses between two contexts
in one relationship alone, whichever term of the word it names, as the
judge holds it now.

### 8. What the skill asks

`proposing-claims` asks three questions of an agent that proposes a
context or a new version of one: what is it responsible for, in one line
in the words of its language; what does it offer its neighbours; what
does it leave to them. It gives the body as the two lists "It offers its
neighbours" and "It leaves to them", which the contexts that wait in Boom
use. It draws a context where a responsibility differs from the rest of
the repository, or where its rules differ. It binds a term to the context
that defines it, names aggregates and events as terms, and draws a
context for words that several share.

## Risks / Trade-offs

- [A host with an older boom stops its tables at the first entry that
  this one writes] → its answers say that a newer boom reads the entry.
  Each host and the cloud take this boom before anyone writes with it.
- [A term moved to a context leaves `boom rules`, so an agent that only
  holds that text does not hold the word] → the first edit in the context
  gives it, as do `boom query` and the page of the context.
- [`boom query` grows by the body of each context] → a context's body is
  short, and design and planning read the whole map
  (`design-and-planning-read-the-whole-context-map`).
- [A repository's default context matches each of its files, so a word of
  it and of a narrower context both stand for a file] → both are given,
  each with its context.

## Migration Plan

1. The change lands, and timber publishes it.
2. Each host of a drive runs it, and the cloud takes its module. No table
   is migrated: each store's tables are built again by the new judge.
3. Agents propose moves of the accepted terms, and a person accepts them.

To go back before an entry of rule set 13 is written, a host runs the
boom before. After one is written, an older boom stops its tables there.
