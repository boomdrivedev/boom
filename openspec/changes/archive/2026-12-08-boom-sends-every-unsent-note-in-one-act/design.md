# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `the-person-sends-the-notes-written-outside-a-round-in-one-act`: one
  act sends every note not yet sent on versions that no round waits on.
  It is an entry with the person's name and no key, names each note that
  it sends, and changes no claim. The page shows the count with Send,
  and `boom send` takes the same act. Each tool reads the sends from
  Boom's log after its own position.
- `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`, point
  6: the key signs each act of a person but a withdrawal and a send. A
  send names only notes that the person signed, so a forged send passes
  on only the person's own notes.
- `a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`: a round
  still ends only in Accept, Send back or Drop. A send back names the
  open notes of what it rejects.
- `a-reader-keeps-its-own-position`: a reader asks for the events after
  its saved position, and the writer keeps no list of what each reader
  still owes.
- `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`:
  flume reads each send after its position, and launches again the kind
  of each place that is the origin of a noted version.
- `the-book-and-the-drawer-take-notes-and-send-them`: the cloud's book
  has the same bar, which counts the member's notes not yet sent, with
  Send.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: a new act
  comes with a new rule set.
- `booms-ledger-is-the-drives-boom-store`: a change of a table's shape
  builds the tables again from the log.
- `booms-judge-crate-computes-the-batches-that-wait-on-a-person` and
  `booms-webassembly-judge-speaks-json-text-to-a-javascript-host`: what
  a page shows is computed by the judge crate, and the WebAssembly module
  gives it to the cloud as JSON text.
- `boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`:
  the person's words of 2026-11-01 are "no person's act at all".
- `boom-publishes-example-ledgers-that-its-tests-replay` and
  `wrong-input-is-one-table-of-cases-for-each-input`.

Today the acts are `Act` in `crates/judge/src/entry.rs`. `check_person`
in `crates/judge/src/judge.rs` counts a withdrawal with the person's name
and no signature, and refuses a signed one. A note is `Note` in the
state and a row of the table `notes` (`crates/judge/src/ledger.rs`). A
send back names notes in `Round::SendBack`, and `State::left_open` gives
the notes that a reject leaves open. No entry records that a note went
to the work, and no command reads the log after a position. The bar of
`boom page` is `shell` in `crates/boom/src/page.rs`; it gives each view
and the count of the batches that wait.

## Goals / Non-Goals

**Goals:**

- One act passes on every note of the person not yet sent, with no key,
  from the page or the terminal.
- The judge alone decides which notes a send may name, so a send that a
  program forges passes on nothing that the person did not write.
- A reader with storage of its own reads the sends after its position
  and saves the new position itself.
- The cloud's page computes the same count from the same tables.

**Non-Goals:**

- flume's reader of the sends and millpond's intake of a note. Those
  are flume's and millpond's changes.
- The cloud's bar and its write of a send. That is the cloud's change;
  it takes the event, the schema and the module's functions from here.
- A send of some notes and not others. A send takes every note not yet
  sent.
- A command that a reader runs to save its position in Boom. The
  reader keeps its position in its own storage.

## Decisions

### 1. The act `sent` and rule set 6

`Act::Sent { notes: Vec<String> }`, the event `v1.Sent`. Its signed part
holds `format`, `act` `sent`, `at`, `rules`, `actor`, which is a person,
and `notes`, the name of each note that it sends, in the order written.
`SentPart` has `deny_unknown_fields`, as each part has. A send names no
`read_up_to` and no `signers_last_act`, since no key signs it: those
name how far a signer had read (`a-signed-act-links-only-what-is-fixed-when-it-is-signed`),
and a send links each note by its name, which is a content hash.

`RULES` becomes 6, with `pub const SENDS: u32 = 6` and its comment
naming `the-person-sends-the-notes-written-outside-a-round-in-one-act`.
Every entry that boom writes takes rule set 6.

- Not taken: `read_up_to` in a send's signed part. Only a signed act
  names it, and a withdrawal names none either.

### 2. What the judge holds of a send

`check_person` takes a send as it takes a withdrawal: a person that the
store registered before it, and no signature. A signed send counts for
nothing, as a signed withdrawal does. Before rule set 6, a send counts
for nothing, and the judge says that a send comes with rule set 6.

`check_sent(state, person, notes)` refuses, naming the cause: no note;
a note named twice; and each note that the log lacks, that another
person wrote, that a version answers (`State::answer_of`), that a send
or a send back named before (decision 3), or that is on a proposed
version. A proposed version is one that a round waits on: its status is
`proposed` until an accept, a reject or a withdrawal closes it, and a
closed version never waits again. So a note on an accepted, superseded,
rejected or withdrawn version may be sent.

`State::unsent(person) -> Vec<&Note>` gives the person's notes that a
send may name, in the order written, by the same test. `check_sent` and
`unsent` share that test as one function, so the judge never refuses a
send that `boom send` wrote from `unsent` in the same write.

The judge does not hold a send to name every note not yet sent. A note
written after the send was computed stays not yet sent, and the next
send takes it.

- Not taken: only notes on accepted versions. The source claim says
  versions that no round waits on. A note on a dropped version stays
  open, and Boom refuses each next version of its claim until it
  answers the note, so the work needs that note too.
- Not taken: the judge counts the part of a send that holds. An entry
  counts whole or not at all, as each entry does.

This rule is proposed to Boom as
`a-send-names-only-its-persons-notes-not-yet-sent`.

### 3. The note's `sent_in`

`Note` gains `sent_in: Option<u64>`, the number of the first counted
send or send back that named it. `apply` sets it for each note of a
counted `sent` entry, and for each note of a counted `rejected` entry
that says `send_back`, where it is not set. So a note that a send back
named is sent, and the page does not count it again.

The table `notes` gains `sent_in`, a nullable integer. The table's shape
changes `state_hash`, so each store builds its tables again from its log
the first time that the new boom opens it
(`booms-ledger-is-the-drives-boom-store`). The materializer's `Scope`
of a `sent` entry loads each note that it names, the person and the
versions that the notes are on, as the scope of a send back loads its
notes.

### 4. The judge crate's notes not yet sent and sends

A new `crates/judge/src/sends.rs` gives two reads of the store's tables:

- `unsent(db, person) -> Vec<SentNote>`, the person's notes not yet sent,
  read from `tables::notes_state` and `State::unsent`.
- `sends(db, after) -> Sends`, each counted send after the entry
  `after`, the oldest first, read from the rows of the table `acts`
  whose `act` is `sent`, `counted` is 1 and `seq` is after `after`, each
  signed part read with `Entry::parse`; and `head`, the greatest `seq`
  of `acts`, 0 for an empty store.

`SentNote` is a note as a send gives it, and `SentNote::json` its JSON: `note`,
`claim`, `version`, `paragraph`, `selected`, `words`, `person` and
`elaboration`, from `State::elaboration_of`. A send's JSON is `entry`,
`person`, `at` and `notes`. Both builds and `boom` take these forms from
the judge crate, so the native judge, the module and the commands give
the same JSON.

`host.rs` gives `unsent(person, reads)` and `sends(after, reads)`, and
`wasm.rs` exports them as `unsent(person, read)` and
`sends(after, read)`, each as JSON text, the sends as their array alone.
They throw an `Error` that says why where `read` throws.

This decision is proposed to Boom as
`booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends`.

### 5. boom send

`Command::Send { person, json }`. It takes the person as `boom note`
does (`person_of`): `--person`, else the one person that the store
registers. In the write's closure it reads `State::unsent(person)`, and
where it is not empty it appends one entry, `Actor::Person`, with no
signer, through the write path that `boom withdraw` takes. Each word for
the person says that the send takes `<n>` notes, then gives each note
with its claim, version, paragraph and words, one on each line. The
answer is `boom-send/1`: `person`, `sent`, the entry's number or null,
and `notes`, each in `SentNote::json`.

`--key` is no argument of `boom send`, so clap refuses it and boom exits
2. A send that finds no note appends nothing and exits 0, so a repeated
send adds nothing (command-line, "A repeated write adds nothing").

A library function `send(store, person) -> Result<Sending, Failure>`
does the write, and the command and the page call it.

### 6. boom sends

`Command::Sends { after, json }`, `--after` a whole number, 0 by
default. It opens the store for reading, as `boom wait` reads it, and
calls `sends::sends`. Where `after` is greater than `head`, boom refuses
and names the log's last entry, since a reader's position past the log
means that it reads another store. The answer is `boom-sends/1`:
`after`, `head` and `sends`. The words give one line for each send,
`entry <n>: <person> sent <m> notes at <time>`, then each note on its
line, and `head` last. It appends nothing.

The reader keeps `head` as its position and saves it in the same
transaction as its act on the sends (`a-reader-keeps-its-own-position`).
Boom keeps nothing of any reader.

- Not taken: `boom log --after <n>`. A reader then parses each entry's
  signed part and finds each note's claim and elaboration itself, which
  is the judge's work.
- Not taken: `boom wait --sends`, which waits for the next send. A
  reader of a feed reads after its position at its own pace; a wait
  holds a process for a send that may never come.

This decision is proposed to Boom as
`boom-sends-gives-the-sends-after-a-readers-position`.

### 7. The bar of boom page

`Shell` gains `unsent: usize` and `back: &str`. Each page computes the
count from `sends::unsent` for the person of the page, `Context.person`,
on each request (`views-computed-from-the-ledger`). Where the count is
not 0, the bar gives `<n> notes not yet sent`, or `1 note not yet sent`,
and a form that sends `POST` to `<base>/send` with the hidden field
`back`, the page's path under the base, and the button Send. The form
holds no key and needs none, so the page gives it where Boom's settings
name no key. Where the page knows no person, the bar gives no count.

`Page::answer` routes `POST <base>/send`, with the check of `Origin`
that a note takes, to `Page::send`, which calls `send` of decision 5 for
the person of the page. It answers 303 to `<base><back>` where `back`
starts with one `/`, and to `<base>/` otherwise, so the form cannot send
the browser off the page. With no person, it answers 400 with the words
that name `boom page --person <name>`. The bar holds no script, as each
view holds none (`boom-pages-own-script-runs-on-a-narratives-page-alone`).

- Not taken: the bar on the book alone. A note is written on a claim's
  page and on a narrative's page too, and the person sends from where
  they finish reading.

### 8. No tool sends

`boom mcp` names `send` absent: a send is the person's act, though no
key signs it, and the person's words for `boom mcp` are "no person's act
at all"
(`boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`).
An agent's send would also start the work while the person still reads,
which the source claim rules out. The instructions say that only a
person sends their notes, with Send on the page or with `boom send`.

`boom mcp` names `sends` absent too: the tool that runs the work reads
the sends after its own position with `boom sends`, and an agent keeps
no position, as `wait` is absent for the tool that waits.

### 9. The examples

`crates/boom/src/tests/examples.rs`: `scenarios()` adds `sends`, an
example in which chuck accepts an agent's invariant and an agent's
narrative, writes a note on the invariant's statement with selected
words and a note on a paragraph of the narrative, and sends both with
`boom send`; then writes a note on an accepted decision, which stays not
yet sent. Each example gains `unsent`, the notes not yet sent of its
`accepter`, and `sends`, the sends after entry 0. `older_forms` gains an
entry made by hand under rule set 5, and `refused`'s entry of a newer
rule set names `RULES + 1`. Every example is written again under rule
set 6.

`not_held` adds a send and a note not yet sent. The WebAssembly test
replays each example and compares `unsent` and `sends` as it compares
`waiting` and `closed`.

### 10. The schema

`schema/v1/Sent.schema.json`, "Notes sent", in the form of
`Withdrawn.schema.json`: `signed`, `signature`, which is null, `blobs`
and `files`, with the permission `boomdrive.host.report`, and an
example. `sent_entry` in `shared.schema.json` requires `format`, `act`
`sent`, `at`, `rules`, `actor` and `notes`, an array of one string at
least of the pattern `^[0-9a-f]{12}$`. Its description says that a
person's send carries no signature, from rule set 6.
`crates/judge/src/events/v1.rs` is what `weir schema gen` writes from it.

## Risks / Trade-offs

- [A send forged by a program that runs a shell] → It passes on only the
  person's own notes, which the person signed, and changes no claim
  (`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`). The
  work starts early on notes that the person wrote.
- [Two machines send the same note before they sync] → The send that the
  log orders second counts for nothing whole, and its other notes stay
  not yet sent. The page counts them again, and the next Send takes them.
- [A note on a dropped version counts as not yet sent] → The note is
  open, and the next version of its claim must answer it. flume or
  millpond decides what a note on a dropped version starts.
- [A note never sent reaches no one] → The bar counts it on every page
  until the person sends it.
- [Every example changes] → Each entry names rule set 6, and its
  signature, its act hash and the tree change. The batches, the closed
  batches and the pages stay as they are.
- [Each store builds its tables again] → One replay of the log, the
  first time the new boom opens the store.
- [An older boom judges no entry of rule set 6] → It says that a newer
  boom judges the entry. Each machine takes the new boom before a person
  sends.

## Migration Plan

boom with rule set 6 writes each new entry under it. The table `notes`
changes shape, so each store builds its tables again from its log at its
first open, and each note that a send back of rule set 4 or 5 named
gets its `sent_in` then. No event changes. A reader that starts reads
`boom sends --after 0`, and every send of the log is new to it.
