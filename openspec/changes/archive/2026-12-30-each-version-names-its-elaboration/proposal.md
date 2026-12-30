# Proposal

## Why

An elaboration stays open for weeks, through many answers, and several
places can run it one after another
(`an-elaboration-stays-open-until-it-is-closed@8d209592d9d0`). Its rules
belong to it and to no place, so each version that it proposes carries its
id, apart from the files that the version came from
(`how-an-intent-enters-inception-and-which-path-it-takes@7ab67d929fc0`,
`a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`).
Today no version that boom writes names it, and boom counts a version that
does for nothing: a rule does not lead back to the elaboration that made it.

This change takes in two units that never began, and closes both:

- `boom-records-the-proposing-places-correlation-id`: the id on each version,
  the batch, and the commands that read by it.
- `boom-links-takes-the-stable-set-with-the-correlation`: the pin of the
  published schemas moves to the published commit on their branch `main`.

Both were written for
`a-version-carries-the-correlation-id-of-the-place-that-proposed-it@e830360a792b`,
which `@a99220c79976` replaced. Of the older version:

| It said | Now |
|---|---|
| The correlation is a field of its own, apart from the origin | holds |
| flume hands it over in `BOOM_CORRELATION`; `boom propose` and `boom supersede` write it, and a person's command with no variable writes none | holds |
| Boom puts the waiting versions of one correlation into one batch, and `boom accept`, `boom wait`, `boom page` and `boom query` take `--correlation <id>` | holds |
| A note on such a version goes back to the work that made it | holds: to the elaboration, or to the place that none started |
| Boom gives the versions proposed after a given entry and not withdrawn | holds, by the id and the entry alone |
| The origin names files, commits and prototypes, and no elaboration | holds |
| A later version of the event `Proposed` carries it, and earlier events stay as they are | holds: versions 7 and 8 |
| The value is a record of the place, the start, the repository and the name | replaced: one opaque value of 1 to 128 characters |
| The value names the place | replaced: the elaboration, which several places can run; the place's own id only where no elaboration started it |
| A reader finds the versions of one stage by its name | replaced: a place has one agent that owes versions at a time, so the id and the entry are enough |

## What Changes

- **Each version carries its elaboration's id.** `boom propose`,
  `boom supersede`, `boom import adr`, `boom import rules` and the tools of
  `boom mcp` read `BOOM_CORRELATION` and write it on each version that they
  propose, as its correlation id. It is the id of the elaboration, or the
  place's own id where no elaboration started the place. With no variable, a
  version carries none.
- **The id is opaque.** Boom holds it to 1 to 128 characters, compares it,
  and reads nothing from it. It is no part of the version's fingerprint.
- **Boom reads the events that hold it.** A version with an id is a
  `v7.Proposed`, and a relationship with one a `v8.Proposed`. Each counts
  from rule set 14. `v7.Proposed` stops boom's tables no more.
- **BREAKING**: beside `BOOM_CORRELATION`, `--origin
  elaboration:<repository>/<name>` is refused, since these events hold no
  such origin. With no variable it stays as it is.
- **A reader finds it.** `boom show`, the page of a version and each note
  give the id. `boom query --correlation <id>` gives the elaboration's
  versions that nobody withdrew, after an entry where `--after` names one,
  and the open notes on them. `boom page` says what each version was made
  in, and opens every version of the same elaboration.
- **A caller waits by it.** `boom wait --correlation <id>` and `boom acts
  --correlation <id>` read the rounds and the acts of one elaboration, as
  `--origin` does today.
- **An elaboration is one batch.** Two waiting versions or more of one id
  wait as one batch, of the new shape `elaboration`, and one alone as a
  ruling. `boom accept --correlation <id>` takes all of them with one touch.
  `boom page --correlation <id>` opens the elaboration's versions with the
  acts of its batch.
- **The pin names the published set.** Last, and only once the forms are
  published, `devenv.yaml` pins the published commit on the branch `main` of the
  schemas. The task of the pin stays open on this change until then.

Left out, each a piece of its own:

- The walk through an elaboration's versions by keys, with what each
  amendment changes (`one-cursor-walks-a-review-by-keys-on-every-page`).
- The intents that a launch hands over
  (`a-version-names-the-intents-it-serves-beside-its-correlation-id`).
- The elaboration's name on a page, which Rollway keeps and boom does not
  read, and the variable itself, which flume sets.

## Capabilities

### New Capabilities

- `correlation-ids`: the id of the run of work that proposed a version: how
  a version gets it, its form, and where boom gives it and reads by it.

### Modified Capabilities

- `ledger-events`: which event a proposal is, `v7.Proposed` read, and a
  `v8.Proposed` with a correlation id counted.
- `record-log`: rule set 14.
- `record-store`: the examples of a later rule set name 15.
- `rounds`: `boom wait` and `boom acts` by a correlation id.
- `judge`: a note's one form and a version's page give the id; an
  elaboration's batch, its rows, its close and the act on it.
- `persons-acts`: the accept of a correlation id.
- `narrative-page`: an elaboration's batch on "Waiting on you" and on the
  page of its id.
- `agent-tools`: the arguments of the tool `query`.
- `ledger-examples`: rule set 14, versions with a correlation id, and an
  elaboration's batch.

## Impact

- `crates/judge`: `entry.rs`, `judge.rs`, `ledger.rs`, `tables.rs`,
  `round.rs`, `notes.rs`, `page.rs`, `batch.rs`, `batch_rows.rs`, `act.rs`,
  `host.rs`. The tables `versions`, `waiting_batches` and `closed_batches`
  gain a column, so each store builds its tables again from its log.
- `crates/boom`: `cli.rs`, `import.rs`, `mcp.rs`, `ledger.rs`, `page.rs`,
  `batch.rs`.
- `examples/`: a new example, and `correlation` in each note and page.
- An older boom stops its tables at the first entry of rule set 14, as at
  each new rule set, so the cloud and each host of a drive take this boom
  before one of them writes with it.
- `README.md`, `CLAUDE.md` and the site's page of commands.
- A reader of the batches' rows, such as the cloud's page, meets a shape
  that it does not know, `elaboration`. It takes this change before a boom
  that writes ids serves it.
- No new dependency, crate or schema: the pinned set holds both events. So
  only the move of the pin waits for the publish (`design.md`, "What waits
  for the publish").
