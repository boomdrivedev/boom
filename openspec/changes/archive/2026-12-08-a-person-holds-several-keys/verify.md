# Verify: a-person-holds-several-keys

The change holds. The whole checks pass, OpenSpec takes the change, and a
passing test proves each requirement and each scenario of its specs.

The work was checked on `change/a-person-holds-several-keys` at `80737f79`,
which was cut from `bolt/a-person-signs-booms-acts-with-a-passkey`, on
2026-12-08.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-fast` ran one time.
The layer `check-fast` holds each task that has the tag `check-static`, and
the tests of each project too. **Exit 0: all 31 tasks completed, and 3 of
them came from the cache** (`models:typecheck`, `claude-code:format`,
`claude-code:lint`).

| project | tasks | outcome |
|---|---|---|
| `boom` | format, lint, typecheck, test | pass. Unit tests: 1113 passed, 0 failed, 1 ignored (`write_examples`, which runs only when asked). Binary tests: 19 passed. |
| `judge` | format, lint, typecheck, test | pass. Rust: 85 passed. The WebAssembly module in bun: 29 pass, 0 fail. It replays all twelve examples, `keys` and `refused` among them. |
| `claude-code` | format, lint, typecheck, test | pass. Claude Code validated the plugin. |
| `nix` | lint, typecheck, test | pass |
| `site` | format, lint, typecheck, test, build | pass |
| `models` | typecheck | pass (from the cache) |
| `root` | format, toolchain, terms, specs, changes, changes-cases, versions, release, marketplace | pass. `root:specs`: 33 passed, 0 failed. |

moon also logged warnings that it could not write `.moon/cache/outputs` or
the shared blob cache. These come from the read-only cache that each agent's
login sets (`MOON_CACHE=read`). They did not change the outcome of a task.

## OpenSpec

- `openspec instructions apply --change a-person-holds-several-keys --json`
  gives the state `all_done`: 18 of 18 tasks are complete.
- `openspec validate a-person-holds-several-keys --strict`: "Change
  'a-person-holds-several-keys' is valid", exit 0.
- Each `MODIFIED` requirement has the same heading as a requirement in
  `openspec/specs/<capability>/spec.md`. No `ADDED` requirement has the
  heading of a requirement that exists. No `MODIFIED` requirement leaves out
  a scenario of the requirement that it replaces.

## Requirements and scenarios

Unless a row names another file, each test is in
`crates/boom/src/tests/keys.rs`. Each test passed in the run above. A
scenario that a `MODIFIED` requirement keeps without change is proved by
the test that proved it before. Those tests passed too.

### persons-acts

| requirement | scenario | test |
|---|---|---|
| The first owner registers their own key | A store made; Made twice with the same key; Made again with another key | `persons::a_store_made_registers_its_first_owner`, `persons::made_twice_with_the_same_key_adds_nothing`, `persons::made_again_with_another_key_is_refused` |
| | Made again with a key added to the first owner | `made_again_with_a_key_added_to_the_first_owner` |
| Only a security key is registered | A plain key file | `persons::a_plain_key_file_is_refused` (init, register), `a_plain_key_file_added` (key add) |
| | A passkey's key | `persons::a_passkeys_key_registers` |
| Owners register persons | A second person registered; Registered by someone not an owner; A key registered to another | `persons::an_owner_registers_a_second_person`, `persons::a_register_by_someone_not_an_owner_is_refused`, `persons::a_key_registered_to_another_is_refused` |
| | A person registered again with another key | `a_person_registered_again_with_another_key` |
| A person's act is signed with the person present | each of its six scenarios | `persons::signed_without_presence_is_refused`, `persons::signed_by_a_key_not_registered_is_refused`, `persons::a_note_signed`, `persons::a_note_with_no_signature`, `persons::a_withdrawal_with_no_signature`, `note_sends::a_send_with_no_signature` |
| A person's act signs with the key of the settings | An accept with no --key; The batches listed with a key in the settings | the tests of `batches.rs` that prove them, among them `batches::an_accept_signs_with_the_key_of_the_settings` |
| | A key added with no --key | `a_key_added_with_no_key`: exit 0, one signature, and the actor `ada` |
| A passkey signs a person's act | each of its three scenarios | `persons::an_accept_signed_by_a_passkey`, `persons::a_passkeys_signature_without_presence`, `persons::a_passkey_that_the_store_does_not_register` |
| A person holds one key or more | A person with two keys | `a_person_with_two_keys` |
| An owner adds a key to a person | A passkey's key added | `a_passkeys_key_added` |
| | Added by someone not an owner | `a_key_added_by_someone_not_an_owner` |
| | A person that the store does not register | `a_key_added_to_a_person_that_the_store_does_not_register` |
| | A key that another person holds | `a_key_added_that_another_person_holds` |
| | A key added again | `a_key_added_again`: the same answer, and one `key_added` |
| An owner removes a person's key | A security key removed by its fingerprint | `a_security_key_removed_by_its_fingerprint` |
| | A key removed by its public key file | `a_key_removed_by_its_public_key_file` |
| | The person's last key | `the_persons_last_key` |
| | A key that the person never held | `a_key_that_the_person_never_held` |
| | A key removed again | `a_key_removed_again`: the same answer, and one `key_removed` |
| | Removed by someone not an owner | `a_key_removed_by_someone_not_an_owner` |
| A person's act counts by a key held at its place | Signed at the machine and with a passkey | `signed_at_the_machine_and_with_a_passkey`, with `boom verify` exit 0 |
| | Signed by a removed key | `signed_by_a_removed_key` |
| | A removed key's act committed by another program | `a_removed_keys_act_committed_by_another_program`: it counts for nothing, the version stays `proposed`, and the reason is "it is signed by a key removed from bo by entry 5" |
| | An act before the removal | `an_act_before_the_removal` |
| A removed key is never registered again | A removed key added again; A removed key registered to another person | `a_removed_key_added_again`, `a_removed_key_registered_to_another_person` |
| A key's add or removal comes with rule set 8 | A key added under rule set 7 | `a_key_added_under_rule_set_7` |
| boom key show gives the persons' keys | The keys of a person | `the_keys_of_a_person`: the whole JSON answer and the words, and the log does not change |
| | A person that the store does not register | `the_keys_of_a_person_that_the_store_does_not_register` |

The judge's refusals of design decision 3 are one table of cases,
`each_refusal_of_a_keys_act`, with its words compared whole. The refusals
of the input of `boom key` are one table of cases,
`each_refusal_of_boom_keys_input`.

### record-store

| scenario | test |
|---|---|
| A key added and a key removed | `a_key_added_and_a_key_removed_in_the_tables`: `persons` holds `["bo", 0, 2]`, and `keys` holds bo's two rows with `removed_in` 4 and null |
| Tables of the older shape | `tables_of_the_older_shape` |

### record-log

| scenario | test |
|---|---|
| A new entry names its rule set | `signatures::a_new_entry_names_its_rule_set` (`rules` 8 before `actor`) |
| A rule set that this boom does not hold | `signatures::a_rule_set_that_this_boom_does_not_hold` (rule set 9) |

### ledger-events

| scenario | test |
|---|---|
| A proposal's event; An event that names another act; A send's event | `events::a_proposals_event`, `events::an_event_that_names_another_act`, `note_sends::a_sends_event` |
| A key's events | `a_keys_events`: `v1.KeyAdded` and `v1.KeyRemoved`, each of which counts |
| The definition of a proposal's entry; A definition for each event | `events::the_schema_read_by_weir`, `events::a_definition_for_each_event` (thirteen events) |
| A key's add read back | `a_keys_add_read_back`: the actor, the person and a key line with no comment, and the signature verifies by ada's key |
| A key's removal with a field that it does not hold | `events::each_refusal_of_a_signed_parts_form`, the case "a key's removal with a field that it does not hold", which holds to `key_removed_entry`, and the judge's `entry::tests::a_keys_removal_with_a_reason_is_refused` |

### ledger-examples

| scenario | test |
|---|---|
| What the examples hold | `examples::what_the_examples_hold` (thirteen events, rule sets 0 to 8) |
| A table that no example fills; A shape that no example closes; A round that no example sends back; A note not yet sent that no example holds | `examples::a_table_that_no_example_fills`, `examples::a_shape_that_no_example_closes`, `examples::a_round_that_no_example_sends_back`, `examples::a_note_not_yet_sent_that_no_example_holds` |
| Several keys among the examples | `examples::what_the_examples_hold`, which holds the example `keys` (`examples/keys.json`) |
| An added key's act that no example holds | `examples::an_added_keys_act_that_no_example_holds` |
| A removed key's act that no example holds | `examples::a_removed_keys_act_that_no_example_holds` |

The machine's replay (`examples::an_example_replayed`) and the replay of
the WebAssembly module (`judge:test`, bun) both hold each example to its
rows, the table `keys` among them.

### command-line

| scenario | test |
|---|---|
| A key added answered as JSON | `command_line::a_key_added_answered_as_json` |
| A key removed answered as JSON | `command_line::a_key_removed_answered_as_json` |
| The keys answered as JSON | `command_line::the_keys_answered_as_json` |

`command_line::the_commands` finds `key` in `boom --help`, and `add`,
`remove` and `show` in `boom key --help`.

### agent-tools

| scenario | test |
|---|---|
| No person's act listed | `mcp::no_persons_act_listed` |
| An accept asked of the server; A key given to propose; The server holds no key | `mcp::an_accept_asked_of_the_server`, `mcp::a_key_given_to_propose`, `mcp::tests::the_server_holds_no_key` |
| A key's add asked of the server | `mcp::a_keys_add_asked_of_the_server`: `-32602`, the words of the owner's act, and the log does not change |

`mcp::ABSENT` names `key add`, `key remove` and `key show` with the words
of design decision 9, and `each_command_served_or_absent` passes.

## The pages

`README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md` (with the
sections for `boom key add`, `boom key remove` and `boom key show`) and the
skill `using-boom` say what tasks 3.6, 3.7 and 4.2 ask for. `root:terms`,
`root:format`, `site:build` and `claude-code:typecheck` pass.

## Claims

The design proposes the decision
`an-owner-adds-or-removes-a-persons-key-by-a-signed-act@a6cf5f06528e` and
the invariant
`a-persons-act-counts-only-by-a-key-they-held-at-its-place@b495d86f0fa1`.
Both are proposed in Boom and wait on a person. The code and the tests
name them. Until a person accepts them, they do not bind work.
