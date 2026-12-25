# Verify: boom-builds-its-store-from-the-published-schemas

Verified on 2026-12-25 at `7ab78cc2`, on
`change/boom-builds-its-store-from-the-published-schemas`, against
`bolt/booms-records-have-one-definition` at `51b7e5fc`.

**Verdict: the work falls short on four points, and the change is not
archived.** The gate passes, all 30 tasks are done, and `openspec validate
--strict` passes. The four points: a main spec that needs a delta, roads
that read a stopped store and do not say so, checks that would answer
differently with the network, and a test that changes the log where it
should change the judge.

## 1. A main spec that needs a delta

`openspec/specs/ledger-examples/spec.md`, "The examples hold each state of
an intent", still says that Boom's examples SHALL hold "a
`v6.IntentAnswered`, which counts for nothing". Its scenario "Intents among
the examples" still finds "a `v6.IntentAnswered` that counts for nothing".

The work does the opposite, as the change means it to:

- `examples/intents.json` lost that event (task 5.5), and the test
  `examples::intents_among_the_examples` no longer looks for one.
- The one `v6.IntentAnswered` left is in `examples/stopped.json`, where it
  stops the tables and has no judgment, so it does not count for nothing.

The archive would leave that text in the main spec beside the change's own
"An example's tables stop before an event that boom does not read" (the
same spec) and "The tables stop before an event that boom does not read"
(record-store), which it contradicts.

What it needs: in the change's `specs/ledger-examples/spec.md`, the
requirement "The examples hold each state of an intent" under MODIFIED,
whole with its three scenarios, without the `v6.IntentAnswered` in its text
and in the scenario "Intents among the examples". No code changes.

## 2. The second read

Read in the code at `7db24096`, whose code is that of `7ab78cc2`.
`origin/main` and the bolt were both at `51b7e5fc`, which this branch
holds, so there was nothing to merge. What is marked "probed" was run by
temporary tests, through `sluice exec`, on stores that the tests made.
None is committed.

### Stopped tables: some roads are silent

These say so:

- Each command that opens the store to read says it on standard error, on
  a refusal too, for `Store::open` says it. Each JSON answer with `head`
  has `stopped`.
- Both hooks, in each answer that they give.
- Each page that is drawn: the book, `waiting`, `claims`, the search, a
  claim and a narrative (probed).
- `log`, `query` and `search` of `boom mcp`, by `stopped`; `propose` and
  `intent_propose`, by their refusal (probed).

These are silent:

- **`boom mcp`**: `show`, `rules`, `intents` and `intent_show`, and
  `lineage`. `mcp::call` gives the agent the command's standard output
  alone and drops its standard error, and the JSON of these five has no
  `head` and no `stopped`. Probed: `show` and `rules` answer from the stale
  tables with no word of it, and `show` of a claim proposed after the stop
  says "no claim has the name after-the-stop". `lineage` and `intent_show`
  were probed on a refusal alone; the code of their answers has no
  `stopped`.
- **`boom page`**, where it answers in plain words: 404 for a claim or a
  narrative that it does not find, one proposed after the stop among them,
  and 400 for a view's wrong field (probed).
- `boom hook pre-tool-use` where it has nothing to give, as at the second
  edit of a context: it says it on standard error alone, with exit 0. The
  spec asks for the words in an answer only, so this holds.

Each write is refused before a key is asked. Each command that writes
opens the store by `open_to_write`, which refuses first; `Store::sign`
refuses before it asks the key; `Store::append_all` and the commits refuse
again, and so does `boom host`. The page checks before it starts a
signature. The bar's Send, which has no key, goes through `append_all`
where there are notes to send; with none it writes nothing. The test of
writes runs `propose`, `accept`, `reject`, `note`, `send`, `repo add` and
`intent propose`, and holds the count of signatures; the others are read
in the code alone.

### The stop is computed: it holds, and its test is indirect

`store::stopped_in` computes the stop at each read from the tree's last row
and the log's next event. No table, file or flag keeps it. `boom host`
holds in memory only which stop it has said.

`stopped::the_tables_fill_whole_once_the_event_is_read` renames the event
in the log to one that this boom reads, and deletes the tables. So it
changes the log and not the judge, and it does not show that a newer build
fills the tables by itself. No committed test gives one log to two judges.
Probed in the judge crate: the log `v1.Proposed`, `v6.IntentAnswered`,
`v1.Proposed` gives a tree of 1 entry where the event stops, and the same
log gives 3 entries and 3 judgments where the judge reads it. The behavior
holds; `ledger::materialize_as` takes the class, so such a test is short.

### A store with none of the three events: the tables hold

13 of the 15 files of `examples/` are byte for byte as on main, and both
builds of the judge give what each holds. Two differ:

- `intents.json`: its `v6.IntentAnswered` and `v7.RepositorySet`, entries
  15 and 16, are gone, since each now stops the tables. So entry 17 is
  entry 15, and the tree, the acts' `read_up_to` and the bytes to sign
  follow, with the description.
- `stopped.json` is new: the example whose tables stop.

The examples hold the judge's tables and parts, not the command line. There
the JSON is not byte for byte as main's: each answer with `head` gains
`stopped`, `null` on such a store, as the spec asks.

### The network: four checks would answer differently

The gate's runs of this report had no network: sluice reads the policy of
the branch, which opens it only once this lands. So the answers with the
network are read from the checks' commands, and were not run.

- **`boom:lint`, `boom:test`, `judge:lint` and `judge:test`** run `cargo
  clippy`, `cargo test` and `cargo tree` with no `--locked`. Where
  `Cargo.lock` lags a manifest and names no such crate, cargo fails with no
  network. With it, cargo takes the newest crate from crates.io, writes
  `Cargo.lock` again in the checkout, and goes on. Shown in a scratch copy
  with `cargo metadata`: exit 101 and the lock unchanged with `--offline`,
  exit 0 and the lock rewritten without. Cargo's home is writable in the
  gate's sandbox. `cargo deny --locked`, later in the same lint, then reads
  the new lock.
- What would close it: `--locked` on each of those commands.
- `root:terms` and `claude-code:test` build with `--locked`. With the
  network, they and the four can fetch a locked crate that the host lacks,
  whose checksum the lock holds: that turns a failure into a pass, and
  never gives another crate.
- moon says "No internet connection, skipping dependency install" for the
  Rust toolchain in each run. With the network it does not skip that step.
  What the step then does was not established.
- `root:pins` differs, as it means to.
- The others name nothing outside. `nix:typecheck` and `nix:test` run nix
  `--offline`, `site:install` runs bun `--offline`, `cargo deny` runs
  `--offline`, `check-openspec` turns off telemetry and the look for an
  update, Claude Code runs with its other traffic off and against
  127.0.0.1, and boom's tests use a cloud on 127.0.0.1. The formatters, the
  linters, `astro check`, `astro build`, `allium check`, `root:schemas` and
  `root:toolchain` were read by their commands alone, and none asks for a
  file from outside.

### The cloud's calls

The pinned weir posts each call of `boom host` to `/host/v7/<call>`; main's
posts to `/host/v3`. **A computer takes this boom only once its cloud
serves version 7.** Before that, `boom host` gets no sync token, and no
file goes up or down. The cloud's main serves it: at `14df96a7`,
`workers/control-plane/src/seam/host-api.ts` answers `sync-token`,
`file-uploads` and `file-downloads` at versions 1 to 7. Whether a deployed
cloud runs that commit was not asked.

## The checks

`sluice exec bolt/booms-records-have-one-definition`, with no command, once
for each read, at `7ab78cc2` and at `7db24096`. Exit 0 both times: `Tasks: 26 completed (21
cached)`, `passed: 25 tasks (21 replayed)`, so 21 results are those of an
earlier run on the same inputs. The logs that it gave:

- `boom:test`: 1390 passed, 0 failed, 1 ignored; the end-to-end suite, 38
  passed.
- `judge:test`: 122 passed on the machine; the WebAssembly module in bun,
  43 pass, 0 fail.

## OpenSpec

- `openspec instructions apply --change
  boom-builds-its-store-from-the-published-schemas --json`: `state`
  `all_done`, 30 tasks, 30 complete, 0 remaining.
- `openspec validate boom-builds-its-store-from-the-published-schemas
  --strict`: `Change 'boom-builds-its-store-from-the-published-schemas' is
  valid`.

## The delta specs against the work

Each test named is in the logs above, and passed.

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
| versioning | the cases of `nix/tests/policy.nix` |

The text searches of tasks 3.1, 3.3, 6.8 and 7.3 were run again, and pass.

`headwater check`, run on the tree outside sluice, names the commit
`f3135766a4453a7ad47ccefc1886a829d7e2704b` and the branch `stable`, as the
scenario "The pin asked about" asks. It exits 1: `gh: Branch not found
(HTTP 404)`, for `boomdrivedev/schemas` has no branch `stable` yet. No
bolt's gate asks for it. The bolt cannot land on `main` until that branch
holds the pinned set, as the proposal says.

## Other notes, none of which holds the change back

- `stopped::boom_host_says_a_stop_once` looks three times at a store that
  is stopped already; no test brings three more events by the sync, as the
  scenario "One line for one stop" words it. `Heard::stop` compares the
  stop alone, so later events change nothing of it.
- `stopped::verify_of_an_entry_changed_before_the_stop` asserts that the
  exit code is not 0, where the scenario says 3. The code gives 3, as each
  store whose tree does not hold does.
