# Verify

The verify stage of `booms-webassembly-judge-writes-the-signed-part-of-a-persons-act`,
on `change/booms-webassembly-judge-writes-the-signed-part-of-a-persons-act`
at `e949a9f9`, cut from `bolt/a-person-signs-booms-acts-with-a-passkey`.

Outcome: the whole checks pass, every task is done, the change is valid
under `--strict`, and the work meets every requirement and scenario of
its three delta specs. The change is ready to archive.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-fast`, run one
time. `check-fast` holds every task of `check-static`, the tag that the
gate requires, and the tests of each project besides.

- Exit 0. `Tasks: 31 completed (13 cached)` in 3m 32s.
- `judge:test` replayed a pass at the same inputs from moon's cache. Its
  output shows 85 unit tests of the machine's judge passing, and the
  WebAssembly judge in bun: 32 pass, 0 fail, 2 snapshots, the replay of
  each of the eleven examples with its `acts` among them, the test of
  the bytes of an act and the table of the act's refusals.
- `judge:lint` and `judge:typecheck` ran, clippy and cargo check for the
  machine and for `wasm32-unknown-unknown` among them.
- `boom:test`: 1129 passed and 1 ignored in the crate, `write_examples`,
  which writes `examples/` and runs by hand. 19 passed end to end.
- `root:changes`: 4 open changes, each valid under
  `openspec validate --strict` and archiving to specs that validate.
  `root:changes-cases`: every case holds.
- `root:specs`: 33 passed.
- `root:terms` ran with no store, so it said that no term of boom is
  accepted and checked nothing.
- moon warned that it could not write an archive of each task's outputs
  to `.moon/cache/outputs`, since the cache is read-only for an agent. No
  task failed because of it.

## OpenSpec

- `openspec instructions apply --change booms-webassembly-judge-writes-the-signed-part-of-a-persons-act --json`:
  `state` `all_done`. Each of the 12 tasks is done.
- `openspec validate booms-webassembly-judge-writes-the-signed-part-of-a-persons-act --strict`:
  `Change 'booms-webassembly-judge-writes-the-signed-part-of-a-persons-act' is valid`.

## Each requirement and scenario

Each test below passed in the run above.

### judge

**The judge writes the signed part of a person's act on a batch.**
`crates/judge/src/act.rs`'s `written` reads the batches that wait as the
person's accept, takes the one headed by `claim@version`, and writes an
`Act::Accepted` of `batch.proposed()`, or an `Act::Rejected` of them
with `Round::SendBack` naming `state.left_open(..)` or `Round::Drop`, at
`asked.at`, under `judge::RULES`, rule set 8.
`crates/boom/src/tests/acts.rs` compares each signed part, read as
JSON, field by field.

| scenario | test |
|---|---|
| The accept of a ruling | `tests::acts::the_accept_of_a_ruling`: `accepted`, the time `1763424000`, the newest rule set, chuck, `name` and `version` |
| The accept of a narrative | `tests::acts::the_accept_of_a_narrative`: `versions` the narrative's version, then `status-read-from-events@<s>` |
| The send back of a narrative | `tests::acts::the_send_back_of_a_narrative`: `rejected`, `round` `send_back`, both versions, the two notes, paragraph 2 first |
| The drop of a revision | `tests::acts::the_drop_of_a_revision`: `rejected`, `round` `drop`, `Not now.`, the cause and the revision's version, no note |

**The signed part names what its signer had read.** `written` names
`read_up_to` of `fixed` and `tables::head_at(db, fixed)`, and
`signers_last_act` of `tables::last_signed(db, person)`.

| scenario | test |
|---|---|
| An accept read up to the log's last entry | `tests::acts::an_accept_read_up_to_the_logs_last_entry`: number 4, the head at 4, the act hash of entry 1 |
| An accept read up to an earlier entry | `tests::acts::an_accept_read_up_to_an_earlier_entry`: number 3, the head at 3 |

**The judge's signed part counts once its person signs it.** `written`
holds the person to what they had read with `tables::held_to`, moved
from `crates/boom/src/store.rs` to `crates/judge/src/tables.rs`, and
judges the entry with `Proof::ToBeSigned` of the first key that the
person holds, `Person::held`, as rule set 8 lets a person hold one key
or more.

| scenario | test |
|---|---|
| A security key signs the judge's accept | `tests::acts::a_security_key_signs_the_judges_accept`: the entry counts, the version is `accepted`, the batch is gone from `boom accept --waiting --json` |
| A passkey signs the judge's send back | `tests::acts::a_passkey_signs_the_judges_send_back`: a passkey's signature, the entry counts, the narrative's version is `rejected` |
| A key that an owner added signs the judge's accept | `tests::acts::a_key_that_an_owner_added_signs_the_judges_accept`: bo registered with a security key, chuck adds bo's passkey with `boom key add` and removes the security key with `boom key remove`, the passkey signs, the entry counts, the ruling's version is `accepted` |

**The judge refuses an act that would count for nothing.** `written`
refuses, in design decision 1's order and words, an unregistered person,
a batch that waits no more, the accept of a refused batch and an entry
with no head, and gives the judge's words for an entry that it refuses.

| scenario | test |
|---|---|
| A batch that waits no more | `tests::acts::each_refusal_of_an_act`, one table of four cases, each answer compared with its words and the log unchanged |
| The accept of a refused batch | the same table: `Boom refuses this accept: status-read-from-events@<s> is rejected; ...` |
| A person that the store does not register | the same table: `no person bo is registered` |
| An entry at which the tree holds no head | the same table: `the store's tree holds no head at entry 9` |

**The judge gives the bytes that a signature signs over the signed
part.** `crates/judge/src/sign.rs`'s `signed_data` gives the bytes that
SSH's signature format signs in the namespace `boom` with SHA-512, and
`verify_passkey` reads its challenge from them, so the bytes given and
the bytes checked come from one function.

| scenario | test |
|---|---|
| A passkey signs the judge's bytes | `tests::acts::a_passkey_signs_the_judges_bytes`: bo's passkey signs with the judge's `signed_data` as its challenge, `boom::sign::verify` accepts it over the signed part, and the entry counts |

**The module gives a person's act as JSON text.** `crates/judge/src/host.rs`'s
`act` reads the act asked and gives `signed` and `signed_data`, the
base64url with no padding; `crates/judge/src/wasm.rs` exports
`act(asked, read)`.

| scenario | test |
|---|---|
| The bytes of an act from the module | bun: "gives the bytes that a signature signs over the signed part of an act": the accept of the first batch of `claims` decodes to bytes that begin with `SSHSIG` and end with the SHA-512 of `signed` |

**The module refuses an act that it does not read.** `host::act` checks
JSON, an object, each field in order, the act's word, `at` and `fixed`
as whole numbers to 2^53 − 1, the fields' forms and unknown fields, and
a reason with an accept, then gives `written`'s refusals.

| scenario | test |
|---|---|
| Each refusal of an act | bun: "refuses an act that it does not read, or that the judge refuses, saying why": one table of 18 cases after `narratives`, each an `Error` whose message is its inline snapshot |

**Each build gives each example's acts.**

| scenario | test |
|---|---|
| An example's acts by the native judge | `tests::examples::the_acts_of_an_example_replayed`, and `an_example_replayed`, which compares `acts` with the tables |
| An example's acts by the WebAssembly judge | bun: "makes the rows ..., the book and the acts of the example <name>", one test for each of the eleven examples |
| An act that the WebAssembly judge does not make | bun: "names the example, acts and the act where an act is not the judge's": the first act of `claims` with its rule set lowered by one gives `claims: acts differs at its act 0: ` |

### ledger-examples

**Boom publishes its examples beside its schema.** Each file of
`examples/` holds `acts` after `book`, written from its events of rule
set 8, the example `keys` among them; every act's signed part names
rule set 8.

| scenario | test |
|---|---|
| The examples' folder | `tests::examples::the_examples_folder`: each file's keys, `acts` among them, an array |

**An example's acts end the round on each batch that waits.**
`crates/boom/src/tests/examples.rs` makes them through
`boom_judge::host::act`, for each batch of `waiting`: the accept where
`refused` is null, the send back (`Not now.` where the batch gives no
note), the drop with `Not now.`, at the time of the last entry and read
up to the last event. `narratives` holds 8 acts for 3 batches, the
refused `pricing` with 2; `claims` 6 for 2; `older-forms` 12 for 4;
`accepts-and-rejects`, `keys`, `pages` and `refused` 3 for 1; `lineage`,
`passkeys`, `rounds` and `sends`, with no batch that waits, none.

| scenario | test |
|---|---|
| The acts of an example replayed | `tests::examples::the_acts_of_an_example_replayed` |
| The acts of a refused batch | `tests::examples::the_acts_of_a_refused_batch`: `pricing` gives `send_back` and `drop`, each `rejected`, and no accept |
| An example with no batch that waits | `tests::examples::an_example_with_no_batch_that_waits`: `lineage` gives `acts` empty |

### narrative-page

**The page's act is the one that the judge writes.** `page.rs`'s `act`
asks `act::written` through `cli::write_act` with the batch's head, the
person of the settings' key, the clock's time, the reason and
`Store::fixed`, now public; `write_act` tells the person what the act
takes, signs the signed part as written, and appends it, asking again
with the store's `fixed` where the append is refused for
`signers_last_act`. The page's earlier tests of its acts pass.

| scenario | test |
|---|---|
| An accept from the page is the judge's | `tests::page_acts::an_accept_from_the_page_is_the_judges`: 303, the entry appended holds the judge's signed part and counts |
| A send back from the page is the judge's | `tests::page_acts::a_send_back_from_the_page_is_the_judges`: two notes, 303, the entry appended holds the judge's signed part and counts |

## Pages and claims

- `README.md` and `CLAUDE.md` say that the judge writes the signed part
  of a person's accept, send back or drop of a batch, with the bytes
  that a signature signs over it, that the module gives them as JSON
  text, and that each example holds `acts`.
- Design decision 7's claim is in Boom:
  `booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch@931a20e38fe1`,
  proposed at entry 3667, binding boom and boomdrive-cloud. It waits on
  a person's accept.
