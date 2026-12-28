## Context

Boom reads an event in two steps, and each is closed today.

1. **The event's arguments.** `Event::read` in `crates/judge/src/entry.rs` holds them to the event's file with weir's `Checker::check`, which refuses a property that the file lacks. Both the materializer and the check of a commit (`fit::words`) call it.
2. **The signed part.** `Entry::parse` reads the string `signed` with boom's own structs, each `#[serde(deny_unknown_fields)]`. Every reader of an entry calls it: the materializer, the batches, the sends, the intents, `authors`, and boom's commands.

weir-instance, at the revision that boom pins, already has the two other calls of a checker. `Checker::read` leaves out each property that the file lacks, at any depth, and then checks the rest. `Checker::write` refuses each such property by its place, `Refused::Lacking`, and gives no value.

`proposal.md` says why the closed read is a fault. These claims bind the design:

- `a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3`: a reader ignores the property, and the commit and the push check stay closed.
- `an-entry-is-judged-by-the-rules-it-was-written-under@c1609c15f0c3`: a rule that boom adds for a field takes a new rule set.
- `each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`: an entry of a later rule set stops the tables, whatever fields it holds.
- `booms-schema-describes-each-entry-in-a-definition-named-for-its-event@1bb4de1a6e48`: the definition of each entry, which stays closed.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`: another build fills the tables again from the log.
- `weir-instance-holds-the-one-check-of-a-value-against-its-version@d43724dbaf9b` and `a-capability-is-built-once-in-the-context-responsible-for-it`: boom writes no walk of a schema of its own.
- `no-tool-repeats-a-secret-or-a-private-name`: a refusal names a place, never a value.

## Goals / Non-Goals

**Goals:**

- One read of a signed part, open to fields that it does not know, for every act and at every depth.
- One closed check of what boom writes, in the one place that checks a new entry.
- The words of each other refusal stay as they are where they can, since a judgment keeps them.

**Non-Goals:**

- A value that boom does not know: another act, kind of claim, round, answer or origin. Boom refuses each as it does now.
- A field that changes what the judge decides. It comes with a later rule set or a new event, and both stop the tables of a boom that does not know it.
- A warning that boom read past a field. `boom log --json` gives the signed part whole.
- What the cloud's typed method or its push refuses, which is the cloud's.
- What a program asks of the judge in JSON, an act to write (`host.rs`), a settings file and an import's drafts. Each stays closed, since none is an entry of a log.

## Decisions

### 1. The structs of a signed part ignore a field that they lack

`deny_unknown_fields` goes from each struct of `entry.rs` and `claim.rs` that a signed part is read with: the parts of each act, and `Imported`, `Selected`, `IntentVersion`, `Named`, `Change`, `ChangeFile`, `Attach`, `ReadUpTo`, `History`, `Proposal`, `Supersession` and `Answer`. serde then passes over the field at every depth.

`Actor` and `Origin` are enums with the variant as the one key of an object, and serde refuses a second key whatever the attribute says. Each is read through a private struct with one optional field for each variant, and takes the one that is there. None of them, or two of them, is refused, and so is a known one that is null, as the definition refuses it. Both write as they do now. The variants of `Origin` hold their own fields, which are read open too.

Alternatives:

- Strip the signed part with weir's `Checker::read` before the parse. It reads by the pinned set, not by what the judge knows: version 5's claim names `upstream`, which the judge's struct lacks. It also holds the rest to the definition at each entry, which would change the words of refusals and cost a second check for each event of a replay.
- Try the closed read, and the open one where it fails. Two reads of one entry, for no gain.

### 2. An event of the log is read with `Checker::read`

`Event::read` takes the arguments that `Checker::read` gives, and reads the event from those. The rest of its refusals keep their words, since `read` ends in the same check. The leaf of the tree is the hash of the arguments as the log holds them, so `boom verify` holds as before.

`Event::input`, which writes, keeps `held_to_schema`, which refuses the property. `fit::words` calls `held_to_schema` before `Event::read`, so a commit stays closed with the words that it has now.

### 3. The check of a new entry refuses a field that the definition lacks

`fit::words` is the one check of a new entry: each commit alone and in `boom host`, the look before a key signs and the move of an old ledger all call it. It gains one step, after the event's schema and before the new bodies: the signed part held to its entry's definition for fields that it lacks.

The judge gives that step as `entry::fields_not_known(name, signed)`. It asks weir's `Checker::write` of a checker whose file is a reference to the definition, `shared.schema.json#/$defs/<definition>`, in the version's own shared definitions, and takes `Refused::Lacking` alone. Any other refusal of the definition is left to the judge, so nothing else that boom commits today is refused. `checkers::Held`, the judge's holder, keeps each of these checkers from its first use, in a second static beside `own`. The materializer never calls it, so a replay and the WebAssembly module pay nothing.

The words are: `the event v1.Withdrawn holds a field that boom does not know in its entry, /signed: /colour`. The places are weir's, which cut a name that holds a secret, and the secret's check runs first.

Today `Store::append` refuses such an entry when it parses it, and `boom host` commits it from another program and counts it for nothing. With an open read and no closed check, a misspelled field would be written for good and pass unseen. The claim keeps the commit closed for that reason.

An old ledger's entry is held to the step too. `ledger-move` holds each entry to the checks of a commit, and an exemption would hold only where the store is held alone, since `boom host` cannot tell a moved entry from a new one.

Alternative: compare the signed part with what the parsed entry writes. It refuses an entry of the same content in another form, such as another order of its fields.

### 4. Another tool's entry is found by the bytes that the log holds

`Scope::of`, which says what the judge loads, finds a repeat of another tool's entry by the act hash of `entry.signed_part()`, the entry written again. Past a field that the read dropped, that hash is not the log's, the first entry is not loaded, and a repeat would count twice. `Scope::of` takes each entry with its signed part as written and hashes that. It has two callers, the materializer and `Store::plan`, and both hold the string.

No other code writes a parsed entry again to hash it or to check a signature: `judge::step`, `judge::judge` and `write_act` take the signed part as written.

### 5. A fingerprint that covers an unknown field does not hold

A version of a claim, an intent or a change record names the fingerprint of its content, and boom computes it from the fields that it knows. Where a newer boom put a new field under the fingerprint, this boom cannot check the version, so the entry counts for nothing with the words that it has now. To take the version unchecked would let a name stand for content that boom never checked, and a person's accept signs that name.

So a new field under a fingerprint changes what the judge decides, and comes with a new rule set, before which an older boom stops. `an-entry-is-judged-by-the-rules-it-was-written-under` already asks that of the boom that adds it, and no new claim is needed.

### 6. No new rule set

The read is open for an entry of every rule set that boom knows. A new rule set would make an older boom stop at each new entry, and would leave the entry of a known rule set refused, which is the fault. `a-reader-ignores-properties-its-pinned-set-lacks` makes no exception for older entries.

An entry that an older build refused for a field can now count, on each host once its boom is updated. No entry that counted is judged by a stricter rule. The drive's log held no entry that counts for nothing on 2026-12-28, among 10,216.

## Risks / Trade-offs

- [A newer boom adds a field that narrows an act, and forgets the rule set, so an older boom counts more than the person meant] → The rule is `an-entry-is-judged-by-the-rules-it-was-written-under`, and `later_rule_set` stops the tables before such an entry, whatever its fields. An existing test holds that stop.
- [Two hosts judge one entry differently until both are updated] → Only for an entry with an unknown field, which the older build refuses. Each build fills its tables from the log at its first opening.
- [An act or a struct that a later change adds is closed again by habit] → The property test adds a field to each object of each act, and fails for one that refuses it.
- [`Checker::read` takes the arguments by value, so the read copies them] → `Event::read` copies them once for the typed read already. It moves the value on to that read and takes its fields from it by reference before, so an event is copied once, as now.
- [Tests bring an event with an unknown field through boom's own commit, which now refuses it] → They bring it as the sync does, `Place::synced_by_hand` for a signed part and `Place::committed_unchecked` for an argument.
