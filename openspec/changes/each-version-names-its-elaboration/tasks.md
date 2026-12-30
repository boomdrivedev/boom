# Tasks

New tests of boom go in `crates/boom/src/tests/correlations.rs`, a module
`correlations` of `crates/boom/src/tests/mod.rs`, with the names that the
tasks give. A filter that finds no test passes, so each task's run must show
at least one test.

## 1. The judge reads the id

- [ ] 1.1 `Act::Proposed` and its written form hold `correlation`, beside `claim` and left out where absent, and `not_held_of` no longer refuses it (design, decision 2). A unit test, `a_correlation_id_reads_back` in `crates/judge/src/entry.rs`, holds an entry with an id and one with none, each byte for byte, and each refusal that `not_held_of` keeps: `sluice exec main -- moon run judge:test-files -- entry::tests::a_correlation_id_reads_back` passes
- [ ] 1.2 The judge reads `v7.Proposed`, and `Event::of` and `Event::check` choose and hold a proposal's event as decision 3 says. The test `the_events_that_stop_the_tables` names the five events that stop, and unit tests in `entry.rs`, their names starting `a_version_with_a_correlation_id_`, hold each kind with and without an id and intents, an id in versions 1 and 5, and a relationship in version 7: `sluice exec main -- moon run judge:test-files -- entry::tests::a_version_with_a_correlation_id_` and `sluice exec main -- moon run judge:test-files -- entry::tests::the_events_that_stop_the_tables` pass
- [ ] 1.3 `RULES` is 14, with `CORRELATIONS`, and the judge counts an id only from it and only with 1 to 128 characters (design, decision 4). Unit tests in `crates/judge/src/judge.rs`, their names starting `a_correlation_id_of_`, hold rule sets 13 and 14, no character, 128 and 129, with characters of several bytes among them: `sluice exec main -- moon run judge:test-files -- judge::tests::a_correlation_id_of_` passes
- [ ] 1.4 `versions` has the column `correlation` and its index, the materializer writes it, and both reads of a claim give `Version::correlation` (design, decision 5). A unit test in `crates/judge/src/tables.rs`, `a_version_keeps_its_correlation_id`, reads a version whole and short, with an id and with none: `sluice exec main -- moon run judge:test-files -- tables::tests::a_version_keeps_its_correlation_id` passes

## 2. The store takes the events

- [ ] 2.1 `crates/boom/src/ledger.rs` materializes `v7.Proposed` and gives it to a commit. In `crates/boom/src/tests/events.rs`, tests whose names start `version_7_` prove each scenario of ledger-events' "Boom judges a v7.Proposed as a v1.Proposed" and "Only versions 7 and 8 hold a correlation id" but the relationship that an agent proposes, and `version_8_a_correlation_id` proves the changed scenario of version 8: `sluice exec main -- moon run boom:test-files -- tests::events::version_` passes
- [ ] 2.2 The property test of `events.rs` writes proposals with and without an id, in each event that holds one, and its list of parts that boom does not read loses `/correlation` of `v8.Proposed` and holds `v7.Proposed` to the definitions of version 7: `sluice exec main -- moon run boom:test-files -- tests::events::every_entry_that_boom_writes` passes
- [ ] 2.3 Rule set 14 stands in the log: tests named `rule_set_14_` prove both scenarios of record-log's "Rule set 14 brings the correlation id of a version": `sluice exec main -- moon run boom:test-files -- tests::correlations::rule_set_14_` passes
- [ ] 2.4 Tests named `the_table_` prove both scenarios of correlation-ids' "The table versions holds the correlation id", the index by the query's plan and the older store by a store whose tables lack the column: `sluice exec main -- moon run boom:test-files -- tests::correlations::the_table_` passes

## 3. A proposal carries the id

- [ ] 3.1 `Env` reads `BOOM_CORRELATION`, and `boom propose` writes it, a relationship and a version that names its intents among them (design, decisions 1 and 3). Tests named `proposed_` prove the first three scenarios of "A version carries the correlation id that its launcher hands over", ledger-events' "A version that names its intents and a correlation id" and "A relationship with a correlation id", and each scenario of "Boom reads nothing from a correlation id" but the query's, a variable that is no Unicode among them: `sluice exec main -- moon run boom:test-files -- tests::correlations::proposed_` passes
- [ ] 3.2 `boom supersede`, both imports and the tool `propose` of `boom mcp` write it. Tests named `also_` prove the scenarios "A supersession", with its accept, "An import of two records", with a rules page too, and "A tool of boom mcp": `sluice exec main -- moon run boom:test-files -- tests::correlations::also_` passes
- [ ] 3.3 Tests named `fingerprint_` prove each scenario of "A correlation id is no part of a version": `sluice exec main -- moon run boom:test-files -- tests::correlations::fingerprint_` passes
- [ ] 3.4 Beside the variable, an elaboration as the origin is refused before anything is written, and a file or a commit is taken (design, decision 7). Tests named `origin_` prove each scenario of "A version with a correlation id names no elaboration as its origin": `sluice exec main -- moon run boom:test-files -- tests::correlations::origin_` passes

## 4. A reader finds the versions

- [ ] 4.1 `boom show` gives the id in its words and its JSON. Tests named `shown_` prove the scenario of "boom show gives the correlation id of a version", for a claim and for one version: `sluice exec main -- moon run boom:test-files -- tests::correlations::shown_` passes
- [ ] 4.2 A note's one form gives `correlation`, in the judge's `notes.rs` and in each answer that gives a note. Tests named `note_` prove each scenario of "A note gives the correlation id of its version": `sluice exec main -- moon run boom:test-files -- tests::correlations::note_` passes
- [ ] 4.3 `boom query --correlation <id> [--after <entry>]` gives the versions and the open notes, and refuses what it cannot take with it (design, decision 6). Tests named `query_` prove each scenario of "A query gives the versions of a correlation id" and "A query gives the open notes on a correlation id's versions", two ids that differ in case, and an `--after` past the log: `sluice exec main -- moon run boom:test-files -- tests::correlations::query_` passes
- [ ] 4.4 The tool `query` takes `correlation` and `after`, and the test of the tools' arguments in `crates/boom/src/tests/mcp.rs` names them: `sluice exec main -- moon run boom:test-files -- tests::mcp::a_tools_arguments_are_its_commands` passes

## 5. A caller waits by the id

- [ ] 5.1 `round::Target` holds a correlation id, and one function gives the spans of an origin and of an id (design, decision 6). `boom wait --correlation` waits on it. Tests named `wait_` prove each scenario of rounds' "boom wait waits on each version of a correlation id": `sluice exec main -- moon run boom:test-files -- tests::correlations::wait_` passes
- [ ] 5.2 `boom acts --correlation` gives the acts, and both commands take one target. Tests named `acts_` prove each scenario of "boom acts gives the acts on a correlation id's versions" and "A wait or a read of acts names one target": `sluice exec main -- moon run boom:test-files -- tests::correlations::acts_` passes
- [ ] 5.3 What `--origin` gives stays as it was, but for `correlation` null in the JSON: `sluice exec main -- moon run boom:test-files -- tests::origin_acts::` and `sluice exec main -- moon run boom:test-files -- tests::wait::` pass

## 6. The pages

- [ ] 6.1 The judge's page gives `correlation`. A test named `judges_page_` proves the first scenario of judge's "A page gives the correlation id of its version": `sluice exec main -- moon run boom:test-files -- tests::correlations::judges_page_` passes
- [ ] 6.2 `boom page` says "Made in" on the page of a narrative and of any other claim, and serves the list of the elaboration's versions (design, decision 8). Tests named `made_in_` prove each scenario of "The page says what a version was made in", with an id that holds `<`, `/`, `?` and `%`: `sluice exec main -- moon run boom:test-files -- tests::correlations::made_in_` passes

## 7. The examples

- [ ] 7.1 `crates/boom/src/tests/examples.rs` holds the scenario of the example `correlation-ids`, the check of what the examples hold asks for versions with an id, and `write_examples` has written `examples/` again: each old example keeps its events and gains the field and the column alone. Tests named `correlation_ids_` prove both scenarios of ledger-examples' "The examples hold versions with a correlation id": `sluice exec main -- moon run boom:test-files -- tests::examples::correlation_ids_` passes
- [ ] 7.2 Boom makes each example's rows of its events, and the examples hold rule sets 0 to 14 and `v7.Proposed`: `sluice exec main -- moon run boom:test-files -- tests::examples::an_example_replayed` and `sluice exec main -- moon run boom:test-files -- tests::examples::what_the_examples_hold` pass
- [ ] 7.3 The WebAssembly test, `crates/judge/tests/wasm/examples.test.mjs`, holds the page of a version of `correlation-ids` to its `correlation`: `devenv shell -- biome lint crates/judge/tests/wasm/examples.test.mjs` passes, and `judge:test` runs the test at the verify stage

## 8. The documents

- [ ] 8.1 `README.md` says what a correlation id is, how a version gets it, and which commands read by it, and names five events that stop and rule set 14: `grep -c -e 'BOOM_CORRELATION' -e '--correlation' README.md` prints 2 or more
- [ ] 8.2 `CLAUDE.md` says the same in the paragraphs that hold the events, the origins, `boom wait` and `boom acts`, and no longer lists `v7.Proposed` among the events that boom does not read: `grep -c 'BOOM_CORRELATION' CLAUDE.md` prints 1 or more
- [ ] 8.3 The site's page of commands gives `--correlation` and `--after` for `boom query`, `--correlation` for `boom wait` and `boom acts`, and the variable for `boom propose`, each with an example that boom's own answer gave: `grep -c -e 'BOOM_CORRELATION' -e '--correlation' site/src/content/docs/commands.md` prints 4 or more
