# Verify

The change at `e64d2aae` on
`change/booms-page-module-gives-each-level-with-its-claims`, against
`bolt/booms-page-module-gives-each-level-with-its-claims` (`aeab020f`).

**Outcome: not archived.** The checks pass, OpenSpec passes, and every
requirement and scenario of the delta specs is met. One comment that
this change moved breaks
`a-code-comment-says-its-point-or-names-a-claim`, and the change goes
back to its apply stage to fix it.

## The checks

`sluice exec bolt/booms-page-module-gives-each-level-with-its-claims`,
run one time with no command, passed: 8 tasks, recorded under their
keys for `e64d2aa`. These are the `#check-static` tasks of the projects
that the head touches: `boom:format`, `boom:lint`, `boom:typecheck`,
`judge:format`, `judge:lint`, `judge:typecheck`, `nix:typecheck` and
`root:format`. cargo-deny's `no-license-field` warnings on the
`livestore-*` git crates are warnings only, and each lint says
`licenses ok`.

No gate runs a test. moon's last runs in this place, from the apply
stage, show `boom:test-files`, `judge:test`, `judge:test-files` and
`root:terms` each exited 0. This stage ran no test.

## OpenSpec

- `openspec instructions apply --change booms-page-module-gives-each-level-with-its-claims --json`:
  state `all_done`. All 9 tasks are checked.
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
| A context of two repositories | `tests::judge_levels::a_context_of_two_repositories` |
| A version of a repository and a context | `tests::judge_levels::a_version_of_a_repository_and_a_context` |
| The whole system as JSON | `tests::judge_levels::the_whole_system_as_json` |
| A context's level as JSON | `tests::judge_levels::a_contexts_level_as_json` |
| A claim that a narrative includes | `tests::judge_levels::a_claim_that_a_narrative_includes` |
| A claim's open notes | `tests::judge_levels::a_claims_open_notes` |
| An example's levels by the WebAssembly judge | the replay of each example in `crates/judge/tests/wasm/examples.test.mjs` |
| Levels that the WebAssembly judge does not make | "names the example, levels and the level where a level is not the judge's" in the same file |
| A read that fails | `host::tests::the_levels_where_no_row_is` |

`view::levels` places the claims through `view::claim_levels`, which
`boom page` already uses, with the kinds invariant, decision,
assumption and term (`view::LEVEL_KINDS`). A context's repositories
come from `view::shown`: its accepted version, else its newest. The
claims of a level give `narratives` from the book that the table `book`
keeps (`view::kept`), and `open_notes` from `State::open_notes`. The
module's `levels(read)` calls `host::levels`. No test holds a context
with no accepted version. The tasks ask for none, and the placing in
`claim_levels` is older than this change.

### ledger-examples

| Scenario | Where the work proves it |
|---|---|
| The examples' folder | `tests::examples::the_examples_folder`, which now names `levels` and needs it to be an array |
| The levels of an example replayed | `tests::examples::the_levels_of_an_example_replayed` |
| Levels that boom does not make | `tests::examples::levels_that_boom_does_not_make` |
| An example with no repository | `tests::examples::an_example_with_no_repository` (`passkeys`, one level `system`) |
| What the examples' levels hold | `tests::examples::what_the_examples_hold`, through `Levels::not_held` |
| A context's level that no example holds | `tests::examples::a_contexts_level_that_no_example_holds` |
| A claim at two levels that no example holds | `tests::examples::a_claim_at_two_levels_that_no_example_holds` |

`examples/claims-by-level.json` holds the levels `system`, `shop`,
`shop/billing`, `shop/ledger`, `till` and `till/ledger`. They hold an
invariant and an assumption of the whole system, the decision
`prices-are-shown-with-tax` at `shop` and `till` with one open note,
the term `basket` at `shop`, `invoices-never-change` at `shop/billing`,
`entries-balance` at both levels of `ledger`, the proposed
`a-till-prints-each-receipt` at `till`, and `a-store-keeps-one-log`,
which `the-shop-end-to-end` includes. The other 12 examples only gain
lines: no event changes (`events-are-appended-never-changed`). Every
example whose tables name no repository and no context gives `system`
alone. `older-forms` gives `shop` too, because its versions name
`shop`, though no owner registered it. The judge's requirement says
this.

### The pages and the claim

`README.md` and `CLAUDE.md` say that the judge gives each level with
its claims, that the module gives them as `levels`, and that each
example gives `levels`. The decision of the change,
`booms-judge-crate-gives-each-level-with-the-claims-that-bind-it@73283095dd72`,
is proposed in Boom and waits on a person.

## What fails

`crates/boom/src/tests/examples.rs`: the new constant `SHOP_BODY` and
the function `claims_by_level` were put between the doc comment of
`PAGES_BODY` and `PAGES_BODY`. Now the comment of `PAGES_BODY` ("The
body of the example `pages`: a heading, a paragraph that names
`status-read-from-events`, an image beside the body, a fenced `mermaid`
block, …") is the first four lines of the doc comment of `SHOP_BODY`,
above that constant's own line, and `const PAGES_BODY` has no comment.
The comment on `SHOP_BODY` gives a body that `SHOP_BODY` does not hold.
This breaks the invariant
`a-code-comment-says-its-point-or-names-a-claim`, and tasks.md cites
that invariant. To fix it, move the four lines back to directly above
`const PAGES_BODY`. Then the comment of `SHOP_BODY` is only its own
line.
