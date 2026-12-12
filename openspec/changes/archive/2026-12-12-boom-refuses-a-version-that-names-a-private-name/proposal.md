# Proposal

## Why

No claim, narrative, figure or design page names a client, a client's
machine or a private person (`public-design-names-no-client`). Boom
stops a write that holds an old word of an accepted term, and nothing
else, so a client's name reached a claim, a narrative and a figure on
2026-12-11 with no check. The person's ruling is that a drive's store
holds a private list of names, that an owner adds or removes a name by a
signed act, that no page or export shows the list, and that
`boom propose` refuses a version that holds a name of the list
(`boom-refuses-a-version-that-names-a-private-name`).

## What Changes

- A drive's store holds a private list of names: clients, their
  machines and private people. An owner adds a name with
  `boom private-names add <name>` and removes one with
  `boom private-names remove <name>`, each an act that the owner's key
  signs: the entries `private_name_added` and `private_name_removed`,
  the events `v2.PrivateNameAdded` and `v2.PrivateNameRemoved`.
- Boom's rule set becomes 9. The judge counts the two acts only from
  rule set 9 and only by an owner. An older boom says that a newer boom
  judges an entry of rule set 9.
- The store's new table `private_names` holds each name of the list,
  with the entry that added it and the entry that removed it.
- `boom propose`, `boom supersede`, `boom import adr` and
  `boom import rules` refuse a version that holds a name of the list,
  before any key signs: in its name, its statement, its body, the text
  of an SVG image that it names, its provenance, or another text of its
  entry. The refusal names each field and line that holds a name, and
  never the name, and boom appends nothing.
- A name matches as its words in order, in any case, accent or form of
  a word, on one line or across lines, and never inside a longer word.
  No marker allows a name, as `boom: allow` allows an old word.
- No answer, page or tool of boom gives a name of the list.
  `boom log` names a private name's entry by its act and its owner, and
  its JSON gives the entry with no signed part and no signature. No
  command shows the list.
- `boom mcp` serves no tool that adds or removes a private name.
- The examples gain `private-names`: an owner who adds two names and
  removes one, and a person who is no owner whose add counts for
  nothing. Every example is written again under rule set 9.

## Capabilities

### New Capabilities

- `private-names`: the drive's private list of names, an owner's add and
  removal of a name, the refusal of a version that holds a name of the
  list, and the outputs of boom that never give a name of it.

### Modified Capabilities

- `record-log`: each new entry names rule set 9, and an entry of rule
  set 10 is one that a newer boom judges.
- `ledger-events`: the events `v2.PrivateNameAdded` and
  `v2.PrivateNameRemoved`, their entries' definitions and their files,
  seventeen events in all.
- `ledger-examples`: the examples hold the seventeen events and an
  entry of each rule set from 0 to 9.
- `record-store`: the table `private_names`.
- `command-line`: the commands `private-names add` and
  `private-names remove`.

## Out of scope

- Naming version 2 in `ledger::SPOKEN`. A later change of boom does it
  once boomdrive-cloud's pin of boom's store on main marks version 2
  spoken (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).
  Until then each store speaks version 1 alone, `boom private-names add`
  is refused naming version 2, the list holds no name, and the check of
  a version finds none.
- Point 3 of `boom-refuses-a-version-that-names-a-private-name`: boom's
  write hook stops a write of a design page that holds a name of the
  list. Which files are design pages is a question of its own, since the
  hook sees every write in a repository that Boom serves, and a client's
  own repository holds its client's name.
- The acts of an agent that are not a version: a withdrawal, a change
  record and another tool's entry. A person's note and the reason of a
  reject are a person's words.
- The cloud's pages. The judge's WebAssembly module gives the table
  `private_names` with the other tables, so the cloud materializes the
  store, and boomdrive-cloud shows no row of it.

## Impact

- Code: `crates/judge/src/entry.rs` (the two acts, their form and their
  events), `crates/judge/src/judge.rs` (rule set 9, the owner's check,
  the list in `State`), `crates/judge/src/ledger.rs` and
  `crates/judge/src/tables.rs` (the table `private_names`),
  `crates/judge/src/events/v2.rs` (what weir writes from the schema),
  `crates/boom/src/terms.rs` and a new `crates/boom/src/private_names.rs`
  (the check of a version's texts), `crates/boom/src/cli.rs` (the
  commands, the check in `propose`, `supersede` and the imports, and
  `boom log`), `crates/boom/src/ledger.rs` and `crates/boom/src/mcp.rs`.
- Schema: `schema/v2/PrivateNameAdded.schema.json`,
  `schema/v2/PrivateNameRemoved.schema.json` and their definitions in
  `schema/v2/shared.schema.json`. Version 1 does not change.
- Tests: a new `crates/boom/src/tests/private_names.rs`, and
  `crates/boom/src/tests/events.rs`, `examples.rs`, `log.rs`, `mcp.rs`
  and `tables.rs`.
- Examples: every file of `examples/`, written again under rule set 9,
  and a new `examples/private-names.json`.
- Pages: `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md`,
  and the skills `using-boom` and `proposing-claims`.
- The tables change shape, so each store builds them again from its log
  the first time that the new boom opens it.
- An older boom judges no entry of rule set 9.
