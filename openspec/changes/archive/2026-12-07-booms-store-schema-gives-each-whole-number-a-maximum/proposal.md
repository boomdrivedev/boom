## Why

weir's check of a store's schema refuses an integer whose `maximum` is
missing or past 9007199254740991, 2^53 − 1, the largest integer that
JavaScript holds exactly
(`a-stores-schema-gives-only-limits-both-ends-check@13533e9c8771`, proposed).
No whole number of version 1 of boom's store schema gives a `maximum`,
so weir refuses boom's schema once boom moves its pin of weir.

The user ruled on 2026-12-07: "Allow it: whole numbers in formats the
cloud reads get the limit it keeps". The decision
`the-spoken-store-schemas-give-each-integer-its-maximum-in-place@26eba8671875`
(proposed) records it: Boom's store, version 1, gives every whole
number a top of 9,007,199,254,740,991, in place, with no new version.
It changes
`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`
for this version alone: version 1 changes its tree once, by each
integer's `maximum`, and stays spoken.

## What Changes

- Each `integer` of `schema/v1/shared.schema.json` gives the `maximum`
  9007199254740991, beside its `minimum`: a listed file's `size`,
  `read_up_to`'s `number`, and each entry's `at`, `rules` and a note's
  `paragraph`.
- Version 1 changes in place. No event moves to a version 2, and the
  Rust that weir writes from the schema does not change.
- A test reads each file of `schema/v1/` and holds each whole number to
  the maximum, and a test holds that an event with a whole number past
  it counts for nothing.
- No entry that boom wrote holds a whole number past the maximum: its
  times are Unix seconds, its files are 1 MiB or less, and its numbers
  of the log and of a rule set are small. So no entry that counted
  before counts for nothing now
  (`an-entry-is-judged-by-the-rules-it-was-written-under@1bb8590cba0f`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-events`: a new requirement, "Each whole number of the schema
  gives a maximum".

## Impact

- `schema/v1/shared.schema.json`: the `maximum` of each whole number.
- `crates/boom/src/tests/events.rs`: the two tests.
- `README.md`: the schema's paragraph names the maximum.
- No change to the generated Rust, the judge, an event, the act hash or
  a signature.
