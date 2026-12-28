# Design

## Context

See proposal.md for why. What shapes the approach:

- Every copy of a store makes its tables with one function, `ledger::materialize`. It reads the tables as they were before the event, through the host's `Db`, and gives statements that the host runs in order after it returns. So a statement of an event sees the rows that the statements before it wrote.
- An accepted version changes only by a counted accept, of the claim's own version or of one that supersedes it. `tables::Was::stands_otherwise` finds each claim whose accepted version an event changed, and `State` holds each such claim whole.
- `edges` holds each `source`, `includes`, `relates` and `crosses` of a version, indexed by `target_name`. `bindings` holds the contexts of a version, indexed by `context`.
- The table `book` is written whole after each event that changes it. The batches are written in part (`crates/judge/src/batch_rows.rs`), because a first visit folds the whole log and may not get slower.

On one working store of some 10,000 entries: 463 accepts among 8,950 proposals, 17 contexts of which 4 are accepted, 145 accepted narratives with 2,984 includes, and 74 accepted versions that bind a context. So few events change the map, and a map written whole at each of them would walk every include each time.

## Goals / Non-Goals

**Goals:**

- A page draws the Map, its side panel and a selected line's panel with SQL that filters, joins and orders, and no judge.
- The cost of an event's map follows what the event changed.
- One test holds the rows to the judge's own answer after every event.
- Another change writes the tables of the book. The two share no table, and either can land first.

**Non-Goals:**

- The Map view, its layout, its cursor and its overlays, which are the page's. The rows are facts, in an order that is the same for the same claims. The rows of `map_narratives` and `map_terms` carry what the overlays of a narrative's path and of the terms need. The work in flight comes from the Board, and each context's test policy from claims that Boom does not read yet.
- A map in `boom page` or in a command, and the brief of a design or planning launch.
- What waits: the map holds accepted versions alone.

## Decisions

### 1. The map is rows, and no function of the module

The module gives `levels` and `book` as JSON computed at the read. The map does not follow them. `a-stores-materializers-write-what-a-view-reads` binds boom and names a view that calls the judge at each read as what breaks it. The page queries the tables, and SQL that joins and counts rows is allowed.

Alternatives: an export `map` beside `levels`, which that rule refuses; and SQL in the page over `versions`, `edges` and `bindings`, which would put what crosses a context, and the reading of a relationship's JSON, in the page's code (`a-rule-two-tools-apply-has-one-owner`).

### 2. Six tables, in both builds

`TABLES` gains, after `closed_batches`:

| Table | Key | Other columns |
|---|---|---|
| `map_repositories` | `repository` | `invariants`, `decisions`, `assumptions`, `terms` |
| `map_contexts` | `context` | `version`, `statement`, `repositories`, `invariants`, `decisions`, `assumptions`, `terms` |
| `map_relationships` | `relationship` | `version`, `statement`, `pattern`, `words`, `line`, `first_context`, `second_context`, `equals`, `first_roles`, `second_roles` |
| `map_claims` | `relationship`, `position` | `claim`, `version`, `kind`, `statement`, `in_narrative` |
| `map_terms` | `relationship`, `position` | `term`, `version`, `statement`, `context` |
| `map_narratives` | `crossed`, `narrative` | `kind`, `version`, `title` |

- `repositories`, `first_roles` and `second_roles` are JSON lists, as `repositories` is in `versions`.
- `first_context` and `second_context` are names with no version. The map draws a context one time, at its accepted version, while a relationship may have meant an older one. With `equals` 0 the first is upstream, the one that serves, and the second relies on it. Two equals keep the order of their version, by name. Each of the two columns has an index, so a context's neighbours are one query.
- `line` is `Relationship::line`, and `words` is `Pattern::words`, so no word of either is written again.
- `crossed` is the name of a context or of a relationship, and `kind` says which. Two claims that are no terms never share a name, so the name is key enough. `map_narratives` and `map_claims` have an index, on `narrative` and on `claim`.
- A statement is one line, which the judge holds each to, so the row's `statement` is the line that a box shows.
- Each key is made of names, and a `position` is a place within one version. So a read by key has one order, whatever order the claims came in.
- A page finds a context's paths in `paths`, by the context and its version, the claims that bind it in `bindings`, a source or a term that is out of date by a join with `claims`, and the book's order of narratives by a join with `book`.

**What is this change's, and what the book's.** The tables of the book, `levels`, `level_claims`, `page_paragraphs`, `page_claims` and `page_notes`, are another change's, and this one writes none of them. The six tables above are this change's. Where both hold one thing they use one word: `repository`, `context` and a claim's `version`. `map_repositories` gives a row to the same repositories as `levels` does, so the page's cursor finds a repository in both views. It adds the counts of a box. A count can be read from `level_claims` joined with `versions`, and the map keeps its own, since it draws every box at one time from one row each, and needs no table that has not landed. `map_contexts` differs from the contexts of `levels`: `levels` shows a context's newest version where none is accepted, and the map holds accepted contexts alone.

### 3. What crosses, and what counts

The claims say that the Map gives each context "its counts" and "the narratives that cross it", and define neither. This change defines both, from the mockups `Map.dc.html` and `Edge.dc.html`:

- **Counts.** The accepted claims that bind the context, by kind: the claims that the level of the context gives in `levels`, counted one time for a context of several repositories. The judge refuses a term that binds a context, so `terms` of a context stays 0 until a rule set takes one, as `a-term-binds-one-repository` says that it binds; the column then counts it with no change of the tables. A claim that binds only a repository counts at the repository's row and for no context, the repository's default context among them, since `levels` places it at the repository.
- **A narrative crosses a context** where it binds the context, or includes the context, a relationship of the context, or a claim that binds it.
- **A narrative crosses a relationship** where it includes the relationship or a claim that the relationship names as a source. A narrative that only includes both contexts does not cross the line between them: nothing in it is about how they relate.
- **A claim is named through the version that names it.** Two repositories can each have a term of one name, so an `includes` or a `source` finds its claim by the name and the version in `versions`, which gives the claim's repository, and then by both in `claims` and `bindings`.
- **Accepted narratives alone.** `levels` reads the narratives of the design book, which shows a proposed narrative where none is accepted. The map draws what a person accepted. It also makes each accept, and no proposal, an event of the map.
- **The claims behind a relationship are its sources**, and no claim that merely binds both contexts, which the mockup's text says and the later invariant refuses (`an-edge-of-the-map-opens-the-relationship-and-the-claims-behind-it`: "a panel that lists a claim that the relationship does not name" breaks it).

### 4. An event writes the parts that it changed

`map_rows.rs` runs in `materialize_entry` after `write_touched`. It takes the claims of the state that `stands_otherwise` names, and writes only what these steps name:

1. **Repositories.** For a registration, and for each repository that a proposed version binds, one read says whether its row is there, and a row with each count 0 is written where it is not. For each changed claim of the four kinds, the counts of each repository that it left or joined move by one. The accepted version before and after are both in the state, so no claim is counted again: `versions` has no index by repository, and a count would walk every claim at each accept.
2. **Contexts.** For each changed context, its row is written from the state.
3. **Relationships.** For each changed relationship, its rows of `map_relationships`, `map_claims` and `map_terms` are deleted, and written again where it stands: the first and the context of each term from the state, the statements by `INSERT ... SELECT` from `edges`, `versions` and `claims`.
4. **Counts.** For each changed context, and each context that a changed claim bound or binds, one `UPDATE` counts the rows of `bindings` joined with the accepted versions of `claims`.
5. **Narratives.** The narratives to write again are the changed ones, and those that one read of `edges` gives: accepted narratives that include a changed claim that binds or bound a context, a changed relationship or a source of its version before or after, or a context accepted for the first time or a claim that binds it, and, from a read of `bindings`, accepted narratives that themselves bind such a context. For each, its rows are deleted and one `INSERT ... SELECT` of a `UNION` writes them from its includes and its bindings.
6. **In a narrative.** Where a narrative or a relationship changed, one `UPDATE` sets `in_narrative` of `map_claims`.

The statements that count and join run after the event's own rows, so they need no copy of the event laid over the tables, as `book_state` does. The judge is handed only the names of step 5 and whether a repository has a row. The accepted version before an event is in `before`, and what it bound or named is in the claim's versions, which the state holds whole.

The host needs nothing new: LiveStore reads the tables that a statement touches from the statement itself, and counts a table that an `INSERT ... SELECT` reads as touched. An accept writes those tables already, so no query runs again that would not have.

Alternatives: the map written whole at each such event, as `book` is, which walks each include of each accepted narrative at each accept; an `INSERT OR IGNORE` of each repository at each proposal, which would have a page read the map again at every proposal; and rows computed in Rust from a state laid over the tables, which reads the same rows into the judge first.

### 5. The rows are held to the judge's own answer

`view::map(state, repositories)` is the judge's own answer: the six tables' rows computed from a whole `State`, as `view::book` computes the book, with no SQL. Its counts come from `claim_levels`, which the levels of `boom page` and of the module come from, so the map and the book count alike. The module does not export it, and no command calls it. `support::held_to_the_map` of boom's tests compares it with the tables, naming the table and the event. A log written by hand and the logs of `tests::ledger`'s generator are compared after each event (`a-rule-over-every-input-is-one-property-test`). The generator gains invariants that bind a context, relationships with a source, and narratives that include a context, a relationship or such an invariant, within the acts that it makes today.

### 6. The example

A new scenario `context-map` makes `examples/context-map.json`. The examples that stand gain no event (`events-are-appended-never-changed`), and `write_examples` writes their tables again. No other example gains a field, since the map is among `tables`, which both builds are held to already.

## Claims this design relies on

- `a-relationship-between-two-contexts-is-a-claim-of-its-own-kind@d73d9582fc87`: two contexts can have several relationships, and the map gives a row for each.
- `the-context-map-is-a-second-view-of-the-book@006448f86ee1`, `a-context-shows-its-place-on-the-map-from-the-pages@eeac187fa1d0`, `an-edge-of-the-map-opens-the-relationship-and-the-claims-behind-it@3fe7bb95ce9d`, and the narrative `the-context-map-and-how-design-and-planning-reason-across-it@f47a05cb95b9`.
- `a-stores-materializers-write-what-a-view-reads@1ae076e20c17` and `booms-judge-is-one-crate-that-the-page-runs-as-webassembly@ffba457dd6e9`: decisions 1 and 2.
- `views-computed-from-the-ledger@a2e6d27d4f28`: the rows are made from the log and built again from it, and no command reads them.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them`: a page never reads a copy that a build with no map filled.
- `boom-publishes-example-ledgers-that-its-tests-replay` and `booms-webassembly-judge-is-held-to-the-examples-by-bun`: decision 6.

This design makes no rule that guides other work, so it proposes no claim. A table is no rule of the judge: no entry is judged otherwise, and no rule set is added.

## Risks / Trade-offs

- [The rows that an event writes drift from the map of the whole store] → decision 5 compares them after each event of every test log.
- [A context that many claims bind makes each count walk them all] → the count walks one context's rows of an index, and only at an accept that changes that context.
- [An accept of many narratives writes the rows of each] → at most their contexts and relationships, and one accept is one event.
- [A default context counts none of its repository's claims, and may look empty] → the repository's own row counts them, and the page can show that count on the repository's frame. A claim counts for the context once a version binds it (`a-contexts-language-is-the-terms-that-bind-it`).

- [A repository's count moves by one and is never counted anew, so one missed move stays wrong] → the comparison after every event, and `boom verify`, which holds each table to a replay.

## Migration Plan

A change of the tables' shape names another state file, so each copy builds its tables again from its log one time: on the machine at the first command, and on a page at its first visit with the new module. No event is written and no store version changes. Going back to the version before builds them again once more.
