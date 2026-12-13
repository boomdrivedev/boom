# Proposal

## Why

The design book on the drive page lists each level, the whole system,
each repository and each context of a repository. Each level gives its
narratives, then each rule, decision, assumption and term that binds
it, each kind with its count. A context gives its statement, its paths
and its claims (`the-book-is-laid-out-by-part-chapter-and-context`, the
mockups `Main.dc.html` and `Chapter.dc.html` in blueprints at
`design/research/2026-12-12-design-book-mockups/`). The cloud runs
Boom's judge as WebAssembly, and no other language holds a copy of the
judge (`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`).

The judge places each claim at the levels that it binds, in
`view::claim_levels`, and `boom page` draws its claims' views from that
placing. The module gives the narratives of each level, in the book,
but no claim of any other kind at its level. So the cloud can list a
level's claims only with a second copy of the judge's placing.

## What Changes

- The judge crate gives the levels of the store's tables: the whole
  system, then each repository by name, each followed by its contexts
  by name. Each level gives the accepted and the proposed versions of
  each invariant, decision, assumption and term that bind it, placed as
  `view::claim_levels` places them. A context's level gives the context
  at its shown version, with its statement and its accepted globs.
- Each claim of a level gives its name, its kind, its version, its
  statement, the narratives of the design book that include it, and the
  count of its open notes. The page reads its filters In no narrative
  and With notes from them.
- The WebAssembly module exports `levels`, which gives the levels as
  JSON text, read through the host's function, as the machine's judge
  gives them.
- Each example gains `levels`, the levels of its tables, which both
  builds of the judge give. A new example, `claims-by-level`, holds a
  claim at each level: the whole system, two repositories, a context of
  one repository and a context of two, a claim of each of the four
  kinds, a claim that two repositories bind, a proposed version, a claim
  that a narrative includes and a claim with an open note. The other
  examples gain no event, and are written again from the events that
  they hold.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `judge`: the judge gives each level of the store's tables with the
  claims that bind it, in one form for the machine and the module, and
  the module exports it as `levels`.
- `ledger-examples`: each example gives `levels`, and together the
  examples hold each sort of level and each placing of a claim.

## Impact

- Code: `crates/judge/src/view.rs` (the levels and their JSON),
  `crates/judge/src/tables.rs` (the read of the levels' claims and the
  registered repositories), `crates/judge/src/host.rs` and
  `crates/judge/src/wasm.rs` (the module's `levels`), and the module
  docs of `crates/judge/src/lib.rs`.
- Tests: `crates/boom/src/tests/` (a new `judge_levels.rs`, and
  `examples.rs`) and `crates/judge/tests/wasm/examples.test.mjs`.
- Examples: a new `examples/claims-by-level.json`, and every other file of
  `examples/`, written again from its events.
- Pages: `README.md` and `CLAUDE.md`.
- Nothing changes in the log, the schema, the rule set or the tables.
  `boom page` keeps its views, which already draw from
  `view::claim_levels`.
- The cloud's book reads the module's `levels`, beside its `book`. That
  work is boomdrive-cloud's.
