# Verify: boom-builds-its-store-from-the-published-schemas

Verified on 2026-12-25 at `3e7a06d0`, on
`change/boom-builds-its-store-from-the-published-schemas`, against
`bolt/booms-records-have-one-definition` at `51b7e5fc`. `origin/main` is
the same commit, and this branch holds it, so there was nothing to merge.

**Verdict: the work falls short, and the change is not archived.** The gate
passes, all 33 tasks are done, and `openspec validate --strict` passes. Four
things are to be mended: answers that an agent or a person acts on and that
do not say that the tables are stale, three main requirements with no
delta, cargo checks that can pass on a lock that is not the committed one,
and a scenario whose test does not run it.

## To mend

### 1. Answers that are acted on, and do not say that they are stale

`mcp::call` (`crates/boom/src/mcp.rs`) gives the agent the command's
standard output alone. The words of the stop go to standard error, and the
JSON of these calls has no `stopped`:

| Call of `boom mcp` | What an agent acts on |
|---|---|
| `rules` | the list of rules that bind the repository: one accepted after the stop is missing, one taken out of force is given |
| `show` | a claim's status and its versions; for a claim proposed after the stop, "no claim has the name" |
| `intents`, `intent_show` | an intent's state |
| `lineage` | which entries reach a target: those after the stop are missing |

`show` with `artifact` gives bytes by their fingerprint, which no stop
changes. `log`, `query` and `search` give `stopped`, and `propose`,
`record_change`, `intent_propose` and the imports are refused with the
stop's words.

`boom page` answers 404 in plain words for a claim, a narrative or an
outline that the tables lack (`Server::read` and the pages that it serves).
For one proposed after the stop, it tells a person that no such claim
exists, with no word of the stop. The other plain 404 ("Not found.", for a
path or an image) and the 400 for a wrong field of a view tell nothing of a
claim, and need nothing.

These break `each-event-is-critical-unless-its-schema-marks-it-skippable`:
a reader serves its tables marked stale. The delta's "A read of a stopped
store says that its tables are stale" asks for standard error, which the
commands do write, so the letter of that requirement holds and the agent
still never sees it.

What it needs: `stopped` in the JSON of the five calls, or the stop's words
in each result of `boom mcp`; the words in the page's 404 for a claim, a
narrative or an outline; the delta of the spec agent-tools or record-store
that says so; and a test of each.

### 2. Three more requirements that a stopped store makes false

Each says "the log" where the code reads the tables, and has no delta:

- **claim-search, "Answered in one JSON object, or in words an agent
  reads"**: the same words as the requirement of `boom query` that the
  delta amends. It lists the JSON's keys without `stopped`, which `boom
  search` now gives, and says that `boom search` writes to standard output
  only, where on a stopped store it writes the stop to standard error.
- **lineage, "The views of the links"**: `acts` and `links` are kept "in
  step with the log", and `boom verify` builds them again "from the log".
  Both end at the stop.
- **claim-versions, "Each version's status is read from the log"**: a
  status is that of the tables, so an accept after the stop does not count
  in it.

Requirements of a write that a stopped store refuses were not listed: "Each
write to a stopped store is refused" governs them.

### 3. Four checks run cargo without `--locked`

| Check | Its commands without `--locked` |
|---|---|
| `boom:lint` | `cargo clippy` |
| `boom:test` | `cargo test` |
| `judge:lint` | `cargo clippy` twice, and `cargo tree` in `check-dependencies.sh` |
| `judge:test` | `cargo test` |

**Yes, such a check can pass on a `Cargo.lock` that is not the committed
one.** Shown in a scratch clone with a crate added to
`crates/judge/Cargo.toml` and not to the lock, by `cargo tree`:

- with `--locked`: exit 101, the lock unchanged;
- without it, with the network: exit 0, the lock rewritten and the crate
  downloaded;
- then `cargo deny --locked`, the later step of `judge:lint`, reads the
  rewritten lock and says `licenses ok`.

The clippy and test commands were not run so; cargo resolves the lock in the
same way for each. `root:terms`, `claude-code:test` and `build-wasm.sh`
build with `--locked`, but one that runs after the rewrite finds a lock that
agrees. The change opens the network to the whole gate, and its comment in
`.config/sluice.toml` says that no other check may ask anything outside.

What it needs: `--locked` on each command of the table.

### 4. No test runs "A boom that reads the event"

The scenario gives one log to two builds.
`stopped::the_tables_fill_whole_once_the_event_is_read` changes the event's
name in the log and deletes the tables, under one build. The behavior was
shown once by a probe that is not committed (the report at `c4767d6a`).
`ledger::materialize_as` takes the class, so the judge crate can hold it: a
log with an event of the class stop, then the same log with that event of
the class read.

## The twelve amended requirements against the code

"Whole" is a store whose every event boom reads. Read in the code.

| Requirement | On a whole store | On a stopped store |
|---|---|---|
| ledger-examples, "The examples hold each state of an intent" | holds, no `v6.IntentAnswered` in `intents.json` | does not apply |
| ledger-examples, "An example's acts end the round…" | the tables' last entry is the log's | `acts_of` reads `head_entry`, the tree's last row |
| ledger-events, "Each act is one event" | a name that is not its act's counts for nothing | it says so of an event that boom reads alone |
| record-store, "The views are the store's tables" | every event | `materialize_as` gives nothing from the stop on |
| record-store, "boom verify checks the log and rebuilds the views" | the whole log | `Store::verify` checks the entries before the stop |
| record-log, "The log is proved by a hash tree" | a leaf for each event | no leaf from the stop on |
| intents, the two of `boom intent acts` | head is the log's last entry | head, and the refusal, by the last row of `acts` |
| note-sends, the two of `boom sends` | the same | the same |
| repository-rules, "Answered in one JSON object…" | `stopped` is `null` | `head` from the tree, `stopped` the event |
| narrative-page, "The page is computed from the log…" | the log's last entry | the tables' last entry |
| session-context, "Each hook shows the person one line" | the line as before | each line ends with the stop's words |

All twelve say what the code does. No modified requirement of the delta
drops a scenario of the main spec.

One wording beside them: `boom sends` and `boom intent acts` refuse a
position after the tables' last entry with "the log ends at entry <n>",
which on a stopped store names the tables' end and not the log's. The words
of the stop stand beside it on standard error.

## What changed since the first report

`git diff 7db24096..HEAD` holds the mend, the tests of task 6.10 in
`crates/boom/src/tests/stopped.rs`, the proposal's list of capabilities, the
tasks 5.7, 6.9 and 6.10, and `verify.md`. It holds nothing else, and no code
but that test file.

## The checks

`sluice exec bolt/booms-records-have-one-definition`, with no command, once
at `3e7a06d0`: exit 0, `Tasks: 26 completed (23 cached)`, `passed: 25 tasks
(23 replayed)`. `site:archive` runs in the pool alone, and was left out.
The logs that it gave:

- `boom:test`: 1390 passed, 0 failed, 1 ignored; the end-to-end suite, 38
  passed.
- `judge:test`: 122 passed on the machine; the WebAssembly module in bun,
  43 pass, 0 fail.

## OpenSpec

- `openspec instructions apply --json`: `state` `all_done`, 33 tasks, 33
  complete, 0 remaining.
- `openspec validate --strict`: `Change
  'boom-builds-its-store-from-the-published-schemas' is valid`.

## The delta specs against the work

Each test named is in the logs above, and passed. The one scenario that no
test runs as it is written is that of point 4.

| Spec | Held by |
|---|---|
| schema-pin | `tests::published::`, the end-to-end `schemas::`, `root:schemas`; `headwater check`, below |
| ledger-events | `tests::events::`, `keys::a_keys_events*`, `intents::an_intents_act_where_the_store_offers_version_1_alone`, `host::boom_host_refuses_an_event_that_boom_does_not_commit`; the judge's `entry::tests::` |
| record-store | `tests::stopped::`, `ledger::a_skipped_event_is_said_once`; the judge's `ledger::tests::` |
| boom-host | `stopped::a_read_through_another_process_gives_the_stop`, `stopped::boom_host_refuses_a_commit_to_a_stopped_store`, `stopped::boom_host_says_a_stop_once`, `host_log::the_log_says_a_stop_once` |
| judge | the WebAssembly test of the example `stopped`, and of the readings |
| ledger-examples | `examples::the_example_that_stops`, and the check of what the examples hold |
| persons-acts | `tests::keys::` |
| rounds | `stopped::a_wait_*` |
| session-context | `stopped::a_hook_*` |
| narrative-page | `stopped::a_page_of_a_stopped_store`, `stopped::a_note_from_a_page_of_a_stopped_store` |
| intents, note-sends | `stopped::a_position_never_passes_the_stop` |
| record-log, repository-rules | `stopped::the_tables_stay_as_before_the_stop`, `stopped::a_query_*` |
| versioning | the cases of `nix/tests/policy.nix` |

`headwater check`, run on the tree outside sluice, names the commit
`f3135766a4453a7ad47ccefc1886a829d7e2704b` and the branch `stable`, as the
scenario "The pin asked about" asks. It does not pass: `gh: Branch not found
(HTTP 404)`, for `boomdrivedev/schemas` has no branch `stable` yet. The
landing on `main` waits for that branch to hold the pinned set, as the
proposal says.

## The cloud's calls

The pinned weir posts each call of `boom host` to `/host/v7/<call>`. **A
computer takes this boom only once its cloud serves version 7.** The cloud's
main serves it, read at `14df96a7` for the report before this one. Whether a
deployed cloud runs that commit was not asked.
