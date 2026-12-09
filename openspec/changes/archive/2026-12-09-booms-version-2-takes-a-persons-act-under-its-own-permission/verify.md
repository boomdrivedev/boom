# Verify

The verify stage of `booms-version-2-takes-a-persons-act-under-its-own-permission`,
on `change/booms-version-2-takes-a-persons-act-under-its-own-permission`
at `0c1473c4`, cut from `bolt/booms-store-takes-a-persons-act-in-version-2`.

Outcome: the whole checks pass, every task is done, the change is valid
under `--strict`, and the work meets every requirement and scenario of
its three delta specs. The change is ready to archive.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-fast`, run one
time. `check-fast` holds every task of `check-static`, the tag that the
gate requires, and the tests of each project besides.

- Exit 0. `Tasks: 31 completed (8 cached)` in 3m 59s. The eight replays
  are of projects that the change does not touch: `models:typecheck`,
  `site:format`, `site:lint`, `site:typecheck`, `nix:lint` and the
  plugin's `format`, `lint` and `typecheck`.
- `judge:test` ran: 86 unit tests of the machine's judge pass,
  `entry::tests::each_acts_event_is_one_of_its_events` among them, and
  the WebAssembly judge in bun: 36 pass, 0 fail, 3 snapshots, 312
  `expect()` calls, the replay of each of the twelve examples with its
  `acts` and their `authors` among them, `cloud-acts` too.
- `judge:lint` and `judge:typecheck` ran, clippy and cargo check for the
  machine and for `wasm32-unknown-unknown` among them, and the check of
  the judge's dependencies.
- `boom:test`: 1145 passed and 1 ignored in the crate, `write_examples`,
  which writes `examples/` and runs by hand. 19 passed end to end.
- `boom:format`, `boom:lint`, `boom:typecheck` and `judge:format` ran
  and pass.
- `claude-code:test`: the session hook and the write hook pass every
  case.
- `root:changes`: 4 open changes, each valid under
  `openspec validate --strict` and archiving to specs that validate.
  `root:changes-cases`: every case holds. `root:specs`: 33 passed.
- `root:terms` ran with no store, so it said that no term of boom is
  accepted and checked nothing.
- moon warned that it could not write an archive of each task's outputs
  to `.moon/cache/outputs`, since the cache is read-only for an agent. No
  task failed because of it.

## OpenSpec

- `openspec instructions apply --change booms-version-2-takes-a-persons-act-under-its-own-permission --json`:
  `state` `all_done`. Each of the 9 tasks is done.
- `openspec validate booms-version-2-takes-a-persons-act-under-its-own-permission --strict`:
  `Change 'booms-version-2-takes-a-persons-act-under-its-own-permission' is valid`.

## The schema

`schema/v1/` does not change in the change's commits. In `schema/v2/`,
`Accepted.schema.json` and `Rejected.schema.json` differ from version
1's only in `x-permission`, `boomdrive.record.accept`, and in their
titles, descriptions and examples. `shared.schema.json`'s `named`,
`accepted_entry` and `rejected_entry` are version 1's but for their
descriptions. `crates/judge/src/events/v2.rs` is what weir writes:
`events::the_generated_rust_is_what_weir_writes` passes.

## Each requirement and scenario

Each test below passed in the run above.

### ledger-events

**One event for each act.** `crates/judge/src/entry.rs`'s `events_of`
gives `v1.Accepted` or `v2.Accepted` for an accept, `v1.Rejected` or
`v2.Rejected` for a reject, and `event_name`'s one event for each other
act. `Event::check` holds an event's name to one of them. `event_name`
stays `v1.Accepted` and `v1.Rejected`, the events that boom writes.

| scenario | test |
|---|---|
| A proposal's event | `tests::events::a_proposals_event` |
| An event that names another act | `tests::events::an_event_that_names_another_act` |
| A version 2 accept that names another act | `tests::events::an_event_that_names_another_act`, its case of `v2.Accepted` whose signed part names `rejected`, in a store that speaks versions 1 and 2 |
| A send's event | `tests::note_sends::a_sends_event` |
| A key's events | `tests::keys::a_keys_events` |

**The schema names each event and its permission.**

| scenario | test |
|---|---|
| The schema read by weir | `tests::events::the_schema_read_by_weir`: `v2.Accepted` and `v2.Rejected` with `boomdrive.record.accept`, each other event with `boomdrive.host.report` |
| The events of each version | `tests::events::each_example_reads_and_writes_back`: eleven events of version 1, `Accepted`, `KeyAdded`, `KeyRemoved` and `Rejected` of version 2, each example read and written back |

**The schema describes each entry's signed part.**

| scenario | test |
|---|---|
| The definition of a proposal's entry | `tests::events::the_schema_read_by_weir` |
| A definition for each event | `tests::events::a_definition_for_each_event`, of fifteen events |

`tests::events::every_entry_that_boom_writes` holds every seeded accept
to `accepted_entry` and every reject to `rejected_entry` of both
versions.

**Boom offers only the versions that the cloud's pin marks spoken.**
`ledger::SPOKEN` stays version 1 alone.

| scenario | test |
|---|---|
| Boom offers version 1 alone | `tests::events::boom_offers_version_1_alone` |
| A key's act where the store speaks version 1 alone | `tests::keys::a_keys_events_where_the_store_speaks_version_1_alone` |
| A member's act where the store speaks version 1 alone | `tests::member_acts::a_members_act_where_the_store_speaks_version_1_alone`: the commit is refused naming version 2, and the log and the ruling's status are as before |

**A member's act in version 2 is the act of version 1.**
`crates/boom/src/ledger.rs` gives `v2.Accepted` and `v2.Rejected` a raw
event and a materializer through the judge, and `raw` takes their names.

| scenario | test |
|---|---|
| A member's accept as the cloud writes it | `tests::member_acts::a_members_accept_as_the_cloud_writes_it` |
| A member's send back as the cloud writes it | `tests::member_acts::a_members_send_back_as_the_cloud_writes_it`: the narrative `rejected`, and the note's `sent_in` the entry's number |
| A member's accept of their own proposal | `tests::member_acts::a_members_accept_of_their_own_proposal`: counts for nothing, "waits on another person", the ruling `proposed` |
| A version 2 reject with a field that it does not hold | `tests::member_acts::a_version_2_reject_with_a_field_that_it_does_not_hold` |

In the last scenario, the reason that `boom log --json` gives is the
judge's reading of the signed part, ``unknown field `by` ``: a field that
`rejected_entry` does not hold. The test holds the same signed part to
`rejected_entry` with `held_to_definition`, which fails at its root by
`additionalProperties`. The archived scenario "A key's removal with a
field that it does not hold" reads `key_removed_entry` the same way.

**Boom writes a person's act as version 1.**

| scenario | test |
|---|---|
| An accept on a machine where the store speaks version 2 | `tests::member_acts::an_accept_on_a_machine_where_the_store_speaks_version_2`: one new event, `v1.Accepted` |
| A send back on a machine where the store speaks version 2 | `tests::member_acts::a_send_back_on_a_machine_where_the_store_speaks_version_2`: one new event, `v1.Rejected`, saying `send_back` |

### judge

**The judge gives the author of each version that a person's act
names.** `crates/judge/src/act.rs`'s `authors` reads the signed part,
takes the versions of an `Act::Accepted` or an `Act::Rejected` in their
order, gives each the `proposer` of its version in the judge's state of
the tables, and `by_author` where the person is one of them.
`crates/judge/src/host.rs`'s `authors` gives it as JSON text.

| scenario | test |
|---|---|
| The accept of an agent's ruling | `tests::authors::the_accept_of_an_agents_ruling`, by `act::authors` and by `host::authors` as JSON |
| The send back of a narrative's batch | `tests::authors::the_send_back_of_a_narratives_batch` |
| The drop of a person's own proposal | `tests::authors::the_drop_of_a_persons_own_proposal`: `by_author` true |

**The judge refuses a signed part whose authors it does not give.**

| scenario | test |
|---|---|
| A version that the tables do not hold | `tests::authors::a_version_that_the_tables_do_not_hold` |
| A signed part of another act | `tests::authors::a_signed_part_of_another_act` |

**The module gives the authors of a person's act as JSON text.**
`crates/judge/src/wasm.rs` exports `authors(signed, read)`, which
throws the judge's words.

| scenario | test |
|---|---|
| The authors of an act from the module | the WebAssembly test "gives the authors of an act: its person, each version with its author, and whether the person proposed one" |
| Each refusal of the authors of an act | the WebAssembly test "refuses the authors of a signed part that it does not give them for, saying why", an inline snapshot of four refusals: text that is not an entry, a note's signed part, an agent's signed part and a version that the tables do not hold |

The test of the module's exports names `authors`.

**Each build gives each example's acts.**

| scenario | test |
|---|---|
| An example's acts by the native judge | `tests::examples::an_example_replayed` and `tests::examples::the_acts_of_an_example_replayed`, each act with its `authors` |
| An example's acts by the WebAssembly judge | the WebAssembly replay of each of the twelve examples, which asks `authors` for each act's `signed` |
| An act that the WebAssembly judge does not make | the WebAssembly test "names the example, acts and the act where an act is not the judge's" |
| Authors that the WebAssembly judge does not give | the WebAssembly test "names the example, acts and the act where an act's authors are not the judge's" |

### ledger-examples

**The examples hold each event, rule set, table and shape of batch.**

| scenario | test |
|---|---|
| What the examples hold | `tests::examples::what_the_examples_hold`, of fifteen events |
| A table that no example fills | `tests::examples::a_table_that_no_example_fills` |
| A shape that no example closes | `tests::examples::a_shape_that_no_example_closes` |
| A round that no example sends back | `tests::examples::a_round_that_no_example_sends_back` |
| A note not yet sent that no example holds | `tests::examples::a_note_not_yet_sent_that_no_example_holds` |
| An event that no example holds | `tests::examples::what_the_examples_hold`: with each `v2.Rejected` event taken out, the check names `the event v2.Rejected` alone |

**An example's acts end the round on each batch that waits.** Each act
of each example's `acts` gives `authors`: 40 acts in eight examples, and
none in `lineage`, `passkeys`, `rounds` and `sends`, whose `waiting` is
empty.

| scenario | test |
|---|---|
| The acts of an example replayed | `tests::examples::the_acts_of_an_example_replayed` |
| The acts of a refused batch | `tests::examples::the_acts_of_a_refused_batch` |
| An example with no batch that waits | `tests::examples::an_example_with_no_batch_that_waits` |

**The examples hold a member's acts as the cloud writes them.**
`examples/cloud-acts.json`: two `v1.Registered`, three `v1.Proposed`, a
`v1.Noted`, bo's `v2.Accepted` and two `v2.Rejected` signed by bo's
passkey, ada's `v1.Proposed` with her key and ada's `v2.Accepted` of it,
which counts for nothing. Its `accepter` is ada, and its `acts` are the
send back and the drop of `currency-codes-are-upper-case`, each with
`by_author` true.

| scenario | test |
|---|---|
| A member's acts among the examples | `tests::examples::a_members_acts_among_the_examples` |
| The acts of an author's own batch | `tests::examples::the_acts_of_an_authors_own_batch` |

## The pages

`README.md` and `CLAUDE.md` say that version 2 holds a member's accept
and reject, `v2.Accepted` and `v2.Rejected` under
`boomdrive.record.accept`, which the cloud writes; that boom writes a
person's act as version 1 and reads both; that the judge gives the
authors of a person's act, which the module exports as `authors`; and
that the example `cloud-acts` holds a member's acts.
