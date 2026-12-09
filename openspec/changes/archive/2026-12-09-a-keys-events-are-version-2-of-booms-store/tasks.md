# Tasks

The work is in `schema/`, `crates/judge` (`src/events/`, `entry.rs`,
`ledger.rs`), `crates/boom` (`ledger.rs`, `store.rs`, `cli.rs`,
`examples/scale.rs` and the tests under `src/tests/`), `examples/`,
`README.md` and `CLAUDE.md`. Each scenario of the delta specs is proved
by the check that its task names, run as written.

## 1. The schema's two versions

- [x] 1.1 `schema/v1/KeyAdded.schema.json` and `schema/v1/KeyRemoved.schema.json` move to `schema/v2/`, and `schema/v1/shared.schema.json` loses `key_added_entry` and `key_removed_entry`, so `git rev-parse HEAD:schema/v1` gives `831bc9d9bcfa79875ceae8fb4e14e613546ab36b`. `schema/v2/shared.schema.json` holds `signed`, `signature`, `blobs`, `blob`, `files`, `file`, `actor`, `read_up_to`, `key_added_entry` and `key_removed_entry`, each description naming `v2.KeyAdded` or `v2.KeyRemoved` where it names an event
- [x] 1.2 `crates/judge/src/events/` is what `weir schema gen schema --rust crates/judge/src/events` writes at the revision of weir that the workspace names: `v1.rs`, `v2.rs` and `mod.rs`, whose `VERSIONS` is `[1, 2]`. `tests::events::the_generated_rust_is_what_weir_writes` passes
- [x] 1.3 `crates/boom/src/tests/events.rs` reads each event's file in its own version's folder: `each_example_reads_and_writes_back` proves ledger-events "The events of each version", `the_schema_read_by_weir` "The schema read by weir" and "The definition of a proposal's entry", `a_definition_for_each_event` "A definition for each event", and `each_whole_number_gives_its_maximum` "Each whole number's maximum". `devenv shell -- moon run boom:test-files -- tests::events::` passes

## 2. boom writes a key's events as version 2

- [x] 2.1 `crates/judge/src/entry.rs`: `event_name` gives `v2.KeyAdded` and `v2.KeyRemoved`, `EVENT_NAMES` names them, `definition_of` takes them, each validator holds an event to the file and the shared definitions of its own version, and `Event::input` and `Event::read` read both versions; `crates/judge/src/ledger.rs`'s `names` gives them. `devenv shell -- moon run judge:test` passes
- [x] 2.2 `crates/boom/src/ledger.rs` commits and materializes `v2.KeyAdded` and `v2.KeyRemoved`. In `crates/boom/src/tests/keys.rs`, `a_keys_events` proves ledger-events "A key's events", and in `crates/boom/src/tests/events.rs` the case of a key's removal with a field `reason` proves "A key's removal with a field that it does not hold". `devenv shell -- moon run boom:test-files -- tests::keys::` passes

## 3. boom offers version 1 alone

- [x] 3.1 `crates/boom/src/ledger.rs`: `SPOKEN` names version 1 alone, and its comment names `each-tool-offers-only-schema-versions-the-cloud-speaks` and `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it` and says that version 2 waits on the cloud's mark. `crates/boom/src/store.rs` gains `Speaks`, `SPOKEN` by default, as `Location::speaks`, which `Alone::open` opens the store with; `crates/boom/src/cli.rs` gains `Env::store_speaks`, which `store::resolve` gives the location. `boom host` opens each store with `SPOKEN`. `devenv shell -- moon run boom:typecheck` passes
- [x] 3.2 `crates/boom/src/tests/support.rs`: each `Place` speaks versions 1 and 2, `SPEAKS_1_AND_2`, and `Place::location` gives the place's own. `tests::events::boom_offers_version_1_alone` proves ledger-events "Boom offers version 1 alone", and `tests::keys::a_keys_events_where_the_store_speaks_version_1_alone` proves ledger-events "A key's act where the store speaks version 1 alone" and persons-acts "A key added to a store that speaks version 1 alone" and "A key removed from a store that speaks version 1 alone". `devenv shell -- moon run boom:test` passes

## 4. The examples

- [x] 4.1 `examples/keys.json` is written again from its scenario, with `examples/keys.json` removed, and `examples/refused.json` names its key's add `v2.KeyAdded` and has its rows and acts written again from its events, both by `devenv shell -- moon run boom:test-files -- tests::examples::write_examples -- --ignored`. `devenv shell -- moon run boom:test-files -- tests::examples::` and `devenv shell -- moon run judge:test` pass

## 5. The pages

- [x] 5.1 `README.md`, in "A schema that each reader reads." and its table of paths, and `CLAUDE.md`, where it names the store's schema, say that the schema is one folder for each version, that version 2 holds a key's add and its removal, and that boom offers version 1 alone until the cloud's pin on main marks version 2 spoken. `devenv shell -- moon run root:terms` passes
