# Tasks

Each command runs in the devenv shell, `devenv shell -- <command>`. Each
scenario of the delta specs is one test, named for its scenario in snake
case where the task gives no other name. The tests of a term that binds a
context are in a new file, `crates/boom/src/tests/context_terms.rs`, in
one module for each part. No example, test or page names a client. Where
an existing test holds words that a delta spec changes, the task that
changes them changes the test.

## 1. The judge

- [x] 1.1 `crates/judge/src/claim.rs` holds a term's binding as the whole system, a repository or a context by name, with the text of the column `term` for each and its reading, and `Content` holds `context`, left out where absent (design, decision 2). Unit tests whose names start `a_binding_` hold each form written and read back, one meaning in two contexts as two fingerprints, one context at two versions as one, and an older term's fingerprint as it was: `sluice exec main -- moon run judge:test-files -- --lib claim::tests::a_binding_` passes
- [x] 1.2 `RULES` is 13, with `CONTEXT_TERMS` (design, decision 1). In `crates/boom/src/tests/signatures.rs`, the scenarios of "An entry names its rule set" hold rule sets 13 and 14: `sluice exec main -- moon run boom:test-files -- --lib tests::signatures::a_new_entry_names_its_rule_set` and `sluice exec main -- moon run boom:test-files -- --lib tests::signatures::a_rule_set_that_this_boom_does_not_hold` pass
- [x] 1.3 The scenarios of record-store's "The tables stop before an entry of a rule set that boom does not know" hold a rule set one later than 13 in their tests, and `examples/stopped-by-rule-set.json` stops the same way: `sluice exec main -- moon run boom:test-files -- --lib tests::stopped::the_tables_stay_as_before_an_entry_of_a_later_rule_set` and `sluice exec main -- moon run boom:test-files -- --lib tests::import_ledger::an_entry_of_a_later_rule_set` pass
- [x] 1.4 `check_form` takes a term of one context from rule set 13, and refuses two contexts, naming both and the context to draw, and a context with a repository; before rule set 13 it refuses a context on a term and names rule set 13 (design, decision 3). Unit tests in `judge.rs` whose names start `a_terms_binding_` hold each: `sluice exec main -- moon run judge:test-files -- --lib judge::tests::a_terms_binding_` passes
- [x] 1.5 `check_proposal` takes a move, holds it to the open notes of the wider term, and refuses a base that is not accepted, a context that has an accepted term of the word, and each other change of binding; `check_accept`, `check_accepts` and `apply_accept` hold and apply its accept (design, decision 4). Unit tests in `judge.rs` whose names start `a_moved_term_` hold each refusal and each case that counts, among them a second draft of a move, a draft after a rejected move, an amendment after an accepted move, and an accept that names a move and another version of the wider term: `sluice exec main -- moon run judge:test-files -- --lib judge::tests::a_moved_term_` passes
- [x] 1.6 The tables write and load a term of a context by its binding, load the word's other terms for a proposal and an accept, and write both claims that the accept of a move changes, and `batch_rows.rs` judges a waiting move again once its context or its wider term changes. In `context_terms.rs`, the module `tables` holds a fold of such a log to its replay and proves "A move that waits on its context": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::tables::` passes
- [x] 1.7 One function of the judge gives the terms that stand for a file from its contexts and its repository, and one gives a context's language (design, decisions 5 and 6). Unit tests whose names start `the_narrowest_` and `the_language_` hold a word at each level, a file of two contexts, a context whose term waits, and terms by name: `sluice exec main -- moon run judge:test-files -- --lib the_narrowest_` and `sluice exec main -- moon run judge:test-files -- --lib the_language_` pass
- [x] 1.8 The judge takes no lint for either target: `sluice exec main -- moon run judge:lint` passes

## 2. Proposing, moving and showing a term

- [x] 2.1 `boom propose term` takes one `--context`, stores the context's version, gives a term's `context` in its JSON, and refuses two contexts, and a context with a repository, before it writes; the help of `--context` and the tool `propose` of `boom mcp` say that a term binds one. The module `propose` proves each scenario of "A term binds the one context that defines it" and "Boom refuses a term that binds two contexts", claim-versions' "One term in two contexts", "A term bound to another version of its context" and "A word of a repository and of its context", and record-log's "A term of a context of rule set 12": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::propose::` passes
- [x] 2.2 `crates/boom/src/tests/contexts.rs`'s `a_term_bound_to_a_context` proves context-claims' scenario of its name, and `crates/boom/src/tests/terms.rs`'s `a_term_binds_one_repository_or_the_whole_system` holds the refusal's words: `sluice exec main -- moon run boom:test-files -- --lib tests::contexts::a_term_bound_to_a_context` and `sluice exec main -- moon run boom:test-files -- --lib tests::terms::a_term_binds_one_repository_or_the_whole_system` pass
- [x] 2.3 An agent moves an accepted term to a context, and a person's accept retires the wider term, with each refusal before a key signs. The module `moved` proves each scenario of "A term moves to the context that defines it", and those of "The accept of a moved term retires the wider term" but "A move that waits on its context": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::moved::` passes
- [x] 2.4 A store that rule set 12 wrote keeps each accepted term. The module `kept` proves each scenario of "An accepted term of a repository stays in force", claim-versions' "A version from before terms of contexts" and record-log's "A relationship of rule set 12": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::kept::` passes
- [x] 2.5 `boom show <word>` gives the terms of a word's contexts after those of its repositories, each with what it binds. The module `show` proves "A word of a repository and of two contexts shown": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::show::` passes
- [x] 2.6 `--term <term>=<context>` of a relationship takes the context's own term first. In `crates/boom/src/tests/relationships.rs`, the module `propose` proves "A term of the context that defines it": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::propose::a_term_of_the_context_that_defines_it` passes

## 3. The terms of a file

- [x] 3.1 `boom query --path` gives the narrowest term of each word, and `boom query --repository`, `boom rules` and `boom search` hide none; a term that binds only a context is in no count of `boom rules`. The module `narrowest` proves each scenario of "The narrowest term of a word stands for a file": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::narrowest::` passes
- [x] 3.2 `boom terms check`, with `--hook` too, reads the terms of each file's contexts, gives a term's `context`, and gives no old word that is a term of a context of the file. The module `check` proves the new scenarios of "boom terms check names each old word" and each of "A context's own word is no old word in its files": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::check::` passes
- [x] 3.3 `boom hook pre-tool-use` gives a context's terms at the first edit and checks the text against the narrowest terms. In `crates/boom/src/tests/hooks.rs`, tests whose names start `terms_of_a_context_` prove each scenario of "The first edit in a context gives its terms": `sluice exec main -- moon run boom:test-files -- --lib tests::hooks::terms_of_a_context_` passes

## 4. A context's responsibility and language

- [x] 4.1 `boom query` gives each context's `body_text` and `language`, and both in words (design, decision 6). The module `query` proves each scenario of "boom query gives each context with its responsibility and its language": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::query::` passes
- [x] 4.2 The page of a context gives what it is responsible for, what it offers and leaves, and its language, each paragraph with its number and its note form. The module `page` proves each scenario of "boom page gives a context's responsibility and language": `sluice exec main -- moon run boom:test-files -- --lib tests::context_terms::page::` passes
- [x] 4.3 The program `boom` proposes a term of a context on a store that it made and gives it in the context's language. In `crates/boom-program/tests/end_to_end/store.rs`, `a_contexts_language_on_a_store_that_boom_makes` holds it: `sluice exec main -- moon run program:test-files -- a_contexts_language_on_a_store_that_boom_makes` passes
- [x] 4.4 The engine takes no lint: `sluice exec main -- moon run boom:lint` passes

## 5. What the skills ask

- [x] 5.1 `kinds.md` of `proposing-claims` asks, under `context`, for the responsibility in the statement and for what the context offers its neighbours and what it leaves to them in the body, for a first version and for each new one, with an example of the three, and draws a context where a responsibility or its rules differ (design, decision 8): `sh -c 'f=plugins/claude-code/skills/proposing-claims/kinds.md; rg -q "responsible for" $f && rg -q "It offers its neighbours" $f && rg -q "It leaves to them" $f'` passes
- [x] 5.2 `kinds.md` says, under `term`, that a term binds the one context that defines it, that an aggregate or an event is a term, that shared words bind a context drawn for them, and how an accepted term moves to its context: `sh -c 'f=plugins/claude-code/skills/proposing-claims/kinds.md; rg -q -F -e "--context" $f && rg -q "aggregate" $f && rg -q "core-utils" $f'` passes
- [x] 5.3 `SKILL.md` of `proposing-claims` gives the rows of `term` and `context` the same meaning, and `SKILL.md` of `using-boom` says that `boom query` gives each context's responsibility and language: `sh -c 'rg -q "responsible for" plugins/claude-code/skills/proposing-claims/SKILL.md && rg -q "language" plugins/claude-code/skills/using-boom/SKILL.md'` passes
- [x] 5.4 The plugin with its skills is valid: `sluice exec main -- moon run claude-code:typecheck` passes

## 6. The examples

- [x] 6.1 `examples/context-terms.json` holds what "The examples hold a term of a context" names, written by `write_examples`, and each other example keeps its events: `sluice exec main -- moon run boom:test-files -- --lib tests::examples::an_example_replayed` passes
- [x] 6.2 The check of what the examples hold reads rule sets 0 to 13 and each part of a term of a context: `sluice exec main -- moon run boom:test-files -- --lib tests::examples::what_the_examples_hold` and `sluice exec main -- moon run boom:test-files -- --lib tests::examples::a_term_of_a_context_that_no_example_holds` pass
- [x] 6.3 The WebAssembly module makes the tables, the batches, the pages and the levels of the example `context-terms`: `sluice exec main -- sh crates/judge/test-wasm.sh` passes

## 7. The pages

- [x] 7.1 `README.md` says that a term binds one context, one repository or the whole system, how it moves, which term stands for a file, and what `boom query` and the page of a context give: `sh -c 'rg -q "boom propose term .*--context" README.md && ! rg -q "never a context" README.md'` passes
- [x] 7.2 `site/src/content/docs/commands.md` gives a term's `--context` under `boom propose` with one example, and a context's `language` under `boom query`: `sh -c 'rg -q "boom propose term .*--context" site/src/content/docs/commands.md && rg -q "language" site/src/content/docs/commands.md'` passes
- [x] 7.3 `CLAUDE.md` says that a term binds one context, one repository or the whole system from rule set 13, and that `boom query` and a context's page give its language: `rg -q "rule set 13" CLAUDE.md` passes
- [x] 7.4 The Purpose of `openspec/specs/term-claims/spec.md` says that a term is a word and its meaning in one context, one repository or the whole system: `sluice exec main -- check-openspec` passes
- [x] 7.5 The files of this change hold no old word of an accepted term: `sluice exec main -- moon run root:terms` passes

## 8. The context map

- [x] 8.1 The branch holds `bolt/boom-maps-contexts-and-their-relationships` at `ed619390`, with the examples, the checks of what they hold and the test modules of both sides: `git merge-base --is-ancestor ed619390 HEAD` passes
- [x] 8.2 A context's row of the map counts the accepted terms that bind it, and the accept of a move changes the rows of the repository and of the context. In `crates/boom/src/tests/context_map.rs`, `an_accepted_term_of_a_context` and `a_term_that_moves_from_a_repository_to_a_context` prove the two new scenarios of context-map, each held to the judge's own map after each event: `sluice exec main -- moon run boom:test-files -- --lib tests::context_map::` passes
- [x] 8.3 `examples/context-terms.json` holds the six tables of the map, each act in `examples/context-map.json` names rule set 13, and the check of what the examples hold names a context of the map that counts a term: `sluice exec main -- moon run boom:test-files -- --lib tests::examples::` passes
