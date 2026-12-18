## Context

`weir schema gen` writes `crates/judge/src/events/` from `schema/`: a module for each version, `v1` and `v2`, with a type for each event whose `livestore_schema::Event::NAME` is its name `v<N>.<Name>`; `NAMES`, the name of each event, by version and then by name; `VERSIONS`, the number of each version; and `v1::SCHEMA` and `v2::SCHEMA`, each a `weir_instance::Version` with the text of each event's file and of the version's `shared.schema.json`. A test already holds that Rust to what weir writes ("The Rust is what weir writes from the schema", in `ledger-events`).

The judge spells each name a second time, in `crates/judge/src/entry.rs`:

| Place | What it spells |
|---|---|
| `event_name` and `events_of` | the event of each act |
| `EVENT_NAMES` | the seventeen events, in the order of the acts |
| `SCHEMA_V1`, `SCHEMA_V2`, `SHARED_V1`, `SHARED_V2` and its own `VERSIONS` | each event's file by its `<Name>`, read with `include_str!` from `schema/`, which `validators` keys by `v<N>.<Name>` |
| `definition_of` | each event's entry's definition |
| `Event::input` and `Event::read` | each event's generated type |

boom's store spells them a third time in `crates/boom/src/ledger.rs`, `raw`, which gives `boom host` the event to commit for a name. The judge's `ledger::names` is a fourth list, of the generated `NAME`s, which nothing calls. See proposal.md for why each spelling is a fault.

timber's fix of the same fault in timber-verify, `timber-verify-reads-each-event-by-the-name-the-store-writes` (timber fa6a1faf), takes each name as a constant from the generated `NAME`, matches on those constants, lists the events that carry nothing for the check in `NO_CLAIM`, and holds the events that it reads and `NO_CLAIM`, sorted together, to the generated `NAMES` in one test. boom takes the same shape, so the family has one way to do this (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).

## Goals / Non-Goals

**Goals:**

- Each name of an event in the code of boom's judge and boom's store comes from the generated Rust, or the compiler checks it against that Rust (`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`).
- A test fails, naming the event, where a version adds an event that the judge neither reads nor classes as carrying nothing (`a-gate-check-fails-what-it-cannot-read@8591711fbf84`).
- A test fails where the generated Rust gains a version that the judge does not hold events to.
- The judge's judgments, its messages for each event that it reads, its tables and the example ledgers do not change.

**Non-Goals:**

- An event of a version that the generated Rust lacks. `each-event-is-critical-unless-its-schema-marks-it-skippable@a3950ca45c87` says what a reader does with it, and boom does not do that yet. This change does not build it.
- Holding events to their schema with weir's `events::check`. That check builds its validator at each call and checks each format, and the judge's validators are built once. The judge keeps its own validators and changes only where their files come from.
- The spelled names in flume, rollway, millpond, weir and the cloud. Each of those repositories makes its own change.
- `schema/` as boom's own folder (`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`). This change does not move it.

## Decisions

### 1. One table of the events that the judge reads

`entry.rs` holds one table, `READINGS`, of the events that the judge reads, in the order of the acts. A `const fn` builds each row from the event's generated type `E`. The row holds `E::NAME`, the function that gives LiveStore's input of the event through `E`, which `Event::input` calls, and the function that holds the arguments to `E`, which `Event::read` calls. Each function is the generic function that the judge already has, `typed::<E>` and `held::<E>`, moved to the module level. `EVENT_NAMES` stays a `pub const` array of seventeen names. A `const` loop fills it from `READINGS`, in order. `Event::input` and `Event::read` find the row of the event's name. Each one first holds the arguments to the event's file with `held_to_schema`, as it does now, so a name that is none of the schema's is refused with the words that it has now: `its event <name> is none of boom's schema`. For a name that the schema holds and the table does not, each refuses with `boom's judge does not read its event <name>`.

Alternatives:

- Match on the generated constants (`v1::Registered::NAME => typed::<v1::Registered>(args)`), as timber does. This keeps two matches of seventeen arms, `input` and `read`, which can drift from each other and from `EVENT_NAMES`. With one table, each event is one row.
- Read each event through the generated `events::Event::read` and match its enum. The compiler would then check that the judge reads each event. But that `read` runs weir's `check`, which builds its validator at each call and checks formats that the judge's validators do not check. The judge would then be slower to replay a store, and an event that counts today could count for nothing. The test of decision 2 gives the same proof with neither cost.

### 2. Two classes, and a test that holds them to `NAMES`

`entry.rs` holds `CARRIES_NOTHING`, the events of the generated Rust that carry nothing for the judge, each its generated `NAME`. It is empty, since the judge reads every event of versions 1 and 2. Its doc comment says what timber's `NO_CLAIM` says: each event of the store's schema is in this list or in `EVENT_NAMES`, and a test holds the two lists to the schema's names, so an event that a new version adds is never passed over unread. The test `entry::tests::each_event_of_booms_store_is_read_or_carries_nothing` sorts `EVENT_NAMES` and `CARRIES_NOTHING` together and compares them with the sorted `crate::events::NAMES`. `assert_eq!` gives both lists, so a failure shows the event that the judge does not class, and an event classed twice makes the lists differ in length.

The judge treats an event of `CARRIES_NOTHING` as one that it does not read. The table of decision 1 has no row for it, so the materializer's read refuses it with `boom's judge does not read its event <name>`, and the entry counts for nothing, as an entry of a name that is none of the schema's does now. The change that first puts an event into the class decides whether the judge should pass over it and write no row, and tests that.

### 3. Each act's events and each entry's definition from the generated names

`event_name` and `events_of` keep their match on the act's name, which is the entry's own word and not an event's name. Each arm gives the generated `NAME`s: `"accepted" => &[v1::Accepted::NAME, v2::Accepted::NAME]`. Rust promotes a slice of constants to `'static`, so the signatures do not change.

`definition_of` gives each event of `EVENT_NAMES` its definition, named by the rule that `ledger-events` states: the `<Name>` of `v<N>.<Name>` in snake case, with `_entry`. A `LazyLock` map built from `EVENT_NAMES` keeps each one, so its signature, `Option<&'static str>`, does not change. It gives none for a name that the judge does not read. The test `a_definition_for_each_event` in `crates/boom/src/tests/events.rs` already holds each definition to the schema by the same rule.

Alternative: keep each definition's name in the row of `READINGS`. That adds seventeen literals, and the rule that names them already exists. Their names come from the event's name, so the rule is enough.

### 4. Each version's files from the generated Rust

The judge drops `SCHEMA_V1`, `SHARED_V1`, `SCHEMA_V2`, `SHARED_V2` and its own `VERSIONS`. It holds `SCHEMAS: [weir_instance::Version<'static>; 2] = [events::v1::SCHEMA, events::v2::SCHEMA]`. `registry` and `validators` read each version's number, its `shared` and its `files` from those. The validators are still built once, with the options that they have now, and keyed by `v<N>.<Name>`, the form that weir's own check splits. The test `entry::tests::the_judges_versions_are_the_generated_versions` holds the numbers of `SCHEMAS` to `crate::events::VERSIONS`, and the keys of `validators` to `crate::events::NAMES`.

The generated `SCHEMA` holds each file as `schema/` holds it, and the test of the generated Rust holds that Rust to `schema/`. So each validator reads the same text that `include_str!` reads now.

### 5. The store finds each event by its generated name

In `crates/boom/src/ledger.rs`, `raw` matches each name against the `NAME` of its raw type, `<Registered as livestore_schema::Event>::NAME`, which `raw_event!` takes from the generated type. `schema` keeps its seventeen `materialize` calls, since LiveStore registers an event by its type. The test `tests::events::the_stores_events_are_the_generated_names` holds the names of `ledger::schema().events()` to the generated `NAMES`, sorted. It also holds that `ledger::raw` gives an event for each of those names and none for `v1.Example`.

The judge's `ledger::names` and boom's re-export of it are removed, with any import that only they used.

### 6. What the tests keep, and what they select by the generated name

The invariant separates two kinds of test:

- A test that asserts a name that a spec states, or makes an event under that name, keeps the name as written, since a spec is prose. If the store's name and the spec's name differ, the test fails. Examples: `event_name("key_added") == "v2.KeyAdded"`, `ledger::raw("v1.Withdrawn", …)`, `cloud_event("v2.Accepted", …)`, the list of files in `each_example_reads_and_writes_back`, and `permission_of`.
- A test that selects events by name takes the generated name, which the compiler checks:
  - In `crates/boom/src/tests/examples.rs`, the `retain`, `filter` and `find` calls of `what_the_examples_hold`, `a_members_acts_among_the_examples`, `a_removal_that_no_example_holds` and `a_name_that_is_not_an_examples` compare with `v2::Rejected::NAME`, `v2::Accepted::NAME`, `v2::PrivateNameRemoved::NAME` and `v2::PrivateNameAdded::NAME` of `boom::events`.
  - `not_held` goes over `boom::events::NAMES`, since `ledger-examples` asks for each event of boom's store schema. An event that carries nothing for the judge still needs an example.
  - The WebAssembly module's test, in `crates/judge/tests/wasm/examples.test.mjs`, selects the note by the act of its entry, `JSON.parse(event.args.signed).act === "noted"`, and not by its event's name. The module has no generated TypeScript to name it by, and a note's act is the entry's own word.

`crates/judge/src/tree.rs` tests the leaf's hash with the made-up name `v1.Example`, which reads no event of boom's. It stays.

## Risks / Trade-offs

- [The class `CARRIES_NOTHING` is empty, so no test exercises what the judge does with a member of it] → Decision 2 keeps the behavior that a name with no row has now: the entry counts for nothing and says why. The change that adds the first member decides that behavior and tests it.
- [`Event::input` and `Event::read` look up a row of seventeen at each event, where a `match` jumped to its arm] → A search of seventeen names costs far less than the schema check that runs before it at each event.
- [The judge's validators now depend on the text of the generated Rust, where they read `schema/` directly] → The test of the generated Rust holds that text to `schema/`, so the two cannot differ on a branch whose tests pass.
- [A test that spells a spec's name must change when a version renames that event] → That is the intent: the rename shows in the spec's delta, and each such test fails until the spec, the test and the store agree.
