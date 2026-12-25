# Design

## Context

See proposal.md for why. What shapes the approach:

- Every copy of a store makes its tables with one function of the judge, `ledger::materialize`. It reads the tables as they were before the event, through the host's `Db`, and gives statements that the host runs after it returns. So it never reads its own writes.
- `batch::waiting` finds the claims with a proposed version, reads each of them whole with the claims that they include, name as a cause or supersede, groups the proposed versions (`grouped`) and judges each batch. `batch::closed` does the same over every version that an accept or a reject ever decided. Both grow with the log.
- A revision takes each version that names its cause, proposed or accepted. One cause of this host's drive has 985 versions that name it, and one narrative includes 859 versions. A batch can be large while the record that changes it is small.
- `write_claim` deletes and writes again every version of each claim that a record touches, with each version's edges, globs, contexts and intents. Only the new version, and the status and decision of a few others, differ.

Replaying the 8,886 records of this host's drive by its tables' own rows, outside the judge, counts what each approach would cost:

| What a record would write | Whole drive | First sixth (1,481 records) |
|---|---|---|
| Each batch it touches, whole | 6,056 batches, 582,591 versions | 416 batches, 21,823 versions |
| Only what it changed of each batch | about 34,300 rows | about 2,900 rows |
| Rows that `write_claim` writes again with no change, at proposals alone | about 146,500 rows (12,921 versions, 133,622 edges) | not counted |

These are counts and no times. Task 5.2 takes the times.

## Goals / Non-Goals

**Goals:**

- A page gets both lists with SQL that filters, joins and orders, and no judge.
- The cost of a record's batches follows what the record changed, never the size of a batch or of the log.
- One implementation of the judge's words, and one test that holds the rows to it after every event.

**Non-Goals:**

- The page's own reads, and the end of the module's `waiting` and `closed`. The page calls both until it reads the rows.
- Rows for a version's page, the levels or an intent.
- A faster `boom accept --waiting`. Boom's commands compute as they do today.

## Decisions

### 1. Four tables, in both builds

`TABLES` gains, after `waiting`:

| Table | Key | Other columns |
|---|---|---|
| `waiting_batches` | `batch`, `shape` | `since`, `claim`, `version`, `kind`, `title`, `counts`, `proposer`, `repositories`, `refused` |
| `waiting_batch_versions` | `batch`, `shape`, `claim`, `version` | `position`, `kind`, `status`, `proposed_in`, `refused`, `supersedes` |
| `waiting_batch_notes` | `batch`, `shape`, `note` | `claim`, `entry`, `shown` |
| `closed_batches` | `number`, `position` | `shape`, `claim`, `version`, `kind`, `title`, `act`, `person`, `at`, `reason` |

- `batch` is the head, `<claim>@<version>`. It is in the key with `shape`, since one narrative can head a narrative batch and be the cause of a revision. `ORDER BY since, batch, shape` is the judge's order: `grouped` sorts by the oldest entry and then by that text, whose bytes order otherwise than the pair of a name and a version.
- `position` is 0 for the head. After it, a narrative's version has its place among the includes, and a revision's version has the number of the entry that proposed it. So a version that joins or leaves moves no other row.
- The three lists of the JSON form, `versions`, `accepted` and `closed`, are the rows of one table by `status`: `proposed`, `accepted`, and any other.
- `proposer` and `repositories` are JSON, as in `versions`, and `shown` is a note in its one form. `waiting_batch_versions` has an index on `claim`, and one on `supersedes`.
- `refused` of a version is why no person's accept of that version alone would count. `refused` of a batch is the judge's words on the whole accept.

Both builds write them. The two builds run one materializer, the examples hold each table's rows in both, and `boom verify` compares each table with a replay. The machine's copy pays the few rows and reads none.

Alternatives: one row for each batch with its JSON whole, which is the first line of the table above, since each new version of a large revision writes the list again; tables in the WebAssembly build alone, which gives two materializers and breaks "Each build makes the example ledgers' tables"; and SQL on the page over `versions` and `edges`, which copies the grouping and the check of an accept into the page.

### 2. A record finds its batches by the claims that it changed

`batch_rows.rs` runs in `materialize_entry` after `write_touched`, for a counted entry that changes a claim or writes a note. It has the state after the entry, with each changed claim whole, and the tables before it. It takes as changed each version whose status differs, each new version, and each claim whose accepted version or notes differ. Then:

1. It reads the batches that hold a changed claim, by the index on `claim`, and those with a version that supersedes one, by the index on `supersedes`.
2. It adds the batches that a changed version now belongs to: the one that it heads as a narrative, the one of its cause, those of the waiting narratives that include it, and the one that it heads as a cause. The last two come from `edges` by its index on `target_name`, joined with `waiting`.
3. For each it decides whether the batch stands: a narrative batch while the narrative waits, a revision while a version that names the cause waits, a ruling while its version waits and no other batch holds it.
4. A batch that starts is written whole, from one read of `edges` joined with `versions` and `claims`. A waiting version that it takes already has a row in another batch, whose `refused` and `supersedes` it copies. A batch that ends is deleted, and each waiting version that it alone held becomes a ruling. A batch that goes on gets the rows of the changed versions alone.

The read of the tables before the event leaves out the changed claims, whose rows come from the state. This is how `book_state` already lays the state over the tables.

A narrative that includes 859 versions still costs 859 rows as it is proposed. The same event writes as many rows of `edges` today.

Alternative: run `batch::waiting` over the changed batches alone. It is less code, and it reads every version of each touched batch, 582,591 on this log.

### 3. A batch's own row comes from one aggregate

`counts`, `since` and `refused` depend on every version that the batch takes. One `SELECT` over `waiting_batch_versions` for the batch gives, by status, the number of versions, the least `proposed_in`, and how many have a `refused`, a `supersedes` or a claim named twice. SQLite walks the batch's own key and hands the judge a few numbers, however many versions there are. `Batch::counts` takes those numbers in place of the lists, for both callers.

Where no version supersedes a claim and no claim is named twice, no version is against another, and the words are those on the first version that is refused alone, which its own row holds. Else the judge reads the versions that can refuse the accept, in their order. Where none of them is against another, the words come from the rows in the same way. Where one is, the judge loads those versions alone, with the claims that they supersede, and asks `judge::check_accepted` for no person. That check is a check of each version and of pairs, so the first refusal among those versions is the first among all, in the same words. Where a version is closed, the words are `closed_refusal`, from the rows whose status is neither proposed nor accepted. No word of a refusal is written twice in the code.

### 4. An act's closed batches come from the act

An accept or a reject has each version that it decided in the state, whole. The materializer groups them with `grouped`, as `batch::closed` does, and adds only the causes that they name, read short where the state lacks them. `closed_of_act`, taken out of `batch::closed`, makes the batches for both. A version keeps the number of the act that decided it when a later accept supersedes it, so the rows are written once and never again.

### 5. A record writes only the versions that it changed

`materialize_entry` keeps, of each whole claim it loaded, each version's status, decider, deciding entry and reason, before `judge::step`. `write_claim` then inserts a version that was not there, with its edges, globs, contexts and intents, and updates those four columns of `versions` where they differ. It writes nothing for a version that is as it was. A version's proposal and binding never change after its entry, so its other rows cannot.

This is in the change because the batches add rows to nearly every record, and a first visit may not get slower. On this host's log it takes away about four times as many rows as decision 1 adds. The comparison that finds the changed versions is also what decision 2 starts from.

Alternative: leave `write_claim` as it is. The added rows would then have to hide in the noise of the runs.

### 6. How a page learns that the rows are there

By the module that it loaded, in two facts that hold today:

- The module's `tables()` names `waiting_batches` exactly where its materializer fills it. The page makes its schema from that list.
- A copy names the build of the judge that filled it, by the SHA-256 of the module's bytes, and a copy that another build filled is built again from its events before anything reads it (`every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`). So a copy that an older module wrote is never read by the newer module's page without its rows.

So a page that finds the table in `tables()` may query it, and an empty table means that nothing waits. A page whose module does not name the table calls `waiting` and `closed` as today. No version number, flag or row that says "filled" is added: each could disagree with those two facts.

### 7. The rows are held to the judge after every event

The incremental writes are a second path to an answer that `batch::waiting` and `batch::closed` already give, so one test compares them. A helper of boom's tests reads the four tables by SQL alone and builds the JSON of `waiting` and `closed`. `tests::fold` folds a log and compares after each event, not only at the end, so that a row left behind fails at the event that left it. The log with each ending is written by hand, and the generator of `tests::ledger` gives the others (`a-rule-over-every-input-is-one-property-test`). The generator makes supersessions already, and gains causes, send backs, drops and claims of two repositories. Its logs stay as long as they are.

### 8. The timing is a tool that no check runs

`crates/judge/measure/fold.mjs` runs in bun, by the task `judge:measure-fold`, with no tag, no cache and no CI. It takes a folder with the module before, one with the module after and a copy of a store's `eventlog.db`, which it opens read only. It folds the log into SQLite in memory with each module in turns, five times at the whole log and five at its first sixth. For each it prints the median, the lowest and the highest time, the reads, the rows read and the statements, and the host's load at each run. It says whether the median after is more than the median before by more than the runs of one module differ among themselves, and exits 1 where it is. It prints no name or word of the log.

A working drive's log is this host's own and never enters the repository. The task's figures go into this file, under "Measured".

It times the fold, the one part of a first visit that this change alters. It does not time a page: the fetch, LiveStore's own work for each statement and the drawing are the cloud's, and its own comparison of two builds times a whole first visit once it takes the version. The reads and the statements are reported because LiveStore charges for each.

### 9. The module's size is reported

Neither Boom nor the cloud states a bound on the module: `the-ui-stays-within-its-budget@ba79693d1209` reports a cold load's bytes and caps none, and `booms-webassembly-judge-is-built-for-size@ee6884934f89` says how it is built. The timing tool prints each module's bytes, whole and with gzip, for "Measured".

### 10. A revision's batch names every accepted version of its cause

`of_cause` takes each version that names the cause, proposed or accepted. `waiting` hands it only the claims with a version that waits and the claims that those name. So an accepted version that names the cause is in the batch only where its claim is read for another reason, and a batch's words change with batches that have nothing to do with it. No row can follow that, since a record writes only the batches of its own claims. `waiting` therefore also reads each claim with an accepted version that names the cause of a version that waits, by the index of `edges` on `target_name`. `accepted` and `counts` of a revision then say the whole revision, in `boom accept --waiting`, on `boom page` and in the rows alike. The versions that an accept takes, its command and its refusal stay as they are.

Alternative: leave accepted versions out of a revision's batch. The person then no longer sees how much of a revision is accepted already.

## Measured

One run of `judge:measure-fold` on 2026-12-25, on a copy of the largest store of this host, whose `integrity_check` gave `ok`. The module before is built from `51b7e5fc`, the main that this branch merged, and the module after from `cd4d217b`. The two ran in turns, five times each at each length.

The computer was not quiet: its load was 39.8 at the run's start and 35.5 at the start of its last fold, and between 24.8 and 39.8 at the start of each fold. So the seconds are high for this computer, and the comparison is between two modules under the same load.

| Events | Module | Runs | Median | Lowest to highest | Reads | Rows read | Statements | Load, first and last fold |
|---|---|---|---|---|---|---|---|---|
| 1,551 | before | 5 | 1.23 s | 1.11 s to 1.53 s | 30,952 | 54,841 | 58,017 | 39.8, 38.0 |
| 1,551 | after | 5 | 1.18 s | 1.10 s to 1.51 s | 35,862 | 60,197 | 39,845 | 39.8, 35.8 |
| 9,307 | before | 5 | 15.12 s | 14.90 s to 18.09 s | 367,688 | 1,099,915 | 705,036 | 35.8, 33.9 |
| 9,307 | after | 5 | 14.18 s | 13.76 s to 18.37 s | 412,138 | 1,148,679 | 397,079 | 31.9, 35.5 |

The module after is not slower. Its median is 0.93 s less at the whole log and 0.05 s less at a sixth of it, and the runs of one module differ by up to 4.60 s and 0.42 s, so the run shows no gain in time either. The statements fall by 44% at the whole log, and the reads rise by 12%.

| Module | Bytes | With gzip |
|---|---|---|
| before | 3,211,732 | 1,165,790 |
| after | 3,321,257 | 1,205,434 |

## Claims this design relies on

- `a-stores-materializers-write-what-a-view-reads@1ae076e20c17`, `booms-judge-crate-computes-the-batches-that-wait-on-a-person@911e6dc15c23` and `booms-judge-crate-gives-the-batches-that-each-accept-or-reject-closed@d80cba26a8f3`: what is built here. The rows give each field of an example's `waiting` and `closed`, with a batch's versions and notes in rows of their own.
- `views-computed-from-the-ledger@a2e6d27d4f28`: the rows are made from the log and built again from it, and Boom's commands do not read them.
- `boom-gives-only-an-accept-command-that-the-judge-takes@121f489e0c0c`: the person's own check stays at the accept.
- `a-gate-test-asserts-no-real-time-bound@c64dd66adb0a`, `a-change-times-its-gain-in-speed-before-and-after-in-one-run@18e37f501bf2` and `a-speed-figure-measures-the-shipped-build-on-a-working-drive@b200cc13babd`: decision 8.
- `booms-judge-crate-takes-no-sqlite-runtime-or-network@1ed809566ca6`: the judge asks its host for each read, as before.

This design makes no rule that guides other work, so it proposes no claim.

## Risks / Trade-offs

- [The incremental rows drift from the judge's answer] → decision 7 compares them after each event of every test log, and both builds hold each example.
- [A record that releases or starts a large batch writes many rows] → at most the batch's size, once at its start and once, as one delete, at its end. On this log the largest is 940.
- [`write_claim` misses a column that changes] → the generated logs hold each table to the judge's replay in memory, which reads no table.
- [LiveStore keeps a read in its cache until one of the read's tables is written, and each later write walks the cache] → each new read names `edges`, `versions` or `waiting_batch_versions`, which every proposal writes. The reads of `waiting_batch_notes` are only for a claim with a note.
- [The fold in bun is not the page's fold] → decision 8 says so, and counts the reads and the statements.

## Migration Plan

A change of the tables' shape names another state file, so each copy builds its tables again from its log once: on the machine at the first command, and on a page at its first visit with the new module. No event is written and no store version changes. Going back to the version before builds them again once more.

The page's change follows the version that holds this one. Until then a page that takes this version works as it does today.
