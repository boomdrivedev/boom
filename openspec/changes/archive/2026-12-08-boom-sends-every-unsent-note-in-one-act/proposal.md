# Proposal

## Why

A round's end sends the notes on a waiting batch
(`a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`). While
the person reads the design book, no round waits on them, so a note on
an accepted version reaches no one. If each note woke the work, the work
would start while the person still reads. The person sends every note
not yet sent on versions that no round waits on in one act, an entry
with the person's name and no key, which changes no claim
(`the-person-sends-the-notes-written-outside-a-round-in-one-act`). The
key signs each act of a person but a withdrawal and a send
(`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`). Each
other tool reads the sends from Boom's log after its own position
(`a-reader-keeps-its-own-position`).

## What Changes

- A new act, `sent`, the event `v1.Sent`: an entry of a person, with no
  signature, that names each note that it sends, and changes no claim.
  Boom's rule set becomes 6. The judge counts a send only where each
  note that it names is the person's own, open, sent by no send or send
  back before it, and on a version that no round waits on.
- `boom send` writes one send of every note of the person not yet sent,
  and says each note that it sends. It takes `--person` and no key. With
  no note to send, it appends nothing.
- `boom sends --after <entry>` gives each send after that entry, with
  each note whole, and the newest entry that it read, which the reader
  saves as its position. It writes nothing.
- Each page of `boom page` gives, in its bar, the count of the person's
  notes not yet sent, with Send, which writes the send that `boom send`
  writes. A round still ends only in Accept, Send back or Drop.
- The judge crate computes a person's notes not yet sent and the sends
  after a position from the store's tables, and the WebAssembly module
  gives both as JSON text. The table `notes` gains `sent_in`, the entry
  of the first send or send back that named the note.
- `boom mcp` serves no tool that sends.
- The examples gain `sends`, an example of notes sent, and each example
  gains `unsent` and `sends`, which both builds of the judge give. Every
  example is written again under rule set 6.

## Capabilities

### New Capabilities

- `note-sends`: the person's notes not yet sent, the send that passes
  them all on with no key, the judge's rules of a send, and the read of
  the sends after a reader's position.

### Modified Capabilities

- `narrative-notes`: a send of rule set 6 counts with no signature, as
  a withdrawal does.
- `persons-acts`: the key signs each act of a person but a withdrawal
  and a send.
- `narrative-page`: each page's bar counts the person's notes not yet
  sent and sends them.
- `judge`: the judge crate computes the notes not yet sent and the sends
  after a position, and the WebAssembly module gives them.
- `command-line`: Boom offers `send` and `sends`.
- `agent-tools`: no tool sends a note.
- `ledger-events`: the event `v1.Sent` and its entry's definition,
  `sent_entry`.
- `ledger-examples`: each example gives `unsent` and `sends`, and the
  examples hold a send and an entry of each rule set from 0 to 6.

## Impact

- Code: `crates/judge/src/entry.rs` (the act `Sent`),
  `crates/judge/src/judge.rs` (rule set 6, the check of a send),
  `crates/judge/src/ledger.rs` and `crates/judge/src/tables.rs` (the
  column `notes.sent_in`), a new `crates/judge/src/sends.rs` (the notes
  not yet sent and the sends after a position), `crates/judge/src/host.rs`
  and `crates/judge/src/wasm.rs` (the module's `unsent` and `sends`),
  `crates/boom/src/cli.rs` (`boom send`, `boom sends`),
  `crates/boom/src/page.rs` (the bar's count and Send) and
  `crates/boom/src/mcp.rs` (`send` absent).
- Schema: a new `schema/v1/Sent.schema.json`, and `sent_entry` in
  `schema/v1/shared.schema.json`; `crates/judge/src/events/v1.rs` is
  what weir writes from it.
- Tests: `crates/boom/src/tests/` (a new `note_sends.rs` and
  `page_sends.rs`, `events.rs`, `examples.rs`, `mcp.rs`,
  `command_line.rs`, `signatures.rs`) and
  `crates/judge/tests/wasm/examples.test.mjs`.
- Examples: every file of `examples/`, written again under rule set 6,
  and a new `examples/sends.json`.
- Pages: `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md`
  and the skill `using-boom`.
- Each store builds its tables again from its log the first time the
  new boom opens it, since the table `notes` changes shape.
- An older boom judges no entry of rule set 6: it says that a newer
  boom judges it.
- flume reads `boom sends` after its position and takes each note on a
  version that one of its places made; millpond's intake takes each
  other note. Those changes are flume's and millpond's.
