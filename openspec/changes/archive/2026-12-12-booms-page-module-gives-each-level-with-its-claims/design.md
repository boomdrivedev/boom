# Design

## Context

See proposal.md for why. The judge crate already places each claim at
the levels that it binds: `view::claim_levels(state, kinds,
repositories)` gives the whole system, then each repository by name,
each followed by its contexts by name, each with the accepted and the
proposed versions of the kinds asked that bind it. `boom page` draws
its views of the rules, the decisions, the terms and every claim from
that function (`crates/boom/src/page/claims.rs`). The module gives the
design book, whose levels hold narratives alone
(`booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch`).

The design relies on these claims:

- `booms-judge-is-one-crate-that-the-page-runs-as-webassembly`: the
  cloud runs the judge's own code, and holds no copy of it.
- `booms-webassembly-judge-speaks-json-text-to-a-javascript-host`: each
  export reads the tables through the host's function and gives JSON
  text.
- `the-book-is-laid-out-by-part-chapter-and-context` and the mockups
  `Main.dc.html` and `Chapter.dc.html`: each level lists its narratives,
  then each rule, decision, assumption and term, with the counts, the
  filters In no narrative, With notes and Waiting on you, and each
  context with its statement, its paths and its claims.
- `views-computed-from-the-ledger`: each view is computed from the log,
  and no table stores it as the truth.
- `boom-publishes-example-ledgers-that-its-tests-replay` and
  `booms-webassembly-judge-is-held-to-the-examples-by-bun`: both builds
  are held to the examples.
- `events-are-appended-never-changed`: an example's events stay as
  written.

The decision of this change is proposed to Boom as
`booms-judge-crate-gives-each-level-with-the-claims-that-bind-it`.

## Goals / Non-Goals

**Goals:**

- One placing of a claim at its levels, the judge's, for `boom page`,
  the machine and the module.
- Each claim of a level carries what the page's filters need, its
  narratives and its open notes, so the cloud computes none of them.
- The examples hold the levels, so both builds are held to one placing.

**Non-Goals:**

- The narratives of a level. The book gives them, in the outline's
  order, and `levels` gives no narrative.
- A person's view. `levels` takes no person, as the book takes none.
- A change to `boom page`, to a command of `boom`, to the log, the
  schema, the rule set or the tables.
- The cloud's book, which boomdrive-cloud builds on the module's
  `levels`.

## Decisions

### 1. The levels come from `view::claim_levels`, read at the time of the call

`view::levels(state, repositories, book)` calls `claim_levels` with the
kinds invariant, decision, assumption and term, and the repositories
that the table `repositories` registers. It adds what the page needs to
each level and each claim. `view::levels_of(db)` reads the tables and
calls it. `host::levels(db)` gives its JSON text, and the module's
`levels(read)` calls `host::levels`.

- Alternative: a table `levels` that the materializer keeps. Each event
  that changes a claim, a context, a note or the book then changes the
  table, and the table stores a view. `waiting`, `closed` and `unsent`
  are computed from the tables at the time of the call, and `levels`
  follows them.
- Alternative: the cloud places each claim from the table `versions`.
  That is a second copy of the judge's placing, which
  `booms-judge-is-one-crate-that-the-page-runs-as-webassembly` refuses.

### 2. The four kinds, and each context as a level

A level gives the invariants, the decisions, the assumptions and the
terms that bind it. The mockups and
`the-book-is-laid-out-by-part-chapter-and-context` list assumptions and
terms at each level beside the rules and the decisions, and the same
call places them.
A context is a level, under each repository of its accepted globs, and
not a claim of its repository's level. A narrative and an outline are
in no level: the book places a narrative at one level and orders it by
the outline, and `claim_levels` orders by name.

### 3. The form of a level

Each level gives `level`, the id of `ClaimLevel::id`: `system`,
`<repository>` or `<repository>/<context>`. It gives `repository`, or
null for the whole system, and `context`, or null for a level that is
no context. A context gives its `name`, its shown `version` and
`status`, its accepted version where it has one, else its newest
(`view::shown`), its `statement`, and the `globs` of its accepted
version, each `<repository>:<pattern>` as written. `accepted` and
`proposed` keep `claim_levels`' split and order, the claims' names.

Each claim gives `claim`, `kind`, `version` and `statement`, then
`narratives` and `open_notes`:

```json
{
  "level": "shop/billing",
  "repository": "shop",
  "context": {
    "name": "billing",
    "version": "6814419a3b8b",
    "status": "accepted",
    "statement": "Billing issues the invoices.",
    "globs": ["shop:src/billing/**"]
  },
  "accepted": [
    {
      "claim": "invoices-never-change",
      "kind": "invariant",
      "version": "5264c1ae3654",
      "statement": "An invoice never changes once issued.",
      "narratives": [],
      "open_notes": 0
    }
  ],
  "proposed": []
}
```

The cloud counts each kind from `kind`, reads In no narrative from an
empty `narratives` and With notes from `open_notes`, and reads Waiting
on you from the batches that `waiting` gives for the member, by the
`claim` and the `version` of each version of a level's `proposed`.

- Alternative: one list of claims, each with its status. The split
  keeps the judge's own form, and the page lists what the person
  accepted apart from what waits.
- Alternative: a level that takes a person and marks what waits on
  them. `waiting` already judges each batch for a person; a second
  judgment in `levels` is a second copy of it.

### 4. A claim's narratives are the book's

`narratives` names each narrative of the design book whose version
there includes a version of the claim, by name. `levels_of` reads the
book that the table `book` keeps (`view::kept`), and reads each of its
narratives' `includes` from the state. So the narratives of a claim are
those that a reader of the book reads, at the versions shown, and a
narrative whose every version is rejected names none.
`open_notes` is `State::open_notes(name)`, as the book counts a
narrative's notes.

### 5. The read of the tables

`tables::levels_state(db)` reads the claims of the kinds invariant,
decision, assumption, term, context and narrative with their versions,
and every note. It reads no act, approval, change or paragraph, which
`tables::load_state` reads and `levels` does not need. The registered
repositories come from the table `repositories`, by name.

### 6. The examples

`Made` gains `levels`, which `made_of` reads through
`host::levels(db)`; `File` writes it after `book`; `difference` and the
bun test compare it. A new scenario, `claims-by-level`, writes the
example that holds each placing (ledger-examples "The examples hold each
placing of a claim"). The examples that stand gain no event
(`events-are-appended-never-changed`), and `write_examples` writes them
again from their events. `not_held` checks what the examples' levels
hold.

## Risks / Trade-offs

- [The book places the narratives of a context of two repositories in
  Part I (`the-design-book-follows-the-three-binding-levels`), and
  `levels` places the context under each of its repositories, as
  `claim_levels` does for `boom page`.] → The module gives both as the
  judge computes them, and the cloud draws the context's section where
  its own design says. A change of either placing is a change of the
  judge, made once for every page.
- [`levels` reads every claim of four kinds at each call, as `boom
  page` does for each request.] → The read takes no paragraph and no
  act, and the page calls it once for each view of the book.
- [Every example file changes, with `levels` added.] → `write_examples`
  writes them from their events, and the replays of both builds hold
  each file.
