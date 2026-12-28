# Design

## Context

See proposal.md for why. What shapes the approach:

- Every copy of a store makes its tables with one function, `ledger::materialize`. It reads the tables as they were before the event, through the host's `Db`, and gives statements that the host runs in order after it returns.
- `materialize_entry` holds the state after a counted entry, with each claim that the entry names whole, and `before`, what each of them was.
- The judge answers the same questions at a read today: `view::levels_of` gives the levels, and `page::page` a version's page. Boom's commands, `boom page` and the module's exports `levels`, `narrative` and `book` use them, and stay.
- Already rows: the book's order (`book`), each version's statement and status (`versions`), a context's globs (`paths`), what a narrative includes (`edges`).

A copy of one working store, read for this design, holds 8,954 versions, 30.7 MB of body text in about 180,000 paragraphs, 22,635 includes and 7 notes. Its tables use 109 MB, without the file's empty pages.

## Goals / Non-Goals

**Goals:**

- Any page of the book opens with SQL that filters, joins, orders and counts.
- The cost of an event's rows follows what the event changed.
- One test holds the rows to the judge's own levels and pages after every event.

**Non-Goals:**

- The reader's own queries, its drawing, and what it says while a copy is built anew.
- An end of the module's exports. A reader uses them until it reads the rows.
- A new rule set. A table is no rule: no entry is judged otherwise.

## Decisions

### 1. Five tables, in both builds

`TABLES` gains, after `book`:

| Table | Key | Other columns |
|---|---|---|
| `levels` | `level` | `repository`, `context`, `context_version`, each null where the level has none |
| `level_claims` | `level`, `claim`, `version` | none |
| `page_paragraphs` | `claim`, `version`, `number` | `kind`, `fingerprint`, `html` |
| `page_claims` | `claim`, `version`, `position` | `included`, `included_version`, `paragraph`, null where no paragraph names the claim |
| `page_notes` | `note` | `claim`, `version`, `paragraph`, `entry`, `open`, `shown` |

- `level` is the id of `ClaimLevel::id`: `system`, `<repository>` or `<repository>/<context>`. `ORDER BY repository, context` is the judge's order, since SQLite puts null first.
- `level_claims` and `page_notes` each have an index on `claim`.
- A reader joins what stands elsewhere: a claim's kind in `claims`, a statement and a status in `versions`, a context's globs in `paths`, and a level's narratives in `book` with `edges`. So an accept of a claim that is no context writes no row of the five tables.
- `level_claims` holds every version, whatever its status, and the join picks the accepted and the proposed ones.
- `shown` is `Shown::json`, as in `waiting_batch_notes`. A claim's open notes are the count of its rows with `open` 1.

Alternative: each page as one JSON text. A note, or a new status of an included claim, would then write the whole page again.

### 2. `page_paragraphs` has no words

The judge's page gives each paragraph's `words` beside its `html`. Rows with both would hold each body twice more: from the figures in "Context", the two texts, the statements and the keys come to about 93 MB on 109 MB, which is 85%. So the table has no `words`. A reader that needs a paragraph's words takes them from the version's body in `blobs`, by the paragraph's number. A note's own selected words are in its `shown`.

Alternative: build with `words` and take the column away after the measure. Each change of a table's shape makes each copy build itself anew.

### 3. An image keeps its fingerprint

The HTML is `html::paragraph` at the address `blob:sha256-`, so an image that the version names has the source `blob:sha256-<hex>`, as in an example's `pages`. The judge knows no drive's address. The reader puts its own in, after its sanitizer has let the HTML through, and only for a fingerprint that the version names.

### 4. When each row is written

`book_rows.rs` runs in `materialize_entry` for a counted entry, after `write_touched`:

1. **The whole system.** The log's first event writes the row `system`, whether or not its entry counts, so no later event asks for it.
2. **A repository.** A registration, and a proposed version that names a repository, writes the repository's row where one read finds none. A version is never taken out of the tables, so no such row ever goes.
3. **A proposed version.** Its paragraphs, its includes with the paragraph that names each first, and its rows of `level_claims`. None of the first two changes after. The body comes from the event's own blobs, else from the store. A body that is not text gives paragraph 0 alone, and no event fails for it.
4. **A context's shown version.** For each context that the entry names, the wanted rows of `levels` come from `view::shown` after the entry, and are compared with the rows that stand. Only a difference is written. Where the context's repositories differ, each version that binds it is found by the index of `bindings` on `context`, and its rows of `level_claims` are compared and written the same way.
5. **A note.** The state holds each note of the claims that the entry names. `before` keeps the version that answered each. A new note, and a note whose answer differs after the entry, gets its row. This covers a version that answers a note, and a reject or a withdrawal of that version, which opens the note again or leaves it to a later answer.

Where a version binds is one function for the rows and for `view::claim_levels`, given a context's repositories. Which paragraph names an included claim first is one function for the rows and for `page::page`. So no rule is written twice (`a-rule-two-tools-apply-has-one-owner`).

The rows of one version go in with statements of up to 100 rows each, since LiveStore charges for each statement and SQLite's oldest limit is 999 binds.

A repository may be named `system`, which a repository's name allows, and its level's id is then that of the whole system. Rows of `levels` and `level_claims` are therefore written with `INSERT OR IGNORE`: the row of the whole system stays, and the claims of both stand at it. No event fails (`no-event-stops-a-stores-tables`). The judge's own levels have the same id twice today, and this change does not mend that.

### 5. `book` is written in part

`write_book` compares the rows of the new book with those that the table holds, by `position`. It writes each that differs and deletes those past the new end. A note, an answer or an accept in place writes one row. A narrative that enters the middle moves those after it, and each of those rows changed its position. The table keeps its form, and `position` stays without gaps, so no reader and no example changes.

Alternative: positions with gaps, so that nothing moves. Every reader of `book` and every example's rows would change, for a table of a few hundred rows.

### 6. The rows are held to the judge after every event

`support::held_to_the_book` builds, by SQL alone, the JSON of `view::levels_of` and of `page::page`, the latter at the address `blob:sha256-` and without `words` and `paragraph_words`, and compares them, naming the event. It compares `book` with `support::book_rows` too. It runs:

- after each event of a log written by hand, for every version;
- after each event of the logs that `tests::ledger` and `tests::fold` generate, for the levels, the book and each version of the claims that the event names, and for every version at the end. A page of every version at every event would grow as the square of the log and prove no more.

The generator of `tests::ledger` gains contexts of one repository and of two, versions that bind a context, and new versions of a context that change its repositories, with as many acts in a log as today (`a-rule-over-every-input-is-one-property-test`).

### 7. A made-up log, and one command that measures

`crates/boom/examples/scale.rs` already signs acts with a security key made in software from a fixed seed, for stores of invariants alone. It gains, in a module `made_up`, a generator of a whole drive's log: repositories, contexts, invariants, decisions, terms, narratives with bodies and includes, an outline, notes, answers, accepts, rejects and withdrawals. The kinds, the lengths of the bodies and the number of includes follow the averages of a working store, in made-up words. It folds each event as it makes it, since a signed act names the tree's head. Two runs give the same bytes.

- `moon run boom:made-up-log -- <entries> <file>` writes the log, one event on each line in the form of an example's `events`, for any reader of Boom's store to fold.
- `moon run boom:measure-book -- <entries>`, or `-- <path>` for a store's `eventlog.db`, prints one table of three things, each before and after the five tables and with how much more that is:
  - the database in megabytes, after a `VACUUM`;
  - the median time of three rebuilds from the events;
  - a reader's first copy, as its rows and as its megabytes with gzip. That copy is a snapshot, the file of the store's tables (`tables-are-livestores-wherever-they-are-read`). The database's megabytes are its size where nothing packs it.

  Below the table it prints the lowest and the highest time, the host's load and the megabytes of each of the five. It only reads the store's file: it copies it, with its `-wal` file, to a scratch folder that it removes, and works there. It prints figures alone, no name and no word of the log. It ends with a fault where the tables stop inside the log.

"Before" is a build by `ledger::materialize_without_pages`, on tables that lack the five: the same materializer without the call of `book_rows`, so its time holds none of their work. It writes `book` in part too, so that gain is in neither side. The two are built in turns.

Both are built for release. Neither is a check, has a tag or runs in CI, and no test asserts a time or a size. The time is that of the machine's build, without LiveStore's own work for each statement. `judge:measure-fold` still compares two modules.

### 8. Beside the map of the contexts

Another change writes the tables of the context map, `map_repositories`, `map_contexts`, `map_relationships`, `map_claims`, `map_terms` and `map_narratives`. The two share no table, and either lands first.

- Its counts come from `claim_levels`, as these levels do, so both views count alike. Decision 4 changes how `claim_levels` finds a version's places, and not what it gives.
- `map_repositories` and `levels` hold the same repositories. `levels` shows a context's newest version where none is accepted, and the map holds accepted contexts alone.
- Both add to `TABLES`, call their rows from `materialize_entry`, and write the examples' tables again. The second to land keeps both, and runs `write_examples` again. Its comparisons after each event then hold both.
- A claim of the kind that it adds, a relationship, gets its paragraphs here as every claim does.

A change that stores each body as text, on another branch, alters `tables::blob` alone, through which these rows read a body.

## Size

The five tables should add about 65 to 70 MB to the 109 MB of the store in "Context": 32 MB of HTML, some 30 MB for the keys and the row of each paragraph, and 4 to 6 MB for the includes. That is an estimate of some 60%.

Every version keeps its rows, HTML among them, if the measure holds: `boom:measure-book` gives the true figures on another computer before this lands, on a copy of a real store of some 10,000 entries and on a made-up log of 10,000. Where they do not hold, the HTML goes first for each version that another replaced, whose rows keep `number`, `kind` and `fingerprint`. Only `book_rows.rs` writes `page_paragraphs`, so that is a change of one module and of the table's column.

## Claims this design relies on

- `a-stores-materializers-write-what-a-view-reads@1ae076e20c17`: what is built here.
- `views-computed-from-the-ledger@a2e6d27d4f28`: the rows are made from the log and built again from it, and Boom's commands do not read them.
- `booms-judge-crate-gives-the-page-of-a-version-of-any-claim@f92a4d774fec` and `booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch@b3e3008a0145`: decisions 1 and 6.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them`: a reader never reads a copy that a build without these rows filled.
- `booms-judge-crate-takes-no-sqlite-runtime-or-network`: the judge asks its host for each read.
- `a-speed-figure-measures-the-shipped-build-on-a-working-drive`: decision 7.
- `boom-publishes-example-ledgers-that-its-tests-replay` and `booms-webassembly-judge-is-held-to-the-examples-by-bun`: both builds are held to each example's rows.

This design makes no rule that guides other work, so it proposes no claim.

## Risks / Trade-offs

- [The store, its rebuild and a reader's first copy grow, the store by some 60%] → the measure is run before the landing, and its reader decides. "Size" says what goes first.
- [The rows drift from the judge's answer] → decision 6, and `boom verify`, which holds each table to a replay.
- [A context that many claims bind changes its repositories] → one read of the index of `bindings`, and only the rows that differ are written.
- [Each proposal parses its body again for its HTML] → one parse gives the paragraphs that the judge checks notes on and the rows.
- [An older module's reader finds no rows] → the module's `tables()` names the five exactly where it fills them.

## Migration Plan

A change of the tables' shape names another state file, so each copy builds its tables again from its log one time: on the machine at the first command, and on a page at its first visit with the new module. No event is written and no store version changes. Going back to the version before builds them again once more.
