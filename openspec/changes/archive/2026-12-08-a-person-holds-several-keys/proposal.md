# Proposal

## Why

A person signs boom's acts at their machine with a security key and in
a browser with a passkey
(`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`, points
2 and 4), and boom's judge verifies both forms from rule set 7. But a
store registers one key to each person, and no act changes it, so a
person signs with one device alone, and a lost or stolen key stays the
person's key for good. The drive's page, where a person signs with a
passkey, needs a person who holds the passkey beside the key at their
machine.

## What Changes

- A person holds one key or more. Their registration gives them their
  first key.
- An owner adds a security key to a registered person with
  `boom key add <person> <public-key-file>`, an act signed by the
  owner's key: the entry `key_added`, the event `v1.KeyAdded`.
- An owner removes a person's key with `boom key remove <person> <key>`,
  the key named by its public key file or its fingerprint: the entry
  `key_removed`, the event `v1.KeyRemoved`. Boom refuses to remove a
  person's last key.
- Boom takes a person's act signed by any key that the person held at
  the act's place in the log: registered or added by a counted entry
  before it, and removed by none before it. A removal never changes an
  act before it.
- Boom never registers or adds again a key that it removed from a
  person.
- `boom key show [<person>]` gives each person's keys, held and removed,
  with each key's fingerprint and the entries that added and removed it.
- Boom's rule set becomes 8. The judge counts `key_added` and
  `key_removed` only from rule set 8. An older boom says that a newer
  boom judges an entry of rule set 8.
- The table `persons` loses its column `key`, and a new table `keys`
  gives each key of each person, with the entry that added it and the
  entry that removed it. Each store builds its tables again from its
  log the first time the new boom opens it.
- `boom mcp` serves no tool that adds, removes or shows a key.
- The examples gain `keys`, a person who signs with a security key and
  with a passkey, and whose security key an owner removes. Every example
  is written again under rule set 8.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `persons-acts`: a person holds several keys; an owner adds and
  removes a key; an act counts by a key that its person held at its
  place; a removed key is never registered again; `boom key show`.
- `record-log`: each new entry names rule set 8, and an entry of rule
  set 9 is one that a newer boom judges.
- `ledger-events`: the events `v1.KeyAdded` and `v1.KeyRemoved` and
  their entries' definitions, thirteen events in all.
- `ledger-examples`: the examples hold the thirteen events, an entry of
  each rule set from 0 to 8, and a person who holds several keys.
- `record-store`: the tables `persons` and `keys`.
- `command-line`: the commands `key add`, `key remove` and `key show`.
- `agent-tools`: no tool adds or removes a key.

## Impact

- Code: `crates/judge/src/entry.rs` (the acts `key_added` and
  `key_removed`), `crates/judge/src/judge.rs` (a person's keys, rule
  set 8, and the check of a person's signature by the keys held at its
  place), `crates/judge/src/ledger.rs` and `crates/judge/src/tables.rs`
  (the tables `persons` and `keys`), `crates/judge/src/events/` (what
  weir writes from the schema), `crates/boom/src/cli.rs` (`boom key`,
  `boom init`, `boom register`, `boom log`), `crates/boom/src/settings.rs`
  and `crates/boom/src/mcp.rs`.
- Schema: `schema/v1/KeyAdded.schema.json`,
  `schema/v1/KeyRemoved.schema.json` and their definitions in
  `schema/v1/shared.schema.json`.
- Tests: a new `crates/boom/src/tests/keys.rs`, and
  `crates/boom/src/tests/persons.rs`, `events.rs`, `signatures.rs`,
  `examples.rs`, `command_line.rs` and `mcp.rs`.
- Examples: every file of `examples/`, written again under rule set 8,
  and a new `examples/keys.json`.
- Pages: `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md`
  and the skill `using-boom`.
- A reader of the store's tables, such as the drive's page, reads a
  person's keys from `keys`, not from `persons`.
- An older boom judges no entry of rule set 8.
- The drive's page, where a person makes a passkey and an owner adds
  its key, is the drive's, and not this change.
