# Tasks

Each scenario of the delta specs is one test, named for its scenario in
snake case where the task gives no other name. `boom:test` and `judge:test`
run them, on the computer that runs the bolt's whole tests.

## 1. The judge

- [x] 1.1 `crates/judge/src/tier.rs` holds the two tiers, each ordered, read from its word and given as its word, and the words for a tier that a context does not give (design, decisions 1 and 3). Unit tests, `tier::tests::a_tier_`, hold each word, each order and a word that is no tier
- [x] 1.2 `Proposal` holds `testing_tier` and `planning_tier`, both last in its content, and its check refuses each on a kind that is not a context (design, decision 1). Unit tests, `claim::tests::a_contexts_tiers_`, hold the version `009eda12381d` of the published example, four versions for the four ways to give the tiers, the fingerprint of a context with neither, and the refusal of each tier on each other kind
- [x] 1.3 `Event::of` writes a version that gives a tier as a `v8.Proposed`, `Event::check` counts a tier in another version's `Proposed` for nothing, and the judge reads both tiers of a `v8.Proposed` and refuses a null one (design, decision 2): `tests::events::version_8_` and `tests::events::every_entry_that_boom_writes`
- [x] 1.4 `RULES` is 16, with the constant `TIERS` for what it brings, and a proposal of an earlier rule set that gives a tier counts for nothing: `tests::signatures::a_new_entry_names_its_rule_set`, `tests::signatures::a_rule_set_that_this_boom_does_not_hold` and `tests::signatures::a_tier_of_a_rule_set_`
- [x] 1.5 `tier.rs` gives the globs whose paths can get a lighter tier, from the accepted version and the one that waits (design, decision 4): `tier::tests::lighter_`
- [x] 1.6 The judge's `Page` of a context gives `testing_tier`, `planning_tier` and `lighter`, which is empty for a version that does not wait, and the page of another kind gives none of them: `tests::contexts::judges_page::`

## 2. Boom's commands

- [x] 2.1 `boom propose` takes `--testing-tier` and `--planning-tier`, with their help, refuses each on another kind and an elaboration as the origin beside either, and stores what each names: `tests::contexts::tiers_proposed::` and `tests::events::a_tier_where_the_store_does_not_speak_version_8`
- [x] 2.2 `boom show` gives both tiers of each version of a context that it shows, in words and in JSON: `tests::contexts::tiers_shown::`
- [x] 2.3 `boom query` gives both tiers with each context, in words and in JSON: `tests::contexts::tiers_queried::`
- [x] 2.4 The tool `propose` of `boom mcp` takes `testing_tier` and `planning_tier`, each with its words: `tests::mcp::a_tools_arguments_are_its_commands` and `tests::mcp::a_context_with_its_tiers_through_its_tool`

## 3. Boom's page

- [x] 3.1 The page of a context's version gives both tiers beside its globs: `tests::page::tiers::`
- [x] 3.2 The page of a waiting version of a context gives, before its commands, each glob whose paths can get a lighter tier, from the judge's `lighter`, each escaped, with the words on what keeps a path at a stricter tier, or says that no path gets one: `tests::page::lighter_tiers::`
- [x] 3.3 The view "Waiting on you" and the page of a waiting narrative give the same words before the acts of each batch whose accept takes a version of a context: `tests::page::a_context_that_waits` and `tests::page::a_narrative_that_includes_the_context`

## 4. The examples and the answers

- [x] 4.1 `examples/tiers.json` holds what "The examples hold a context's tiers" names, with a note on the version that waits, so that `pages` holds its page, and `write_examples` writes it: `tests::examples::an_example_replayed`
- [x] 4.2 The check of what the examples hold reads rule sets 0 to 16 and the tiers: `tests::examples::what_the_examples_hold`, `tests::examples::tiers_among_the_examples` and `tests::examples::a_lighter_tier_that_no_example_holds`
- [x] 4.3 The WebAssembly module gives the example's tables and pages, the page of its context that waits among them: `judge:test`
- [x] 4.4 `answers/` holds what Boom answers with both tiers, as `boom:answers` writes it

## 5. The pages

- [x] 5.1 `site/src/content/docs/commands.md` gives `--testing-tier` and `--planning-tier` under `boom propose` with an example, each tier's words from the lightest to the strictest, and both tiers in the answers of `boom show` and `boom query`
- [x] 5.2 `README.md` and `CLAUDE.md` say that a version of a context can give either tier, that neither gives the other, that a person's accept changes them, and what the page says before it
- [x] 5.3 The skill `proposing-claims` gives the two flags where it teaches a context, and says that an amendment names each tier that it keeps
