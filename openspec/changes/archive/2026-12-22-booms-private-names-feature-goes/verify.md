# Verify: booms-private-names-feature-goes

Verified on 2026-12-22 at `e9de384c`, on
`change/booms-private-names-feature-goes`, against
`bolt/boom-holds-nothing-for-private-names` at `67b487e`, as origin was
fetched at 09:49 UTC that day.

**Verdict: the work holds.** The checks pass, all 16 tasks are done,
`openspec validate --strict` passes, and each requirement of the five
delta specs is met.

## The checks

Run once, with no command: `sluice exec
bolt/boom-holds-nothing-for-private-names`. Exit 0: `Tasks: 22
completed`, `passed: 21 tasks`, in 5m 9s. The 22nd is `site:install`, on
which the site's tasks depend. sluice left out `site:archive`, which runs
only in forge.

- `boom:test`: 1323 passed, 0 failed, 1 ignored (`write_examples`, run by
  hand); the end-to-end suite, 26 passed.
- `judge:test`: 117 passed on the machine; the WebAssembly module in bun,
  40 pass, 0 fail.

The warnings failed no task: cargo-deny finds no license in the manifests
of the livestore crates, and the plugin's validation gives one warning.

## OpenSpec

- `openspec instructions apply --change booms-private-names-feature-goes --json`:
  `state` `all_done`, 16 tasks, 16 complete, 0 remaining.
- `openspec validate booms-private-names-feature-goes --strict`:
  `Change 'booms-private-names-feature-goes' is valid`.

## The specs against the work

### ledger-events

Each test is of `boom:test`, and passed in the run above.

| Requirement | Scenario | Test |
|---|---|---|
| Each act is one event | A proposal's event | `events::a_proposals_event` |
| | An event that names another act | `events::an_event_that_names_another_act` |
| | A version 2 accept that names another act | `events::an_event_that_names_another_act` |
| | A send's event | `note_sends::a_sends_event` |
| | A key's events | `keys::a_keys_events` |
| | An intent's events | `intents::an_intents_events` |
| | A version that names its intents | `events::a_version_that_names_its_intents` |
| | A version that names its intents in version 1 | `events::a_version_that_names_its_intents_in_version_1` |
| The schema names each event and its permission | The schema read by weir | `events::the_schema_read_by_weir` |
| | The events of each version | `events::each_example_reads_and_writes_back` |
| Boom speaks versions 1, 5, 6 and 7 | Boom offers versions 1, 5, 6 and 7 | `events::boom_offers_versions_1_5_6_and_7` |
| | A key's act where the store does not speak version 2 | `keys::a_keys_events_where_the_store_does_not_speak_version_2` |
| | A member's act where the store does not speak version 2 | `member_acts::a_members_act_where_the_store_does_not_speak_version_2` |
| | An intent's act where the store speaks version 1 alone | `intents::an_intents_act_where_the_store_speaks_version_1_alone` |

"Each act is one event" keeps every scenario of "One event for each act"
but the one of a private name.

### The removed requirements

- `private-names`, `command-line`: the module, the two commands, their
  answer, the check at each write and in the imports, and the two rows of
  `boom mcp` are gone. `boom log --json` gives `signed` and `signature`
  of every entry, with no case for an act.
- `ledger-events`: the two events, their definitions and their acts are
  gone. `schema/v2/` holds four events, and its `shared.schema.json` has
  the published SHA-256, `fe715c61…d0fa78`.
- `record-store`: the table `private_names` is gone from the store's
  tables and from each example.
- `ledger-examples`: `private-names.json` is gone. `refused.json` lost
  its last event alone, and every other example keeps its events and its
  other tables as they were, compared as JSON with the bolt's.

The design's search over the tree outside `openspec/` prints nothing and
exits 0.

Task 4.5 was run again. On a copy of the one store of this host, the new
build answers `The tree holds, to entry 7772` and `No table differed from
the replay`. The copy was then deleted.

## Notes, none of which holds the change back

- Four comments of `crates/boom/src/tests/` (`events.rs`, `intents.rs`,
  `keys.rs`, `member_acts.rs`) cite
  `boom-speaks-each-published-version-of-its-store-that-it-holds-whole`.
  That claim was withdrawn in entry 5972 and never accepted. boom now
  holds version 2 whole and does not speak it, so the citations no longer
  explain the tests. No accepted claim is departed from.
- The accepted `public-design-names-no-client@511893be3f0a` still says in
  its body that Boom holds the rule by a private list. That is a claim's
  text, outside this change.
