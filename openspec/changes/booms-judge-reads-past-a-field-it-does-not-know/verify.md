# Verify: booms-judge-reads-past-a-field-it-does-not-know

Verified on 2026-12-28 at `391c3b7e`, on
`change/booms-judge-reads-past-a-field-it-does-not-know`, by reading the
code, the tests and the documents. The branch leaves
`bolt/boom-29-december` at `811ce5e9`.

**Verdict: the work falls short, so the change is not archived.** One test
that the change adds cannot pass as it is written.

## What fails

`a_version_whose_fingerprint_covers_a_field_that_boom_does_not_know`,
`crates/boom/src/tests/events.rs:2197`, task 4.4, asserts that the reason
contains `is the fingerprint of its content`. For a claim the judge says, at
`crates/judge/src/claim.rs:758`:

    its version {} is not the fingerprint of its content, {fingerprint}

The asserted words are not in that text, since `not` stands between `is` and
`the`. The judge's words are those that the spec asks for, so the fault is in
the test. Task 4.4 is ticked, though the check that it names cannot pass.
This comes from reading alone; the test was not run.

## The checks

`sluice exec bolt/boom-29-december` was started once and ended before it
finished, on an instruction that came during the run: no tests run on this
computer, and the bolt's whole tests run on the Mac Studio. sluice said
`stopped: the run was ended; nothing recorded`. So the gate has no verdict for
this head.

These tasks had finished before the end, with no failure in the log:
`boom:format`, `judge:format`, `root:format`, `boom:lint` (cached),
`judge:lint` (cached) and `root:openspec`. `program:lint` was under way. No
test task gave a result.

Owed, on the bolt's newest head: every test, `boom:test`, `judge:test` with
its WebAssembly module and `program:test` among them, and the rest of the
gate's tasks.

## OpenSpec

- `openspec instructions apply --json`: 22 of 22 tasks done, `all_done`.
- `openspec validate --strict`: the change is valid.

## The requirements

Each was read against the code and its test. "Holds" means by reading.

| Requirement | Finding |
|---|---|
| The judge gives the authors of an act past a field that it does not know | holds: `Entry::parse` is open, and the WebAssembly test compares the two texts |
| A signed part counts by the fields that boom knows | holds: no struct of a signed part denies a field, `Actor` and `Origin` read through open structs, the signature is checked over the text as written, and `Scope::of` hashes that text; each of the 5 scenarios has its test |
| A field that boom does not know excuses no other fault | the code holds; the test of its scenario "A version whose fingerprint covers the field" fails, as above |
| Boom commits no field that it does not know | holds: `fit::words` refuses it for a commit alone, for `boom host`'s look and commit and for the move of an old ledger; each of the 3 scenarios has its test |
| Each event is checked against its schema | holds: `Event::read` uses weir's `Checker::read`, and `fit::words` calls `held_to_schema` first |
| A signed part that boom refuses for its form fails its definition | holds: the definitions stay closed, and the table of cases has a field that lacks beside one not known |
| A key's entry names the person and the key | holds |
| A member's act in version 2 is the act of version 1 | holds |
| An intent's act is an event of version 6, and its answer of version 7 | holds |

The pinned schemas give `actor` and `origin` as closed objects with no union,
so weir's walk finds a field beside their one key and within it.
