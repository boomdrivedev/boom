# Design

## Context

See proposal.md for the motivation. What shapes the approach:

- `Host::commit` (`crates/boom/src/host.rs`) runs under the one `tokio::sync::Mutex<Host>` that every ask takes. It judges, sends the files within `SEND_BOUND`, 15 seconds, and commits, all in that one hold.
- Boom reads its tables, its log and its stop through `OpenStore::leader()`, seven calls in `host.rs` and `store.rs`. At Weir's main that call is private, and `OpenStore::tables()` and `OpenStore::log()` stand in its place. With it goes `rebuild_state`, by which `boom verify` builds the tables again.
- Weir's check of each event refuses a secret's form and a path in every field that `Opening.fields` does not name. Boom's words are full of paths, and its signed keys and base64 bodies are long mixed runs.
- Weir's main gains two things together: `Fields::written` with a line in each refusal of a secret, and `Spoken.checker` with `Event::read_by` and `OpenStore::checkers()`, so each event's form is built once.

Measured on 2026-12-27 with Weir main's forms, over the four stores of one machine, 9675 events in the largest:

| What | Found |
|---|---|
| `signed` with a mixed run | the first registration of each store, and no other |
| `signed` with a path | 87 |
| bodies, decoded, with a mixed run | 74, and one with a known opening that is no secret, the public header of a token |
| bodies, decoded, with a path | 592 |
| `signed` by the lists below, `signature` and each body's base64 as identifiers | 25,248 texts, 7,377 of them bodies, and none refused |

The claims this design relies on:

- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`: the send runs outside the turn, and its answer comes back to it.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: each refusal names the field and the line, never the value.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`: a secret stays refused in written words and in a moved ledger.
- `a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`: the forms of a secret are Weir's, and Boom writes no pattern.
- `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`: the check at the commit, and its order.
- `boom-import-ledger-moves-an-old-ledger-whole-into-one-drives-store@62690d748c44`: a ledger moves whole, or not at all.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`: LiveStore moves only with Weir.
- `a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`: what the check before a key may hold open.

This change proposes `boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs@77392f60be1a`, for the event that a later change adds. It waits on a person, and this design does not rest on it: decisions 4 and 5 stand here in full.

## Goals / Non-Goals

**Goals:**
- No ask waits on another ask's call to the cloud.
- One place in Boom that says what each field of an event holds, held by a test to the generated names.
- One check of a new entry, which each way in calls: a command, the page, `boom mcp`, `boom host` and the move.

**Non-Goals:**
- Opening a store, and LiveStore's own commit, outside the host's lock. Both are work of the machine, and neither waits on the cloud.
- A check of the files beside a store, such as an image or a change record's file. They are no words of an event.
- Any change of an event, a table or the socket's words.
- A public call in Weir to build the tables again.

## Decisions

### 1. The pin is the revision of Weir's main that holds both parts

Task 1.1 names it in `Cargo.toml` and `crates/boom/Cargo.toml`, with `Cargo.lock` and `nix/packages/git-crates.nix` in one commit. LiveStore's pin is the one that Weir's workspace names there. The code waits for Weir's main. It never pins a branch of Weir's. `weir-words` comes in as a crate of `boom`, and has no dependency of its own.

### 2. A commit through boom host is three steps

1. **Under the lock.** Open the store, answer the stop, compare the base, hold each event to the checks (decision 5), and see that the machine keeps each file. Take the drive's `Arc<Cloud>` and the files not yet sent.
2. **With no lock.** Send, within `waits.bound`, where there is a file to send. A failure or the bound's end is recorded in `Cloud` as today, and the commit goes on.
3. **Under the lock again.** Look at the stop and at the base, right before the write. Where the store moved, answer `moved`; else commit.

A commit with nothing to send does the three in one hold. The step in the middle is a function of the shared host, not a method on `&mut Host`, so the compiler refuses a hold across the send. Two commits may send the same file at once: the put is by fingerprint, so the second does no harm.

The client already reads and judges again on `moved`. Its next try sends nothing that the cloud took, so a slow send costs its commit one more round.

`serve_while` counts the asks in hand, and the idle time runs from the answer of the last. It ends as idle only at a count of 0, since a send no longer keeps the lock that the idle look waits for. A stop of the host cancels nothing of a commit's send: the connection's task is waited for, as today, within the bound. `send_waiting` and `fetch_lacking` may now start during a commit's send.

Not taken: one lock for each drive. A slow send would still hold up its own drive. Not taken: a commit first and the send after it. The store would push an event before its files.

### 3. Reads go through the tables and the log that Weir gives

The tables and the log are two reads, with no lock over both. So:

- **The stop.** Read the tables' last event first, then the log's next event after it. An event there whose class is `Stop` is the stop. An event there of another class is one that the tables take next, and is no stop.
- **`fixed`.** Read it before the rows, so it never names an event that the rows lack.
- **A base.** `append_at_base` reads the last event before it loads the state, so an event that comes between the two gives `Moved`, never a judgment on a stale state.

`Tables::rows` runs any statement. Boom refuses one that writes, as today, by preparing it on a database in memory that has the store's tables and asking SQLite whether it only reads. `Log::rows` makes that check itself. A row of Weir's is an object, which keeps one value for each name. So Boom reads a statement with two columns of one name through a table expression that names each column apart, and gives each value in its place.

### 4. Boom says what each field holds, in one list

In `crates/boom/src/ledger.rs`, beside `SPOKEN`:

| Field | Events | List |
|---|---|---|
| `/signed` | each but the three below | `written` |
| `/signed` | `v1.Registered`, `v2.KeyAdded`, `v2.KeyRemoved` | `identifiers` |
| `/signature` | each | `identifiers` |
| `/blobs/*/bytes` | each that carries blobs | `identifiers` |

A fingerprint is lowercase hexadecimal, which no form counts. A test reads the pinned set's files and holds the lists to the generated `NAMES`, so an event added to the set fails the test until it has its reading.

`written` for the bodies would do nothing: base64 is itself a mixed run. So Weir sees an identifier there, and Boom reads the text (decision 5).

### 5. One check of a new entry, before the key and at the commit

`crates/boom/src/fit.rs` has one function that takes an event to commit and gives the first refusal:

1. Each text of the parsed signed part, by its JSON Pointer in the entry, with the calls that Weir's own check makes: `weir_words::first_secret_in_written` where the event's `signed` is written words, and `first_secret` with the private key and the token alone where it is an identifier. The refusal names the event, the entry's field, such as `/claim/statement`, the line in it and the form. The signed part is one line of JSON, so Weir's own words can say only `/signed`.
2. The event against its schema, in the words that the judge has for it.
3. Each blob that the event carries, decoded, by `first_secret_in_written`. The refusal names the claim or the intent that the entry names, the first line and the form.
4. Weir's public `weir_resident::check::check` with `SPOKEN` and the lists, which also gives the size, the name and the form.

It is called at two places. `Store::sign` takes the signed part and the bodies that go with it, makes the event that the signature will complete, with a `null` signature, which the schema takes, and checks it before it lets go of the store and asks for the key. `boom init` signs before there is a store, and calls the check itself. So no path to a key goes round it. The commit, alone and in step 1 of `boom host`, checks the event as it will be written. A program that speaks to `boom host` directly gets the same words as a command.

The page answers a note that the check refused as it answers one whose key failed: at its paragraph, with why and the form open with the person's words. A refused act on a batch is answered 400, as each other refusal of it.

An event carries a body only where no event before it did. So the check of a carried blob is the check of what is new, and an act on a version whose body the store holds is never refused for it.

The refusal of a body ends with what to do: shorten the example, or take the secret out and replace it where it is in use. Boom has no pattern, no list of issuers and no exception of its own. So a long mixed run in a new body is refused whatever it is, a signature shown as an example among them, until its writer shortens it: only a key, a fingerprint or a signature in a field of its own is an identifier. What Weir's crate lets through, such as a fingerprint with its label, passes.

Not taken: `OwnCheck` for the bodies. Its `Fault` holds two fixed texts, so it can name neither the claim nor the line, and it runs after the key has signed. Not taken: only known openings in a body, which lets through the many tokens of 40 mixed characters that have none. One body in a hundred then has to shorten an example, which its writer does with an ellipsis.

### 6. Each event's form is built once

`weir schema gen` writes the Rust again, and `SPOKEN` gives `events::checker`. The judge drops its own build of every validator. `Event::read` and `held_to_schema` take a `&dyn weir_instance::Checkers`. A read of an open store gives them `OpenStore::checkers()`.

A materializer runs while LiveStore opens the store, when there is no open store to ask, and in the WebAssembly module there never is one. So the judge has a holder of its own for these, which builds a checker at the first event of its name and keeps it. `weir-instance` holds the trait and has no runtime, so the judge takes on nothing that `check-dependencies.sh` refuses.

### 7. The move checks the whole file first

`ledger_file::import` runs decision 5 over every entry of the file but for step 3, before it makes the store: a body of an old ledger is not written new. It gathers each refusal and names each entry by its number, its act and the field. Weir's check at each batch then finds nothing. `boom host` cannot tell an old body from a new one, and holds each to step 3. So where a batch carries a body that would not pass as new, the move holds the store alone.

### 8. boom verify takes the tables' file away and opens the store

LiveStore builds the tables from the whole log where the folder has no complete `state<hash>.db`. This was tried on a copy of a store: with the file gone, the next command gave the same log, and `boom verify` found no table that differs. So `verify`:

1. holds the store alone, replays the log in memory, and checks the tree and each signed head;
2. compares each table, and ends here where none differs;
3. shuts the store, removes the `state*.db` files and their side files in the store's folder while it holds the lock of the folder, Weir's `leader.lock`, and opens the store again as a read opens it;
4. gives the head that the new tables hold.

Between 3's shut and its opening another command may open the store. It then builds the tables itself, and the end is the same. A stop anywhere leaves a store whose next opening builds what lacks. A state file that was cut off while it was built is not marked complete, and LiveStore builds it again. The log's files are named nowhere in the step.

Where another opening of the same process shares the store, verify is not run, and says so.

Not taken: a public `rebuild_state` in Weir. Nothing that Boom needs lacks here.

### 9. The proof over real bodies runs again at the pin

The count above used the forms of Weir's main on 2026-12-27. Task 3.5 adds an ignored test that reads a copy of a store's log, named by `BOOM_PROOF_LOG`, and holds each event's `signature`, each body's base64 and each `signed` to Weir's check with Boom's lists. It prints counts and entry numbers, and no value. A body whose base64 is refused could never be committed, so one is enough to stop and ask.

## Risks / Trade-offs

- [The pin's Weir differs from what this design read on its branches] → Task 1.1 compares the names that this design uses, and stops with the difference where a decision no longer stands.
- [An agent's body is refused for an example] → The refusal gives the claim, the line and what to do.
- [Base64 of a future body holds an issuer's opening by chance] → Weir passes long base64 as a whole. Decision 9 proves it on every body there is.
- [A store that moves often makes a commit with a slow send start again] → A file is sent once, so only the first round is slow, and the client tries 32 times.
- [Two commits send one file at the same time] → The put is by fingerprint, and the cloud holds one file.
- [An act on a key with an unlucky key text has a path's form] → The identifier's reading passes a key's own base64. The tests register, add and remove a key.

## Migration Plan

No store moves. A machine that takes this boom opens each store as it is: the tables' hash is the same, and no old event is checked again. An older boom reads each event that this one writes. To go back is to install the older boom.
