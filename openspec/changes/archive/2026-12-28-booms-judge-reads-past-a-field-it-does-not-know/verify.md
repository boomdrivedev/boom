# Verify: booms-judge-reads-past-a-field-it-does-not-know

Verified on 2026-12-28 at `f9c9a2a3`, on
`change/booms-judge-reads-past-a-field-it-does-not-know`, by reading the
code, the tests and the documents. The branch leaves
`bolt/boom-29-december` at `811ce5e9`, which is still that bolt's head in
this host's copy of origin.

**Verdict: by reading, the work holds, and the change can be archived. No
test was run, and the gate has no verdict for this head.**

## The checks

`sluice exec bolt/boom-29-december` was not run on this head: an instruction
that came during this stage says to run no tests on this computer, and that
the bolt's whole tests run on the Mac Studio.

Run once at this head, through `sluice exec main -- moon run`, and passed:
`boom:format`, `judge:format`, `program:format`, `boom:lint`, `judge:lint`
and `program:lint`. Four of the six came from moon's cache. A Rust project's
lint is its type check.

Owed, on the bolt's newest head: every test, `boom:test`, `judge:test` with
its WebAssembly module and `program:test` among them, and the rest of the
gate's tasks. The tasks of `tasks.md` whose check is a test are ticked with
that run owed.

## OpenSpec

- `openspec instructions apply --json`: 23 of 23 tasks done, `all_done`.
- `openspec validate --strict`: the change is valid.

## The requirements

Each was read against the code and its test. "Holds" means by reading.

| Requirement | Finding |
|---|---|
| The judge gives the authors of an act past a field that it does not know | holds: `Entry::parse` is open, and the WebAssembly test compares the two texts |
| A signed part counts by the fields that boom knows | holds: no struct of a signed part denies a field, `Actor` and `Origin` read through open structs, the signature is checked over the text as written, and `Scope::of` hashes that text; each of the 5 scenarios has its test, and the property test covers all 18 kinds of entry |
| A field that boom does not know excuses no other fault | holds: `a_version_whose_fingerprint_covers_a_field_that_boom_does_not_know` expects the words that `crates/judge/src/claim.rs` gives, `is not the fingerprint of its content`, and the table of cases has the withdrawal with no reason |
| Boom commits no field that it does not know | holds: `fit::words` refuses it for a commit alone, for `boom host`'s look and commit and for the move of an old ledger; each of the 3 scenarios has its test |
| Each event is checked against its schema | holds: `Event::read` uses weir's `Checker::read`, and `fit::words` calls `held_to_schema` first |
| A signed part that boom refuses for its form fails its definition | holds: the definitions stay closed, and the table of cases has a field that lacks beside one not known |
| A key's entry names the person and the key | holds |
| A member's act in version 2 is the act of version 1 | holds |
| An intent's act is an event of version 6, and its answer of version 7 | holds |

The `unknown field` refusals that remain in the tests are of an act that a
program asks the judge to write, `host.rs`, which the design keeps closed.
