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

A store's tables are stale from the first event in its log that this
`boom` does not read. They stop before that event, and the log and its
sync go on. A read then answers from the entries before it, with its usual
exit code. It names the event on standard error, and its JSON gives
`stopped`, that entry's `number` and `event`, which is null on any other
store. The tables stop the same way before an entry of a rule set that
this `boom` does not know, and `stopped` then gives its `rules` too. A
tool of `boom mcp` gives the same words after its JSON. A write exits 3
before it asks for a key. `boom
wait` exits 3 where the round did not end before that event. `boom verify`
checks the entries before the event and exits 3. A newer `boom` that reads
the event fills the tables from the whole log and goes on.

| Command | What it does |
|---|---|
| [`boom propose`](#boom-propose) | Proposes a claim, or a narrative, context, relationship or term. |
| [`boom accept`](#boom-accept) | Accepts proposed versions in one sign: a narrative with its claims, a cause with its revision, or what waits. A person's. |
| [`boom reject`](#boom-reject) | Rejects one or more proposed versions in one sign, with a reason; sends them back with their open notes, or drops them. A person's. |
| [`boom wait`](#boom-wait) | Waits until the person's round on a version, or on each version of an origin, ends, and gives each act with each note. |
| [`boom acts`](#boom-acts) | Gives each act on an origin's versions after a reader's position, the versions that wait now, and the log's last settled entry. |
| [`boom withdraw`](#boom-withdraw) | Withdraws proposed versions, with a reason and no key. Their author's. |
| [`boom deprecate`](#boom-deprecate) | Takes one or more accepted claims of any kind out of force in one sign, with a reason and nothing in their place. A person's. |
| [`boom supersede`](#boom-supersede) | Proposes a version that supersedes an accepted claim: a new claim, or the accepted claim to keep, whose words it copies. A person's accept takes the claim out of force. |
| [`boom note`](#boom-note) | Writes a note on one paragraph of a version of any claim, its statement or a paragraph of its body, with the words selected in it. A person's. |
| [`boom send`](#boom-send) | Sends every note of the person not yet sent, in one act with no key that changes no claim. A person's. |
| [`boom sends`](#boom-sends) | Gives each send after a reader's position, with its notes, and the log's last settled entry. |
| [`boom key add`](#boom-key-add) | Adds a security key to a registered person. An owner's, signed with their key. |
| [`boom key remove`](#boom-key-remove) | Removes a key from a person who holds another, by its public key file or its fingerprint. An owner's, signed with their key. |
| [`boom key show`](#boom-key-show) | Gives each person's keys, held and removed, with the entries that added and removed each. |
| [`boom intent propose`](#boom-intent-propose) | Proposes a version of an intent: an agent's, which waits, or a person's, signed, which is their accept. |
| [`boom intent accept`](#boom-intent-accept) | Accepts a version of an intent that waits: it is the intent's words. A person's, signed with their key. |
| [`boom intent reject`](#boom-intent-reject) | Rejects a version of an intent that waits. A person's, signed with their key. |
| [`boom intent split`](#boom-intent-split) | Splits a proposed intent's version that waits into two intents. A person's, signed with their key. |
| [`boom intent done`](#boom-intent-done) | Marks an intent in progress done. A person's, signed with their key. |
| [`boom intent reopen`](#boom-intent-reopen) | Reopens a done intent. A person's, signed with their key. |
| [`boom intent cancel`](#boom-intent-cancel) | Cancels an intent in progress. A person's, signed with their key. |
| [`boom intents`](#boom-intents) | Lists the intents apart from the claims, each with its state, its words and its claims. |
| [`boom intent show`](#boom-intent-show) | Gives one intent with each of its versions and each act on it. |
| [`boom intent acts`](#boom-intent-acts) | Gives each act on an intent after a reader's position, and the log's last settled entry. |
| [`boom show`](#boom-show) | Gives a claim and its versions, or one version with its paragraphs and the notes on it. |
| [`boom query`](#boom-query) | Lists what applies to a path, a context or a name. |
| [`boom rules`](#boom-rules) | Prints each accepted rule that binds a repository, one line each, for an agent to start with. |
| [`boom outline`](#boom-outline) | Prints the headings of the design book for a repository, with the pages and the sections that each has, for an agent that writes a page. |
| [`boom status`](#boom-status) | Says whether a drive takes entries on this computer, or where its rules are signed. |
| [`boom check`](#boom-check) | Reads a change against the standing claims it touches. |
| [`boom render`](#boom-render) | Computes a view: the design book, the rules, the ADRs or the map. |
| [`boom sync`](#boom-sync) | Writes each repository's slice, rules and ADRs, on one pull request. |
| [`boom import adr`](#boom-import-adr) | Records a folder of MADR files as decisions. |
| [`boom mcp`](#boom-mcp) | Serves these commands as tools to an agent. |

## `boom propose`

```text
boom propose <kind> <name> <statement> --scenario <text>...
             [--attach <part>]... [--body <file>] [--check <rule>]
             [--amends] [--supersedes <name>@<version>=<reason>]...
             [--provenance <text>]
             [--testing-tier low|standard|critical]
             [--planning-tier none|auto|manual]
```

`<kind>` is `invariant`, `decision` or `assumption` for a claim, or
`narrative`, `context`, `relationship` or `term`. A claim needs at least
one `--scenario` saying how one would know it holds; a decision takes
its context, options, outcome and consequences from `--body`. Boom
refuses a decision that lacks one of them, or whose outcome names its
option and gives no reason, names each fault at once with
an example, and writes nothing. It refuses an invariant of more than two
sentences, or with a body that holds more than examples, the same way. With no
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

`--supersedes <name>@<version>=<reason>` names an accepted claim that
the version supersedes, and why, in one line, any number of times, each
claim one time. The words after the first `=` are the reason. An
invariant, a decision or an assumption supersedes claims of these three
kinds. Boom refuses a version that is not the accepted one of its claim,
and `--supersedes` beside an origin of an elaboration. Each claim stays
accepted until a person accepts the version, and one accept takes them
all out of force, or none.

```console
$ boom propose invariant refund-within-payment \
    "A refund is never more than what is left of its payment." \
    --supersedes "no-refund-over-the-total@c9eb54c4520d=It follows from this one." \
    --supersedes "a-refund-names-its-payment@3f2a9c1d7e4b=The payment bounds the refund, so each refund names it." \
    --provenance run-2
```

With `--json`, the answer is `boom-propose/2`. Its `supersedes` lists
each claim, empty where the version supersedes none:

```json
"supersedes": [
  { "claim": "no-refund-over-the-total", "version": "c9eb54c4520d", "reason": "It follows from this one." },
  { "claim": "a-refund-names-its-payment", "version": "3f2a9c1d7e4b", "reason": "The payment bounds the refund, so each refund names it." }
]
```

Before the key signs, the person reads each claim that leaves force,
with its reason:

```console
$ boom accept refund-within-payment@7a1b2c3d4e5f --key ~/.ssh/id_ed25519_sk
This accept takes 1 version in one entry:
  invariant refund-within-payment@7a1b2c3d4e5f, which supersedes 2 claims:
    invariant no-refund-over-the-total@c9eb54c4520d: It follows from this one.
    invariant a-refund-names-its-payment@3f2a9c1d7e4b: The payment bounds the refund, so each refund names it.
```

A claim that left force comes back as a first version, with no
`--amends` and with other content. Boom refuses a version that amends
one that was in force.

A launcher sets `BOOM_CORRELATION` to say which elaboration, or which
place that no elaboration started, a session runs. Each version that the
session proposes then carries that value, its correlation id, also from
`boom supersede`, the imports and `boom mcp`. No argument gives it. An id
has 1 to 128 characters, and Boom compares it and reads nothing else from
it. Beside the variable, Boom refuses `--origin
elaboration:<repository>/<name>`, since the id names the elaboration.

```console
$ export BOOM_CORRELATION=5e0c3b1f9a2d47c8b6e1d0a4f7c92b35
$ boom propose invariant refunds-name-an-order "A refund names its order." --provenance run-2
invariant refunds-name-an-order@83cecde8685e is proposed, by entry 3
it binds the whole system
it serves no intent: it is a first version, and the proposal names none; --intent names one
a person accepts it with: boom accept refunds-name-an-order@83cecde8685e --key <key>
$ boom show refunds-name-an-order@83cecde8685e
invariant refunds-name-an-order@83cecde8685e proposed, proposed by an agent (run-2) in entry 3 with the correlation id 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35
A refund names its order.
binds: the whole system
```

A term is a word and its meaning, and it binds the one context that
defines it:

```text
boom propose term <word> <meaning> --context <name>
             [--replaces <old word>]... [--body <file>] [--amends <version>]
             (--provenance <text> | --key <key>)
```

`--repository <name>` in place of `--context` binds one repository, and
`--system` binds the whole system. Boom refuses a term for two contexts:
draw a context for the words that they share. For a file, the term of its
context stands over the term of its repository, and that over the term of
the whole system. `--amends <version> --context <name>` moves an accepted
term of a repository or of the whole system to a context, and the accept
of the move takes the wider term out of force.

```console
$ boom propose term order-placed "A customer has paid for a cart." --context checkout --provenance run-1
```

A relationship says how two contexts relate, and its statement says why:

```text
boom propose relationship <name> <statement> --pattern <pattern>
             (--between <context> --between <context> |
              --upstream <context> --downstream <context>
              [--upstream-role <role>]... [--downstream-role <role>]...)
             [--term <term>=<context>]... [--body <file>] [--amends <version>]
             (--provenance <text> | --key <key>)
```

`--pattern` takes `partnership` or `shared_kernel`, which join two
equals, each named with `--between`. It also takes `customer_supplier`,
`conformist`, `anticorruption_layer`, `open_host_service` or
`published_language`, which put `--upstream` before `--downstream`: the
changes of the upstream context reach the downstream one.
`--upstream-role` takes `supplier`, `open_host_service` or
`published_language`, and `--downstream-role` takes `customer`,
`conformist` or `anticorruption_layer`. Boom adds the role that the
pattern names, and a downstream side has one role at least. `--term`
names a term that crosses, and the context that defines it.

A relationship binds the repositories of its two contexts. Between two
contexts a term crosses in one relationship alone. Where a person accepts
more than one relationship of the same two contexts, each names its
terms. A person accepts a relationship only between accepted contexts,
accepted before it or in the same accept.

```console
$ boom propose relationship checkout-takes-the-prices-of-catalog \
    "The catalog gives each price in one published form." \
    --pattern open_host_service --upstream catalog \
    --upstream-role published_language --downstream checkout \
    --downstream-role conformist --term price=catalog --provenance run-1
```

`boom show` gives it in one line, after its statement:

```text
catalog -> checkout: open host service; catalog offers a published language; checkout conforms; price crosses, catalog defines it
```

`boom show <context>` gives each accepted relationship of the context,
one line each, and so does the stop of a session's first edit in that
context.

A context can give the tiers of its paths. `--testing-tier` takes
`low`, `standard` or `critical`, and `--planning-tier` takes `none`,
`auto` or `manual`, each from the lightest to the strictest. A context
gives either, both or neither, and neither gives the other. A tier that
it does not give is the policy file's. An amendment names each tier that
it keeps, because a version that leaves a tier out gives none. Boom
refuses a tier on any other kind, and refuses one with an elaboration as
the `--origin`.

```console
$ boom propose context payments \
    "Payments charges a customer's card and refunds it." \
    --path 'shop:src/payments/**' \
    --testing-tier critical --planning-tier manual --provenance run-8
```

Only a person's accept changes a context's tiers. Before it, the page of
the version and "Waiting on you" name each glob whose paths can get a
lighter tier by the accept, with the tier from and to, or say that no
path gets one.

An outline holds the narratives of the design book in order, and its body
is one TOML text that lays them out under headings:

```text
boom propose outline <name> <title> --view book [--body <file>]
             [--narrative <name>]... [--amends <version>]
             (--provenance <text> | --key <key>)
```

```toml
template = "house"
instructions = "Name each price."

[repositories]
till = { template = "command-line", instructions = "Show the till." }

[[templates.house.headings]]
title = "Overview"
description = "What it is, and who uses it"

[templates.command-line]
instructions = "Show each command with what it prints."

[[templates.command-line.headings]]
title = "Commands"
description = "What a person types"
sections = ["Every command", "When it says no"]

[pages]
Overview = ["what-the-shop-sells"]
Commands = ["selling-a-thing"]
```

A template is a named list of headings, each with a title and a
description, and with the sections that its pages cover together. A
repository's chapter takes the template that `[repositories]` names for it,
else the drive's, `template`, else Boom's own, `boom`, whose headings are
Overview, Conceptual design, Logical design and Physical design. `[pages]`
lists each narrative by its name under a heading's title. A narrative given
with `--narrative` stands under no heading, before the first one. Boom
refuses a fault in the text and names its line.

## `boom accept`

```text
boom accept [<name>@<version>]... [--cause <name>@<version>]...
            [--correlation <id>]... [--key <key>]
boom accept --waiting [--key <key>]
```

Accepts each version named, in one entry that the person's security key
signs one time: every version, or none. Only a person accepts. A
narrative takes each proposed version that it includes, and boom refuses
it while it includes a rejected or superseded version. `--cause` takes a
cause and each proposed version that names it with `boom propose
--cause`. `--correlation` takes each proposed version that carries the
correlation id, and what each narrative among them includes, and Boom
refuses an id that no proposed version carries. Before the key signs, boom lists each version that the entry
takes, and under it each claim that it takes out of force, with the
reason. Boom refuses an accept that takes out of force a claim that a
narrative of the same accept includes.

The versions of an elaboration are accepted together or one at a time:
name some of them, and the others go on waiting. Where one of those named
rests, by its source or its cause, on a version that still waits, boom
refuses the accept and names the version to accept with it:

```console
$ boom accept prices-in-cents@404333dfae74
boom: refused: boom refuses the accept: prices-in-cents@404333dfae74 rests on money-has-currency@c9eb54c4520d, which still waits: accept money-has-currency@c9eb54c4520d with it
```

Where boom refuses to accept that version too, such as your own proposal,
it says why, and that the accept goes through once that version is
accepted, sent back or dropped. Where a source was sent back, dropped,
withdrawn or replaced by a newer draft, the accept goes through, and boom
says so before the key signs.

Once a rule of a narrative was sent back or dropped, `--correlation` and
`--waiting` leave that narrative waiting and take the other versions of
its elaboration. A version of another elaboration that only that narrative
includes goes on waiting with it. Boom names each before the key signs, and
in `remains` of the JSON answer. Send the narrative back, or drop it.

`--waiting` lists what waits on a person, as the page "Waiting on you"
gives it: each elaboration, two proposed versions or more of one
correlation id, each narrative with the claims that it includes, each
revision with its cause, and each other proposed claim alone, a ruling,
each with the claims that its accept takes out of force and the one
command that accepts it, and one command for every batch. With `--key`,
it accepts each of them in one sign. With `--json` and no key, the answer
is `boom-waiting/1`, whose batches each list those claims as
`leaves_force`.

With `--json`, the answer of an accept is `boom-accept/3`. Its
`supersedes` lists each claim that the accept took out of force, with its
`claim`, its `version` and its `reason`, null where the version gives
none.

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

```console
$ boom accept --waiting
1 batch wait on a person, 2 versions.
Each one that Boom does not refuse, in one sign: boom accept --correlation 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35 --key <key>
elaboration 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35: A refund names its order.
  2 invariants
  boom accept --correlation 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35 --key <key>
```

`boom page --correlation <id>` opens the page of the id: each version that
carries it, with its status, and the acts on those that wait together. It
takes no claim and no `--view`, and an id that no version carries is
refused:

```console
$ boom page --correlation run-z
boom: refused: no version carries the correlation id run-z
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
one. A send back takes too each waiting narrative that includes one of
the versions, and a drop leaves it waiting; Boom names it before the key
signs. Boom refuses `--send-back` with `--drop`. The page "Waiting on you"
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
boom wait --correlation <id> [--timeout <time>]
```

Reads the log until the person's round ends, and gives each act that
ended it. On a version, the round is the version and each newer draft of
its line, and it ends when a person accepts, sends back or drops the
newest draft, or its author withdraws it. On an origin,
`elaboration:<repository>/<name>` or `git:<repository>@<commit>:<path>`,
the round starts when one of its versions is proposed while none waits,
and ends when none waits. On a correlation id, the round is that of the
versions that carry the id, in the same way. Boom takes one of the three. It
gives the last round that ended. The
round ended in a send back where one of its acts sends back, else in an
accept where one accepts, else in a drop.

`--timeout` is a whole number with `s`, `m` or `h`, as `30s`, `9m` or
`1h`. With none, Boom waits until the round ends. Boom reads the store
every 2 seconds, holds it only while it reads, and writes nothing. The
tool that runs the work waits with it, not the agent.

| Exit | What ended |
|---|---|
| 0 | the round, in an accept |
| 3 | the round, in a send back; or a run that cannot run, at its first read or where the store's tables stop before the round ends, whose answer is `boom-not-run/1` |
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
$ boom wait --correlation 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35 --timeout 1s
Boom: the time ended, and the round on 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35 goes on: prices-in-cents@404333dfae74 waits.
$ echo $?
5
```

```json
{
  "format": "boom-wait/1",
  "version": "boom-end-to-end@a541548cc582",
  "origin": null,
  "correlation": null,
  "ended": "sent_back",
  "acts": [{
    "act": "sent_back", "entry": 16, "person": "ada",
    "at": 1765190000, "reason": null,
    "versions": ["boom-end-to-end@a541548cc582"],
    "notes": [
      {"note": "1a2b3c4d5e6f", "claim": "boom-end-to-end", "version": "a541548cc582",
       "correlation": null, "paragraph": 2, "selected": null, "words": "Name the claim."},
      {"note": "0f0f0f0f0f0f", "claim": "boom-end-to-end", "version": "a541548cc582",
       "correlation": null, "paragraph": 3, "selected": null, "words": "Say what a drive is."}
    ]
  }],
  "waiting": []
}
```

An act is `accepted`, `sent_back`, `dropped`, `rejected`, `withdrawn`,
or `superseded`, where a newer draft of another origin took the place of
a version. Where one act answers versions of several origins, Boom gives
the versions of the round and the notes on their claims. At the timeout, `ended` is null, `acts` is empty, and
`waiting` names each version that waits.

## `boom acts`

```text
boom acts --origin <origin> [--after <entry>]
boom acts --correlation <id> [--after <entry>]
```

A reader, such as the tool that runs the work, reads the acts on an
origin's versions after its own position, the number of the last entry
that it read: 0 by default, for every act. Boom gives each act after it
that closed a version of the origin, the oldest first and as soon as it
is made, in the form that `boom wait` gives it. An act names the
versions of the origin alone, and gives the notes on their claims alone,
a note on an older draft among them. A newer draft of the same origin
closes nothing. Boom then gives each version of the origin that waits.
`head` is the log's last settled entry, which the reader saves as its next
position, in its own storage. An entry is settled once the cloud holds it,
since until then another computer's entry can take its number. On a drive
that no account holds, each entry is settled at once. An act after `head`
comes once it is settled.

Boom keeps nothing of any reader, writes nothing and waits for nothing.
An origin that no version names gives no act, and a position after
`head` is refused. `--correlation` in place of `--origin` gives the same
for the versions that carry a correlation id.

```console
$ boom acts --origin elaboration:boom/the-round --after 9
sent back by ada in entry 16: boom-end-to-end@a541548cc582
  note 1a2b3c4d5e6f on boom-end-to-end@a541548cc582, paragraph 2: Name the claim.
waits: money-has-currency@0c9d8e7f6a5b
head: 19
$ boom acts --correlation 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35 --after 4
sent back by ada in entry 7: refunds-name-an-order@83cecde8685e
  note ff8a60dc79d4 on refunds-name-an-order@83cecde8685e, paragraph 0: Say which order.
waits: prices-in-cents@404333dfae74
head: 7
```

With `--json`, the answer is `boom-acts/1`. `acts` and `waits` are empty
where there is none:

```json
{
  "format": "boom-acts/1",
  "origin": "elaboration:boom/the-round",
  "correlation": null,
  "after": 9,
  "head": 19,
  "stopped": null,
  "acts": [{
    "act": "sent_back", "entry": 16, "person": "ada", "at": 1765184400, "reason": null,
    "versions": ["boom-end-to-end@a541548cc582"],
    "notes": [{"note": "1a2b3c4d5e6f", "claim": "boom-end-to-end", "version": "a541548cc582",
               "correlation": null, "paragraph": 2, "selected": null, "words": "Name the claim."}]
  }],
  "waits": ["money-has-currency@0c9d8e7f6a5b"]
}
```

## `boom withdraw`

```text
boom withdraw <name>@<version>... --reason <text> (--provenance <text> | --person <name>)
```

The author of a proposed version withdraws it, with a reason and no
key: an agent the versions that an agent proposed, with
`--provenance`, and a person the versions that the person proposed,
with `--person`, since no key signs a withdrawal. A withdrawn version is
closed. No one accepts or rejects it, and it leaves each list of what
waits.
`boom search --proposed` lists the versions that wait, each with its
author and its age.

```console
$ boom withdraw cash-only@5c6d7e8f9a0b --reason "a duplicate" --provenance run-2
cash-only@5c6d7e8f9a0b is withdrawn
withdrawn by its author: a duplicate, by entry 15
```

## `boom deprecate`

```text
boom deprecate <name>@<version>... --reason <text> [--key <key>]
```

A person takes one or more accepted claims out of force, with nothing in
their place. The claims are of any kind, and the reason is one line for all
of them. The person's security key signs one time, and every claim leaves
force or none does. Where one version is not the accepted one of its claim,
Boom names it, asks for no key and appends nothing. With no `--key`, it
signs with the key of Boom's settings. No agent runs it.

Each version is then `deprecated`. Its claim has no accepted version and
binds nothing, so `boom rules`, `boom query`, `boom search` and the start of
a session leave it out. `boom show` still gives it, with who took it out of
force, when and why. The name comes back only as a first version.

Before the key signs, Boom gives each claim with its statement, the reason,
and each version, accepted or waiting, that still names the claim, such as a
narrative that includes it. Those stay as they are, and their link to the
claim is out of date. A context goes only with each accepted relationship
and each accepted term that names it: name them in the same command.

```console
$ boom deprecate cash-only@5c6d7e8f9a0b --reason "The shop takes cards now."
This act takes 1 claim out of force, with nothing in its place:
  invariant cash-only@5c6d7e8f9a0b
    The shop takes cash only.
    still there: narrative how-a-buyer-pays@0c9d8e7f6a5b, accepted, includes it
Why: The shop takes cards now.
cash-only@5c6d7e8f9a0b is deprecated
  still there: narrative how-a-buyer-pays@0c9d8e7f6a5b, accepted, includes it
deprecated by ada: The shop takes cards now., by entry 16
```

With `--json`, the answer is `boom-deprecate/1`: `deprecated`, each version
with its `kind`, its `status` and `named_by`, then `by`, `reason` and
`entry`.

## `boom supersede`

```text
boom supersede <name> <new-name> [<statement>] [--kind <kind>] [--body <file>]
               --reason <text> [--answers <note>=<words>]...
               [--intent <intent>... | --no-intent]
               (--provenance <text> | --key <key>)
```

Proposes one version that supersedes the accepted version of `<name>`:
an agent's with `--provenance`, or a person's with `--key`. Only an
invariant, a decision or an assumption supersedes, or is superseded.
The version names `<name>@<version>` and the reason, of one line, in
its content, so the person signs them with the rest. It only waits:
`<name>` stays accepted until a person accepts the version. Boom refuses
a `<name>` with no accepted version, and a `<new-name>` that is
`<name>`, which a new version amends with `boom propose --amends`.
`--reason` is required. To supersede several claims with one version, run
[`boom propose`](#boom-propose) with `--supersedes`.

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
  that it copies. Boom reads new words as `boom propose` does, and not
  the words that it copies. Boom refuses a claim of another kind, and a `--kind`
  of another kind.

A version of an accepted claim answers each open note of that claim, as
a version that `boom propose` proposes does. `--answers <note>=<words>`
gives the answer to one note, in one line, any number of times. Boom
refuses a version that leaves a note of `<new-name>` open, names each
open note, and appends nothing.

```console
$ boom supersede tests-as-units-too tests-as-units \
    --answers "3c4d5e6f7a8b=It says units now." \
    --reason "a duplicate" --provenance run-2
```

```console
$ boom supersede billing-owns-invoices invoice-writers \
    "Only billing and refunds write invoices." \
    --reason "Refunds issue their own credit notes." --provenance run-2
invariant invoice-writers@6f5583f4232b is proposed, by entry 4
it binds shop
it serves no intent: it is a first version, and the proposal names none; --intent names one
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
  "intents": [],
  "intents_from": null,
  "intents_left": [],
  "serves": ["it serves no intent: it is a first version, and the proposal names none; --intent names one"],
  "supersedes": "billing-owns-invoices",
  "supersedes_version": "8b4f037293f0",
  "reason": "Refunds issue their own credit notes.",
  "accept": "boom accept invoice-writers@6f5583f4232b --key <key>",
  "plan_words": [],
  "advice": []
}
```

The person's accept takes the claim out of force. Before the key signs,
`boom accept` lists each claim that each version supersedes, with its
reason. Once the
accept counts, that version is `superseded` and its claim has no
accepted version, so `boom query`, `boom search` and the hooks no longer
give it. The log keeps each entry. Boom refuses the accept where that
version is no longer the accepted one, or where the accept also names a
version of that claim. `boom show <name>` gives the versions that
supersede a claim under `superseded_by`, and
`boom show <name>@<version>` gives each claim that the version supersedes
under `supersedes`, with its statement and its reason. A link to a claim
that left force is out of date, and boom names the version that
superseded the claim.

```console
$ boom accept invoice-writers@6f5583f4232b --key ~/.ssh/id_ed25519_sk
This accept takes 1 version in one entry:
  invariant invoice-writers@6f5583f4232b, which supersedes 1 claim:
    invariant billing-owns-invoices@8b4f037293f0: Refunds issue their own credit notes.
invoice-writers@6f5583f4232b is accepted, accepted by ada, by entry 5, and it superseded billing-owns-invoices@8b4f037293f0
```

## `boom note`

```text
boom note <name>@<version> --paragraph <n> [--selected <words>] <words>
          [--person <name>]
```

A person writes a note on one paragraph of a version of any claim: an
invariant, a decision, an assumption, a term, a context, a relationship,
a narrative or an outline. Paragraph 0 is the statement. The paragraphs of the body
have the numbers that `boom show <name>@<version> --paragraphs` gives
them, from 1. A version of any status takes a note.

The note is an entry with the person's name and no key, so it asks for no
touch. `--person` names the person. With no `--person`, it is the one
person that the store registers. Boom refuses to guess between more.
`boom note` takes no `--key`. One touch of the person's key signs the
accept, the send back or the drop that ends the round.

`--selected` gives the words of the paragraph that the note is about, as
the paragraph writes them. Boom keeps them with the whole words of the
paragraph before and after them, up to 32 characters each, so that a
reader finds them again. Boom refuses words that the paragraph does not
hold, or holds more than one time: select more words.

A note stays open until a later version of its claim answers it, with
`--answers <note>=<words>` of `boom propose` or `boom supersede`.

```console
$ boom show status-read-from-events@febbd1c3e80e --paragraphs
¶0 statement: A record never holds its status.
$ boom note status-read-from-events@febbd1c3e80e --paragraph 0 \
    --selected "its status" "Say which record."
note 6a7b8c9d0e1f on paragraph 0 of status-read-from-events@febbd1c3e80e, by ada, by entry 12
  selected: A record never holds [its status].
It stays open until a version of the claim answers it.
```

With `--json`, the answer is `boom-note/2`:

```json
{
  "format": "boom-note/2",
  "note": "6a7b8c9d0e1f",
  "claim": "status-read-from-events",
  "version": "febbd1c3e80e",
  "paragraph": 0,
  "fingerprint": "0b1c2d3e4f5a",
  "selected": {"words": "its status", "before": "A record never holds ", "after": "."},
  "person": "ada",
  "words": "Say which record.",
  "entry": 12
}
```

## `boom send`

```text
boom send [--person <name>]
```

A person sends every note of theirs not yet sent in one act: an entry
with the person's name and no key, which names each note and changes no
claim. A note is not yet sent while it is open, no send or send back
names it, and the version that it is on is not proposed, so no round
waits on it. A note on an accepted, rejected or withdrawn version can
be sent, and a note on a version that waits goes with the round's send
back. With one person registered, the send is that person's; otherwise
`--person` names the person, since no key signs a send, and `boom send`
takes no `--key`. Where no note waits to be sent, Boom appends nothing.
Send in the bar of `boom page` writes the same act.

```console
$ boom send
The send of ada takes 2 notes, by entry 21:
  6a7b8c9d0e1f status-read-from-events@febbd1c3e80e paragraph 0: Say which record.
    selected: A record never holds [its status].
  2b3c4d5e6f7a boom-end-to-end@a541548cc582 paragraph 3: Say what a drive is.
```

With `--json`, the answer is `boom-send/1`. `sent` is null where Boom
appended nothing:

```json
{
  "format": "boom-send/1",
  "person": "ada",
  "sent": 21,
  "notes": [
    {"note": "6a7b8c9d0e1f", "claim": "status-read-from-events", "version": "febbd1c3e80e",
     "paragraph": 0,
     "selected": {"words": "its status", "before": "A record never holds ", "after": "."},
     "words": "Say which record.", "person": "ada", "elaboration": null,
     "correlation": null},
    {"note": "2b3c4d5e6f7a", "claim": "boom-end-to-end", "version": "a541548cc582",
     "paragraph": 3, "selected": null, "words": "Say what a drive is.", "person": "ada",
     "elaboration": {"repository": "boom", "name": "notes-reach-the-work",
                     "reference": "elaboration:boom/notes-reach-the-work"},
     "correlation": null}
  ]
}
```

## `boom sends`

```text
boom sends [--after <entry>]
```

A reader, such as the tool that runs the work, reads the sends after its
own position, the number of the last entry that it read: 0 by default,
for every send. Boom gives each send after it, the oldest first, with
the notes that it sent as `boom send` gives them, and `head`, the log's
last settled entry, as `boom acts` gives it. A send after `head` comes
once it is settled. The reader saves `head` as its next position, in its own
storage. Boom keeps nothing of any reader and writes nothing. A send
that counts for nothing is not given, and a position after the log's
last entry is refused.

```console
$ boom sends --after 20
entry 21: ada sent 2 notes at 2025-12-08 09:00 UTC
  6a7b8c9d0e1f status-read-from-events@febbd1c3e80e paragraph 0: Say which record.
    selected: A record never holds [its status].
  2b3c4d5e6f7a boom-end-to-end@a541548cc582 paragraph 3: Say what a drive is.
head: 23
```

With `--json`, the answer is `boom-sends/1`:

```json
{
  "format": "boom-sends/1",
  "after": 20,
  "head": 23,
  "sends": [
    {"entry": 21, "person": "ada", "at": 1765184400,
     "notes": [{"note": "6a7b8c9d0e1f", "claim": "status-read-from-events", "...": "..."},
               {"note": "2b3c4d5e6f7a", "claim": "boom-end-to-end", "...": "..."}]}
  ]
}
```

## `boom key add`

```text
boom key add <person> <public-key-file> [--key <key>]
```

A person holds one key or more: the key of their registration and each
key that an owner adds to them. An owner adds a key to a registered
person with this act, signed by the owner's key: the key of `--key`,
else the key of Boom's settings. Boom adds only a security key or a
passkey's key, of the types `sk-ssh-ed25519@openssh.com` and
`sk-ecdsa-sha2-nistp256@openssh.com`. It refuses a key that another
person holds, and a key that an owner removed from any person: Boom
never registers or adds a removed key again. An add of a key that the
person holds appends nothing and answers as the first did. From the
entry that adds it, Boom takes the person's act signed by either key.

A key is named by its fingerprint, `SHA256:<base64>`, as
`ssh-keygen -l` gives it.

```console
$ boom key add bo bo-passkey.pub
bo holds the key SHA256:Vb2Nc8Kq5Zr1Lm7Yt4Xs9Pw3Hd6Jf0Ga2Ue8Ri5To1E, added by entry 14
```

With `--json`, the answer is `boom-key/1`:

```json
{
  "format": "boom-key/1",
  "store": "/home/ada/.local/share/boom",
  "person": "bo",
  "act": "added",
  "key": "sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFkat3...",
  "fingerprint": "SHA256:Vb2Nc8Kq5Zr1Lm7Yt4Xs9Pw3Hd6Jf0Ga2Ue8Ri5To1E",
  "entry": 14
}
```

## `boom key remove`

```text
boom key remove <person> <key> [--key <key>]
```

An owner removes a person's key with this act, signed by the owner's
key, as `boom key add` signs. `<key>` is the key's public key file, or
its fingerprint, which `boom key show` gives. Boom refuses to remove a
person's last key, so a person holds one key at least. From the entry
that removes it, the key signs nothing for the person; each act that it
signed before stands. A removal of a key removed from that person
already appends nothing and answers as the first did.

```console
$ boom key remove bo SHA256:3hVq9Ld0n2mWb8yKc5TfR1pZx7GjU4sEaN6oQwHiYrM
bo no longer holds the key SHA256:3hVq9Ld0n2mWb8yKc5TfR1pZx7GjU4sEaN6oQwHiYrM, removed by entry 15
```

With `--json`, the answer is `boom-key/1`, its `act` `removed`:

```json
{
  "format": "boom-key/1",
  "store": "/home/ada/.local/share/boom",
  "person": "bo",
  "act": "removed",
  "key": "sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIIqKFKLW...",
  "fingerprint": "SHA256:3hVq9Ld0n2mWb8yKc5TfR1pZx7GjU4sEaN6oQwHiYrM",
  "entry": 15
}
```

## `boom key show`

```text
boom key show [<person>]
```

Gives each person that the store registers, or the one named, whether
they are an owner, and each key that they hold or held: its type, its
fingerprint, the entry that registered or added it, and the entry that
removed it. It appends nothing.

```console
$ boom key show
ada, an owner
  sk-ssh-ed25519@openssh.com SHA256:Ka9Pz3Wn6Rt0Yv2Bq8Lm5Hx1Cs7Df4Gj6Ue0Ni3Oy9Q, registered by entry 1
bo
  sk-ssh-ed25519@openssh.com SHA256:3hVq9Ld0n2mWb8yKc5TfR1pZx7GjU4sEaN6oQwHiYrM, registered by entry 2, removed by entry 15
  sk-ecdsa-sha2-nistp256@openssh.com SHA256:Vb2Nc8Kq5Zr1Lm7Yt4Xs9Pw3Hd6Jf0Ga2Ue8Ri5To1E, added by entry 14
```

With `--json`, the answer is `boom-keys/1`:

```json
{
  "format": "boom-keys/1",
  "persons": [
    {"person": "ada", "owner": true,
     "keys": [{"key": "sk-ssh-ed25519@openssh.com AAAA...", "type": "sk-ssh-ed25519@openssh.com",
               "fingerprint": "SHA256:Ka9Pz3Wn6Rt0Yv2Bq8Lm5Hx1Cs7Df4Gj6Ue0Ni3Oy9Q", "added_in": 1, "removed_in": null}]},
    {"person": "bo", "owner": false,
     "keys": [{"key": "sk-ssh-ed25519@openssh.com AAAA...", "type": "sk-ssh-ed25519@openssh.com",
               "fingerprint": "SHA256:3hVq9Ld0n2mWb8yKc5TfR1pZx7GjU4sEaN6oQwHiYrM", "added_in": 2, "removed_in": 15},
              {"key": "sk-ecdsa-sha2-nistp256@openssh.com AAAA...", "type": "sk-ecdsa-sha2-nistp256@openssh.com",
               "fingerprint": "SHA256:Vb2Nc8Kq5Zr1Lm7Yt4Xs9Pw3Hd6Jf0Ga2Ue8Ri5To1E", "added_in": 14, "removed_in": null}]}
  ]
}
```

## `boom intent propose`

```text
boom intent propose <name> <subject> [--amends <version>] [--body <file>]
                    (--provenance <text> | --key <key>)
```

An intent is a record of Boom's own, apart from the claims: a name for
life, kebab case, of a name space of its own, and versions, each a
subject of one line and a body that Boom keeps by its fingerprint. Its
version is the fingerprint of its name, its base, its subject, its body
and the version it was split from. An agent proposes a version with its
`--provenance` and no key, and it waits on a person's answer; an agent's
first version makes the intent `proposed`. A person proposes one with
`--key`, and their version is their accept: it is the intent's words, and a
`proposed` intent is `in_progress`. A new version names with `--amends`
the intent's newest version, and replaces a version that waits, which is
`superseded`. Boom refuses a version that amends another, a first
version of a name that an intent holds, and a version of an intent that
is `rejected` or `split`. The same version again appends nothing.

```console
$ boom intent propose checkout-in-under-a-minute "Users complete checkout in under a minute." --provenance run-1
intent_proposed checkout-in-under-a-minute@7c41d0e2a9b3: the version is proposed and the intent is proposed, by entry 4
a person accepts with: boom intent accept checkout-in-under-a-minute@7c41d0e2a9b3 --key <key>
```

With `--json`, the answer is `boom-intent-act/1`, as each act on an
intent answers:

```json
{
  "format": "boom-intent-act/1",
  "store": "/home/ada/.local/share/boom",
  "act": "intent_proposed",
  "entry": 4,
  "intent": "checkout-in-under-a-minute",
  "version": "7c41d0e2a9b3",
  "status": "proposed",
  "state": "proposed",
  "accept": "boom intent accept checkout-in-under-a-minute@7c41d0e2a9b3 --key <key>"
}
```

`boom propose` and `boom supersede` take `--intent <name>` or
`--intent <name>@<version>`, any number of times: the intent versions
that the claim came from. A name stores the intent's words, or its
newest version where none is accepted. A version that names its
intents is a `v5.Proposed`, and `boom show <name>@<version>` gives each
intent with its subject and its state now.

A next version that names no intent serves those of the version that it
amends, each at its newest version. An intent that a person ended, such
as a done or a canceled one, is not carried over. `--no-intent` proposes
a version that serves none. The answer says which intents the version
serves and where they came from, or that it serves none:

```console
$ boom propose invariant each-order-ships-in-a-day "Each order ships within a day, weekends too." \
    --amends 2b7e90c4d1f5 --provenance run-3
invariant each-order-ships-in-a-day@9d3c51a7e048 is proposed, by entry 9
it binds shop
intent: orders-ship-in-a-day@51f7d3e8a2c6, carried over from each-order-ships-in-a-day@2b7e90c4d1f5, which serves orders-ship-in-a-day@0c96b2f1d7e4
a person accepts it with: boom accept each-order-ships-in-a-day@9d3c51a7e048 --key <key>
```

With `--json`, `serves` gives the same lines and `intents` the intent
versions. `intents_from` is `proposal`, `base` for the version that it
amends, or null for a first version that names none, and `intents_left`
gives each intent that was not carried over, with its state.

## `boom intent accept`

```text
boom intent accept <name>[@<version>] [--key <key>]
```

A person accepts a version of an intent that waits, signed with their
key: the key of `--key`, else the key of Boom's settings. A person
answers an intent's version with the words that answer a version of a
claim: accept, reject or split. Boom writes the answer as a
`v7.IntentAnswered` event, whose `answer` is `accept`, `reject` or
`split`, and reads no `v6.IntentAnswered`, whose answer is `yes`,
`drop` or `split`. The
version is `accepted` and the intent's words, and a `proposed` intent is
`in_progress`. `<name>` alone names the version that waits. Boom refuses
an answer to a version that does not wait, naming its status. The same
answer of the same person again appends nothing and answers as the first
did.

Before the key signs, Boom gives the words that the person signs, on
standard error: the version's subject and its body, and for a split the
two subjects. A control character shows as its escape, `\u{1b}`. This
holds for each act on an intent.

A person acts on what they had read. In a drive of the cloud, an act on a
version that the cloud does not hold waits 5 seconds at most for its push,
then exits 2 with `This proposal is not in the cloud yet.` So do
`boom accept`, `boom reject` and `boom note`. A mark done, a reopen or a
cancel is refused where another person moved the intent since.

```console
$ boom intent accept checkout-in-under-a-minute
intent_answered checkout-in-under-a-minute@7c41d0e2a9b3: the version is accepted and the intent is in progress, by entry 6
```

With `--json`, the answer is `boom-intent-act/1`, its `act`
`intent_answered`, its `status` `accepted`, its `state` `in_progress`
and its `accept` null.

## `boom intent reject`

```text
boom intent reject <name>[@<version>] [--key <key>]
```

A person rejects a version of an intent that waits, signed with their
key. The version is `rejected`, and an intent with no accepted version
is `rejected`; an intent in progress keeps its words.

```console
$ boom intent reject orders-ship-in-a-day
intent_answered orders-ship-in-a-day@3b8e1f0c6a27: the version is rejected and the intent is in progress, by entry 8
```

With `--json`, the answer is `boom-intent-act/1`.

## `boom intent split`

```text
boom intent split <name>@<version> --into <name>=<subject> --into <name>=<subject> [--key <key>]
```

A person splits the version that waits of a `proposed` intent into two
intents, in one answer signed with their key. The version is `rejected`
and the intent `split`; each of the two is a first version with no body
that names the version it was split from, and waits on an accept, a
reject or a split, from any person, the one who split too. Boom reads each
`--into` at its first `=`, and refuses a split of an intent that is not
`proposed`, `--into` given other than two times, two of one name, and a
name that an intent holds. The same split again appends nothing, and
another split of a version that one answered is refused.

```console
$ boom intent split checkout-in-under-a-minute@7c41d0e2a9b3 \
    --into "card-checkout-in-under-a-minute=A card payment completes checkout in under a minute." \
    --into "wallet-checkout-in-under-a-minute=A wallet payment completes checkout in under a minute."
intent_answered checkout-in-under-a-minute@7c41d0e2a9b3: the version is rejected and the intent is split, by entry 6
card-checkout-in-under-a-minute@3e8a1f5c7d20 is proposed, split from checkout-in-under-a-minute@7c41d0e2a9b3: A card payment completes checkout in under a minute.
wallet-checkout-in-under-a-minute@9b6d2c4e1a73 is proposed, split from checkout-in-under-a-minute@7c41d0e2a9b3: A wallet payment completes checkout in under a minute.
```

With `--json`, the answer is `boom-intent-act/1`.

## `boom intent done`

```text
boom intent done <name>[@<version>] [--key <key>]
```

A person marks an intent `in_progress` done, signed with their key,
naming its words, the version that they read: `<name>` alone names
them. Boom refuses an intent in another state, naming it, and a version
that is not the intent's words, naming its words. The same mark done of
the same person again appends nothing.

```console
$ boom intent done orders-ship-in-a-day
intent_marked_done orders-ship-in-a-day@51f7d3e8a2c6: the version is accepted and the intent is done, by entry 9
```

With `--json`, the answer is `boom-intent-act/1`.

## `boom intent reopen`

```text
boom intent reopen <name>[@<version>] [--key <key>]
```

A person reopens a `done` intent, signed with their key, naming its
words: it is `in_progress` again. Boom refuses an intent that is not
done.

```console
$ boom intent reopen orders-ship-in-a-day
intent_reopened orders-ship-in-a-day@51f7d3e8a2c6: the version is accepted and the intent is in progress, by entry 10
```

With `--json`, the answer is `boom-intent-act/1`.

## `boom intent cancel`

```text
boom intent cancel <name>[@<version>] [--key <key>]
```

A person cancels an intent `in_progress`, signed with their key, naming
its words. Boom refuses an intent in another state.

```console
$ boom intent cancel gift-wrap-at-checkout
intent_canceled gift-wrap-at-checkout@a541548cc582: the version is accepted and the intent is canceled, by entry 12
```

With `--json`, the answer is `boom-intent-act/1`.

## `boom intents`

```text
boom intents [--state <state>]...
```

Lists the intents apart from the claims, in the order of their first
versions, each with its state, its words, the version that waits, the
version it was split from and its claims: each claim version that names
a version of it, with its kind, its status and the intent version that
it names. `--state` keeps only the intents in the states it names,
`proposed`, `in_progress`, `done`, `canceled`, `rejected` or `split`. It
writes nothing.

```console
$ boom intents
orders-ship-in-a-day, done
  words: 51f7d3e8a2c6: Each order ships within a day.
  claim: invariant each-paid-order-ships-in-a-day@6d2a9c41e7b5, proposed, from orders-ship-in-a-day@51f7d3e8a2c6
returns-within-a-month, proposed
  waits: e4a09b6c3f18: A buyer returns an order within a month.
```

With `--json`, the answer is `boom-intents/1`:

```json
{
  "format": "boom-intents/1",
  "store": "/home/ada/.local/share/boom",
  "stopped": null,
  "intents": [
    {"name": "orders-ship-in-a-day", "state": "done",
     "words": {"version": "51f7d3e8a2c6", "subject": "Each order ships within a day."},
     "waiting": null, "split_from": null,
     "claims": [{"claim": "each-paid-order-ships-in-a-day", "kind": "invariant",
                 "version": "6d2a9c41e7b5", "status": "proposed",
                 "intent_version": "51f7d3e8a2c6"}]}
  ]
}
```

## `boom intent show`

```text
boom intent show <name>
```

Gives one intent as `boom intents` lists it, with each of its versions,
its base, subject, body, the version it was split from, proposer, entry,
status and answer, and each act on it, as `boom intent acts` gives it.
Boom refuses a name that no intent holds. With `--json`, the answer is
`boom-intent/1`, with `state`, `versions`, `acts`, `claims` and
`stopped`.

```console
$ boom intent show checkout-in-under-a-minute
checkout-in-under-a-minute, in progress
  words: 7c41d0e2a9b3: Users complete checkout in under a minute.
version 7c41d0e2a9b3 accepted, proposed in entry 4; ada answered accept in entry 6
  Users complete checkout in under a minute.
entry 4: intent_proposed checkout-in-under-a-minute@7c41d0e2a9b3 by an agent (run-1)
entry 6: intent_answered checkout-in-under-a-minute@7c41d0e2a9b3 accept by ada
```

## `boom intent acts`

```text
boom intent acts [--after <entry>]
```

A reader, such as the tool that runs the work, reads the acts on an
intent after its own position, the number of the last entry that it
read: 0 by default, for every act. Boom gives each counted act after it,
the oldest first, with its entry, its act, its person or its agent's
provenance, its time, the intent version that it names, its answer and
the versions a split makes, and `head`, the log's last settled entry, as
`boom acts` gives it, which the reader saves as its next position. Boom keeps nothing of any reader and
writes nothing. A position after the log's last entry is refused.

```console
$ boom intent acts --after 6
entry 9: intent_marked_done orders-ship-in-a-day@51f7d3e8a2c6 by ada
head: 10
```

With `--json`, the answer is `boom-intent-acts/1`:

```json
{
  "format": "boom-intent-acts/1",
  "after": 6,
  "head": 10,
  "acts": [
    {"entry": 9, "act": "intent_marked_done", "person": "ada", "provenance": null,
     "at": 1765184400, "intent": "orders-ship-in-a-day", "version": "51f7d3e8a2c6",
     "answer": null, "into": []}
  ]
}
```

## `boom show`

```text
boom show <name> | <name>@<version> | <number> [--paragraphs] [--repository <name>]
```

Gives a claim, its accepted version and its versions by base, or one
version with its statement, its body, its edges, its paragraphs and the
notes on it. Each note gives its claim, its paragraph, its selected
words, its person, its words, and `open` or the version that answers
it. `--paragraphs` gives one line for each paragraph of one version,
`<name>@<version>`: its number, its kind and its words, the statement
first as paragraph 0.

```console
$ boom show one-way@4d5e6f7a8b9c --paragraphs
¶0 statement: The shop takes one way.
¶1 heading: Context
¶2 text: The shop needs one way.
```

With `--json`, the answer is `boom-show/4`. A version gives
`paragraphs`, each with its `number`, `fingerprint`, `kind` and
`words`, `notes`, each with its `claim` and its `selected` words, or
null, and `supersedes`, a list of the claims that it supersedes, each
with its `claim`, `version`, `statement` and `reason`. Each link to a
claim gives `accepted`, `out_of_date` and `superseded_by`, the version
that took the claim out of force, or null. Each answer gives `stopped`.

Each version of a context gives its two tiers in lines, `testing tier:
critical` and `planning tier: the policy file's`. With `--json`, it
gives `testing_tier` and `planning_tier`, null where the version does
not give the tier.

## `boom query`

```text
boom query [<path>|<part>|<name>]... [--status <status>] [--kind <kind>]
boom query --correlation <id> [--after <entry>]
```

Lists the records that apply to a file or a directory, through the
contexts homed there; to a context; or by name. With nothing named, it
lists every standing claim. `--status proposed` lists what waits on a
person.

Each context comes with its two tiers, with its body, which says what it
offers its neighbours and what it leaves to them, and with its language,
the accepted terms that bind it. In JSON, they are the context's
`testing_tier` and `planning_tier`, null where the context does not give
the tier, `body_text` and `language`, each term with its `name`,
`version` and `statement`:

```text
context checkout@8c1f0e27a4d9: Checkout takes a cart to a placed order.
  testing tier critical, planning tier the policy file's
  It offers its neighbours each placed order.
  language:
    cart: What a person will buy.
    order-placed: A customer has paid for a cart.
```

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

`--correlation` gives each version that carries a correlation id and is not
withdrawn, in the order proposed, and the open notes on the versions of
that id. `--after` gives the versions that a later entry proposed, and
leaves out no note. Boom refuses `--correlation` beside `--elaboration`,
`--repository`, `--path` or `--if-declared`.

```console
$ boom query --correlation 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35
Boom: 3 versions and 1 open note of the correlation id 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35, at entry 6
invariant refund-within-payment@1c678531acaf accepted, proposed in entry 2: A refund never exceeds the payment.
invariant refunds-name-an-order@83cecde8685e proposed, proposed in entry 3: A refund names its order.
invariant prices-in-cents@404333dfae74 proposed, proposed in entry 5: A price is kept in cents.
note ff8a60dc79d4 on paragraph 0 of refunds-name-an-order@83cecde8685e, by ada: Say which order.
  correlation: 5e0c3b1f9a2d47c8b6e1d0a4f7c92b35
  open
```

With `--after 4 --json`, `versions` gives the last of the three alone:

```json
{
  "format": "boom-query/3",
  "repository": null,
  "correlation": "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35",
  "after": 4,
  "head": {"number": 6, "hash": "17f67e97f7217948a4750d27e0b1daae56efb46e76252b0d0536a18aac347a63"},
  "stopped": null,
  "claims": [],
  "versions": [{
    "name": "prices-in-cents", "version": "404333dfae74", "kind": "invariant",
    "statement": "A price is kept in cents.", "status": "proposed", "entry": 5
  }],
  "notes": [{
    "note": "ff8a60dc79d4", "claim": "refunds-name-an-order", "version": "83cecde8685e",
    "paragraph": 0, "fingerprint": "9e287d9b062c", "selected": null, "person": "ada",
    "words": "Say which order.", "at": 1763424000, "entry": 6, "elaboration": null,
    "correlation": "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35", "status": "open", "answer": null
  }]
}
```

## `boom rules`

```text
boom rules [--repository <name>]
```

Prints each accepted rule that binds a repository, one line each, with
its name and what it says, as a text to start an agent with. Three fixed
lines come first. The rules of the whole system follow, then those of
the repository, then the invariants of each of its contexts, then the
decisions and the assumptions by name. It cuts nothing. The line of the
repository gives how many rules it has, how many the whole system has
and how many its contexts have, where they have one. A rule of two
contexts comes under both, and counts one time. The text stays the same
until a claim that it gives changes, and that line names the entry of
the log that last changed it. With no `--repository`, it answers for the
repository of the working folder.

```console
$ boom rules --repository shop
These are the accepted rules that bind work in this repository. You hold them all from here on.
A line is a rule's name and what it says. Before you rely on a rule or cite it, read it whole with `boom show <name>`: it gives the version, what breaks the rule and what does not.
A rule that you break or leave out is named, with why.

The rules of the whole system:
money-has-currency: Every amount names its currency.

The rules of shop, 1, beside the 1 of the whole system above and the 1 of its contexts below, at entry 31 of the log:
refund-within-payment: A refund never exceeds its payment.

The rules of the context shop-billing:
invoices-final: An issued invoice is never edited; a correction is a credit note.

The decisions, by name:
amounts-in-cents
```

With `--json`, the answer is `boom-rules/1`. It gives `repository`,
`entry`, `system`, `rules`, `contexts`, `decisions` and `assumptions`, in
the order of the text, and `stopped`. A rule has its `name`, its `kind` and its
`statement`, a context its `name` and its `rules`, and the last two hold
names.

What starts an agent can ask for less, with one JSON object on standard
input. `of` is `repository` or `work`, and `kinds` holds one or more of
`invariant`, `term`, `decision` and `assumption`. Boom refuses any other
word, and names those that it takes. With `repository`, the answer is the
text above, of those kinds alone, and a fourth line names them:

```console
$ echo '{"entry": {"of": "repository", "kinds": ["invariant"]}}' | boom rules
```

With `work`, the answer is each rule that `rules` names, whole, with its
version, its scenarios and its body, of those kinds. It needs no
repository. The first line of a rule that is superseded or withdrawn says
so, and names the version that is accepted. A rule of another kind comes
last, by its name alone. With `--json`, the answer is `boom-work-rules/1`.

```console
$ echo '{"entry": {"of": "work", "kinds": ["invariant"]}, "rules": ["refund-within-payment@5e8c210"]}' | boom rules
```

## `boom outline`

```text
boom outline [--repository <name>]
```

Prints what an agent reads before it writes a page of the design book: the
headings of the repository's template, each with what belongs under it, the
accepted pages of the repository there, and its sections. It marks each
heading with no accepted page, and each section that no page has as a
heading of the same words. The instructions come first: Boom's own, then
those of the outline, the template and the repository. With no
`--repository`, it answers for the whole system. Where the store has no
outline, it gives Boom's own template.

Boom's own instructions are these, in every store:

> Write for a reader who opens the book at your page.
> In the first two sentences, say what the thing is and what it does for them.
> Before you write a new page, look for the page that has the subject already, and amend that one.
> Put the page under the heading whose description fits it.
> Cover a section with a Markdown heading of the same words.
> Show a design with a diagram, and a setting or a command with a real example.
> The skill writing-narratives says the rest.

```console
$ boom outline --repository till
```

With `--json`, the answer is `boom-outline/1`:

```json
{
  "format": "boom-outline/1",
  "outline": "the-design-book@83cecde8685e",
  "level": { "repository": "till" },
  "template": "command-line",
  "instructions": ["…", "Name each price.", "Show each command with what it prints.", "Show the till."],
  "headings": [
    {
      "title": "Commands",
      "description": "What a person types",
      "sections": [
        { "title": "Every command", "covered": true },
        { "title": "When it says no", "covered": false }
      ],
      "pages": ["selling-a-thing@5e8c2107b1d4"]
    }
  ],
  "stopped": null
}
```

## `boom status`

```text
boom status [--drive <id>]
```

Says whether the drive takes entries on this computer, and whether the
computer holds a store of it. It opens no store and writes nothing, so a
program can ask before it starts an agent.

A computer can hold a copy of a drive's log that is only read, while its
rules are signed in another place. A person then writes that place's name,
in one line, into the file `signed-elsewhere/<drive>` of the folder of
boom's stores. While the file stands, `boom` refuses each write to the drive
with `This drive's rules are signed on <place>. Propose it there.` and exits
2, and each read answers as before. Whoever lays the file down first proves
that one `boom propose` for that drive is refused.

With `--json`, the answer is `boom-status/1`:

```json
{
  "format": "boom-status/1",
  "drive": "shop",
  "store_made": true,
  "signed_elsewhere": {
    "state": "stands",
    "place": "the shop's own drive",
    "reason": null,
    "file": "/home/ada/.local/share/boom/signed-elsewhere/shop"
  }
}
```

`state` is `stands`, `absent` where there is no file, or `unreadable`, with
why in `reason`. With an unreadable file, each write exits 3.

## `boom check`

```text
boom check [--base <revision> | <diff>]
boom check --answer <name> holds|violated --reason <text>
```

Reads a change, the working tree against `--base` (`main` when left
out) or a diff file, against the standing claims in the repository's
slice, `.boom/slice.rec`. It prints one line per claim it touched:
`holds`, `violated` or `unclear`, with a few words. A person answers an
unclear claim for this change with `--answer`. [boom check](/check/)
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
who accepts](/roadmap/#open-questions).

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
