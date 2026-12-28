## Why

A person's signed answer counts for nothing where it holds one field that this boom does not know. Boom's judge refuses the whole entry, `unknown field`, so an accept that a newer boom or the cloud wrote is lost on each host that has not updated, and a claim that the person accepted stays proposed there. A schema version that production speaks grows by optional properties (`a-released-schema-version-only-grows@0255d45b5e20`), so such an answer will come. The accepted rule `a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3` names this fault of boom's judge.

## What Changes

- Boom judges an entry whose signed part holds a field that it does not know, at any depth and in every act, as it judges the same entry without the field. The signature still covers the whole signed part as written, and the log keeps and gives it whole.
- Boom reads an event past an argument that its schema's file does not name, at any depth, in the same way.
- A field that boom does not know excuses nothing else. An entry that lacks a field, breaks its form or breaks a rule counts for nothing as before. So does a version whose fingerprint covers a field that boom does not know.
- What boom writes stays closed. Boom refuses to commit an event with an argument that its schema lacks, as before, and now also one whose signed part holds a field that its entry's definition does not name. It names the place of each such field and gives no part of a value.
- Another tool's entry that is appended twice is still found as a repeat where its signed part holds a field that boom does not know.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-events`: an event and a signed part are read past what boom does not know and written closed. The requirements that said that such an entry counts for nothing change.
- `judge`: the judge, native and as the WebAssembly module, gives the authors of an accept or a reject past a field that it does not know.

## Impact

- `crates/judge`: `entry.rs` and `claim.rs`, the forms of a signed part and the read of an event; `tables.rs`, what the judge loads for another tool's entry; `checkers.rs`, the holder of the checkers of the entries' definitions; the module's test in bun.
- `crates/boom`: `fit.rs`, the one check of a new entry; `store.rs`, the call that loads what a commit judges; the tests of events, members' acts, intents, `boom host` and the move of an old ledger.
- `CLAUDE.md`: what boom reads past and what it refuses to commit.
- No table, schema, rule set, command or dependency changes. Each build fills its tables from the log at its first opening, so an entry that an older build refused for a field is judged again. On 2026-12-28 the drive's log of 10,216 entries held no entry that counts for nothing.
- Boom: this change proposes no claim. It builds what accepted claims already say.
