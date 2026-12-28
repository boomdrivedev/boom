# Tasks

Each command runs in the devenv shell. Each test's example of a token is built from parts in the test, so no file of the tree holds a secret's form. Each test of a refusal also asserts that no part of the value stands in the answer.

## 1. Weir's revision and the generated Rust

- [x] 1.1 Find the revision of Weir's main that holds `Fields::written`, `weir_words::line_of`, `Spoken.checker` and `weir_instance::Checkers`, and compare each with design.md. Where Weir's main lacks one, or a decision no longer stands on it, stop short with `flume needs`, naming it; pin no branch. Move each `weir-*` pin in `Cargo.toml` and `crates/boom/Cargo.toml` to it, and LiveStore's to the one that Weir's workspace names. Add `weir-words` to `crates/boom/Cargo.toml`, write `Cargo.lock`, and give each git crate its revision and hash in `nix/packages/git-crates.nix`. Check: `sluice exec main -- moon run nix:typecheck`
- [x] 1.2 Write the Rust of the events again with `weir schema gen "$BOOM_PUBLISHED_SCHEMAS/stores/boom" --rust crates/judge/src/events`, with the `weir` of the pin. Have the judge read events through `weir_instance::Checkers`, with its own holder for the materializers and the WebAssembly module, and remove its build of every validator (design.md, decision 6). Add the test `each_checker_is_built_once`, which reads two events of one name and counts one build. Check: `sluice exec main -- moon run judge:test-files -- each_checker_is_built_once`
- [x] 1.3 Hold the judge's dependencies and both of its targets to their rules. Check: `sluice exec main -- moon run judge:lint`

## 2. Boom on the tables and the log

- [x] 2.1 Give `SPOKEN` the generated `checker`, add the lists of fields beside it (design.md, decision 4) and give them to each opening. Move each use of the leader in `store.rs` and `host.rs` to `tables()` and `log()`, by the order of reads in decision 3, `boom verify`'s among them (decision 8). Boom goes on refusing a statement that writes. Check: `sluice exec main -- cargo check --locked -p boom --lib`
- [x] 2.2 Move the tests and `crates/boom/examples/scale.rs` off the leader. Check: `sluice exec main -- cargo check --locked -p boom --all-targets`
- [x] 2.3 Prove that the Rust is what weir writes. Check: `sluice exec main -- moon run boom:test-files -- the_generated_rust_is_what_weir_writes`
- [x] 2.4 Add `a_statement_that_writes_is_refused` to `tests/host.rs`: a read through `boom host` of an `UPDATE` and of an `INSERT … RETURNING` is refused, and the tables stay. Check: `sluice exec main -- moon run boom:test-files -- a_statement_that_writes_is_refused`
- [x] 2.5 Prove the stop by the new order of reads, through each way to a store. Check: `sluice exec main -- moon run boom:test-files -- stopped::`
- [x] 2.6 Read the base before the state in `append_at_base`, and prove two writers at once. Check: `sluice exec main -- moon run boom:test-files -- two_proposals_at_once`

## 3. What the fields hold

- [x] 3.1 Add `each_event_has_a_reading_of_its_fields` to `tests/events.rs`, which holds the lists to the generated names and to the pinned set's files. Check: `sluice exec main -- moon run boom:test-files -- each_event_has_a_reading_of_its_fields`
- [x] 3.2 Write `crates/boom/src/fit.rs`, the one check of a new entry (design.md, decision 5), and call it at each commit, alone and in `boom host`. Add `tests/fit.rs` with the scenarios of "Words that somebody wrote keep their paths" and "An act on a key holds its key", and a proposal's token, alone and through `boom host`. Check: `sluice exec main -- moon run boom:test-files -- fit::`
- [x] 3.3 Have `Store::sign` take the event that it signs and check it before it asks for the key, and move each caller in `cli.rs` and `page.rs`. Add `tests/fit_signed.rs`: a reject's reason and a page's note that hold a token start no signing, with the page's form given back. Check: `sluice exec main -- moon run boom:test-files -- fit_signed::`
- [x] 3.4 Add the check of each carried body, with the claim or the intent, the line and what to do. Add `tests/fit_bodies.rs` with each scenario of "A new body holds no secret's form" and of "A body that a store holds stays as it is"; the store that holds such a body gets its event from a commit past Boom's check. Check: `sluice exec main -- moon run boom:test-files -- fit_bodies::`
- [x] 3.5 Add the ignored test `each_stored_text_passes_weirs_check` (design.md, decision 9), and run it on a copy of this machine's largest boom store in the git-ignored `target/`, removed after the run. Write the counts into design.md, decision 9. Where one body is refused, stop short with `flume needs`, naming the number of refusals. Check: `sluice exec main -- env BOOM_PROOF_LOG="$PWD/target/proof/eventlog.db" moon run boom:test-files -- --ignored each_stored_text_passes_weirs_check`
- [x] 3.6 Say in the skill `plugins/claude-code/skills/proposing-claims/SKILL.md` that a body with a secret's form is refused, and to shorten an example with an ellipsis. Check: `sluice exec main -- moon run claude-code:typecheck`

## 4. The move of an old ledger

- [x] 4.1 Check every entry of the file before the store is made, and name each refused one by its number, act and field (design.md, decision 7). Add `entries_that_hold_a_token_stop_the_move` to `tests/import_ledger.rs`. Check: `sluice exec main -- moon run boom:test-files -- entries_that_hold_a_token_stop_the_move`
- [x] 4.2 Add `an_old_ledger_with_each_act_on_a_key` to `tests/import_ledger.rs`, with a path in a statement and a mixed run in a body. Check: `sluice exec main -- moon run boom:test-files -- an_old_ledger_with_each_act_on_a_key`

## 5. boom verify

- [x] 5.1 Add to `tests/verify.rs` `a_verify_that_stops_in_the_middle_loses_nothing`, which ends it between the removal and the opening through a seam of the test, `a_changed_entry_leaves_the_tables_as_they_were`, and `the_log_is_the_same_after_the_tables_are_built_again`. Check: `sluice exec main -- moon run boom:test-files -- verify::`

## 6. boom host's send with no lock held

- [x] 6.1 Make a commit through `boom host` three steps, the send with no lock held (design.md, decision 2), and count the asks in hand for the idle end. Move the tests in `tests/sends.rs` to the new form, and say what now holds in the module's comment of `host.rs`. Check: `sluice exec main -- moon run boom:test-files -- sends::`
- [x] 6.2 Add `tests/slow_sends.rs`, through the socket and against a cloud that holds its answer until the test lets it go: a read and a commit of the same drive and of another during a send, a store that moves and one that stops during it, and a send longer than the idle time. No test measures with a sleep. Check: `sluice exec main -- moon run boom:test-files -- slow_sends::`
- [x] 6.3 Say in `CLAUDE.md` what this change makes true: a send with no lock held, what a field may hold and when a secret's form is refused, how `boom verify` builds the tables again, and the move's check. Check: `treefmt --fail-on-change CLAUDE.md`

## 7. The lint of what the change touches

- [x] 7.1 Run rustfmt and hold the engine to Clippy and its licenses, `weir-words` among them. Check: `sluice exec main -- moon run boom:lint`

- [x] 7.2 Have the look before a person's key signs, `Store::look` and the ask `look` of `boom host`, hold the event and each new body to the check of a new entry, then to weir's check as the open store speaks its events, so a secret and an event that the store does not take are both refused with no touch. A note that the look refuses gives its form again. Check: `sluice exec main -- moon run boom:lint`
