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

Left out, each a piece of its own:

- One batch, one accept and one page for all that an elaboration proposed
  (`proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`):
  it changes what a person signs, and it reads the id that this change stores.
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
- `judge`: a note's one form and a version's page give the id.
- `agent-tools`: the arguments of the tool `query`.
- `ledger-examples`: rule set 14, and versions with a correlation id.

## Impact

- `crates/judge`: `entry.rs`, `judge.rs`, `ledger.rs`, `tables.rs`,
  `round.rs`, `notes.rs`, `page.rs`. The table `versions` gains a column, so
  each store builds its tables again from its log.
- `crates/boom`: `cli.rs`, `import.rs`, `mcp.rs`, `ledger.rs`, `page.rs`.
- `examples/`: a new example, and `correlation` in each note and page.
- An older boom stops its tables at the first entry of rule set 14, as at
  each new rule set, so the cloud and each host of a drive take this boom
  before one of them writes with it.
- `README.md`, `CLAUDE.md` and the site's page of commands.
- No new dependency, crate or schema: the pinned set holds both events.
