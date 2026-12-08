# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`: three
  acts end a round, each signed with the person's key. Send back is a
  rejection that names each open note, drop a rejection that names none,
  and the act is in the log, not in the page's process.
- `boom-wait-returns-when-the-persons-round-ends`: `boom wait
  <name>@<version>` and `boom wait --origin <origin>`, exit 0, 3, 4 and
  5, the act with each note, `--json`.
- `a-stage-that-proposes-waits-on-the-persons-round-in-boom`: flume
  calls `boom wait --origin elaboration:<repository>/<place>` at its
  pass. That call is flume's, not this change's.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: a new field of
  a signed part comes with a new rule set.
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed`: a signed
  act names what it is about by content, and how far its signer read.
- `boom-keeps-the-persons-key-in-its-own-settings` and
  `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`: the
  page signs a note with the key of Boom's settings, the person
  present.
- `boom-gives-only-an-accept-command-that-the-judge-takes`: the page
  gives Accept only where the judge takes the batch.
- `boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`:
  a command reads through `boom host`, or opens the store alone and
  takes turns with the other commands.
- `the-status-words`: the status words stay six.
- `booms-judge-crate-computes-the-batches-that-wait-on-a-person` and
  `booms-judge-crate-gives-the-batches-that-each-accept-or-reject-closed`:
  the judge crate computes from the store's tables what waits and what
  an act closed.

Today a `rejected` entry holds its versions and a reason
(`crates/judge/src/entry.rs`, `RejectedPart`, `deny_unknown_fields`).
`boom reject` requires `--reason`. A note is open while no version
answers it, and the answer of a rejected or withdrawn version does not
count (`State::answer_of`, `State::open_notes` in
`crates/judge/src/judge.rs`). The page's only `POST` writes a note,
signed with the key of Boom's settings (`Page::note` in
`crates/boom/src/page.rs`). The view "Waiting on you"
(`crates/boom/src/page/waiting.rs`) gives commands and the form that
picks batches. No command waits on the log.

## Goals / Non-Goals

**Goals:**

- The send back and the drop as entries of rule set 4, judged by the
  native and the WebAssembly judge alike.
- One function that gives the notes a send back names, which the
  command, the page and the judge all call.
- The acts on the page, signed as a note is signed.
- `boom wait`, with the end of a round computed by the judge crate from
  the store's tables.

**Non-Goals:**

- `boom send`, the act that sends the notes written outside a round
  (`the-person-sends-the-notes-written-outside-a-round-in-one-act`).
- A note on any claim's version
  (`a-note-is-on-a-paragraph-of-any-claims-version`). A note stays on a
  narrative's paragraph. The function of decision 2 takes the notes of
  any claim, so it holds when notes reach every kind.
- The act word of a closed batch. A closed batch of a send back or a
  drop keeps the act `rejected`.
- The cloud's drawer, and a WebAssembly export of the end of a round.
- flume's call of `boom wait`.
- A tool of `boom mcp` that waits. `boom mcp` serves no act of a person
  (`boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`),
  and the stage's agent does not wait by itself: flume waits
  (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).

## Decisions

### 1. A send back and a drop are rejects of rule set 4

`judge::RULES` becomes 4, with `pub const ROUNDS: u32 = 4`. Under rule
set 4, the signed part of a `rejected` entry may hold two fields more:

- `round`: `"send_back"` or `"drop"`. A reject with no `round` says
  neither, as every reject before rule set 4.
- `notes`: the names of the notes that a send back names, each 12
  hexadecimal characters (`narrative::note_name`), in the order written.
  It is left out where it is empty.

`reason` stays required in the signed part. A send back that names a
note, or a drop, with no reason given writes `reason` empty, and its
readers give it as null.

`Act::Rejected` gains `round: Option<Round>`, with `enum Round {
SendBack { notes: Vec<String> }, Drop }`. `RejectedPart` takes `round`
and `notes` as optional fields, so `deny_unknown_fields` still refuses
any other field.

`schema/v1/shared.schema.json`'s `rejected_entry` gains `round`, an
`enum` of the two words, and `notes`, an array of strings of the
pattern `^[0-9a-f]{12}$`. Its description says that `notes` comes only
with `round` `send_back`, from rule set 4. `Rejected.schema.json`'s
description names a send back and a drop. The property test of every
entry's form writes both fields, and the table of form refusals gains a
`round` that is not one.

- Not taken: two new events, `v1.SentBack` and `v1.Dropped`. The source
  decision makes each a rejection, a version takes the status
  `rejected` in both (`the-status-words`), and each reader of a reject
  reads them with no new event.

### 2. A send back names the notes that its reject leaves open

`State::left_open(&self, rejected: &[Named]) -> Vec<&Note>` gives each
note of each claim named in `rejected` that no version answers once the
versions of `rejected` count as rejected, in the order written. It is
`open_notes` with the answers of the versions of `rejected` left out.
A note whose answer the send back rejects is among them: the answer
stops counting, and the work answers it again.

`boom reject --send-back` names `left_open` of its targets. The page's
Send back names `left_open` of the batch's proposed versions, and gives
its count on the button. The judge holds a send back of rule set 4 to
these rules, and counts it for nothing otherwise:

- `notes` comes only with `round` `send_back`, and `round` only from
  rule set 4.
- Each note is in the state, of a claim that the entry rejects, named
  one time, and in `left_open` of the entry's versions.
- A send back that names no note gives a reason that is not empty.

The judge does not hold a send back to name every note of `left_open`.
A note written after its signer read the log stays open, and Boom
refuses the next version until it answers that note.

This decision is proposed to Boom as
`a-send-back-names-each-note-that-its-reject-leaves-open`.

- Not taken: the notes open when the person signs. A note whose answer
  the person sends back reopens, and the send back would not name it.

### 3. boom reject --send-back and --drop

`Command::Reject` gains `--send-back` and `--drop`, which clap makes
exclusive. `reject` takes a `round` and writes it in the entry:

- With `--send-back`, the entry names `left_open` of the targets, read
  in the write's closure from the state it judges. Before the key signs,
  standard error says `the send back takes <n> versions and <m> notes`,
  then gives each note, `<name> <claim>@<version> paragraph <n>:
  <words>`, one on each line, as an accept lists its versions. With no
  note and no `--reason`, boom refuses.
- With `--drop`, the entry says `drop`. `--reason` is optional.
- With neither, `--reason` is required, as now.

`closed_answer` gives `boom-reject/4`: the fields of `boom-reject/3`,
then `round` (`"send_back"`, `"drop"` or null) and `notes`, each note
with `note`, `claim`, `version`, `paragraph` and `words`. An answer
whose fields change takes a new major, as
`claims-hold-what-their-kind-needs` set.

### 4. The page signs the three acts

`waiting::batch_html` gives, under each batch, where the context's
signing is `Signing::Settings { person }`, one form:

```html
<form class="round" method="post" action="<base>/waiting/act">
  <input type="hidden" name="batch" value="<shape>-<name>">
  <label>Why, for a send back with no open note or a drop
    <textarea name="reason"></textarea></label>
  <button name="act" value="accept">Accept</button>
  <button name="act" value="send-back">Send back, 2 open notes</button>
  <button name="act" value="drop">Drop</button>
</form>
```

Accept is in the form only where the batch is not refused. Where the
signing is `Signing::Given`, the batch gives no form, and gives after
its accept command `boom reject <versions> --send-back --key <key>` and
`boom reject <versions> --drop --key <key>`, each naming the batch's
proposed versions. The narrative's page gives the same block under "To
accept" where the version heads a waiting narrative batch.

`Page::answer` routes `POST <base>/waiting/act` before its `n/` route,
with the same check of `Origin` as a note. `Page::act` reads the
fields, reads the key of Boom's settings and its signer, as
`Page::note` does, and computes the batches that wait as the view does.
It finds the batch by `<shape>-<name>`, or answers 400 that the batch
waits no more. Then it writes:

- `accept`: the batch's accept, the same targets and `--cause` that
  `batch::command` gives, through the function that `boom accept`
  calls.
- `send-back` and `drop`: one reject of each proposed version of the
  batch, through the function that `boom reject` calls.

On a write it answers 303 to `<base>/waiting`. A refusal answers 400
with the judge's words, and a run that cannot run 500. A second `POST`
of the same act repeats: the judge gives `Repeats`, and nothing is
appended. Send back and Drop take every proposed version of the batch:
a reject of the head alone leaves the claims that it includes waiting
as rulings.

`accept` and `reject` in `cli.rs` each split into the part that reads
the arguments and a function over an open `Store`, a signer and the
targets, which the page calls. The page writes through `Store::open`,
as `write_note` does.

This decision is proposed to Boom as
`boom-page-signs-the-acts-that-end-a-round-with-the-key-of-booms-settings`.
It departs from the consequence of `a-waiting-proposal-is-a-card-on-the-rail`
that the person accepts in a terminal where no drive is attached: the
newer accepted `a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`
puts the three acts on the page. The statement of
`a-waiting-proposal-is-a-card-on-the-rail` still holds.

- Not taken: the page gives the commands alone. The person reads and
  writes notes on the page, then goes to a terminal to end the round.

### 5. The end of a round, in the judge crate

`crates/judge/src/round.rs` computes, from the store's tables, the end
of a round on a target:

```rust
pub enum Target { Version(Named), Origin(Origin) }
pub enum Round {
    Waits { waiting: Vec<Named> },
    Ended { ended: End, acts: Vec<RoundAct> },
}
pub enum End { Accepted, SentBack, Dropped }
pub struct RoundAct {
    pub act: ActWord,          // accepted, sent_back, dropped, rejected, withdrawn, superseded
    pub entry: u64,
    pub person: Option<String>,
    pub at: u64,
    pub reason: Option<String>,
    pub versions: Vec<Named>,
    pub notes: Vec<Note>,
}
```

For a version, the round's versions are the version and each newer
draft of its line (`Claim::newer_draft`). The round waits while the
newest draft is proposed. Otherwise its one act is the act that decided
the newest draft.

For an origin, the round's versions come from the `edges` rows with
`edge` `origin` whose `origin` is the target's reference. Each version
opens at its `proposed_in`. It closes at its `decided_in`, or, for a
draft that a newer draft superseded, at the newer draft's
`proposed_in`. The walk goes over those numbers in order, with the
closes and the opens of one entry together. A round starts where the
set of open versions goes from empty to not empty, and ends where it
goes back to empty. A newer draft of the same origin opens as its draft
closes, so the round goes on. A newer draft of another origin closes
the draft with the act `superseded`. With versions open, the answer is
`Waits`. With none open and a round ended, it is the last round that
ended. With no version, it is `Waits` with nothing named.

An act's word, its person, its time, its reason, its round and its
notes come from the entry that decided the version, read from the
`acts` table by `decided_in` and parsed with `Entry::parse`, as the
closed batches read theirs. The versions of the round that one entry
closed are one act, in the order of the log. `End` ranks the acts:
`SentBack` where one is `sent_back`, else `Accepted` where one is
`accepted`, else `Dropped`.

This decision is proposed to Boom as
`a-round-of-an-origin-ends-when-none-of-its-versions-waits`.

- Not taken: the round ends at the first act on a version of the
  origin. flume would resume the stage while another batch of it waits.
- Not taken: `boom wait` gives every act on the origin. Each reader then
  finds the rounds with code of its own.

### 6. boom wait reads the store again until the round ends

`Command::Wait` takes one target, `<name>@<version>` or `--origin
<origin>`, `--timeout <time>` and `--json`. The origin is parsed with
`Origin::elaboration` or `Origin::git`, and any other form is refused
with both forms named. The time is a whole number with `s`, `m` or `h`.

`wait` loops: it opens the store with `Store::open`, which asks
`boom host` or opens the store alone, reads the head entry, and
computes the round only where the head moved. It closes the store
before it sleeps. The sleep is `Env::wait_poll`, 2 seconds, which tests
set to 10 milliseconds. A first read that cannot run exits 3, as any
command does. A later read that cannot run is tried again at the next
poll, so that exit 3 after the start is a send back alone. At the
timeout it exits 5 with `ended` null, `acts` empty and `waiting`.

`--json` gives:

```json
{
  "format": "boom-wait/1",
  "version": "boom-end-to-end@6ea87535414e",
  "origin": null,
  "ended": "sent_back",
  "acts": [{
    "act": "sent_back", "entry": 3512, "person": "chuck",
    "at": 1765190000, "reason": null,
    "versions": ["boom-end-to-end@6ea87535414e"],
    "notes": [{"note": "1a2b3c4d5e6f", "claim": "boom-end-to-end",
               "version": "6ea87535414e", "paragraph": 3,
               "words": "Say what a drive is."}]
  }],
  "waiting": []
}
```

The words give one line for the end, `Boom: the round on <target>
ended: sent back.`, then a line for each act, then each note indented
under its act.

`Outcome.code` takes 0, 3 or 4 from `End`, and 5 at the timeout.

- Not taken: a subscription on `host.sock`. `boom host` serves no
  subscription, and no `boom host` runs on a host with no cloud. A read
  every 2 seconds serves both.

### 7. The examples

A new scenario, `rounds`, writes `examples/rounds.json`: a narrative
with two notes sent back, its next version that answers both and is
accepted, a ruling dropped with no reason, and a ruling sent back with a
reason and no note. `what_the_examples_hold` adds "a send back that
names a note" and "a drop", and a test takes each send back out of
every example and holds that the check names a send back.

`write_examples` writes each example again: each entry that a scenario
writes now names rule set 4. `older-forms` gains an entry made by hand
under rule set 3, as it holds 0, 1 and 2, so that an entry of each rule
set from 0 to 4 stays. The entry of `refused` that names a rule set
newer than boom's names 5. bun's test of the WebAssembly module replays
the new files.

### 8. The pages

`README.md`, `CLAUDE.md` and `site/src/content/docs/commands.md` say
that `boom reject` takes `--send-back` and `--drop`, that the page
gives the three acts, and what `boom wait` gives. The skill `using-boom`
names `boom reject --send-back` and `--drop` among the person's acts,
and says that the tool that runs the work waits with `boom wait`.

## Risks / Trade-offs

- [Exit 3 is also the code of a command that cannot run] → The accepted
  `boom-wait-returns-when-the-persons-round-ends` gives 3 to a send
  back. boom wait exits 3 for a run that cannot run only at its first
  read, and its answer's format, `boom-not-run/1` or `boom-wait/1`,
  tells the two apart. A reader that keeps to the exit codes reads
  `--json`.
- [An older boom judges no entry of rule set 4] → It says that a newer
  boom judges the entry, as for each rule set before. Each machine takes
  the new boom before a person sends back.
- [Every example changes] → Each entry names rule set 4, and its
  signature, its act hash and the tree change, in the events and in the
  tables `acts` and `tree`. The batches, the closed batches and the
  pages that an example gives stay as they are.
- [boom wait opens the store every 2 seconds where no `boom host` runs]
  → It reads the head entry first and computes the round only where the
  head moved, and it holds the store only for the read, so the other
  commands take their turns.
- [The page's process signs an accept] → The token, the check of `Host`
  and the check of `Origin` guard the act as they guard a note, and the
  security key asks for the person's touch.

## Migration Plan

boom with rule set 4 writes each new entry under it. No table changes
its shape, so no store builds its tables again. A store keeps every
entry, and each reject before rule set 4 says neither send back nor
drop.
