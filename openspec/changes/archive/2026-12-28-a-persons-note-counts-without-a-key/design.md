# Design

## Context

`check_person` in `crates/judge/src/judge.rs` counts a person's note with
no signature only under rule sets 0 and 1. `write_note` in
`crates/boom/src/page.rs` writes the note of `boom note` and of the page,
signed, with `read_up_to` and `signers_last_act`. The page signs it on
the thread that waits for a touch. A send (`sent`, rule set 6) is already
an entry with the person's name and no signature.

Claims that this design relies on:

- `a-note-takes-no-touch-and-the-end-of-a-round-takes-one`
- `a-persons-act-in-boom-is-signed-with-their-own-key`
- `a-send-back-names-each-note-that-its-reject-leaves-open`
- `a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`
- `an-entry-is-judged-by-the-rules-it-was-written-under`
- `who-signed-is-read-from-the-key`
- `booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch`
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed`
- `a-note-is-on-a-paragraph-of-any-claims-version`
- `no-page-loses-what-a-person-has-typed`
- `the-page-asks-for-the-touch-where-the-act-was-made`
- `what-a-person-does-on-a-page-is-proved-in-a-browser`
- `boom-publishes-example-ledgers-that-its-tests-replay`

The design departs from none of them.

## Goals / Non-Goals

**Goals:**

- A person's note counts with no key, from the command line and the page,
  on every version that the store holds.
- The person's one signature on a send back names those notes, and the
  person sees each of them first.
- Each entry that a log holds keeps its judgment.

**Non-Goals:**

- The notes that a member writes in the cloud's drawer: the cloud's own
  repository writes them, through the module's `note`.
- The words of the published schema of `noted_entry`, which
  `boomdrivedev/schemas` holds.

## Decisions

### 1. Rule set 11 takes a note with no signature

A constant beside the others, `UNSIGNED_NOTES`, is 11, and `RULES` is 11.
`check_person` judges a note by its entry's rule set:

| rule set | a note with no signature | a signed note |
|---|---|---|
| 0, 1 | counts | as today |
| 2 to 10 | counts for nothing | counts |
| 11 on | counts | counts for nothing: "a note carries the person's name and no signature" |

A new rule for an act that entries already have needs a new rule set
(`an-entry-is-judged-by-the-rules-it-was-written-under`). The person must
still be registered before the entry. Every other check of a note stays.

- Not taken: count both forms from rule set 11. A note would then have
  two forms, and a reader could take a signed one for more than it is. A
  send and a withdrawal have one form.
- Not taken: count the unsigned notes of rule sets 2 to 10. It changes
  the judgment of entries that a log holds.

Two open branches, `a-context-holds-its-testing-tier-and-its-planning-tier`
and `boom-supersedes-several-claims-with-one-version`, also call their
rule set 11. Neither is on this change's base. The one that lands later
takes the next number: the constant, the numbers in its specs and its
examples.

### 2. An unsigned note names no read

The entry holds no `read_up_to` and no `signers_last_act`, as a send
holds none. So a note waits for no push, and is written on a proposal
that the cloud does not hold yet. `v1.Noted` of the pinned schema takes a
null signature, and `noted_entry` requires neither field. `had_read` in
`act.rs` no longer reads a note.

A version's status does not matter: an agent may propose a newer draft
while the person writes, and their words must not be lost. The note stays
on the version that it names, open until a later version answers it.

The log's order puts the note after the proposal that it is on, and the
push keeps that order.

### 3. The judge prepares a note, and every writer appends that

`act.rs` gets a function beside `written` that writes a note from what is
asked: the claim, the version, the paragraph, the words, the selected
words where it has some, the person and the time. It finds the
paragraph's fingerprint and the selected words' place in the tables, and
judges the entry with no proof. It gives the entry, its signed part and
the note's name, and no bytes to sign. The part of `write_note` in
`page.rs` that finds the paragraph moves into it, so `boom note`, the
page and another host write one form.

`host.rs` reads the JSON of the module, and `wasm.rs` exports `note`. It is
a function of its own, not one more `act` of the module's `act`, whose
answer always gives `signed_data` and which reads `fixed`. The module's
test asks it for a note that the example `sends` holds, and compares the
bytes, so both builds are held to one form with no new part of an
example.

A note that repeats one that the log holds adds nothing. `boom note`
answers with the entry that holds it, as before, and the module says which
entry it is, as `act` does.

`crates/judge/src/entry.rs` changes in its comments and in the numbers of
its tests alone: another open change reads past a field in that file.

### 4. `boom note` takes its person as `boom send` does

`boom note [--person <name>]` calls `person_who`, whose refusal says who is
meant for each of the two commands. `--key` goes, and clap refuses it as it
does for `boom send`. The page's person stays the holder of the key of
Boom's settings, else the one person registered, which its Send uses
already, and `boom page` takes no `--person`.

`who-signed-is-read-from-the-key` speaks of who signed an act. Nobody signs
a note, so `--person` names no signer.

The answer stays `boom-note/2`: no field of it says that a key signed.

### 5. The page writes a note on the request

`Server::note` writes the note while it answers the `POST`, with no thread
of `touch.rs`, no `Place` that waits and no 409. It answers 303 to the
paragraph. Where the note is not written, it keeps the reason and the
words for the next load of the page through `Signing::refused`, as a
stopped store does now, so the person's words are never lost.

The kept forms (`keep`, `keep-words`) stay, since a sent form still loads
the page again. A note that is written while an act's key waits leaves
that act alone: it takes no part of `Signing::current`, and it changes
nobody's last signed act.

The page script sends a note form with the kept words and shows no box.
While an act's key waits, it still disables each other form in that tab,
because a second form's navigation would drop the answer to the first.
Another tab, and a browser with its scripts off, may send a note then.

`note_writer` gives `Context.person`, so the forms are given wherever the
page knows its person. The hint where it knows none says so.

### 6. The page shows each note that a send back carries

A note with no signature may come from any program that runs as the
person, and the accepted decision answers that with "The person sees each
open note before a send back carries it". The command line already writes
each note on standard error before the key signs. The page gives only
their number.

Each batch's form gives, above its buttons, each note of the judge's
`notes`: its claim and version, its paragraph, its person and its words.
It holds a hidden field `note` with the name of each. On `act=send-back`,
once the judge has written the act, boom compares the notes that it names
with those fields. Where the act names one that the form did not give,
boom asks no key and appends nothing. The batch's place then says that
its open notes changed, and gives the form as it now stands, with the
reason that the person typed and no Try again.

- Not taken: show the notes with no check. A page may stand open while
  another program writes a note, and the signature would then cover words
  that the person never saw.
- Not taken: leave the unseen note out of the send back. The judge writes
  the act whole, and the note would not reach the work.

The signed part names each note by its name, a fingerprint of its claim,
version, paragraph, words and person, so the signature covers what the
note says. No rule of the judge changes for a send back.

### 7. The tests and examples move with the acts

The tests of a key that waits now drive an accept, a send back or a drop.
The browser's tests stay in `notes.spec.cjs` for a note and in
`forms.spec.cjs` for an act. The examples `rounds` and `sends` are made
again, so their notes carry no signature and a send back names two of
them. The other examples keep their events, so signed notes of rule set
10 stay in the set. Their `acts` are what the judge writes now, so each
signed part there names rule set 11, and its bytes to sign follow.

## Risks / Trade-offs

- [Any program that runs as the person can write a note in their name] →
  The person accepted this in the decision. A note binds nothing, and
  decision 6 shows each one before a signature covers it.
- [A boom that knows rule set 10 stops its tables at the first entry of
  rule set 11, of any act] → It keeps the log and its sync, answers each
  read from the tables as they stood before that entry, says on standard
  error that they are stale and that a newer boom reads it, and refuses
  each write with exit 3. Each computer and the cloud's judge of a drive
  take this version before a boom of rule set 11 writes to it. That is the
  order of the release, not a task here. A newer boom fills the tables
  from the log, so nothing is lost.
- [A script that runs `boom note --key`] → It exits 2 and names `--key`.
- [A person on two machines writes with a boom of rule set 10 and one of
  11] → Each note is judged by its own rule set, so both count.
- [A form that a script posts with no `note` field] → Its send back of a
  batch with open notes is refused with no key asked, and the page shows
  the notes.

## Migration Plan

No entry and no table changes shape. Going back to an older boom stops
its tables at the first entry of rule set 11 until the newer one returns.

## Open Questions

None.
