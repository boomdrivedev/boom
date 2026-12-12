# Verify: boom-refuses-a-version-that-names-a-private-name

Verified on `change/boom-refuses-a-version-that-names-a-private-name` at
`84d88229`, cut from `bolt/boom-keeps-private-names-out`, on 2026-12-12.

## The checks

`sluice exec bolt/boom-keeps-private-names-out`, with no command, ran
the checks that the head touches against the bolt and exited 0:
14 tasks completed, 13 passed, their results recorded under their keys
for `84d8822`. The bolt's gate is `#check-static` alone, so no test ran
in it, and this stage ran no other suite: each task of `tasks.md` names
the test run that proves its scenarios, and the apply stage ticked each
task.

## OpenSpec

- `openspec instructions apply --change
  boom-refuses-a-version-that-names-a-private-name --json` gives
  `"state": "all_done"`: the sixteen tasks of `tasks.md`, 1.1 to 6.2,
  are each done.
- `openspec validate boom-refuses-a-version-that-names-a-private-name
  --strict` gives `Change 'boom-refuses-a-version-that-names-a-private-name'
  is valid`.

## The specs against the work

Every test that a task names exists, and each one holds its scenario's
WHEN and THEN:

| spec | requirements | scenarios | where they are proved |
|---|---|---|---|
| private-names | 15 | 30 | `crates/boom/src/tests/private_names.rs`; `log.rs` `a_private_names_entry_in_the_log`; `mcp.rs` `no_act_of_the_list_listed`, `a_private_names_add_asked_of_the_server` |
| record-store | 1 | 2 | `private_names.rs` `a_table_of_the_list`, `a_table_of_the_list_built_again` |
| ledger-events | 3 modified, 1 added | 12 | `private_names.rs` `a_private_names_events`, `a_private_names_add_read_back`, `a_private_names_removal_with_a_field_that_it_does_not_hold`; `events.rs` `the_schema_read_by_weir`, `each_example_reads_and_writes_back`, `a_definition_for_each_event`, `every_entry_that_boom_writes` |
| ledger-examples | 1 modified, 1 added | 9 | `examples.rs`, with `a_private_list_among_the_examples`, `a_removal_that_no_example_holds`, `a_name_that_is_not_an_examples`, and rule sets `0..=RULES` with `RULES` 9 |
| record-log | 1 modified | 2 | `signatures.rs` `a_new_entry_names_its_rule_set` (rule set 9), `a_rule_set_that_this_boom_does_not_hold` (rule set 10) |
| command-line | 1 | 2 | `private_names.rs` `a_name_added_answered_as_json`, `a_name_removed_answered_as_json` |

What the reading found:

- **No name in any answer.** Each test of an answer, a refusal, the log
  and the MCP server asserts that neither standard output nor standard
  error holds the name in any case, and `each_refusal_of_a_private_names_act`
  asserts it of each reason that the judge gives.
- **Before any key signs.** `a_persons_proposal` asserts that the key
  signed nothing and was asked nothing, and `support::Place::refused`
  asserts exit 2 and a log as it was for every refusal.
- **Each text of a version.** `each_text_of_a_version` has one case for
  each text that the requirement names: the claim's name, the statement,
  the body, an SVG image's text, the provenance, a term's old words, a
  context's paths, an origin, an answer's words and a supersession's
  reason; `an_import_of_a_record_that_names_a_client` covers a record's
  texts, with `--dry-run` refused the same.
- **"Compared as a snapshot".** The tables of cases compare each case's
  words whole against the words written in the test, as the repository's
  other tables of cases do (`wrong-input-is-one-table-of-cases-for-each-input`);
  the repository keeps no snapshot files.
- **"A supersession that copies the body".** `boom supersede <name>
  <new-name>` copies the kept body of `<new-name>` where it is an
  accepted claim, and a new claim takes a statement and no body. The test
  runs `boom supersede a-single-way one-way`, `one-way` being the
  accepted decision whose line 4 names the client, so the version copies
  that body: the one reading of the scenario under which a supersession
  copies a body.
- **The schema.** `git rev-parse HEAD:schema/v1` gives
  `831bc9d9bcfa79875ceae8fb4e14e613546ab36b`, and `schema/v2/` holds
  `PrivateNameAdded.schema.json` and `PrivateNameRemoved.schema.json`.
- **The pages.** `README.md`, `CLAUDE.md` and
  `site/src/content/docs/commands.md` give the list and the two commands
  with `Example` names; the skill `proposing-claims` says the refusal and
  the role to write in a name's place, and `using-boom` names the two
  commands among an owner's acts.

## The claims

`boom-refuses-a-version-that-names-a-private-name@3d75ddf125a9` and
`public-design-names-no-client@511893be3f0a` are accepted, and the
work cites each where it relies on it.

## Outcome

The checks pass and the work holds every requirement and scenario of
the change's six specs. The change is archived.
