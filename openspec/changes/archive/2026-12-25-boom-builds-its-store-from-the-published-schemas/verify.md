# Verify: boom-builds-its-store-from-the-published-schemas

Verified on 2026-12-25 at `00e1b095`, and what changed since `fa7fba73`
read a second time at `aabfe569`, on
`change/boom-builds-its-store-from-the-published-schemas`, against
`bolt/booms-records-have-one-definition` at `51b7e5fc`.

**Verdict: the work holds, and the change is archived.** The gate
passes, all 40 tasks are done, `openspec validate --strict` passes, and
each requirement of the delta is met by the code and its tests.

## The second read of what changed since `fa7fba73`

`origin/main` and the bolt are both still at `51b7e5fc`, which this branch
holds, so there was nothing to merge.

1. **A call never gives the stop of another call.** `store::saying` clears
   the kept stop before each command, `store::stale` takes it, and a server
   answers each line before it reads the next, on one thread. No test held
   one server over several calls, so `aabfe569` adds
   `stopped::a_server_gives_no_stop_of_an_earlier_call`: whole, stopped,
   whole, stopped, and after a stopped one a call refused before its command
   runs and one refused before it opens a store. It fails where the stop is
   neither cleared nor taken.
2. **`boom show` prints what it printed, and `stopped`.** `git diff -w` of
   `cli.rs` shows `show_in` with the lines of `show`, wrapped anew. The 49
   string literals of the two are the same, in the same order, spaces
   included, which `-w` would hide. A claim, a version, a word with several
   terms, a change record and `--paragraphs` gain the key in `with_stopped`,
   an artifact in its own object. The words of each, and the bytes of an
   artifact, are as they were. This was read, and not run on two builds.
3. **A new tool that reads cannot pass without the stop's words.** The test
   took the tools marked read-only from `tools/list`. A new one left out of
   the server's `READ_ONLY` was not among them, so `aabfe569` also holds each
   other tool to a list of the writes. The test was seen to fail for a new
   tool that is not marked, for one that is marked, and for a result without
   the words.
4. **The three requirements keep each scenario.** claim-search, lineage and
   claim-versions hold every requirement and every scenario of
   `origin/main`; claim-versions gains one requirement.
5. **No reader outside this repository refuses `stopped`.** Searched on the
   `main` of each clone:

| Repository | At | What it reads of the five forms |
|---|---|---|
| crew | `2268edff` | `boom show <name>@<version> --json`, in `boom_held` of `plugin/lib/plan.py`. It takes `status` from the object, and `refused.reason` of a refusal, and neither checks the format nor refuses a key |
| eddy | `f2f0aa5` | none |
| millpond | `4ee73b80` | none; it reads `boom-sends/1` alone |
| plugin-openspec | `f09d61f` | none in code; its `CLAUDE.md` names `boom show` for an agent |
| boomdrive | `03fcc0839` | none |

crew takes a version's `status` where `boom show` exits 0, and reads neither
`stopped` nor the standard error. So on a stopped store it takes the status
as the tables hold it. That is not a refusal of a key, and nothing was
changed there.

A write through a tool on a stopped store gives the stop's words in its
refusal, its one text item, and no second item.

## The checks

`sluice exec bolt/booms-records-have-one-definition`, with no command, once
at `00e1b095`: exit 0, `Tasks: 26 completed (23 cached)`, `passed: 25 tasks
(23 replayed)`. sluice found the results recorded already for that head.
`site:archive` runs in the pool alone, and was left out. The logs of the
test tasks:

- `boom:test`: 1393 passed, 0 failed, 1 ignored; the end-to-end suite, 38
  passed.
- `judge:test`: 123 passed on the machine; the WebAssembly module in bun, 43
  tests, 0 failed.

## OpenSpec

- `openspec instructions apply --json`: `state` `all_done`, 40 tasks, 40
  complete, 0 remaining.
- `openspec validate --strict`: `Change
  'boom-builds-its-store-from-the-published-schemas' is valid`.
- Each modified and each removed requirement has its name in the main
  specs, and no modified one drops a scenario of the main spec.

The searches of the tasks 2.6, 3.1, 3.3 and 6.8, run again, pass.

## What the report at `fa7fba73` asked for

| Asked | Now |
|---|---|
| The stop in the results of `boom mcp` | `mcp::call` adds the stop's words as a second text item for every tool, on an answer and on a refusal. `boom show`, `boom rules`, `boom intents`, `boom intent show` and `boom lineage` give `stopped`. Held by `stopped::a_tool_that_reads_a_stopped_store`, which takes the tools that read from the server's own list |
| The stop in the page's 404 | `Reply::lacking` gives it before it says what is not there. Held by `stopped::a_page_that_a_stopped_store_lacks` |
| Three requirements with no delta | claim-search, lineage and claim-versions each have one, whole with its scenarios |
| `--locked` on clippy, test and tree | on each of those commands of `boom` and `judge` |
| A test of "A boom that reads the event" | `ledger::tests::a_build_that_reads_the_event_fills_the_tables_of_one_that_stopped`, one log under two classes |
| The wording of a position past the tables | "the tables end at entry <n>" on a stopped store. Held by `stopped::a_position_after_the_stop_is_refused` |

The main requirement of agent-tools that a result holds the command's JSON
"as one text item" stays true: the words of the stop are an item of their
own after it.

`boom show` of a change record and of an artifact give `stopped` too. That
was read in the code (`show`, `artifact` in `crates/boom/src/cli.rs`): the
tests ask it of a claim, which is what the scenarios name.

## The delta specs against the work

Each test named is in the logs above, and passed. The rows of the specs
that did not change since `fa7fba73` stand as that report found them.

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
| narrative-page | `stopped::a_page_*`, `stopped::a_note_from_a_page_of_a_stopped_store` |
| agent-tools | `stopped::a_tool_that_reads_a_stopped_store` |
| intents, note-sends | `stopped::a_position_*`, `stopped::a_tool_that_reads_a_stopped_store` |
| claim-search, claim-versions, lineage, repository-rules | `stopped::a_tool_that_reads_a_stopped_store`, `stopped::a_query_*`, `stopped::the_tables_stay_as_before_the_stop` |
| record-log | `stopped::the_tables_stay_as_before_the_stop`, `stopped::verify_*` |
| versioning | the cases of `nix/tests/policy.nix` |

## What waits outside this change

- **The landing on `main`.** `headwater check`, run on the tree outside
  sluice, names the commit `f3135766a4453a7ad47ccefc1886a829d7e2704b` and
  the branch `stable`, as the scenario "The pin asked about" asks. It does
  not pass: `gh: Branch not found (HTTP 404)`, for `boomdrivedev/schemas`
  has no branch `stable` yet. main requires `root:pins`, so the bolt waits
  until that branch holds the pinned set, as the proposal says.
- **The cloud's calls.** The pinned weir posts each call of `boom host` to
  `/host/v7/<call>`, so a computer takes this boom only once its cloud
  serves version 7. The report at `c4767d6a` read that in the cloud's main.
  Whether a deployed cloud serves it was not asked.
