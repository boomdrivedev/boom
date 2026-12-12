# Design

## Context

See proposal.md, Why. Boom checks the words of a write in two places
today, and neither refuses a client's name:

- `boom propose` warns of each plan word in a statement or a body
  (`cli::plan_words_of`, through `terms::plan_words`), and never refuses
  one.
- `boom terms check` and `boom hook pre-tool-use` name each old word of
  an accepted term (`terms::find`). Both match a word with SQLite's
  FTS5 tokenizer, `porter unicode61 remove_diacritics 2`, one row for
  each line, in a table in memory, and `split_names` splits a name in
  code at each change of case.

A version's texts reach the write in `cli::propose`: the statement, the
body read from its file or, for `boom supersede`, the kept body that
`kept_body` names, the images that `images_beside` reads beside the
body or from the store, the provenance, and the other fields of
`Proposed`. `write_told` reads the state, builds the entry, judges it,
and only then signs and appends it. `cli::import_records` builds each
record's entry and judges it against one state.

An owner's act exists already: `boom key add` and `boom key remove`
write `key_added` and `key_removed`, the events `v2.KeyAdded` and
`v2.KeyRemoved` of rule set 8, which the judge counts only from an
owner (`check_key_added`, `check_key_removed`). `ledger::SPOKEN` names
version 1 alone, so weir refuses each event of version 2 at its commit,
and boom's tests open their places with `SPEAKS_1_AND_2`.

Claims that bind this design:

- `boom-refuses-a-version-that-names-a-private-name`, the source
  decision: points 1 and 2 are this change. Point 3, the write hook, is
  not (proposal.md, Out of scope).
- `public-design-names-no-client`: what the list holds, and what breaks
  the rule: a name in a statement, a body, a figure or a provenance.
- `owner`: an owner registers the persons, their keys and the
  repositories of a store; the source decision gives the list to an
  owner too.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: the two new
  acts come with rule set 9.
- `events-are-appended-never-changed`, `status-read-from-events` and
  `views-computed-from-the-ledger`: the list is read from the log, and
  the table `private_names` is computed from it.
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed` and
  `a-persons-act-counts-only-by-a-key-they-held-at-its-place`: the two
  acts are signed acts of a person.
- `a-released-schema-version-never-changes`,
  `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`
  and `each-tool-offers-only-schema-versions-the-cloud-speaks`: version
  1 is spoken and keeps its tree; version 2 is not spoken yet, so it
  takes the two events, and boom offers it only once the cloud's pin on
  main marks it spoken.
- `a-stores-schema-holds-one-file-for-each-event-with-its-permission`,
  `booms-schema-describes-each-entry-in-a-definition-named-for-its-event`
  and `a-stores-schema-gives-only-limits-both-ends-check`: the two
  events' files, their definitions and the length of a name.
- `boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`:
  no tool adds or removes a name.
- `boom-keeps-the-persons-key-in-its-own-settings`: the commands sign
  with the key of Boom's settings where no `--key` is given.
- `boom-publishes-example-ledgers-that-its-tests-replay`,
  `wrong-input-is-one-table-of-cases-for-each-input`,
  `a-rule-over-every-input-is-one-property-test` and
  `logic-is-tested-as-units-and-few-tests-run-the-binary`: the examples
  and the tests.
- `a-person-in-boom-is-a-member-of-the-drives-account`: a person in
  Boom becomes a principal of the drive's trust domain. This design
  uses the owner as boom's store registers one today. When boom reads
  its persons from the account's ledger, the owner's check of the two
  acts moves with every other owner's act, and the list does not
  change.

## Goals / Non-Goals

**Goals:**

- An owner keeps the drive's private list by signed acts that both
  builds of the judge judge.
- `boom propose`, `boom supersede` and the imports refuse a version
  that names a name of the list, wherever the version holds text, and
  say where without saying the name.
- No output of boom gives a name of the list.

**Non-Goals:**

- A rule of the judge. The judge counts a version whatever it names
  (decision 7).
- A command that shows the list (decision 6).
- Reading the text of a PNG, JPEG or WebP image, or of a file that an
  origin names. Boom keeps an origin's file, and no page shows it.
- A name that markup splits inside a body, such as `Ex**ample**
  Client`. The check reads the body as written.

## Decisions

### 1. The acts `private_name_added` and `private_name_removed`, and rule set 9

`Act::PrivateNameAdded { name }` and `Act::PrivateNameRemoved { name }`,
the events `v2.PrivateNameAdded` and `v2.PrivateNameRemoved`. Each
signed part holds `format`, `act`, `at`, `rules`, `actor`, a person,
`read_up_to`, `signers_last_act` and `name`, the name as the owner gave
it, with `deny_unknown_fields`, as each part has.

`RULES` becomes 9, with `pub const PRIVATE_NAMES: u32 = 9` and its
comment naming `boom-refuses-a-version-that-names-a-private-name`.

`schema/v2/PrivateNameAdded.schema.json`, "A name added to the drive's
private list", and `schema/v2/PrivateNameRemoved.schema.json`, "A name
removed from the drive's private list", in the form of
`KeyAdded.schema.json`: `signed`, `signature`, `blobs` and `files`, the
permission `boomdrive.host.report`, and an example each, whose name
holds the word `Example`. `private_name_added_entry` and
`private_name_removed_entry` in `schema/v2/shared.schema.json` require
the fields above, and `name` of 1 to 200 characters. Their `rules` is
of 1 at least, as a key's entry's is, and their descriptions say that
the act counts from rule set 9: an act of rule set 8, which the judge
counts for nothing, still holds to its definition, as each signed part
of the examples does (ledger-examples). `crates/judge/src/events/v2.rs` is what
`weir schema gen schema --rust crates/judge/src/events` writes.
`entry::event_name`, `EVENT_NAMES`, `definition_of` and `ledger::names`
name seventeen events. Version 1 does not change.

`check_form` holds `name` to the form of decision 2. `check_act` holds
each act to these rules, in this order, against the state before the
entry:

| check | words of the refusal | act |
|---|---|---|
| rule set 9 or later | `adding a private name comes with rule set 9: this one is of rule set <n>` | add |
| rule set 9 or later | `removing a private name comes with rule set 9: this one is of rule set <n>` | removal |
| the actor is an owner, and never an agent | `only an owner adds a name to the drive's private list` | add |
| the actor is an owner, and never an agent | `only an owner removes a name from the drive's private list` | removal |
| the list holds the name | repeats the entry that added it | add |
| an entry removed the name, and none added it again | repeats the entry that removed it | removal |
| the list holds the name | `the drive's private list holds no such name` | removal |

No word of a refusal names the name. A repeat appends nothing and
answers as the first act did (command-line, "A repeated write adds
nothing"). `apply` writes the name's `PrivateName` for a counted add,
and sets its `removed_in` for a counted removal.

These rules are proposed to Boom as the decision
`an-owner-adds-or-removes-a-private-name-by-a-signed-act-of-version-2`.

Alternatives considered:

- A term whose old words are the names. A term is public, so it
  publishes the names that it hides (the source decision, option 2).
- One event that gives the whole list. Two owners who each add a name
  at once write two lists, of which the log keeps the second.
- The names as their SHA-256 fingerprints, matched against the
  fingerprint of each run of words of a text. A short name's
  fingerprint is found by trying names, the store is private already,
  and an owner then reads no name of the list that they keep.

### 2. One form of a name

`judge::private_name(given) -> Result<String, String>` gives the form
in which boom compares names: lowercase, each run of white space one
space, none at either end. It refuses a name of fewer than 1 or more
than 200 characters, one that holds no letter or digit, and one that
holds a control character, a line break among them, with the words
`a private name holds a letter or a digit and no control character, in
200 characters or less`. An add of `  example   CLIENT ` after
`Example Client` repeats the first add.

### 3. The list in the state and in the table `private_names`

`State` gains `private_names: BTreeMap<String, PrivateName>`, by the
name's form, and `PrivateName` holds `added_in: u64` and
`removed_in: Option<u64>`. `State::private_list()` gives the names that
no entry removed. A removed name may be added again: its row takes the
new `added_in` and a null `removed_in`.

A new table `private_names` holds `name`, text, its primary key, the
name's form; `added_in`, an integer; and `removed_in`, a nullable
integer. The materializer writes the row for a counted add and for a
counted removal. `tables::load_persons`, which each state's load runs,
reads `private_names` too, so each write's state holds the list at the
base that it read. The tables' shape changes `state_hash`, so each
store builds its tables again from its log the first time that the new
boom opens it (`booms-ledger-is-the-drives-boom-store`).

The WebAssembly module gives `private_names` with the other tables, so
the cloud materializes the store. The cloud shows no row of it
(proposal.md, Out of scope).

### 4. Version 2, offered once the cloud speaks it

The two events are of version 2, which the cloud does not speak yet and
which may still change (`a-released-schema-version-never-changes`).
`ledger::SPOKEN` does not change: each store opens speaking version 1
alone, and weir refuses a private name's event at its commit, naming
version 2, as it refuses a key's. `crates/boom/src/ledger.rs`
materializes both events, so a store reads a name that syncs to it from
a boom that speaks version 2. The tests open their places with
`SPEAKS_1_AND_2`, and one test proves the refusal where the store
speaks version 1 alone.

Alternative considered: the events in version 1. Version 1 is spoken,
and a spoken version keeps its tree.

### 5. `boom private-names add` and `boom private-names remove`

`Command::PrivateNames { what: PrivateNamesCommand }`, as `boom key`
has its subcommands:

- `private-names add <name> [--key <key>] [--json]`;
- `private-names remove <name> [--key <key>] [--json]`.

Each writes its act through the write path of `boom key add`, signed by
the owner's key: the key of `--key`, else of Boom's settings. The
answer is `boom-private-names/1`: `store`, `act`, `added` or `removed`,
`entry`, and `held`, the number of names that the list holds after the
act. Its words: `the drive's private list holds the name, by entry <n>;
it holds <k> names`, or `the drive's private list no longer holds the
name, by entry <n>; it holds <k> names`. Neither gives the name.

Each refusal of the input of the two commands is one table of cases in
`crates/boom/src/tests/private_names.rs`, each answer compared as a
snapshot (`wrong-input-is-one-table-of-cases-for-each-input`).

### 6. No output of boom gives a name of the list

- `boom log` gives a private name's entry as `<n> private_name_added by
  <owner>`, or `private_name_removed`. Its JSON gives the entry's
  `number`, `leaf`, `act_hash`, `act`, `actor`, `at`, `rules`,
  `counted` and `reason`, and `signed` and `signature` null. The leaf
  and the act hash still let a reader check the tree. The MCP tool
  `log` runs `boom log`, so it gives the same.
- No refusal of the judge or of a command holds the name (decisions 1,
  2 and 8).
- `mcp::ABSENT` names `private-names add`, "adding a name to the
  drive's private list is an owner's act, signed with their security
  key", and `private-names remove`, "removing a name from the drive's
  private list is an owner's act, signed with their security key".
- No command shows the list. An agent on a person's machine runs any
  command that the person runs, so a command that shows the list puts
  its names in the agent's session. An owner keeps the names that they
  add.

This rule is proposed to Boom as the invariant
`no-answer-of-boom-gives-a-name-of-the-private-list`.

Alternative considered: `boom private-names show` for an owner, as
`boom key show` gives the keys. A key is public, and a name of the list
is not.

### 7. The check of a version, at its write

A new module, `crates/boom/src/private_names.rs`, gives:

- `Text { place: Place, text: String }`, where `Place` is one of
  `Name`, `Statement`, `Body`, `Image(address)`, `Provenance`,
  `OldWords`, `Paths`, `Origin(n)`, `Answer(note)`, `Reason`, and, for
  an imported record, `Deciders` and `Section`;
- `texts_of(...)`, the texts of a version in that order: the claim's
  name, its statement, its body, the text of each SVG image that it
  names, its provenance, a term's old words, a context's paths, each
  origin as written, the words of each answer, and the reason of a
  supersession;
- `imported_texts(imported)`, an imported record's decision-makers and
  a rule's section, which its version holds beside the texts above;
- `find(list, texts) -> Vec<Found>`, each place and line that holds a
  name of the list. An image whose address holds a name is left out:
  the line of the body that names the image holds the name, and naming
  the image by its address would give it;
- `refusal(found) -> Failure`, the words of decision 8, each place with
  the record's file of an import where it has one.

`cli::propose` gathers the texts once it has read the body and the
images, the kept body that `boom supersede` copies among them, and
runs the check inside the build of `write_told`, against the list of
the state that the write read, before the judge and before any key
signs. `images_beside` gives each SVG image that the body names, read
from beside the body or from the store, with the address as the body
writes it. `cli::import_records` runs the check on each record's texts, its
claim's name, its statement, its body, the import's provenance and
`imported_texts`, before it judges the first, and refuses the import
whole, `--dry-run` too, which reads the list of the drive's store where
one is made.

The judge holds no rule of the list. It counts a version whatever names
it holds, so a name that the list takes changes no entry before it,
and an entry's count never hangs on a file that the event does not
carry.

This decision is proposed to Boom as the decision
`boom-checks-each-text-of-a-version-against-the-private-list-at-its-write`.

Alternative considered: a rule of the judge from rule set 9. The judge
reads no image file, since an event lists its files and does not carry
them, and an older boom judges no entry of rule set 9 anyway. The term
check is a check at the write for the same reason.

### 8. The words of the refusal

The refusal is `Failure::Refused`, exit 2, `boom-refused/1`. It names
each place found, in the order of `texts_of`, then by line, one place
one time, joined by `; `:

- `line <n> of the body`;
- `line <n> of the image <address>`;
- `the claim's name`, `the statement`, `the provenance`, `the old
  words`, `the paths`, `origin <n>`, `the answer to note <note>`, `the
  reason`, `the deciders` or `the section`;

each followed by `holds a name from the drive's private list`, and the
whole ended by `: a public design names no client, machine or private
person (public-design-names-no-client)`. An import's refusal starts
each place with its record's file, and names a line of a record's body
as its file numbers it, so a person finds it there:
`0003-billing.md: line 5 of the body`. Where the file's name holds a
name of the list, the place starts with `record <n>`, the record's place
among the import's records, from 1.

### 9. How a name matches

`terms.rs` gives its tokenizer and `split_names` to the new module.
`private_names::find` fills one table in memory for one check with one
row for each text, the whole text, with `split_names` run on it, and
asks each name of the list as an FTS5 phrase. It finds the line of each
match from `highlight`: the line breaks before the match's first mark.
So:

- a name matches in any case or accent, and in any form that the porter
  stemmer reads as its word: `Example Clients` matches;
- a name of several words matches across a line break, since a row is
  the whole text: a Markdown body wraps its lines;
- `ExampleClient`, `example-client` and `example_client` match, since
  the tokenizer splits at `-` and `_`, and `split_names` at a change of
  case;
- a name never matches inside a longer word: `counterexample` and
  `clientele` hold no word of it;
- no marker allows a name. A line that held `boom: allow <name>` would
  publish the name.

`terms::find` and `terms::plan_words` do not change: an old word still
matches on one line, its marker still allows it, and an old word with a
hyphen still matches only its words joined.

A property test of `private_names::find` writes texts from a seed:
generated words, and a name of the list at a generated line in each
form above. It proves that the check names that line
(`a-rule-over-every-input-is-one-property-test`).

### 10. An SVG image's text

An SVG image is text. The check reads it two times: as written, so a
name in an attribute, a comment, `<title>` or `<desc>` matches; and
with each tag, from `<` to its `>`, replaced by spaces that keep each
line break of the tag, so `<text>Example</text>` and
`<text>Client</text>` on two lines read as `Example` and `Client` on
those lines. A place found by both reads is named one time. A PNG, a
JPEG and a WebP image hold no text that boom reads.

### 11. The examples

Every example is written again from its scenario, so each entry names
rule set 9. A new example, `private-names`: ada makes the store and
registers bo; an agent proposes an invariant; ada adds `Example Client`
and `Pat Example` to the list; ada removes `Pat Example`; bo's add of
`Example Box`, signed by bo with bo present, is committed by hand and
counts for nothing, since bo is no owner. Its description: "An owner
who adds two names to the drive's private list and removes one, and a
person who is no owner, whose add counts for nothing."

`older_forms` gains a person's signed act of rule set 8, made by hand
as its signed acts of rule sets 2, 6 and 7 are. `refused` gains ada's
`private_name_added` of rule set 8, made by hand, which counts for
nothing, and its entry of a rule set newer than boom's names
`RULES + 1`, 10.

`not_held` names "a counted add to the drive's private list", "a
counted removal from the drive's private list", "an add to the drive's
private list by a person who is no owner" and "a private name that is
not an example's" where a name in a signed part or in `private_names`
does not hold the word `Example`.

## Risks / Trade-offs

- [No store speaks version 2 yet] → `boom private-names add` is refused
  naming version 2, the list holds no name, and `boom propose` refuses
  nothing for it, until a change of boom names version 2 in `SPOKEN`
  after the cloud's pin on main marks it spoken. The check, the
  commands and the outputs are proved now, on a store that speaks both
  versions.
- [A name that is a common word] → Each text that holds the word is
  refused, and the refusal names the line. The agent writes the role
  that `public-design-names-no-client` gives: a client, a box, a member
  or a principal. An owner who listed too wide a name removes it.
- [A name already in the log] → It stays there, since no event is
  deleted (`events-are-appended-never-changed`). A new version replaces
  the words that a page shows, and the check holds that version to the
  list (spec, "The list binds only a version written after it").
- [The name on the owner's command line] → The shell keeps it in the
  owner's history, on the owner's machine, as the source decision's
  command does.
- [A process of the machine reads the store] → The list is private to
  the drive, and not secret from the machine that holds the store. The
  rule is what boom publishes: no answer, page, tool or example gives a
  name of the list.
- [A name that the check does not see] → Markup inside the name, the
  pixels of an image, and an origin's file. The source decision keeps a
  person's review of what they accept.
- [Two owners who add one name at once] → The drive orders the two
  entries, and the second repeats the first.
- [An older boom] → It judges no entry of rule set 9, and does not know
  the two new events. Each machine takes the new boom before an owner
  adds a name.
- [Every example changes] → The writer writes each from its scenario,
  and both builds replay them, as at rule set 8.

## Migration Plan

boom with rule set 9 writes each new entry under it. The tables change
shape, so each store builds them again from its log at its first open,
and `private_names` starts empty. No event changes. An owner adds the
drive's names once the store speaks version 2.
