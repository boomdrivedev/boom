# Verify

The change at `6429c839` on
`change/booms-page-module-gives-each-level-with-its-claims`, against
`bolt/booms-page-module-gives-each-level-with-its-claims` (`aeab020f`).

**Outcome: archived.** The checks pass, OpenSpec passes, and the work
meets every requirement and scenario of the delta specs.

## The checks

`sluice exec bolt/booms-page-module-gives-each-level-with-its-claims`,
run one time with no command, passed: `passed: 8 tasks (3 replayed)`,
with 5 results recorded under their keys for `6429c83`. These are the
`#check-static` tasks of the projects that the head touches against the
bolt: `boom`, `judge`, `nix` and `root`. cargo-deny gives
`no-license-field` warnings for the `livestore-*` git crates. These are
only warnings, and `boom:lint` says `licenses ok`.

No gate runs a test, and this stage ran no test. The tasks name the
tests that the apply stage ran: `boom:test-files`, `judge:test`,
`judge:test-files` and `root:terms`.

## OpenSpec

- `openspec instructions apply --change booms-page-module-gives-each-level-with-its-claims --json`:
  state `all_done`. All 10 tasks are checked, 3.4 among them.
- `openspec validate booms-page-module-gives-each-level-with-its-claims --strict`:
  `Change 'booms-page-module-gives-each-level-with-its-claims' is valid`.

## The specs against the work

### judge

| Scenario | Where the work proves it |
|---|---|
| Three levels | `tests::judge_levels::three_levels` |
| A registered repository with no claim | `tests::judge_levels::a_registered_repository_with_no_claim` |
| A proposed version apart | `tests::judge_levels::a_proposed_version_apart` |
| No claim of another kind | `tests::judge_levels::no_claim_of_another_kind` |
| An example's levels by the native judge | `tests::examples::the_levels_of_an_example_replayed` |
| A claim that binds two repositories | `tests::judge_levels::a_claim_that_binds_two_repositories`, which also holds that `system` does not give it |
| A context of two repositories | `tests::judge_levels::a_context_of_two_repositories`, which holds that `entries-balance` is at `shop/ledger` and `till/ledger` alone |
| A version of a repository and a context | `tests::judge_levels::a_version_of_a_repository_and_a_context` |
| The whole system as JSON | `tests::judge_levels::the_whole_system_as_json` |
| A context's level as JSON | `tests::judge_levels::a_contexts_level_as_json` |
| A claim that a narrative includes | `tests::judge_levels::a_claim_that_a_narrative_includes` |
| A claim's open notes | `tests::judge_levels::a_claims_open_notes` |
| An example's levels by the WebAssembly judge | the replay of each example in `crates/judge/tests/wasm/examples.test.mjs`, which asks the module for `levels(read)` |
| Levels that the WebAssembly judge does not make | "names the example, levels and the level where a level is not the judge's" in the same file |
| A read that fails | `host::tests::the_levels_where_no_row_is` |

`view::levels` places the claims through `view::claim_levels`, which
`boom page` already uses, with the kinds invariant, decision,
assumption and term (`view::LEVEL_KINDS`). A context's repositories
come from `view::shown`: its accepted version, else its newest. Each
claim of a level gets `narratives` from the book that the table `book`
keeps (`view::kept`), and `open_notes` from `State::open_notes`. The
module's `levels(read)` calls `host::levels` and throws the host's
error as an `Error`.

### ledger-examples

| Scenario | Where the work proves it |
|---|---|
| The examples' folder | `tests::examples::the_examples_folder`, which names `levels` |
| The levels of an example replayed | `tests::examples::the_levels_of_an_example_replayed` |
| Levels that boom does not make | `tests::examples::levels_that_boom_does_not_make` |
| An example with no repository | `tests::examples::an_example_with_no_repository`: `passkeys` gives the one level `system` |
| What the examples' levels hold | `tests::examples::what_the_examples_hold`, through `Levels::not_held` |
| A context's level that no example holds | `tests::examples::a_contexts_level_that_no_example_holds` |
| A claim at two levels that no example holds | `tests::examples::a_claim_at_two_levels_that_no_example_holds` |

Each of the 13 examples gives `levels`. `examples/claims-by-level.json`
gives the levels `system`, `shop`, `shop/billing`, `shop/ledger`,
`till` and `till/ledger`:

- `system`: the invariant `a-store-keeps-one-log`, which the narrative
  `the-shop-end-to-end` includes, and the assumption
  `each-sale-has-one-price`.
- `shop`: the term `basket` and the decision
  `prices-are-shown-with-tax`, with one open note.
- `shop/billing`: `invoices-never-change`.
- `shop/ledger` and `till/ledger`: `entries-balance`.
- `till`: `prices-are-shown-with-tax`, and the proposed
  `a-till-prints-each-receipt`.

`claims` gives `system`, `shop` and `shop/billing`, and `older-forms`
gives `system` and `shop`. The versions of `older-forms` name `shop`,
though no owner registered it, as the judge's requirement says. Each
other example gives `system` alone. The other 12 examples only get new
lines, and no event changes (`events-are-appended-never-changed`).

### The code, the pages and the claim

In `crates/boom/src/tests/examples.rs`, the doc comment of
`PAGES_BODY`, the body of the example `pages`, is directly above
`const PAGES_BODY`. The doc comment of `SHOP_BODY` says only that it is
the body of the narrative of the example `claims-by-level` (task 3.4,
`a-code-comment-says-its-point-or-names-a-claim`).

`README.md` and `CLAUDE.md` say three things: the judge gives each
level with its claims, the module gives them as `levels`, and each
example gives `levels`. The decision of the change,
`booms-judge-crate-gives-each-level-with-the-claims-that-bind-it@73283095dd72`,
is proposed in Boom and waits on a person.

## What fails

Nothing.
