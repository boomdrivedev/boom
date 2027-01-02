---
name: proposing-claims
description: Propose a claim to Boom that a person can accept as written. Use before any `boom propose` or the MCP tool `propose`, when deciding whether a finding goes to Boom or to a change's OpenSpec design, when a person makes a ruling about the system, when a design finds a rule, a decision, an assumption, a term, a context or a relationship between two contexts, when a design draws or changes a context map, or when a claim needs a new version. Load writing-decisions too for a rule or a decision. Covers what Boom holds, each kind, contexts and context maps, writing in Plain, what a claim never says, the level a claim binds, its edges, drafts and batches.
---

# Proposing claims

Load `using-boom` first if your session does not have it. A claim says
what the system is and does, and why. A person reads it, and accepts it
or rejects it with a key. Write each claim so that the person can accept
it as it is.

## What Boom holds

Boom holds mostly invariants
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
An invariant is a rule that makes each repository's OpenSpec designs come
out as the person wants. An agent that designs a change reads the
invariants, and its design keeps them. An invariant stays true after the
change that found it is archived.

Boom holds a decision only in two cases:

- The decision binds the whole system or a context. A context can span
  repositories.
- The person wants the decision outside OpenSpec.

What one change builds and decides goes into that change's OpenSpec
design. It never goes into a decision record of its own. A claim that
repeats a requirement of a spec belongs to OpenSpec, even when it reads
as a rule.

One question tests each claim: would an agent that does a different
change in this scope make a mistake without it? When the answer is no,
the finding is not a claim.

The best claim records the lesson of a mistake. A rule gives the mistake
as an example of what breaks it, and a decision names it in its context.

A term and a narrative keep their place. A term goes to Boom where many
changes of its repository use it. A narrative goes to Boom where it
explains a design that guides other work.

A context and a relationship go to Boom too: they are the context map
(below).

These never become a claim, because OpenSpec holds each of them:

- a function, an encoding, a key name or a cache key;
- a test layout;
- the fields of an event, the version number of a store or the columns
  of a table;
- an algorithm;
- the flags and words of a command;
- the name and layout of a file;
- how one change built its feature.

## Before you propose

An invariant is the smallest true thing that explains many cases.

Before you propose one, read the rules around it. Ask what they have in
common, and why each one is there. Write the one sentence from which
they follow.

Then test it. Give the sentence alone to an agent. Does it make the
right call in each old case, and in one that no rule names? If it does
not, the sentence is a slogan. Make it say more.

If the sentence holds, propose it, and retire the rules that follow from
it. Keep an old rule only for what does not follow.

Tell a rule from a choice with one question: would this still have to hold
if the thing were built another way? If not, it is a decision, or a spec
says it. "Each loaf on the shelf is baked that day" holds with any oven and
any baker, so it is a rule. "The bakery bakes a second batch at noon" is one
way to keep it, so it is a decision.

Load the skill `writing-decisions` before you write either. Boom refuses a
decision that lacks a part. It refuses no rule for its length, so the
question is yours to ask.

A good round ends with fewer rules than it began with.

Take these steps for each finding:

1. Decide which of three the finding is: an invariant that guides other
   work in its scope, a decision of the whole system or a context, or a
   decision that the person wants outside OpenSpec (above). A finding
   that is none of the three goes into the change's OpenSpec design. Do
   not propose it. A term, a context, a relationship, an assumption and a
   narrative keep the place that the section above and
   [the kinds](kinds.md) give them.
2. Run `boom search <subject>` and `boom search --all <subject>`. When a
   claim on the subject exists, amend it. Do not propose a second claim.
3. Choose the kind. See [the kinds](kinds.md) for what each kind is for,
   its fields, and examples. For a rule or a decision, load
   `writing-decisions`.
4. Bind the claim wherever its sentence holds (below).
5. Write the statement and the body in Plain (below).
6. Find the claims that it rests on, and where it came from (below).
7. Put it in a batch with the others of its cause (below).

## The kinds, in short

| Kind | It says | Fields |
|---|---|---|
| `invariant` | What holds of the work at every moment | Load `writing-decisions` |
| `decision` | A choice made, and why | Load `writing-decisions` |
| `assumption` | Something taken as true about the world, and not checked | A statement. A body with why it is taken as true |
| `term` | A word and its meaning in the one context that defines it, an aggregate or an event among them, with the old words it replaces | A word as its name, the meaning as its statement, `--context`, `--replaces` |
| `context` | A part of the system with one responsibility and its own words, and the path globs that it owns | A statement of what it is responsible for, a body of what it offers its neighbours and what it leaves to them, and `--path <repository>:<glob>` |
| `relationship` | How two contexts relate, by one of seven patterns, and why | A statement of why, `--pattern`, and `--between` two times, or `--upstream` and `--downstream` with their roles, and `--term <term>=<context>` |
| `narrative` | An explanation of a design in its author's words | Load `writing-narratives` |
| `outline` | The order of the narratives in a view | Load `writing-narratives` |

## A context, a relationship and the map

A context is a part of the system with one responsibility and its own
words. A relationship says how two contexts relate. Together they are the
context map, which design work draws and changes
(`design-work-draws-and-revises-the-context-map`).

Before you propose a context or a relationship, or a new version of one,
read [the guide to contexts and context maps](context-maps.md). It says
when to draw a context, which side is upstream, how to choose a pattern,
and how to draw and change the map in a design.

A context can give the tiers of its paths, each from the lightest to the
strictest: `--testing-tier low`, `standard` or `critical`, and
`--planning-tier none`, `auto` or `manual`. Neither gives the other, and
a tier that it does not give is the policy file's. An amendment of a
context names each tier that it keeps, because a version that leaves a
tier out gives none. A version that gives a tier takes no elaboration as
its `--origin`.

## Say what the system is, never the plan

A claim stays true for as long as it stands. A plan is true for one
moment. So a claim or a narrative never says:

- a wave, a phase, a milestone, a sprint, an epic or a roadmap item;
- an MVP, a first cut, a stopgap, an interim form or a stretch goal;
- the order of work: "first", "then", "later", "after this lands";
- a status of work: TODO, TBD, WIP, FIXME, "for now", "until then",
  "not built yet";
- "the happy path" or "the sad path". Name a failure by what happens:
  "When the store is locked, boom waits 5 seconds and exits 2".

A claim says what the system does when the claim holds. When work is
not done, the claim is still true of the system that the person
accepts. The gap between the claim and the code is the work, and the
plan holds the work, not Boom.

`boom propose` warns when a statement or a body holds a plan word, and
names the word and its line. With `--json`, and through the MCP tool
`propose`, the answer gives each one in `plan_words`. Read the warning.
Change the words, or keep a word on purpose, such as a quote of a
person. A line that holds `boom: allow <word>` gives no warning for that
word.

`boom propose` refuses a statement, a body or a provenance that holds
what looks like a secret: a token, a private key, or a run of 32 or more
capitals, small letters and digits. The refusal names the claim and the
line of the body, or the field of the entry. No line allows one. Shorten
an example of a token, a key or a signature, and put an ellipsis in place
of the rest: `ghp_0a1B…`. A fingerprint with its label, `sha256:<hex>`,
passes, and so does a path. Where the words hold a real secret, take it
out and replace the secret where it is in use.

## Name no client

A public design names no client, no client's machine and no private
person (`public-design-names-no-client`). Boom checks no text for one,
so you hold the rule yourself: read each text of a version for a name
before you propose it. Write the role in the place of the name: a
client, a box, a member or a principal.

## Write in Plain

Plain is ASD-STE100, Simplified Technical English, as this store uses
it:

- One sentence says one thing. A sentence has 20 words or fewer for an
  instruction, and 25 or fewer for a description.
- Use the active voice and the present tense: "boom refuses the
  version", not "the version will be refused".
- Use one word for one meaning, and the same word each time. Use the
  terms of the repository (`boom query` gives them).
- Use a verb for an action, not a noun made from a verb: "boom checks
  the chain", not "boom performs a check of the chain".
- Write numbers and names exactly: `5 seconds`, `exit 2`, `boom show`.
- A paragraph has one subject, and six sentences or fewer.
- No "should", "may want to", "ideally", "simply" or "just".
- No word that a reader must guess: "it", "this" and "that" name a thing
  in the same sentence or the sentence before.

## Bind the claim wherever its sentence holds

A version binds one of these:

| Level | Flag | When |
|---|---|---|
| A context | `--context <name>` | The claim holds only for the files of that context |
| A repository | `--repository <name>`, any number of times | The claim holds for each named repository |
| The whole system | `--system` | The claim holds for every repository |

Bind the claim wherever its sentence holds. A claim that holds only for
one tool binds that tool's repository, not the whole system. A term binds
one of the three, one time: one context, one repository or the whole
system. A context binds the repositories of its globs, and a relationship
binds those of its two contexts, so neither takes a flag of this table.
With no flag, a first version of another kind binds the repository of the
session, and an amendment binds what its base binds.

## Link the claim

| Flag | Links to | Use |
|---|---|---|
| `--source <claim>` | A claim that this one rests on | Each claim that the body cites |
| `--changes <claim>` | A claim that a decision changes | A decision that changes a rule. Its body says Before and Now in plain words |
| `--origin <file>` | A file, or `git:<repository>@<commit>:<path>` | The exploration, mockup or session output that the claim came from |
| `--cause <claim>` | The claim whose change forced this version | Each version of a revision |
| `--intent <intent>` | An intent version that the claim came from | Each intent version that the elaboration served |
| `--no-intent` | No intent | A next version that serves none of the intents of the version before it |
| `--provenance <text>` | Your session | Your place, your session id, and the person's words with their date |

A name stores the accepted version of a claim, or its newest version
when none is accepted. Name `<name>@<version>` to link another version.

A claim of an elaboration names each intent version that it served with
`--intent`, any number of times. A name stores the intent's words, or
its newest version where none is accepted. `boom intents` gives each
intent with its state.

A next version serves the intents of the version that it amends, each at
its newest version, when you give no `--intent`. An intent that a person
ended, such as a done or a canceled one, is not carried over. Where the
version serves other intents, name every one of them with `--intent`:
they replace those of the version before. Where it serves none, say
`--no-intent`, or `no_intent` in the MCP tool.

Read what the answer says of the intents, in `serves`: which ones the
version serves, where they came from, and which were not carried over. A
claim that serves no intent starts no planning by itself. So when the
answer says that it serves none and it serves one, propose it again with
`--amends` the version you just proposed and `--intent`.

The provenance carries the person's words: `the user, 2026-11-24: "<the
words>"`. A ruling's statement is the person's approved sentence.

## Drafts

- A new version of an existing claim amends a version:
  `--amends <version>`. Never propose a second first version of a claim.
  Only a claim that left force comes back as a first version, with no
  `--amends` and with other content.
- A new draft replaces the draft before it. When you amend a proposed
  version, the old draft becomes `superseded`, and the person sees only
  the newest draft.
- Amend the newest version in the line. Boom refuses an amendment of a
  draft that a newer draft superseded, and names the newer draft.
- Never amend a version that another person's accepted version
  supersedes. Run `boom show <name>`, and amend the accepted version or
  the newest draft on it.
- A person's note may be on a version of any claim: its statement,
  paragraph 0, or a paragraph of its body, and may hold the words that
  the person selected in it. Read the open notes with `boom show <name>`
  or `boom query --elaboration <repository>/<name>`. Your new version of
  the claim answers each open note on it with `--answers
  <note>=<words>`, one line that says what the version does about the
  note. Boom refuses a new version that leaves a note open, and names
  each one.
- The same content gives the same version. Boom appends nothing for it.
- Withdraw your own proposal when it is wrong, a duplicate or no longer
  needed, and you have no better version:
  `boom withdraw <name>@<version> --reason <why> --provenance <session>`.
  Boom withdraws only a version that an agent proposed and that waits.
  When you have a better version, amend the draft.

## Supersede an accepted claim

A version that supersedes takes each accepted claim that it names out of
force once a person accepts it. Propose one in three cases only:

- **A duplicate.** Two accepted claims say the same thing. Supersede
  the one to retire with the one to keep. The new version of the claim
  to keep copies its words:
  `boom supersede <claim to retire> <claim to keep> --reason <why> --provenance <session>`.
- **A claim that another replaces.** An accepted claim no longer holds,
  and a new claim says what holds now. Give the new claim its name and
  its statement:
  `boom supersede <old claim> <new claim> "<statement>" --reason <why> --provenance <session>`.
- **Rules that follow from one.** The sentence that you compressed
  explains several accepted rules. Name each rule that it replaces in
  one proposal, a new claim or an amendment, with
  `--supersedes <name>@<version>=<reason>` one time for each:
  `boom propose invariant <name> "<statement>" --supersedes <rule>@<version>=<why> --supersedes <rule>@<version>=<why> --provenance <session>`.
  Each reason is one line that says why that rule follows from the
  sentence. The person reads each rule with its reason, and one accept
  retires them all or none.

When the claim to keep has an open note, the version that supersedes
answers it too: `boom supersede` takes `--answers <note>=<words>`.

Never supersede a claim to get your own change through. When your work
breaks an accepted claim, tell the person which claim and why, and let
the person decide. A version that supersedes waits on a person like
any other, and the old claim holds until the person accepts it. Only an
invariant, a decision or an assumption is superseded. To change the
words of a claim, amend it with `--amends`.

## A claim that ought to leave with nothing in its place

Only a person takes an accepted claim out of force, with `boom deprecate`
and their key. You never run it, and Boom holds no proposal of it. When an
accepted claim of any kind no longer serves and no claim takes its place,
tell the person, with the command ready to run:

`boom deprecate <name>@<version> --reason "<why, in one line>"`

- Name the accepted version, from `boom show <name>`, and say in your own
  words why the claim ought to leave.
- Name several claims in one command only where one reason holds for each.
- Say what still names the claim: a narrative that includes it, a claim
  that names it as its source. Propose the new version of each that the
  person wants to keep.
- A context goes only with each accepted relationship and each accepted
  term that names it. Put them in the same command.

The claim holds until the person signs.

## Batches

The person signs a batch once. Boom computes the batches from the
links of the log, so the links that you give make the batch:

1. **A narrative with its claims.** The narrative includes each claim
   with `--includes`. One accept of the narrative accepts each proposed
   version that it includes.
2. **A revision with its cause.** The new versions that one change
   forces, such as a new rule. Each one names the claim that forced it
   with `--cause <claim>`. One accept of the cause accepts each proposed
   version that names it.
3. **A ruling.** Any other proposed version, alone. Draft it before
   you ask the person, with the person's words in its provenance.

No claim waits alone without a reason. A claim that is in no narrative
and has no cause goes into the narrative of its level, unless it is a
ruling. When you end your work, tell the person each batch: its
narrative, cause or ruling, and the command `boom accept --waiting`
that lists what waits. The person reads the batches on `boom page`,
under "Waiting on you".

## The command

```console
$ boom propose invariant refund-within-payment \
    "A refund never exceeds what the order was paid." \
    --body refund-within-payment.md \
    --repository shop \
    --source money-has-currency \
    --provenance "shop place change--refunds, session 1f2e: the user, 2026-11-24"
```

The answer names the version and its status, and the command that a
person runs to accept it. Do not run that command.
