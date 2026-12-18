## Why

boom's judge spells the name of each event of boom's store itself, in `crates/judge/src/entry.rs`: `EVENT_NAMES`, `definition_of`, `Event::input`, `Event::read`, `event_name`, `events_of` and the table of each version's files. boom's store spells them again in `ledger::raw`. The Rust that weir writes from `schema/` already gives each name. A name that a new version of the schema adds or changes then passes the judge's build and its tests, and the judge reads that event as none of boom's schema. The adversarial review of 2026-12-18 found this in boom's judge, and the accepted invariant `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071` now binds the whole system: a reader takes each event's name from the definition that weir generates, and a test holds its selection to the definition's list of names. timber's fix, `timber-verify-reads-each-event-by-the-name-the-store-writes` (timber fa6a1faf), gives the shape that boom takes.

## What Changes

- The judge takes each event's name from the generated `NAME` of the event's type in `crates/judge/src/events/`. No expression of the judge's code outside its tests spells a name `v<N>.<Name>`. Its comments still name events in prose.
- The judge has two classes of events: each event that it reads, `EVENT_NAMES`, and each event that carries nothing for it, `CARRIES_NOTHING`, which is empty, since the judge reads every event of versions 1 and 2. A test holds the two classes, together, to the generated `NAMES`, each name once. An event that a new version adds fails that test until the judge reads it or classes it as one that carries nothing.
- `Event::input`, `Event::read` and `definition_of` find each event in one table of the events that the judge reads. Each row of the table comes from the event's generated type.
- `event_name` and `events_of` give the generated names of each act's events.
- The judge holds each event to the files of each version that the generated Rust holds, `events::v1::SCHEMA` and `events::v2::SCHEMA`, and keeps no table of the files of its own. A test holds the judge's versions to the generated `VERSIONS`.
- An event that the judge classes as carrying nothing counts for nothing, and its reason says that boom's judge does not read it. An event of a name that is none of boom's schema counts for nothing as before.
- `ledger::raw` in `crates/boom` finds each event by its generated name. A test holds the events that the store's LiveStore schema materializes, and the names that `ledger::raw` takes, to the generated `NAMES`.
- `ledger::names` of the judge, a second list of the generated names that nothing calls, is removed with its re-export.
- A test that selects events by name selects them by the generated name. The WebAssembly module's test selects a note by its entry's act. A test that asserts a name that a spec states, or makes an event under it, keeps the name.
- No event, schema, table, example or command changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-events`: a new requirement, "Boom names each event by the Rust that weir writes": the judge and the store take each event's name from the generated Rust, the judge's two classes of events are held to its list of names, the judge holds each event to the generated files of each version, and an event of a name that is none of the schema's counts for nothing.

## Impact

- `crates/judge/src/entry.rs`: the names, the classes, the table of the events that the judge reads, the versions' files and their tests.
- `crates/judge/src/ledger.rs`: `names` removed.
- `crates/boom/src/ledger.rs`: `raw` and the re-export of `names`.
- `crates/boom/src/tests/events.rs` and `crates/boom/src/tests/examples.rs`: the test of the store's events, and the selections by name.
- `crates/judge/tests/wasm/examples.test.mjs`: the selection of a note.
- Other repositories: the review found spelled names in flume, rollway, millpond, weir and the cloud. Each repository makes its own change. This change touches boom alone.
- Boom: this change proposes no claim. It applies `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`, `each-stores-events-have-one-schema-and-one-generator@fdb635162496`, `a-gate-check-fails-what-it-cannot-read@8591711fbf84` and `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`.
