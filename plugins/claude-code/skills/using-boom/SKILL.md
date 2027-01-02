---
name: using-boom
description: Read and cite the claims that Boom keeps for a repository, and know which acts are a person's. Use in a repository that Boom serves, when the text of a session's start names `boom rules`, before a design or a change that a rule, a decision or a term can bind, when asked what Boom holds about a subject, or before any `boom` command. Load proposing-claims to propose, writing-decisions to write a rule or a decision, and writing-narratives to explain a design.
---

# Using Boom

Boom keeps a ledger of what a project claims about itself. A claim is an
invariant, a decision, an assumption, a term, a context, a relationship
between two contexts, a narrative or an outline. Each claim has one name
for life and a version for each change of its words. An agent proposes a
version. A person accepts it or rejects it with a security key. Only an
accepted version binds work.

Boom computes each answer from its log. No file of the repository holds
the truth of a claim, and you never edit a view to change a claim.

## What your session already has

A session in a repository that Boom serves starts with a short text from
Boom. It says how many rules bind the repository, of the whole system, of
the repository and of its contexts, and how to read them, and names the
contexts. It gives no rule. The person sees one line, such as
`Boom: 77 claims for boom, at entry 720`.

You hold the rules only where your instructions open them with "These are
the accepted rules that bind work in this repository". Where they do not:

- Before you plan, design or judge work, run `boom rules`, save the text
  to a file, and read the file whole, in parts where your reader has a
  limit. The line of the repository gives the same three numbers, so you
  can check that you read them all. A rule of two contexts comes under
  both, and counts one time.
- Before you build, read each rule that your plan or your brief names,
  with `boom show <name>`.

After a compaction, you no longer hold what you read. Read again, with
`boom show <name>`, each rule that your plan, your brief or your draft
names.

Before your first edit of a file in a context, Boom stops the edit and
gives the rules of that context with their bodies. Read them, then make
the edit again. Boom also stops a write that holds an old word of an
accepted term. Use the term's word, or write `boom: allow <old word>` on
a line that names the old word on purpose.

## How to read the claims

Run each command from the repository. Add `--json` for one JSON object.

| To find | Run |
|---|---|
| Each rule that binds this repository and its contexts, one line each, with the decisions and the assumptions by name | `boom rules` |
| Every claim that stands for this repository, and what each of its contexts is responsible for, offers and leaves, with its language, the terms that bind it | `boom query` |
| The claims for one file, with those of its contexts, and the narrowest term of each word | `boom query --path <repository>:<path>` |
| The claims whose words hold some words | `boom search <words>` |
| The same, in every repository | `boom search --all <words>` |
| The versions that wait, with their author and age | `boom search --proposed --all` |
| A claim in full: its versions, edges and body | `boom show <name>` |
| One version | `boom show <name>@<version>` |
| The claims that rest on a claim | `boom show <name>` (under `source of:`) |
| The relationships of a context, one line each | `boom show <context>` (under `relationships:`) |
| The whole context map: each context and each relationship | Follow "Read the map" in `context-maps.md`, the guide of the skill `proposing-claims` |
| The old words of the accepted terms in files | `boom terms check <file>...` |
| The intents, each with its state and its claims | `boom intents` |
| The intents in progress | `boom intents --state in_progress` |
| One intent, with its versions and its acts | `boom intent show <name>` |
| The log, entry by entry | `boom log` |

`boom search` gives only the claims that stand, in the words that a
person accepted. A proposed version is not in its answer. To see a
proposed version, run `boom show <name>`.

`boom page <name>` serves the page of a narrative on `127.0.0.1` for a
person to read. `boom page` with no name serves the design book. These
pages are for the person. You read a narrative with `boom show`.

Where Boom says that its tables are stale, the store's log holds an entry
that this version of Boom does not read, or whose rule set it does not
know. The claims that you get are those
of the entries before it. Tell the person the entry and its event that
Boom named, and that a newer Boom reads it. Stop your writes to Boom until
then: Boom refuses each one. Do not run a refused write again.

Read before you design. Before you write a design, a change or a
claim, run `boom search` for its subject in the repository and in
`--all`. A rule that you do not read still binds the work.

## Intents

An intent is the state of the world that the drive works towards, such
as `orders-ship-in-a-day`. Boom keeps each intent apart from the claims,
with a name of its own for life and a version for each change of its
words. An intent is `proposed`, `in_progress`, `done` or `canceled`, or
`rejected` or `split` where a person's answer ends it. Only a person's
act moves an intent.

You propose a version of an intent with its provenance:
`boom intent propose <name> "<subject>" --provenance <run>`, and
`--amends <version>` for a new version of its newest version. It waits
on a person's answer. A claim that serves an intent names the intent
version with `--intent <name>`, as `boom-intent-act/1` and
`boom intents` give it.

## How to cite a claim

Cite a claim by its name, or by `<name>@<version>` where the version
matters: `status-read-from-events@97d0559deafa`. Run `boom show` on each
name before you cite it. Never cite a claim by a number, a rule id, a
URL or a file path. A source that is not in Boom waits until someone
imports it.

A design or a commit that relies on a rule cites the rule. A design that
departs from a rule names the rule and says why.

## The acts that are a person's

You never run these. Each one is a person's act, signed with a key or
written in the person's name:

- `boom accept`: a person accepts versions, a narrative with its
  claims, a cause with its revision, or each batch that waits.
- `boom reject`: a person rejects one or more versions, with why.
- `boom reject --send-back` and `boom reject --drop`: a person ends a
  round on a batch. A send back names each open note of the versions
  it rejects. A drop names no note.
- `boom deprecate`: a person takes accepted claims out of force, with why
  and with nothing in their place. Tell the person which claim ought to
  leave, and why.
- `boom note`: a person writes a note on one paragraph of a version of
  any claim, its statement or a paragraph of its body, and may give the
  words that the note is about with `--selected`. No key signs a note:
  it is an entry in the person's name. You never write a person's note,
  though it takes no key.
- `boom send`, and Send in the bar of `boom page`: a person sends every
  note of theirs not yet sent, once they finish reading, in one entry in
  their name with no key. You never send a person's notes, though no
  key signs a send.
- `boom init`, `boom register`, `boom repo add` and `boom repo set`:
  an owner sets up the store, its persons and its repositories. Never
  offer `boom init` for a drive that an account holds: its Boom comes
  from the cloud by itself, and a command that says it is still arriving
  is one to run again.
- `boom key add` and `boom key remove`: an owner adds a key to a
  person, such as the key of their passkey, or removes one, signed with
  the owner's key. You never add or remove a person's key.
- `boom intent accept`, `boom intent reject` and `boom intent split`:
  a person answers a version of an intent that waits, signed with their
  key. `boom intent done`, `boom intent reopen` and `boom intent
  cancel`: a person marks an intent done, reopens it or cancels it,
  signed with their key. You never answer or move an intent.
- any command with `--key`.

When a version waits on a person, tell the person its name and its
version. When Boom finds no store or no repository, tell the person what
Boom said, and stop. Never make a store or a key yourself.

The tool that runs your work, not you, waits on the person's round with
`boom wait <name>@<version>` or `boom wait --origin <origin>`. Do not run
`boom wait` yourself, and do not poll the log for an accept. When the
person sends your versions back, your next versions answer each note
that the send back names.

The tool that runs the work, not you, reads the notes that a person
sends outside a round with `boom sends --after <entry>`, after its own
position, and saves the log's last settled entry that it gives as its
next position. Do not run `boom sends` to find work. In the same way, it
reads the acts on intents with `boom intent acts --after <entry>`, and
the acts on the versions of an origin with `boom acts --origin <origin>
--after <entry>`. Do not run `boom intent acts` or `boom acts` to find
work.

A note may be on a version of any claim: an invariant, a decision, an
assumption, a term, a context, a relationship, a narrative or an outline.
Read the open notes with `boom show <name>`, or with
`boom query --elaboration <repository>/<name>` for the elaboration that made the versions. Each
note names its claim, its paragraph and the words selected in it, where
the person selected some. Paragraph 0 is the statement.
`boom show <name>@<version> --paragraphs` gives the words of each
paragraph. Your new version of the claim answers each open note on it,
with `--answers <note>=<words>`. Boom refuses a new version that leaves
a note open.

`boom mcp` serves the same commands that you may run, as tools: propose,
show, log, query, rules, search, the imports, intent_propose, intents and
intent_show. It serves no person's act.

## What you may write

You may propose versions. Load the skill `proposing-claims` before you
propose an invariant, a decision, an assumption, a term, a context or a
relationship. Load `writing-decisions` too before you write a rule or a
decision. The guide `context-maps.md` of `proposing-claims` says how to
draw and change a context map.
`proposing-claims` also says whether a finding is a claim at all, or
goes into the change's OpenSpec design. Load it too before you run `boom supersede`. Run it only for a
duplicate, or for a claim that another claim replaces, and never to get
your own change through. When your work breaks an accepted claim, tell
the person.
Load `writing-narratives` before you write a narrative or an outline, or
before you propose many claims for one design.
