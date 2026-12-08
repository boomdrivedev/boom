# Proposal

## Why

A batch waits on the person on `boom page`. The person reads it and
writes notes on its paragraphs, and nothing ends the round: on
2026-12-07 the person wrote two notes on a narrative, and no one read
them. The person ends a round on a waiting batch in one of three acts,
each signed with their key: accept, send back with the open notes, or
drop (`a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`).
The tool that runs the work waits for that act with one command,
`boom wait`, and Boom alone judges its log
(`boom-wait-returns-when-the-persons-round-ends`). flume waits on it for
each stage that proposes
(`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).

## What Changes

- `boom reject` gains two words. `--send-back` writes a reject that
  says `send_back` and names each open note of each claim that it
  rejects. `--drop` writes a reject that says `drop` and names no note.
  A send back that names a note, and a drop, need no `--reason`. Each is
  one entry that the person's key signs one time.
- Boom's rule set becomes 4. Under it, a `rejected` entry may say
  `round`, `send_back` or `drop`, and a send back names its `notes`. The
  judge holds each named note to be open and on a claim that the entry
  rejects. The schema's `rejected_entry` takes the two fields.
- `boom reject` answers `boom-reject/4`, with `round` and `notes`.
- The view "Waiting on you" of `boom page` gives under each batch
  Accept, Send back with the count of its open notes, and Drop, with a
  field for the reason. The page signs each act with the key of Boom's
  settings, as it signs a note. Accept is there only where the judge
  takes the batch. With no key in the settings, the page gives the three
  commands. The page of a proposed narrative that heads a waiting batch
  gives the same acts.
- `boom wait <name>@<version>` and `boom wait --origin <origin>` read the
  log until the person's round ends on that version, or on each version
  of that origin. It exits 0 on an accept, 3 on a send back, and 4 on a
  drop, a reject or a withdrawal. It prints each act, and each note that
  a send back names, with its paragraph and its words; `--json` gives
  them as one object, `boom-wait/1`. With `--timeout`, it exits 5 when
  the time ends and the round goes on. It writes nothing, and holds the
  store only while it reads.
- The examples gain `rounds`, a send back that names a note and a drop.
  Every example is written again under rule set 4, and `older-forms`
  keeps an entry of rule set 3.

## Capabilities

### New Capabilities

- `rounds`: when a person's round on a version, or on each version of
  one origin, ends, what ended it, and `boom wait`, which returns it to
  the tool that runs the work.

### Modified Capabilities

- `persons-acts`: a person sends versions back with their open notes,
  or drops them; a send back that names a note and a drop need no
  reason; the judge holds a send back to the open notes of what it
  rejects; the answer of `boom reject` is `boom-reject/4`.
- `narrative-page`: the view "Waiting on you" and a narrative's page
  give Accept, Send back and Drop, signed with the key of Boom's
  settings; the page of a proposed version gives a form that accepts
  where the settings name the key.
- `command-line`: Boom offers `wait`; the major of `reject` is 4;
  `boom wait` exits 3, 4 and 5 for the ends of a round.
- `ledger-events`: the definition of the reject's entry takes `round`
  and `notes`.
- `ledger-examples`: the examples hold a send back and a drop, and an
  entry of each rule set from 0 to 4.

## Impact

- Code: `crates/judge/src/judge.rs` (rule set 4, the check of a send
  back), `crates/judge/src/entry.rs` (the reject's `round` and
  `notes`), a new `crates/judge/src/round.rs` (the end of a round),
  `crates/boom/src/cli.rs` (`boom reject --send-back` and `--drop`,
  `boom wait`), `crates/boom/src/page.rs` and
  `crates/boom/src/page/waiting.rs` (the acts on the page).
- Schema: `schema/v1/shared.schema.json` and
  `schema/v1/Rejected.schema.json`.
- Tests: `crates/boom/src/tests/` (a new `rounds.rs` and `wait.rs`,
  `page.rs`, `examples.rs`, `events.rs`) and
  `crates/judge/tests/wasm/examples.test.mjs`, which replays the
  examples again.
- Examples: every file of `examples/`, written again under rule set 4,
  and a new `examples/rounds.json`.
- Pages: `README.md`, `CLAUDE.md`, `site/src/content/docs/commands.md`
  and the skill `using-boom`.
- An older boom judges no entry of rule set 4: it says that a newer
  boom judges it.
- flume calls `boom wait` and keeps to its exit codes; that change is
  flume's.
