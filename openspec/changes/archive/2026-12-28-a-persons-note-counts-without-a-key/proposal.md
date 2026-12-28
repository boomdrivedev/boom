# Proposal

## Why

The person accepted `a-note-takes-no-touch-and-the-end-of-a-round-takes-one`:
a note is kept in the person's name with no touch, and one touch signs
the end of the round. Boom's code still asks the key to sign each note,
so a review with ten notes takes ten touches, and a person whose
settings name no key can write none.

## What Changes

- **A note needs no key.** `boom note` and the note form of `boom page`
  write an entry with the person's name and no signature. No key is
  asked, on any version that the store holds: one that waits, stands, is
  superseded, rejected or withdrawn, or that the cloud does not hold yet.
- **Rule set 11.** From it, a person's note counts with no signature, and
  a signed note counts for nothing, as a send does. Each note of an
  earlier rule set is judged as before: signed from rule set 2 on.
- **The judge prepares a note.** From the claim, the version, the
  paragraph, the words, the person and the time, it writes the entry's
  signed part, as it does an accept's. Its WebAssembly module exports
  that, so another host writes a note with no copy of its form.
- **BREAKING: `boom note` takes `--person`, and no `--key`.** It takes its
  person as `boom send` does: `--person <name>`, else the one person that
  the store registers. The page's person stays the holder of the key of
  Boom's settings, else the one person registered.
- **The page writes a note at once.** It asks for no touch, shows no box
  that waits, and writes a note also while the key of another act waits.
  A page whose settings name no key gives its note forms where the store
  registers one person.
- **The send back covers the notes.** `boom reject --send-back` and Send
  back on the page name each open note in the one entry that the key
  signs, with a signature or with none. The page shows each of those
  notes at the batch's form, and signs no send back that would carry a
  note that the form did not show.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narrative-notes`: a note is written with no key; who writes it; which
  notes count with no signature.
- `judge`: the judge and its module prepare a person's note.
- `persons-acts`: the acts that a key signs, and those that act on what
  their signer had read, are no more a note's; a send back names notes
  with no signature.
- `narrative-page`: the note forms, their `POST`, the acts that wait for
  a key, and the notes shown at a batch's form.
- `record-log`: rule set 11.
- `record-store`: the rule set that this boom does not know is 12.
- `ledger-examples`: the examples hold an entry of rule set 11.
- `boom-host`: a note waits for no key while `boom host` ends.

## Impact

- `crates/judge`: `judge.rs` (the rule set and the rule), `act.rs`,
  `host.rs` and `wasm.rs`, and the module's test.
- `crates/boom`: `cli.rs`, `page.rs`, `page/claims.rs`,
  `page/waiting.rs`, `page/touch.rs`, `mcp.rs`, `assets/page/page.js`,
  and their tests.
- `examples/rounds.json` and `examples/sends.json`, whose notes carry no
  signature, and the `acts` of each other example that has some, whose
  signed parts name rule set 11.
- `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md` and the
  plugin's skill `using-boom`.
- No schema of the store changes: `v1.Noted` takes a null signature.
- Each entry that this boom writes names rule set 11. A boom host and a
  cloud whose judge knows rule set 10 stop their tables at the first one,
  so they take this version before it writes to a drive that they read.
