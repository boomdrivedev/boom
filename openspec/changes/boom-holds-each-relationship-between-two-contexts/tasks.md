# Tasks

Each command runs in the devenv shell, `devenv shell -- <command>`. Each
scenario of the delta specs is one test, named for its scenario in snake
case where the task gives no other name. The tests of
`context-relationships` are in `crates/boom/src/tests/relationships.rs`,
in one module for each part, and each opens its store speaking version 8
through `Speaks` unless its scenario says otherwise. No example, test or
page names a client.

## 1. Version 8 of the schema

- [ ] 1.1 `schema/v8/` holds the three files of design decision 1, byte for byte, and `crates/boom/src/tests/events.rs` holds each to its SHA-256 beside those of versions 5, 6 and 7: `sluice exec main -- moon run boom:test-files -- --lib tests::events::the_published_versions_are_copied_whole` passes
- [ ] 1.2 `crates/judge/src/events/` is what `weir schema gen schema --rust crates/judge/src/events` writes, with `v8.rs`: `sluice exec main -- moon run boom:test-files -- --lib tests::events::the_generated_rust_is_what_weir_writes` passes
- [ ] 1.3 The judge classes `v8.Proposed` as read and `v8.RepositorySet` as `UNREAD`, with the schema's files of version 8, and `entry.rs`'s tests hold the two classes to the Rust's names, twenty-two and three, and the versions to 1, 2, 5, 6, 7 and 8: `sluice exec main -- moon run judge:test-files -- --lib entry::` passes
- [ ] 1.4 `crates/boom/src/ledger.rs` gives `raw_event!`, `raw` and a materializer for the two events, so boom materializes each name of the Rust: `sluice exec main -- moon run boom:test-files -- --lib tests::events::the_stores_events_are_the_generated_names` passes
- [ ] 1.5 `SPOKEN` stays 1, 5, 6 and 7, its comment says why version 8 waits, and `boom_offers_versions_1_5_6_and_7` reads version 8 in the schema: `sluice exec main -- moon run boom:test-files -- --lib tests::events::boom_offers_versions_1_5_6_and_7` passes
- [ ] 1.6 The tests that read each version's folder read version 8 too, its events, their definitions and their whole numbers: `sluice exec main -- moon run boom:test-files -- --lib tests::events::each_example_reads_and_writes_back`, `sluice exec main -- moon run boom:test-files -- --lib tests::events::a_definition_for_each_event` and `sluice exec main -- moon run boom:test-files -- --lib tests::events::each_whole_number_gives_its_maximum` pass

## 2. The judge

- [ ] 2.1 A new `crates/judge/src/relationship.rs` reads and writes the `relationship` of an entry, checks its form, and writes its line (design, decision 5). Its unit tests hold each pattern read and written back, each refusal of form, the order of equals and roles, and the line of each pattern and each role: `sluice exec main -- moon run judge:test-files -- --lib relationship::` passes
- [ ] 2.2 `crates/judge/src/claim.rs` has `Kind::Relationship`, and `Proposal` and `Content` hold `relationship`, left out where absent. Unit tests hold that one more role gives another fingerprint and that a version of each other kind keeps the one that it had: `sluice exec main -- moon run judge:test-files -- --lib claim::` passes
- [ ] 2.3 `Event::of` writes a relationship as a `v8.Proposed` and each other version as before, and `Event::check` and `Entry::parse` refuse a relationship of versions 1 and 5, the kind `example` and a `correlation`, each in words of its own. In `crates/boom/src/tests/events.rs`, `a_relationship_of_version_5` holds its new words, and tests whose names start `version_8_` prove ledger-events' "A decision of version 8", "An example of version 8", "A correlation id", "A repository's settings of version 8" and "A relationship's event": `sluice exec main -- moon run boom:test-files -- --lib tests::events::version_8_` and `sluice exec main -- moon run boom:test-files -- --lib tests::events::a_relationship_of_version_5` pass
- [ ] 2.4 `RULES` is 11, with `RELATIONSHIPS` (design, decision 4). In `crates/boom/src/tests/signatures.rs`, the two scenarios of record-log's "An entry names its rule set" hold rule sets 11 and 12: `sluice exec main -- moon run boom:test-files -- --lib tests::signatures::a_new_entry_names_its_rule_set` and `sluice exec main -- moon run boom:test-files -- --lib tests::signatures::a_rule_set_that_this_boom_does_not_hold` pass
- [ ] 2.5 `check_proposal` holds a relationship to its contexts, its terms, its repositories and the one relationship of its pair, and `check_accepts` holds it to two accepted contexts (design, decisions 7 and 8). Unit tests in `judge.rs`, their names starting `a_relationship_`, hold each refusal and each case that counts, a rule set of 10 among them: `sluice exec main -- moon run judge:test-files -- --lib judge::tests::a_relationship_` passes
- [ ] 2.6 `crates/judge/src/tables.rs` writes the edges `relates` and `crosses` and the words of the search, and loads what decision 9 names for a proposal and for an accept. In `crates/boom/src/tests/fold.rs`, `a_relationship_among_many` proves "The judge reads the other relationships of a pair alone", and in `crates/boom/src/tests/ledger.rs`, `a_generated_log_folds_to_what_the_judge_replays` generates relationships too: `sluice exec main -- moon run boom:test-files -- --lib tests::fold::a_relationship_among_many` and `sluice exec main -- moon run boom:test-files -- --lib tests::ledger::a_generated_log_folds_to_what_the_judge_replays` pass
- [ ] 2.7 The judge's page of a relationship gives `relationship` and `line`, and no level gives a relationship: `the_page_of_a_relationship` and `the_levels_after_a_relationship` in the module `judged` pass with `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::judged::`
- [ ] 2.8 The judge takes no lint for either target with the new kind in each match: `sluice exec main -- moon run judge:lint` passes

## 3. Boom's commands

- [ ] 3.1 `boom propose relationship` takes the flags of design decision 6, whose help says what each takes, and resolves its contexts, roles, terms, sources and intents. The module `propose` proves the scenarios from "A relationship names one pattern" to "A relationship joins two contexts of the store", and those of "A relationship binds the repositories of its contexts", "A relationship names the terms that cross it", "How two contexts relate is part of a version's content" and "A relationship comes from a file, a commit or an intent": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::propose::` passes
- [ ] 3.2 Boom refuses a second relationship of a pair, and names the first. The module `pair` proves each scenario of "Two contexts have one relationship": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::pair::` passes
- [ ] 3.3 A person's accept takes a relationship only between accepted contexts. The module `accept` proves each scenario of "A relationship stands only between two accepted contexts": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::accept::` passes
- [ ] 3.4 An entry of another program is held to the same rules. The module `by_hand` proves each scenario of "Boom holds a relationship to its rules wherever it reads one" and record-log's "A relationship of rule set 10": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::by_hand::` passes
- [ ] 3.5 On a store that speaks versions 1, 5, 6 and 7, `boom propose relationship` is refused, naming version 8. In `crates/boom/src/tests/events.rs`, `a_relationship_where_the_store_does_not_speak_version_8` proves it on the library, and in `crates/boom/tests/end_to_end/store.rs` a test of the same name on the binary: `sluice exec main -- moon run boom:test-files -- a_relationship_where_the_store_does_not_speak_version_8` passes
- [ ] 3.6 `boom show` gives a relationship, its marks and the relationships of a context. The module `show` proves the scenarios of "A relationship in one line", "boom show gives a relationship" and "boom show gives the relationships of a context", and claim-versions' "A relationship with no body": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::show::` passes
- [ ] 3.7 `boom query` and `boom search` give a relationship, after contexts, and `boom rules` does not. The module `find` proves the scenarios of "boom query and boom search give a relationship", "The rules after a relationship" and repository-rules' "Relationships after the contexts": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::find::` passes
- [ ] 3.8 The tool `propose` of `boom mcp` takes the fields of a relationship. In `crates/boom/src/tests/mcp.rs`, `a_tools_arguments_are_its_commands` holds them, and `a_relationship_proposed_through_its_tool` proves the scenario of its name: `sluice exec main -- moon run boom:test-files -- --lib tests::mcp::a_` passes

## 4. What an agent and a person are given

- [ ] 4.1 The first edit in a context gives its accepted relationships (design, decision 10). In `crates/boom/src/tests/hooks.rs`, tests whose names start `relationships_` prove session-context's three new scenarios: `sluice exec main -- moon run boom:test-files -- --lib tests::hooks::relationships_` passes
- [ ] 4.2 `boom page` gives a relationship on its page, on the pages of its contexts and in the claims view. The module `page` proves each scenario of "boom page gives a relationship": `sluice exec main -- moon run boom:test-files -- --lib tests::relationships::page::` passes
- [ ] 4.3 The crate takes no lint with the new kind in each match: `sluice exec main -- moon run boom:lint` passes

## 5. The examples

- [ ] 5.1 `examples/relationships.json` holds what "The examples hold a relationship of each form" names. `write_examples` writes it, and the other examples keep their events: `sluice exec main -- moon run boom:test-files -- --lib tests::examples::an_example_replayed` passes
- [ ] 5.2 The check of what the examples hold reads each event of the schema, rule sets 0 to 11 and each form of a relationship: `sluice exec main -- moon run boom:test-files -- --lib tests::examples::what_the_examples_hold`, `sluice exec main -- moon run boom:test-files -- --lib tests::examples::relationships_among_the_examples` and `sluice exec main -- moon run boom:test-files -- --lib tests::examples::a_form_that_no_example_holds` pass
- [ ] 5.3 The WebAssembly module makes the tables, the batches and the pages of the example `relationships`: `sluice exec main -- sh crates/judge/test-wasm.sh` passes

## 6. The pages

- [ ] 6.1 `site/src/content/docs/commands.md` gives, under `boom propose`, the flags of a relationship with one example, and the line that `boom show` gives: `sh -c 'rg -q -e "--upstream-role" site/src/content/docs/commands.md && rg -q -F "catalog -> checkout: " site/src/content/docs/commands.md'` passes
- [ ] 6.2 `README.md` says what a relationship is, what it binds, that two contexts have one, and what an agent is given of it, with an example beside that of a context: `rg -q "boom propose relationship" README.md` passes
- [ ] 6.3 `CLAUDE.md` says that boom holds a relationship between two contexts, names rule set 11 and `schema/v8/`, the cloud's folder byte for byte, and says that version 8 stays unspoken: `sh -c 'rg -q "schema/v8/" CLAUDE.md && rg -q "rule set 11" CLAUDE.md'` passes
- [ ] 6.4 The three pages hold no old word of an accepted term: `sluice exec main -- moon run root:terms` passes
