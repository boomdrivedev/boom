---
title: Commands
description: Each command boom will have, with its arguments, an example run and its output, plain and as JSON. A sketch of a binary not yet built.
---

:::caution[A sketch]
No command here runs yet: the binary prints its version and nothing
more. The names, the arguments and the output are the design's sketch,
and building boom will change them.
:::

A command finds its ledger from where it runs: in the state repository
itself, or in a repository whose `.config/boom.toml` names its ledger.
`--ledger <path>` names one outright. A command that adds events appends
them and commits them to the state repository before it returns. Every
command takes `--json` and then prints one JSON object instead of lines
for a person; the examples below lay it out over several lines to read.
A command exits 0 when it did what it was asked, 1 when `boom check`
finds a claim violated or unclear, and 2 when it refuses.

| Command | What it does |
|---|---|
| [`boom propose`](#boom-propose) | Proposes a claim, or a narrative, context, relationship or term. |
| [`boom accept`](#boom-accept) | Accepts proposed versions in one sign: a narrative with its claims, a cause with its revision, or what waits. A person's. |
| [`boom reject`](#boom-reject) | Rejects one or more proposed versions in one sign, with a reason; sends them back with their open notes, or drops them. A person's. |
| [`boom wait`](#boom-wait) | Waits until the person's round on a version, or on each version of an origin, ends, and gives each act with each note. |
| [`boom withdraw`](#boom-withdraw) | Withdraws proposed versions, with a reason and no key. Their author's. |
| [`boom supersede`](#boom-supersede) | Proposes a version that supersedes an accepted claim: a new claim, or the accepted claim to keep, whose words it copies. A person's accept takes the claim out of force. |
| [`boom query`](#boom-query) | Lists what applies to a path, a context or a name. |
| [`boom check`](#boom-check) | Reads a change against the standing claims it touches. |
| [`boom render`](#boom-render) | Computes a view: the design book, the rules, the ADRs or the map. |
| [`boom sync`](#boom-sync) | Writes each repository's slice, rules and ADRs, on one pull request. |
| [`boom import adr`](#boom-import-adr) | Records a folder of MADR files as decisions. |
| [`boom mcp`](#boom-mcp) | Serves these commands as tools to an agent. |

## `boom propose`

```text
boom propose <kind> <name> <statement> --scenario <text>...
             [--attach <part>]... [--body <file>] [--check <rule>]
             [--amends] [--provenance <text>]
```

`<kind>` is `invariant`, `decision` or `assumption` for a claim, or
`narrative`, `context`, `relationship` or `term`. A claim needs at least
one `--scenario` saying how one would know it holds; a decision takes
its context, options, outcome and consequences from `--body`. With no
`--attach`, a claim attaches to the context of the repository it was
proposed from. `--amends` proposes a new version of the standing claim
`<name>`.

```console
$ boom propose invariant refund-within-payment \
    "A refund never exceeds what the order was paid." \
    --scenario "Given an order paid 40.00, when a refund of 45.00 is asked, then it is refused."
proposed refund-within-payment@5e8c210, an invariant attached to shop
it waits on a person: boom accept refund-within-payment
recorded in shop-ledger at 2f6d9b1
```

```json
{
  "event": "proposed",
  "record": { "name": "refund-within-payment", "version": "5e8c210", "kind": "invariant", "attach": ["shop"] },
  "status": "proposed",
  "commit": "2f6d9b1"
}
```

## `boom accept`

```text
boom accept <name>@<version>... [--cause <name>@<version>]... [--key <key>]
boom accept --waiting [--key <key>]
```

Accepts each version named, in one entry that the person's security key
signs one time: every version, or none. Only a person accepts. A
narrative takes each proposed version that it includes, and boom refuses
it while it includes a rejected or superseded version. `--cause` takes a
cause and each proposed version that names it with `boom propose
--cause`. Before the key signs, boom lists each version that the entry
takes.

`--waiting` lists what waits on a person, as the page "Waiting on you"
gives it: each narrative with the claims that it includes, each
revision with its cause, and each other proposed claim alone, a ruling,
each with the one command that accepts it, and one command for every
batch. With `--key`, it accepts each of them in one sign.

With no `--key`, `boom accept`, `boom reject`, `boom approve`, `boom
register` and `boom repo` sign with the key of Boom's settings, in
`$XDG_CONFIG_HOME/boom/config.toml`, else `~/.config/boom/config.toml`.
One line names the private key file and, as an option, the program that
gives its passphrase. `ssh-keygen` runs that program as `SSH_ASKPASS`,
and Boom never reads the passphrase. Each path is absolute or starts
with `~/`.

```toml
key = { path = "~/.ssh/id_ed25519_sk", askpass = "~/bin/boom-askpass" }
```

```console
$ boom accept boom-end-to-end@a541548cc582 --key ~/.ssh/id_ed25519_sk
This accept takes 2 versions in one entry:
  narrative boom-end-to-end@a541548cc582
  invariant status-read-from-events@914dd32ed8dd
boom-end-to-end@a541548cc582 is accepted, accepted by ada, by entry 12
status-read-from-events@914dd32ed8dd is accepted, accepted by ada, by entry 12
```

## `boom reject`

```text
boom reject <name>@<version>... --reason <text> --key <key>
boom reject <name>@<version>... --send-back [--reason <text>] --key <key>
boom reject <name>@<version>... --drop [--reason <text>] --key <key>
```

A person rejects one or more versions with one reason, in one entry
that the key signs one time. Boom rejects each version, or none.

`--send-back` and `--drop` end the person's round on a batch. A send
back names each note of the claims that it rejects that no version
answers once the reject counts, and Boom lists each note before the key
signs. A note whose answer it rejects is open again, and the next
version answers it. A drop names no note. A send back that names a note,
and a drop, need no `--reason`; a send back that names no note gives
one. Boom refuses `--send-back` with `--drop`. The page "Waiting on you"
of `boom page` gives the same acts under each batch, as Accept, Send back
and Drop, and signs each with the key of Boom's settings.

```console
$ boom reject card-payments-only@0b77e3d1a2b3 cash-only@5c6d7e8f9a0b \
    --reason "We take bank transfers too." --key ~/.ssh/id_ed25519_sk
card-payments-only@0b77e3d1a2b3 is rejected
cash-only@5c6d7e8f9a0b is rejected
rejected by ada: We take bank transfers too., by entry 14
```

```console
$ boom reject boom-end-to-end@a541548cc582 --send-back --key ~/.ssh/id_ed25519_sk
The send back takes 1 version and 2 notes:
  1a2b3c4d5e6f boom-end-to-end@a541548cc582 paragraph 2: Name the claim.
  0f0f0f0f0f0f boom-end-to-end@a541548cc582 paragraph 3: Say what a drive is.
boom-end-to-end@a541548cc582 is rejected
sent back by ada with 2 notes, by entry 16
  1a2b3c4d5e6f boom-end-to-end@a541548cc582 paragraph 2: Name the claim.
  0f0f0f0f0f0f boom-end-to-end@a541548cc582 paragraph 3: Say what a drive is.
```

With `--json`, the answer is `boom-reject/4`: the versions under
`rejected`, `by`, `reason`, null where the reject gives none, `entry`,
`round`, `send_back`, `drop` or null, and `notes`, each with `note`,
`claim`, `version`, `paragraph` and `words`.

## `boom wait`

```text
boom wait <name>@<version> [--timeout <time>]
boom wait --origin <origin> [--timeout <time>]
```

Reads the log until the person's round ends, and gives each act that
ended it. On a version, the round is the version and each newer draft of
its line, and it ends when a person accepts, sends back or drops the
newest draft, or its author withdraws it. On an origin,
`elaboration:<repository>/<name>` or `git:<repository>@<commit>:<path>`,
the round starts when one of its versions is proposed while none waits,
and ends when none waits. Boom gives the last round that ended. The
round ended in a send back where one of its acts sends back, else in an
accept where one accepts, else in a drop.

`--timeout` is a whole number with `s`, `m` or `h`, as `30s`, `9m` or
`1h`. With none, Boom waits until the round ends. Boom reads the store
every 2 seconds, holds it only while it reads, and writes nothing. The
tool that runs the work waits with it, not the agent.

| Exit | What ended |
|---|---|
| 0 | the round, in an accept |
| 3 | the round, in a send back; or, at its first read, a run that cannot run, whose answer is `boom-not-run/1` |
| 4 | the round, in a drop, a reject that says neither, or a withdrawal |
| 5 | the time of `--timeout`, while the round goes on |

```console
$ boom wait boom-end-to-end@a541548cc582
Boom: the round on boom-end-to-end@a541548cc582 ended: sent back.
sent back by ada in entry 16: boom-end-to-end@a541548cc582
  note 1a2b3c4d5e6f on boom-end-to-end@a541548cc582, paragraph 2: Name the claim.
  note 0f0f0f0f0f0f on boom-end-to-end@a541548cc582, paragraph 3: Say what a drive is.
$ echo $?
3
```

```json
{
  "format": "boom-wait/1",
  "version": "boom-end-to-end@a541548cc582",
  "origin": null,
  "ended": "sent_back",
  "acts": [{
    "act": "sent_back", "entry": 16, "person": "ada",
    "at": 1765190000, "reason": null,
    "versions": ["boom-end-to-end@a541548cc582"],
    "notes": [
      {"note": "1a2b3c4d5e6f", "claim": "boom-end-to-end", "version": "a541548cc582",
       "paragraph": 2, "words": "Name the claim."},
      {"note": "0f0f0f0f0f0f", "claim": "boom-end-to-end", "version": "a541548cc582",
       "paragraph": 3, "words": "Say what a drive is."}
    ]
  }],
  "waiting": []
}
```

An act is `accepted`, `sent_back`, `dropped`, `rejected`, `withdrawn`,
or `superseded`, where a newer draft of another origin took the place of
a version. At the timeout, `ended` is null, `acts` is empty, and
`waiting` names each version that waits.

## `boom withdraw`

```text
boom withdraw <name>@<version>... --reason <text> (--provenance <text> | --person <name>)
```

The author of a proposed version withdraws it, with a reason and no
key: an agent the versions that an agent proposed, with
`--provenance`, and a person the versions that the person proposed,
with `--person`. A withdrawn version is closed. No one accepts or
rejects it, and it leaves each list of what waits.
`boom search --proposed` lists the versions that wait, each with its
author and its age.

```console
$ boom withdraw cash-only@5c6d7e8f9a0b --reason "a duplicate" --provenance run-2
cash-only@5c6d7e8f9a0b is withdrawn
withdrawn by its author: a duplicate, by entry 15
```

## `boom supersede`

```text
boom supersede <name> <new-name> [<statement>] [--kind <kind>] [--body <file>]
               [--reason <text>] (--provenance <text> | --key <key>)
```

Proposes one version that supersedes the accepted version of `<name>`:
an agent's with `--provenance`, or a person's with `--key`. Only an
invariant, a decision or an assumption supersedes, or is superseded.
The version names `<name>@<version>` and the reason, of one line, in
its content, so the person signs them with the rest. It only waits:
`<name>` stays accepted until a person accepts the version. Boom refuses
a `<name>` with no accepted version, and a `<new-name>` that is
`<name>`, which a new version amends with `boom propose --amends`.

It takes one of two cases from the store:

- **A new name.** Where no accepted claim has `<new-name>`, the version
  is a first version of `<new-name>`, with `<statement>` and the body of
  `--body`, of the kind of `<name>` unless `--kind` says otherwise. It
  binds what the accepted version of `<name>` binds. A new claim gives
  its statement.
- **An accepted claim of the same kind.** Where `<new-name>` is an
  accepted claim of the kind of `<name>`, such as the claim to keep of
  two that say the same thing, the version amends its accepted version.
  It copies that version's statement, body and sources, and binds what
  it binds. `<statement>` or `--body`, where given, replaces the one
  that it copies. Boom refuses a claim of another kind, and a `--kind`
  of another kind.

```console
$ boom supersede billing-owns-invoices invoice-writers \
    "Only billing and refunds write invoices." \
    --reason "Refunds issue their own credit notes." --provenance run-2
invariant invoice-writers@6f5583f4232b is proposed, by entry 4
it binds shop
supersedes: billing-owns-invoices@8b4f037293f0
reason: Refunds issue their own credit notes.
a person accepts it with: boom accept invoice-writers@6f5583f4232b --key <key>
```

With `--json`, the answer is `boom-supersede/1`: the fields of
`boom-propose/2`, `supersedes` the name of `<name>`, the version that it
supersedes and the reason.

```json
{
  "format": "boom-supersede/1",
  "claim": "invoice-writers",
  "kind": "invariant",
  "version": "6f5583f4232b",
  "base": null,
  "status": "proposed",
  "entry": 4,
  "repositories": ["shop"],
  "contexts": [],
  "source": [],
  "supersedes": "billing-owns-invoices",
  "supersedes_version": "8b4f037293f0",
  "reason": "Refunds issue their own credit notes.",
  "accept": "boom accept invoice-writers@6f5583f4232b --key <key>",
  "plan_words": []
}
```

The person's accept takes the claim out of force. Before the key signs,
`boom accept` lists the version that each version supersedes. Once the
accept counts, that version is `superseded` and its claim has no
accepted version, so `boom query`, `boom search` and the hooks no longer
give it. The log keeps each entry. Boom refuses the accept where that
version is no longer the accepted one, or where the accept also names a
version of that claim. `boom show <name>` gives the versions that
supersede a claim under `superseded_by`, and
`boom show <name>@<version>` gives the edge `supersedes` with its
reason.

```console
$ boom accept invoice-writers@6f5583f4232b --key ~/.ssh/id_ed25519_sk
This accept takes 1 version in one entry:
  invariant invoice-writers@6f5583f4232b, which supersedes billing-owns-invoices@8b4f037293f0
invoice-writers@6f5583f4232b is accepted, accepted by ada, by entry 5, and it superseded billing-owns-invoices@8b4f037293f0
```

## `boom query`

```text
boom query [<path>|<part>|<name>]... [--status <status>] [--kind <kind>]
```

Lists the records that apply to a file or a directory, through the
contexts homed there; to a context; or by name. With nothing named, it
lists every standing claim. `--status proposed` lists what waits on a
person.

```console
$ boom query src/billing/invoice.rs
2 standing claims apply to src/billing/invoice.rs, in shop:
  invoices-final@3f9a1c2         invariant  An issued invoice is never edited; a correction is a credit note.
  billing-owns-invoices@7d2e91a  invariant  Only billing writes invoices. (rule)
```

```console
$ boom query --status proposed --json
```

```json
{
  "records": [
    { "name": "refund-within-payment", "version": "5e8c210", "kind": "invariant", "status": "proposed", "proposed_by": "agent", "attach": ["shop"] },
    { "name": "card-payments-only", "version": "0b77e3d", "kind": "assumption", "status": "proposed", "proposed_by": "agent", "attach": ["shop"] }
  ]
}
```

## `boom check`

```text
boom check [--base <revision> | <diff>]
boom check --answer <name> holds|violated --reason <text>
```

Reads a change, the working tree against `--base` (`main` when left
out) or a diff file, against the standing claims in the repository's
slice, `.boom/slice.rec`. It prints one line per claim it touched:
`holds`, `violated` or `unclear`, with a few words. A person answers an
unclear claim for this change with `--answer`. [boom check](/boom/check/)
says how it decides.

```console
$ boom check --base main
3 standing claims in scope of 4 changed files
  billing-owns-invoices  violated  its rule: src/refunds/credit.rs imports src/billing/invoices
  invoices-final         holds     a credit note is a new invoice; no issued invoice is edited
  money-has-currency     holds     every new amount is a Money
violated: 1 claim. Fix the code, or propose a claim to replace it: boom supersede billing-owns-invoices
```

```json
{
  "outcome": "violated",
  "claims": [
    { "name": "billing-owns-invoices", "version": "7d2e91a", "outcome": "violated", "layer": "rule", "words": "src/refunds/credit.rs imports src/billing/invoices" },
    { "name": "invoices-final", "version": "3f9a1c2", "outcome": "holds", "layer": "prose", "words": "a credit note is a new invoice; no issued invoice is edited" },
    { "name": "money-has-currency", "version": "c40b5f3", "outcome": "holds", "layer": "prose", "words": "every new amount is a Money" }
  ]
}
```

## `boom render`

```text
boom render [book|rules|adrs|map] [--scope <part>] [--out <dir>]
```

Computes a view from the ledger and writes it under `--out`, the
configured `render.out` when left out, and never into the ledger.
`book`, the default, writes mdBook source, `SUMMARY.md`, `book.toml` and
a chapter for each context, and runs `mdbook build` when mdBook is
installed. `rules` with no `--out` prints to the terminal.

```console
$ boom render book
wrote book/: SUMMARY.md, book.toml, 1 chapter, 4 claims anchored by name
ran mdbook build: book/book/index.html
```

```console
$ boom render rules --scope shop
# Rules for shop

- **invoices-final**: An issued invoice is never edited; a correction is a credit note.
- **billing-owns-invoices**: Only billing writes invoices.
```

```json
{ "view": "book", "out": "book", "files": ["SUMMARY.md", "book.toml", "shop.md"], "mdbook": "book/book/index.html" }
```

## `boom sync`

```text
boom sync [<repository>]... [--dry-run]
```

Writes into each repository what agents and people need there: the
slice `boom check` reads, the rules for its scope, and its decisions as
MADR files. It keeps one pull request open in each repository, on its
own branch, and updates it in place. When the output has not changed, it
changes nothing and touches no pull request. Run it after an accept,
from a hook after each merge to the state repository, or on a schedule.

```console
$ boom sync
shop: .boom/slice.rec, docs/rules.md and docs/adr/0001-money-has-currency.md changed
shop: updated the pull request on boom/sync
```

```json
{ "repositories": [{ "name": "shop", "changed": [".boom/slice.rec", "docs/rules.md", "docs/adr/0001-money-has-currency.md"], "branch": "boom/sync", "pull_request": "updated" }] }
```

## `boom import adr`

```text
boom import adr <dir> [--repository <name>]
```

Reads a folder of MADR files and records each as a decision: its title
as the statement, its sections as the body, its number and title kept.
Its status and date become its events, and a "superseded by" link a
supersession. Run it once; after that, boom writes the MADR files and
`boom sync` keeps them.

```console
$ boom import adr ../shop/docs/adr --repository shop
read 4 MADR files from ../shop/docs/adr
  0001  record-architecture-decisions  standing
  0002  amounts-as-floats              superseded by 0003
  0003  amounts-in-cents               standing
  0004  one-database                   standing
imported 4 decisions, 3 standing
recorded in shop-ledger at 6b3e0f9
```

```json
{
  "imported": [
    { "number": 1, "name": "record-architecture-decisions", "status": "standing" },
    { "number": 2, "name": "amounts-as-floats", "status": "superseded", "by": "amounts-in-cents" },
    { "number": 3, "name": "amounts-in-cents", "status": "standing" },
    { "number": 4, "name": "one-database", "status": "standing" }
  ],
  "commit": "6b3e0f9"
}
```

## `boom mcp`

```text
boom mcp
```

Serves the same commands as MCP tools over standard input and output,
for an agent's harness to start. Each tool takes its command's arguments
and returns its `--json` object. Accepting and rejecting are a person's;
whether `boom mcp` offers them at all is part of the [open question of
who accepts](/boom/roadmap/#open-questions).

```console
$ boom mcp
boom mcp: serving shop-ledger on stdio
tools: propose, supersede, annotate, query, check, render
```

## Also in the design

These come from the design's later work on verdicts, and are sketched
less far.

| Command | What it does |
|---|---|
| `boom annotate <name>[@<version>] <note>` | Adds an `annotated` event: a note on one version, as a review leaves it. |
| `boom judge [<repository>]` | Judges the claims due in a repository at its shared head, and appends a verdict for each. Run twice on the same inputs, it writes nothing the second time. |
| `boom reconcile [<repository>]` | Reads a repository's shared head and marks a verdict due when its evidence is gone or a landing cites its claim. |
| `boom backlog [<repository>]` | Lists the claims judged partial or not satisfied. |
| `boom challenge <name> --signal <text>` | Marks a claim's verdicts for judging again; an assumption goes back to a person. |
