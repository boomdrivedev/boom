# Verify: booms-judge-reads-each-event-by-its-generated-name

Verified on `change/booms-judge-reads-each-event-by-its-generated-name` at `fb2a8887`, against `bolt/booms-judge-names-events-from-its-generated-events` at `ffcfa6ce`, on 2026-12-18.

## Checks

`sluice exec bolt/booms-judge-names-events-from-its-generated-events`, run once with no command: passed. moon reported 8 tasks completed and none failed, and sluice recorded 8 results for `fb2a888`. The change touches the projects `boom`, `judge` and `root`, and the gate's tasks for those projects are these:

| task | outcome |
|---|---|
| `boom:format` | passed |
| `boom:lint` | passed. cargo-deny: licenses ok |
| `boom:typecheck` | passed |
| `judge:format` | passed |
| `judge:lint` | passed. boom-judge takes none of rusqlite, libsqlite3-sys, tokio, mio, socket2, hyper or reqwest, for the machine or `wasm32-unknown-unknown`. cargo-deny: licenses ok |
| `judge:typecheck` | passed, for the machine and for `wasm32-unknown-unknown` |
| `root:format` | passed, 317 files, 0 changed |

cargo-deny warned that the `livestore` crates name no license in their manifests. That does not change the result, and this change does not touch those crates.

The scenarios of the spec say what boom's tests prove. The gate runs no test, so this stage ran only the three tests that prove those scenarios, each by its name, through sluice. All three passed:

- `judge:test-files -- entry::tests::each_event_of_booms_store_is_read_or_carries_nothing`: 1 passed
- `judge:test-files -- entry::tests::the_judges_versions_are_the_generated_versions`: 1 passed
- `boom:test-files -- --lib tests::events::the_stores_events_are_the_generated_names`: 1 passed

## OpenSpec

- `openspec instructions apply --change booms-judge-reads-each-event-by-its-generated-name --json`: state `all_done`, 8 of 8 tasks done.
- `openspec validate booms-judge-reads-each-event-by-its-generated-name --strict`: the change is valid.

## Tasks against the work

| task | holds | where |
|---|---|---|
| 1.1 | yes | `crates/judge/src/entry.rs`: `typed` and `held` are at the module level. Each is generic over a generated event type. `const fn reading::<E>()` builds a row `Reading { name: E::NAME, input: typed::<E>, read: held::<E> }`. `READINGS` holds the 17 events in the order of the acts. A `const` loop fills `EVENT_NAMES` from `READINGS`. `Event::input` and `Event::read` call `held_to_schema` first, so a name that is not in the schema is refused with `its event <name> is none of boom's schema`, as before. They then call `reading_of`, which refuses a name with no row with `boom's judge does not read its event <name>`. `livestore_schema::Event` is imported as `_` |
| 1.2 | yes | `pub const CARRIES_NOTHING: [&str; 0] = []`. Its doc comment says the two classes and cites `a-reader-names-each-event-by-its-stores-generated-definition` and `a-gate-check-fails-what-it-cannot-read`. The test `each_event_of_booms_store_is_read_or_carries_nothing` sorts the two together and compares them with the sorted `crate::events::NAMES` |
| 1.3 | yes | each arm of `event_name` and `events_of` gives the generated `NAME`s, and the signatures do not change. `definition_of` builds a `LazyLock` map from `EVENT_NAMES`: the `<Name>` in snake case, with `_entry`. It gives none for any other name, and its signature does not change |
| 1.4 | yes | `SCHEMA_V1`, `SHARED_V1`, `SCHEMA_V2`, `SHARED_V2`, `Files` and the judge's own `VERSIONS` are gone. `SCHEMAS = [crate::events::v1::SCHEMA, crate::events::v2::SCHEMA]`. `registry` takes `number` and `shared` from it, and `validators` takes `number` and `files`. The validators are still built once and keyed by `v<N>.<Name>`. The test `the_judges_versions_are_the_generated_versions` holds the numbers to `crate::events::VERSIONS` and the keys of the validators to `crate::events::NAMES` |
| 1.5 | yes | `ledger::names`, its `Event as _` import and its `v1`/`v2` import are gone from `crates/judge/src/ledger.rs`. `crates/boom/src/ledger.rs` no longer re-exports it |
| 2.1 | yes | in `crates/boom/src/ledger.rs`, each arm of `raw` matches `<T as livestore_schema::Event>::NAME`, and every other name gives `None`. `schema` is unchanged. The test `the_stores_events_are_the_generated_names` holds the names that `schema().events()` gives to `boom::events::NAMES`, sorted. It checks that `raw` gives each of those names, and gives `None` for `v1.Example` |
| 3.1 | yes | in `crates/boom/src/tests/examples.rs`, the `retain`, `filter` and `find` calls of the four tests compare with `boom::events::v2::{Rejected, Accepted, PrivateNameRemoved, PrivateNameAdded}::NAME`. `not_held` goes over `boom::events::NAMES`. The assertions of names that a spec states (`["the event v2.Rejected"]` and the like) keep their words |
| 3.2 | yes | `crates/judge/tests/wasm/examples.test.mjs` finds the note by `JSON.parse(event.args.signed).act === "noted"`. No test of that file names an event `v<N>.<Name>` |

## The spec against the work

`ledger-events`, "Boom names each event by the Rust that weir writes" (added):

- The judge and the store take each event's name from the generated Rust, and their code spells no event's name. A search of the code of `crates/judge/src` and `crates/boom/src`, outside the generated `events/` and every `#[cfg(test)]` module and `tests/` folder, found no expression `v<N>.<Name>`. The only places that name an event are comments.
- The judge has two classes of events, `EVENT_NAMES` and `CARRIES_NOTHING`. A test holds them to the generated `NAMES`, each once. Scenario "The judge's classes held to the Rust's names": proven by `entry::tests::each_event_of_booms_store_is_read_or_carries_nothing`, which passed. The 17 events of versions 1 and 2 are all in `EVENT_NAMES`, and `CARRIES_NOTHING` is empty.
- Scenario "The store's events held to the Rust's names": proven by `tests::events::the_stores_events_are_the_generated_names`, which passed. That test holds the events that the store materializes, and the names that `ledger::raw` takes, to `NAMES`, and it gets `None` for `v1.Example`.

`ledger-events`, "The judge holds each event to the Rust's files of its version" (added):

- The judge takes each version's files and shared definitions from `events::v1::SCHEMA` and `events::v2::SCHEMA`, and it keeps no list of files or versions of its own.
- Scenario "The judge's versions held to the Rust's versions": proven by `entry::tests::the_judges_versions_are_the_generated_versions`, which passed. Versions 1 and 2 are the generated `VERSIONS`.

The proposal's "Modified Capabilities" names one new requirement, but the delta spec gives the same content as two requirements. The proposal also says that an event of a name the schema does not hold counts for nothing. No requirement of the delta states that, but the work keeps it: `held_to_schema` refuses that name before any reading.

## Claims

The change applies four claims, all accepted:

- `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`
- `each-stores-events-have-one-schema-and-one-generator@fdb635162496`
- `a-gate-check-fails-what-it-cannot-read@8591711fbf84`
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`

The change proposes no claim, as its proposal says.

## Outcome

The checks pass and the work holds. The change is archived.
