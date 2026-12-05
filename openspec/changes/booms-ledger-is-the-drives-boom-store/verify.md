# Verify: booms-ledger-is-the-drives-boom-store

Verified on `change/booms-ledger-is-the-drives-boom-store` at `38ef935`,
2026-12-05.

## Outcome

**Not archived.** Two things block the archive:

- The whole checks fail. `boom:lint` has 33 clippy errors, and it is a
  `check-static` task, so the gate refuses the branch too.
- Five passages of the change's delta specs contradict the code, each
  other, or a requirement the delta leaves in force. The archive would
  write specs that do not hold.

OpenSpec counts every task as done, and the change validates. The code
does what the scenarios ask, apart from the two findings under "Found in
the code". The change goes back to its code stage.

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`sluice exec main -- moon run :#check-static :#check-fast --summary`.
It exited 1.

| Task | Outcome |
|---|---|
| `boom:lint` | **Failed**: clippy `-D warnings`, 33 errors, listed below |
| `boom:test` | **Not finished**: moon stopped the run when `boom:lint` failed. By then 254 of the crate's ~728 tests had passed and none had failed |
| `nix:test`, `claude-code:test` | **Not finished**, for the same reason. claude-code's session-hook cases had passed |
| `boom:format`, `boom:typecheck`; `claude-code:format`, `:lint`, `:typecheck`; `nix:lint`, `:typecheck`; `models:typecheck`; `site:install`, `:format`, `:lint`, `:typecheck`, `:test`, `:build`; `root:format`, `:toolchain`, `:terms`, `:specs`, `:changes`, `:changes-cases`, `:versions`, `:release`, `:marketplace` | Passed. Some of them were replayed from moon's cache |

The clippy errors:

- **`clippy::useless_vec`, 31 errors.** Clippy says: "useless use of
  `vec!` … you can use a slice directly: `&[crate::binds![…]]`".
  - `crates/boom/src/store.rs`: lines 745, 1151, 1393, 1414, 1919,
    1937, 1974, 2077, 2103, 2115, 2129, 2170, 2190, 2207, 2232, 2261,
    2265, 2293, 2296, 2299, 2302, 2331, 2514, 2517, 2615, 2716, 2737,
    2789.
  - `crates/boom/src/lineage.rs`: lines 104, 154, 268.
- **`clippy::type_complexity`, 1 error.** `crates/boom/src/ledger_file.rs:93`,
  the return type of `read`:
  `Result<(Vec<Kept>, BTreeMap<String, Vec<u8>>), Failure>`.
- **`clippy::needless_borrow`, 1 error.** `crates/boom/src/tests/store.rs:388`,
  `boom::store::Store::open(&location)`.

## OpenSpec

- `openspec instructions apply --change booms-ledger-is-the-drives-boom-store --json`:
  state `all_done`, 19 of 19 tasks complete.
- `openspec validate booms-ledger-is-the-drives-boom-store --strict`:
  "Change 'booms-ledger-is-the-drives-boom-store' is valid".

## Requirements and scenarios

Each requirement and scenario of the 17 delta specs was read against the
code and against the test that claims to prove it. For a MODIFIED
requirement, the check covered the text that changed against
`openspec/specs/`. This was a check by reading: the test run was cut off,
as above.

| Capability | Scenarios | What the check found |
|---|---|---|
| record-log | 30 | The code does them all. A contradiction in the spec (A1). Rule set 1 is not run as such. verify can miss an edited event (C1) |
| record-store | 25 | The code does them all. Three scenarios are only partly proved |
| ledger-events | 9 | A contradiction in the spec (A1). Two clauses have no test. The commit does not refuse a bad event (C2) |
| ledger-move | 8 | The code does them all. Four clauses have no test |
| boom-host | 13 | The code does them all. Three scenarios are only partly proved; the 32 tries have no test |
| persons-acts | 11 | The code does them all. Three clauses have no test |
| narrative-notes | 7 | The code does them all. The archived capability would contradict itself (A4) |
| narrative-page | 4 | The code does them all. "A form from another site" is only partly proved |
| command-line | 16 | The code does them all. A contradiction in the spec (A2) |
| agent-tools | 18 | The code does them all. A contradiction in the spec (A3) |
| session-context | 4 | The code does them all. "The store does not change" is only partly proved |
| claim-versions | 26 | The code does them all. The changed "An old version with scenarios" is only partly proved |
| repository-rules | 4 | The code does them all. Two scenarios name a table this change removes (A5) |
| claim-edges, claim-attachments, lineage, plan-approvals | 15 | Every changed scenario is met, and each test commits the other program's entry to the store as an event |

### A. The specs contradict the code or each other

These passages block the archive.

**A1. ledger-events and record-log against persons-acts.**

- ledger-events, "An event holds the signed part as written", says: "No
  argument SHALL hold the entry's number, the number of the event before
  it, or a hash of another event". Its scenario "No place in the log"
  repeats this.
- record-log's added "The log is proved by a hash tree" says: "No entry
  SHALL carry the hash of another".
- persons-acts' added requirements say the opposite. Each signed act of
  rule set 2 names `read_up_to`, which holds the number of the event
  before the entry and the tree head there. It also names
  `signers_last_act`, an act hash. A link of lineage is an act hash too.
- The code follows persons-acts (`crates/boom/src/entry.rs:400-421`).
- `no_place_in_the_log` (`crates/boom/src/tests/events.rs:225`) checks
  only the proposal's event, so the tests pass with the contradiction
  in place.
- **Fix:** narrow the two clauses to what
  `a-signed-act-links-only-what-is-fixed-when-it-is-signed` lets a
  signed act link, and test the scenario on a signed act.

**A2. command-line, "One JSON object with its format".**

- The text: "The major version SHALL be 2 for `propose`, `accept`,
  `reject`, `show`, `query`, `search` and `import`, and 1 for the other
  commands."
- The delta's own scenario "Verify answered as JSON" requires
  `boom-verify/2`. record-log's "The log is proved by a hash tree"
  requires `boom-log/2`. The code gives both (`crates/boom/src/cli.rs:4787`, `:4808`).
- `boom reject` gives `boom-reject/3` (`cli.rs:3249`). That was already
  so on main.

**A3. agent-tools, "Each tool is one of boom's commands".**

- The requirement and its scenario "Each command served or absent" say
  a tool takes its command's arguments "except `key`".
- The code also leaves out `store`, `json` and `drive`
  (`crates/boom/src/mcp.rs:133-143`).
- The delta's scenarios "A store given" and "A drive given" require that
  `store` and `drive` be refused.

**A4. narrative-notes, and two stale passages in persons-acts.**

- The delta's "A person writes a note on a paragraph" makes `--key`
  sign a note, and the code takes it (`cli.rs:1205-1210`).
- The delta leaves "A note names what it meant" in force
  (`openspec/specs/narrative-notes/spec.md:35`). There boom refuses a
  note where "The command gives `--key` or `--provenance`".
- The capability's Purpose still says a note "has no signature".
- persons-acts "An agent proposes" still opens "Except a note or a
  withdrawal of a person" (`openspec/specs/persons-acts/spec.md:95`).
- persons-acts "A person's act signs with the key of the settings"
  (`:319`) does not list `boom note`.

**A5. repository-rules.** The scenarios "A statement edited in the
views" and "A status edited in the views" (delta, lines 9 and 14) still
say "and does not change `views_head`". This change removes that table:
task 3.2 says so, and no `views_head` is left in `crates/boom/src`.

### C. Found in the code

**C1. verify can miss an edited event.** This was found by reading and
was not run.

- record-log says: "`boom verify` SHALL find a change to any event of the
  log."
- `Store::verify` (`crates/boom/src/store.rs:868`) checks the events'
  leaves against the `tree` rows of the state database.
- Where that database is deleted, LiveStore builds it again from
  `eventlog.db`, the tree included (`tests/support.rs:376-391`). So an
  edited event plus a deleted `state*.db` passes `verify`.
- Only the `read_up_to` heads of later signed acts still hold the true
  tree. They make those acts count for nothing, but `verify` does not
  report it.

**C2. A bad event is not refused at commit.**

- ledger-events says: "An event that does not hold to its schema SHALL
  be refused at a commit".
- `Event::input` (`crates/boom/src/entry.rs:1196-1205`) calls `.expect`,
  so such an event panics rather than being refused.
- The schema's `pattern` and `minLength` in `schema/v1/shared.schema.json`
  are applied neither at commit nor at read. Only serde's types and
  `deny_unknown_fields` are. An event that breaks a pattern fails a
  later check, with another reason.

### P. Scenarios that are only partly proved, and clauses with no test

In each case below the code does what the spec asks. The test does not
show it.

- **record-log**
  - "A proposal written under the rule" and "A superseded draft accepted
    or rejected under the rule" (`tests/rules.rs:122`, `:177`) are named
    for rule set 1 but run at rule set 2. The gates are `>=`.
  - "Where the store syncs … the object SHALL order them" has no test.
- **ledger-events**
  - The blob that no event carries (`store.rs:1213-1219`) has no test.
  - "The Rust is what weir writes" never runs its failing case.
- **record-store**
  - "A read during a write" does not force the wait.
  - "Three entries behind" checks only `by-hand-0`, and only through
    `boom show`.
  - "A write on a large log" compares only events and versions read.
  - The `~/.local/share` fallback has no test.
  - Nothing ties `boom show <outline>`, `boom page` or
    `boom accept --waiting` to the `book` and `waiting` tables.
- **ledger-move**
  - The batches of 256 have no test; no test moves more than 6 entries.
  - The refusal for an entry that would count in the store but not in
    the file has no test.
  - A blob that two entries name has no test.
  - "Statuses kept" checks a fixed reason, and the code compares only
    `counted`.
- **boom-host**
  - "A write to a drive of the cloud": `init` starts the host, so
    `propose` only finds it running, and `start_process` never runs.
  - "Events that wait to sync" never shows the host ending once the
    event syncs.
  - "A read with no boom host" asserts neither "opens no connection"
    nor the answer.
  - The 32 tries and the exit 3 after them have no test.
- **persons-acts**
  - A `read_up_to` at or after its entry has no test.
  - A signed act of rule set 2 with no `read_up_to` has no test.
  - `signers_last_act` naming an act that did not count has no test.
- **narrative-page**: "A form from another site", and the no-referrer
  case, cannot tell the Origin refusal from the no-key refusal. No key
  is set and the 403's body is not read.
- **session-context**
  - "The store does not change": `place.log()` builds the tables again
    before either hook runs, so no hook meets the older shape.
  - `session-start` on a store it cannot read has no test.
- **command-line**: `boom mcp --drive` is never run, because the tests
  call `boom::mcp::serve`.
- **claim-versions**: "An old version with scenarios" asserts neither
  that the entry counts nor that `boom show` gives the scenario.

## What goes back

1. Fix the 33 clippy errors. Then run `boom:lint`, `boom:test`,
   `nix:test` and `claude-code:test`; the cut-off run did not finish the
   three test tasks.
2. Amend the delta specs at A1 to A5. A4 adds a MODIFIED "A note names
   what it meant", and changes to the persons-acts passages it names.
3. Settle C1 and C2.
4. Prove the scenarios and clauses under P.
