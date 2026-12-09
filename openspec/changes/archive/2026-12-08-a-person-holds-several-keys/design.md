# Design

## Context

See proposal.md, Why. A store registers a person with one key today.
`Act::Registered { person, key, owner }` is the only act that names a
key, and `judge::Person` holds one `key: PublicKey`. The judge checks a
person's signature against that key in `check_person` and in
`signed_by`; `State::person_by_key` finds a person by their key for
`boom`'s commands (`person_of` in `cli.rs`, `settings::signing`), for
`boom init` run again and for the words of a signature by another
person's key. The table `persons` holds `name`, `key`, `owner` and
`registered_in`, and `tables::load_persons` reads it back.

Claims that bind this design:

- `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`: a
  person signs at their machine with a security key and in a browser
  with a passkey (points 2 and 4); boom registers only a security key
  (point 3); the key signs each act of a person but a withdrawal and a
  send (point 6).
- `owner`: an owner registers the persons, their keys and the
  repositories of a store.
- `signing-identities-are-events-in-the-same-log` (boomdrive-cloud):
  the registration and the revocation of a member's passkey are events
  in the log, and a check of a signature reads what the log held at its
  event's place. Boom keeps the same rule for its own store.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: the two new
  acts come with a new rule set.
- `events-are-appended-never-changed` and `status-read-from-events`: a
  removal is a new entry, and a person's keys are read from the events.
- `each-tool-records-the-acts-on-what-it-owns`: boom owns the keys that
  verify a boom act, so its own store records each add and removal.
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed`: the two
  acts are signed acts, with `read_up_to` and `signers_last_act`.
- `a-stores-schema-holds-one-file-for-each-event-with-its-permission`,
  `booms-schema-describes-each-entry-in-a-definition-named-for-its-event`
  and `each-stores-events-have-one-schema-and-one-generator`: the two
  events, their definitions, and the Rust that weir writes.
- `boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`:
  no tool adds or removes a key.
- `boom-keeps-the-persons-key-in-its-own-settings`: the new commands
  sign with the key of Boom's settings where no `--key` is given.
- `boom-publishes-example-ledgers-that-its-tests-replay`,
  `wrong-input-is-one-table-of-cases-for-each-input` and
  `logic-is-tested-as-units-and-few-tests-run-the-binary`: the examples
  and the tests.
- `views-computed-from-the-ledger`: the table `keys` is computed from
  the log.

## Goals / Non-Goals

**Goals:**

- A person holds several keys, and their act counts by any key that
  they held at its place.
- An owner adds and removes a key with a signed act, which both builds
  of the judge judge.
- A key that an owner removed signs nothing after its removal, whatever
  rule set the entry names.

**Non-Goals:**

- The drive's page, where a person makes a passkey and an owner adds
  its key from the browser.
- A person who adds or removes their own key without an owner. The
  term `owner` gives that act to an owner, and an owner may act on
  their own keys.
- Removing a person, or changing whether a person is an owner.
- A key's own name or label. The fingerprint names a key, as
  `ssh-keygen -l` gives it.

## Decisions

### 1. A person holds a list of keys

`judge::Person` loses `key` and gains `keys: Vec<HeldKey>`, in the
order that the log added them. `HeldKey` holds `key: PublicKey`,
`added_in: u64`, the entry that registered or added it, and
`removed_in: Option<u64>`, the entry that removed it. The registration
gives the first `HeldKey`, whose `added_in` is `registered_in`.

- `Person::holds(key)` is true where a `HeldKey` of the same key data
  has no `removed_in`.
- `State::person_by_key(key)` gives the person who holds the key now,
  as it gives the one person of a key today. Each caller keeps its
  meaning: a removed key finds no person.
- `State::key_holder(key)` gives the person and the `HeldKey` of a key
  that the store registered or added, held or removed, for the words of
  a refusal and for decision 4.

Alternative considered: a second map of keys beside `persons`. Each
reader then joins the two, and a person's keys are in two places.

### 2. The acts `key_added` and `key_removed`, and rule set 8

`Act::KeyAdded { person, key }` and `Act::KeyRemoved { person, key }`,
the events `v1.KeyAdded` and `v1.KeyRemoved`. Each signed part holds
`format`, `act`, `at`, `rules`, `actor`, a person, `read_up_to`,
`signers_last_act`, `person` and `key`, the key as `sign::key_line`
writes it: an OpenSSH public key line with no comment. Each part has
`deny_unknown_fields`, as each part has. A removal names the whole key,
not its fingerprint, so the entry says which key it removes without the
store.

`RULES` becomes 8, with `pub const KEYS: u32 = 8` and its comment naming
`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key` and the
claims of decision 3. Before rule set 8, each act counts for nothing,
and the judge says `adding a key comes with rule set 8: this one is of
rule set <n>`, or `removing a key comes with rule set 8: ...`.

`schema/v1/KeyAdded.schema.json`, "A key added to a person", and
`schema/v1/KeyRemoved.schema.json`, "A key removed from a person", in
the form of `Registered.schema.json`: `signed`, `signature`, `blobs`
and `files`, the permission `boomdrive.host.report`, and an example
each. `key_added_entry` and `key_removed_entry` in `shared.schema.json`
require `format`, `act`, `at`, `rules` of 8 at least, `actor`,
`read_up_to`, `signers_last_act`, `person` and `key`.
`crates/judge/src/events/` is what `weir schema gen schema --rust
crates/judge/src/events` writes from them. `entry::event_name`,
`EVENT_NAMES`, `definition_of` and `ledger::names` name thirteen events.

Alternatives considered:

- A `registered` entry of a person already registered, with another
  key, that adds the key. A removal still needs an act of its own, and
  one act would mean a registration in one place and an add in another.
- One event `v1.KeysSet` that gives a person's whole list of keys. A
  reader then compares two lists to learn which key went, and two
  owners who each add a key at once write two lists, of which the log
  keeps the second.

### 3. What the judge holds of an add and a removal

`check_form` holds `person` to a name and `key` to an OpenSSH public
key, and an added key to the two security key types
(`sign::check_key_type`), as for a registration. `check_act` then holds
each act to these rules, in this order, against the state before the
entry:

| check | words of the refusal | act |
|---|---|---|
| rule set 8 or later | `adding a key comes with rule set 8: this one is of rule set <n>` | add |
| rule set 8 or later | `removing a key comes with rule set 8: this one is of rule set <n>` | removal |
| the actor is an owner | `only an owner adds a key to a person` | add |
| the actor is an owner | `only an owner removes a person's key` | removal |
| the person is registered | `no person <p> is registered` | both |
| the person holds the key | repeats the entry that added it | add |
| no other person holds the key | `that key is registered to <other>` | add |
| no entry removed the key from any person | `that key was removed from <p> by entry <n>, and boom never registers a removed key again` | add |
| the person held the key and an entry removed it | repeats the entry that removed it | removal |
| the person holds the key | `<p> holds no such key` | removal |
| the person holds another key | `<p> holds no other key, and a person holds one key at least` | removal |

A repeat appends nothing and answers as the first act did
(command-line, "A repeated write adds nothing"). An owner may remove
the key that signs the removal, where the owner holds another key.

`apply` pushes a `HeldKey` for a counted add, and sets `removed_in` for
a counted removal.

These rules are proposed to Boom as the decision
`an-owner-adds-or-removes-a-persons-key-by-a-signed-act`.

### 4. A signature is checked by the keys held at its place

`check_person` and `signed_by` check a person's signature against the
keys that the person holds in the state before the entry, under every
rule set. A `Proof::ToBeSigned(signer)` passes where the person holds
the signer's key. A `Proof::Signed(signature)` reads
`sign::signing_key(signature)`, finds the `HeldKey` of the same key
data that the person holds, and verifies by it with `sign::verify`, as
today. Where the person holds no such key:

- a key that an entry removed from the person: `it is signed by a key
  removed from <p> by entry <n>`;
- a key that another person holds or held: `it is signed by <other>'s
  key, not <p>'s`, as today;
- any other key: `its key is not registered`, as today;
- a signature from which no key reads: the words of `sign::verify`, as
  today.

`person_of` in `cli.rs` gives `the key <path> was removed from <p> by
entry <n>` where the key of `--key` or of the settings is a removed key,
so `boom accept` refuses before the key signs.

Before a store holds a `key_added` or a `key_removed` entry, each person
holds exactly the key of their registration, so every log of rule set 7
and before is judged as before, and no entry or signature changes.

This rule is proposed to Boom as the invariant
`a-persons-act-counts-only-by-a-key-they-held-at-its-place`, whose cause
is the decision of decision 3. It is the rule of
`signing-identities-are-events-in-the-same-log` for boom's own store.

Alternative considered: a key that an owner added signs only an entry
of rule set 8 or later, as a passkey's signature signs only one of rule
set 7 or later. That rule reads a property of the entry itself; here a
key is held or not by the state that the entries before it built, as a
version is proposed or accepted. And a removal must hold for every
entry after it: otherwise a person who has a removed key writes an
entry that names rule set 7, and every boom counts it.

### 5. A removed key is never registered again

`check_registration` and the check of an add refuse a key that an entry
removed from any person, with the words of decision 3. A removed key is
one that a person lost or that someone else may hold. A person makes a
new key with a touch, and the owner adds it.

Alternative considered: a removed key added again to the same person.
The person then holds a key that may be in another person's hands, and
`boom key show` gives two spans of one key.

### 6. A registration and `boom init` with several keys

`check_registration` repeats where the person holds the key of their
registration, the `HeldKey` whose `added_in` is `registered_in`, and
the owner flag is the same. A registration of a registered person with
any other key is refused: `<p> is registered already, by entry <n>;
boom key add adds a key to them`.

`boom init` run again answers as the first did where the first owner
holds the key of `--key`, any of their keys.

### 7. The tables `persons` and `keys`

`persons` loses `key`: `name`, `owner` and `registered_in`. A new table
`keys` holds `key`, text, its primary key, the OpenSSH line; `person`;
`added_in`, an integer; and `removed_in`, a nullable integer. The
materializer writes the person's row and the key's row for a counted
registration, a key's row for a counted add, and the key's row again,
with `removed_in`, for a counted removal. `load_persons` reads both
tables into each `Person`.

The tables' shape changes `state_hash`, so each store builds its tables
again from its log the first time that the new boom opens it
(`booms-ledger-is-the-drives-boom-store`). The module of the judge gives
`keys` with the other tables, so the drive's page reads a person's keys
from it.

Alternative considered: `persons.key` kept as the key of the
registration. After a removal it names a key that signs nothing, and a
reader that takes it signs with a removed key.

### 8. `boom key add`, `boom key remove` and `boom key show`

`Command::Key { what: KeyCommand }`, as `boom repo` has its
subcommands:

- `key add <person> <public-key-file> [--key <key>] [--json]` reads the
  public key as `boom register` reads it, and writes the act through the
  write path of `boom register`, signed by the owner's key: the key of
  `--key`, else of Boom's settings.
- `key remove <person> <key> [--key <key>] [--json]`. `<key>` is a
  public key file, or a fingerprint `SHA256:<base64>`, which boom finds
  among the person's keys, held or removed. A fingerprint that none of
  the person's keys has is refused: `<p> holds no key <fingerprint>`.
- `key show [<person>] [--json]` reads the tables and appends nothing.
  A person that the store does not register is refused.

The answer of an add or a removal is `boom-key/1`: `store`, `person`,
`act`, `added` or `removed`, `key`, the OpenSSH line, `fingerprint` and
`entry`. Its words: `<p> holds the key <fingerprint>, added by entry
<n>`, or `<p> no longer holds the key <fingerprint>, removed by entry
<n>`. The answer of `key show` is `boom-keys/1`: `persons`, each with
`person`, `owner` and `keys`, each key with `key`, `type`,
`fingerprint`, `added_in` and `removed_in`. Its words give one line for
each person, then each key on its line, with `removed by entry <n>`
after a removed key.

`boom log` gives a key's entry as `<n> key_added <p> <fingerprint> by
<owner>`, or `key_removed`.

Each refusal of the input of `boom key add`, `boom key remove` and
`boom key show` is one table of cases, its answers compared as a
snapshot (`wrong-input-is-one-table-of-cases-for-each-input`).

### 9. No tool adds, removes or shows a key

`mcp::ABSENT` names `key add`, "adding a key to a person is an owner's
act, signed with their security key"; `key remove`, "removing a
person's key is an owner's act, signed with their security key"; and
`key show`, "a person reads a store's keys from the command line in
this release".

### 10. The examples

Every example is written again from its scenario, so each entry names
rule set 8. A new example, `keys`: ada makes the store and registers bo
with bo's security key; an agent proposes three invariants; bo accepts
the first with the security key; ada adds bo's passkey's key; bo
accepts the second with the passkey; ada removes bo's security key; an
accept of the third by bo, signed by the removed security key with bo
present, is committed by hand and counts for nothing, so the third
waits. Its description: "A person who holds a security key and a
passkey and signs with each, until an owner removes the security key
and its signature counts for nothing."

`older_forms` gains a person's signed act of rule set 7, made by hand
as its signed acts of rule sets 2 and 6 are. `refused` gains ada's
`key_added` of rule set 7, made by hand, which counts for nothing, and
its entry of a rule set newer than boom's names `RULES + 1`, 9.

`not_held` names "a person's act signed by a key that an owner added"
where no counted act's signature is by a key that a counted `key_added`
before it added, and "a person's act signed by a removed key" where no
act after a counted `key_removed` is signed by the key that it removed.

## Risks / Trade-offs

- [Two machines, one removing a key and one signing with it, before
  they sync] → The drive orders the two entries. Where the removal comes
  first, the act counts for nothing, and the person signs it again with
  a key that they hold.
- [A person signs at two devices at once] → Each signed act names the
  person's last signed act (`a-signed-act-links-only-what-is-fixed-when-it-is-signed`),
  so the act that the log orders second counts for nothing, as for two
  machines of one key today. The person signs it again.
- [An owner removes the key that a person lost, after it signed acts in
  the wrong hands] → The acts before the removal stand
  (`events-are-appended-never-changed`). A person rejects or supersedes
  what those acts accepted.
- [A store with one owner who removes their own keys] → Boom refuses to
  remove a person's last key, so an owner holds one key at least.
- [A reader of `persons.key`] → It reads `keys`. The judge's module and
  boom's commands read `keys` in this change, and the drive's page reads
  it from the module.
- [An older boom] → It judges no entry of rule set 8 and does not know
  the two new events. Each machine takes the new boom before an owner
  adds or removes a key.
- [Every example changes] → The writer writes each from its scenario,
  and the readers replay them, as at rule set 7.

## Migration Plan

boom with rule set 8 writes each new entry under it. The tables change
shape, so each store builds them again from its log at its first open,
and `keys` gets the key of each registration then. No event changes. An
owner adds a person's passkey with `boom key add`, and the person signs
with either key from then.
