# The kinds of a claim

Each kind is fixed by the first version of its claim. A name is kebab
case: lowercase letters and digits, in words that single hyphens join.
The name says the claim in short, such as `a-new-draft-replaces-the-one-before`.
A statement is one line. Run `boom show <name>` on an example to see it
in full.

## invariant

**For:** a rule that every piece of work in its scope keeps. It holds of
the work at every moment, and a reviewer can check it against a change.
See "What Boom holds" in [the skill](SKILL.md#what-boom-holds).

**Fields:** a statement. A body is optional, and a rule needs one.

**How to write it:**

- The statement says what holds, in the present tense. A reviewer can
  point at a diff and say that it breaks the statement.
- The body explains the rule in a paragraph or two, then lists:
  - `Breaks the rule:` each kind of change that breaks it;
  - `Does not break it:` each change near the line that does not;
  - `Source:` the claims that it rests on, by name.
- The lines of a list have no blank line between them.
- A rule names another rule by its words in running text, and by its
  name only in `Source:`.

**Example:** `a-decision-that-changes-a-rule-says-before-and-now`

```text
A decision that changes a rule says Before and Now in plain words.

Breaks the rule:
- a decision that says only that it changes a rule, by the id of the rule or the number of a clause
- a Before or a Now that a person cannot read without the rule open beside it

Does not break it:
- a Before that says in plain words what the rule allowed, and a Now that says what holds after the decision
- a decision that changes no rule and has no Before and Now
```

More examples: `a-claim-counts-only-when-its-signer-may-make-it`,
`status-read-from-events`.

## decision

**For:** a choice that binds the whole system or a context, or one that
the person keeps outside OpenSpec, with the reasons written when the
choice was made. See "What Boom holds" in
[the skill](SKILL.md#what-boom-holds).

**Fields:** a statement and a body. Boom refuses a decision with no
body.

**How to write it:**

- The statement gives the choice, not the question.
- The body is a MADR record, in these sections:
  - `## Context and problem statement`: what forced the choice, and the
    person's words with their date.
  - `## Considered options`: each option, numbered, the chosen one
    marked.
  - `## Decision outcome`: what holds now, in numbered points. Each
    option not taken says why.
  - `## Consequences`: `Good:` and `Bad:` lines.
- A decision that changes a rule links it with `--changes <rule>`, and
  says Before and Now in plain words.
- An open question of a design is a decision too. Its statement gives
  the recommended answer, and its body gives the options.

**Example:** `a-narratives-open-question-is-a-proposed-decision-included-at-its-paragraph`

```text
A narrative holds no open question: its author proposes each one as a
decision claim with its options and its recommendation, included at the
paragraph where the question comes up

## Context and problem statement
... On 2026-11-23 the user ruled: "A design's open question is a
proposed decision claim, included at its paragraph."

## Considered options
1. Each open question is a proposed decision claim, included at the
   paragraph where it comes up (chosen).
2. A section of open questions at the end of the narrative, answered
   in notes.

## Decision outcome
1. **A decision at its paragraph.** ...
2. **The person answers with the key or a note.** ...
   - Not taken: a section of open questions (option 2). Its answers
     stay in notes, which bind nothing.

## Consequences
- Good: each answer is a claim, with versions and links ...
- Bad: a narrative with many questions proposes many claims.
```

More examples: `a-new-draft-replaces-the-one-before`,
`each-hook-shows-the-person-one-line`.

## assumption

**For:** something about the world, not the code, that the system takes
as true and does not check: a fact about a user, a vendor, a load or a
law. No repository shows that it holds, so no check judges it. A person
reads it again when something challenges it.

**Fields:** a statement. A body is optional.

**How to write it:**

- The statement says what is taken as true, in the present tense.
- The body says why it is taken as true, and what changes when it stops
  being true.
- An assumption about the code is an invariant. An assumption about a
  plan, such as a date of delivery, is not a claim.

**Example:** the store holds no accepted assumption yet. A form that
fits:

```text
Every order is paid in one currency.

The shop sells in one country, and its payment provider settles in that
country's currency. When the shop sells in a second country, each amount
needs its currency, and the decision `money-has-currency` changes.
```

## term

**For:** a word and its meaning in the one context that defines it, with
the old words that it replaces. The terms that bind a context are its
language. Boom stops a write that holds an old word.

**Fields:** the word is the name. The meaning is the statement.
`--replaces <old word>`, any number of times. A body is optional.

**How to write it:**

- The name is the word, in kebab case.
- The statement is the meaning, in one sentence that starts with "A" or
  "The".
- Name each old word that an agent or a person used for the same thing.
- The body says which plain words stay free, then lists what breaks it,
  what does not, and its source.
- A term binds the one context that defines it: `--context <name>`. Use
  `--repository <name>` where no context is drawn for the word, and
  `--system` where the word means one thing in every repository.
- One word can have a term in each of two contexts, with a meaning for
  each. The narrowest term stands for a file: the term of its context,
  then the term of its repository, then the term of the whole system.
- An aggregate or an event of a context is a term of it, such as `order`
  or `order-placed`. It has no mark.
- A term binds one context, never two. Words that several contexts share
  bind a context that the team draws for them, such as `core-utils`, and
  each context that uses the words relates to it.
- An accepted term of a repository or of the whole system moves to its
  context by a new version: `boom propose term <word> "<meaning>"
  --amends <version> --context <name>`. The accept of the move takes the
  wider term out of force. Boom refuses a move of a draft, a move from
  one context to another, and a move to a context that has the word.
- `boom query` gives the term and never its old words. Only the log
  keeps them.

**Example:** `origin`, for `boom`, replacing `came-from` <!-- boom: allow came-from -->

```text
The file or the commit that a version of a claim came from.

The old word is the name `came-from` in each of its joined forms ... <!-- boom: allow came-from -->
The plain words "came from" stay free.
```

More examples: `owner`, `signer`.

## context

**For:** a part of the system with one responsibility and its own words,
which owns path globs in one or more repositories. A claim that binds a
context binds only the files of its globs. Until someone draws a context,
each repository is one context. Read
[the guide to contexts and context maps](context-maps.md) before you
propose one: it says when to draw a context and how to change one.

**Fields:** a statement, a body, and one or more
`--path <repository>:<glob>`. The glob is relative to the root of the
repository. Boom takes a context with no body, and an agent that reads
it then learns nothing of its neighbours. Write one, for a first version
and for each new version.

**How to write it:**

- The name is the part, such as `checkout`.
- The statement says what the context is responsible for, in one line, in
  the words of its language. It does not list its code.
- The body says two things, each in a list:
  - `It offers its neighbours:` each thing that another context may use,
    such as an event, a command or a published form;
  - `It leaves to them:` each thing near the line that another context is
    responsible for, with the name of that context.
- Each glob names the code, the specs and the changes of the part.
- Draw a context where a responsibility differs from the rest of the
  repository, or where its rules differ.
- An accepted context whose statement names only its code takes a new
  version that says its responsibility.
- The words of its language are terms that bind it, not lines of its
  body.

**Example:** `checkout`

```text
Checkout takes a cart to a placed order, and keeps each order's total.
path: shop:src/checkout/**
path: shop:openspec/specs/checkout-*/**

It offers its neighbours:
- the event `order-placed`, with the order and its total

It leaves to them:
- what a thing costs, which `catalog` says
- the payment and each refund, which `billing` makes
```

## relationship

**For:** how two contexts relate: which side's changes reach the other, by
which pattern, which terms cross, and why. Each one is a line of the
context map. Read
[the guide to contexts and context maps](context-maps.md) before you
propose one: it says how to choose the pattern and the sides.

**Fields:** a statement and `--pattern`, with one of these:

- `--between <context>`, two times, for `partnership` and
  `shared_kernel`. These two take no side and no role.
- `--upstream <context>` and `--downstream <context>`, for
  `customer_supplier`, `conformist`, `anticorruption_layer`,
  `open_host_service` and `published_language`.
  - `--upstream-role`: `supplier`, `open_host_service` or
    `published_language`, any number of times.
  - `--downstream-role`: `customer`, `conformist` or
    `anticorruption_layer`, any number of times. A downstream side has one
    role at least. Boom adds the role of the pattern.

`--term <term>=<context>` names a term that crosses and the one of the two
contexts that defines it, any number of times. A body is optional. A
relationship binds the repositories of its two contexts, so it takes no
`--repository`, no `--system` and no `--context`. It takes no elaboration
as its `--origin`.

**How to write it:**

- The name says the relationship in short, such as
  `checkout-conforms-to-catalog`.
- The statement says why the two relate so. The line of the relationship
  gives the pattern, so the statement does not repeat it.
- `--source` names each claim that holds the relationship.
- Two contexts can have several relationships, one for each model that
  crosses. Each of several names its terms, and a term crosses in one of
  them alone.
- A person accepts a relationship once both contexts are accepted, or in
  the same accept.

**Example:** `checkout-conforms-to-catalog`

```console
$ boom propose relationship checkout-conforms-to-catalog \
    "Catalog sets each price for every part of the shop, and checkout takes a price as catalog gives it." \
    --pattern open_host_service \
    --upstream catalog --upstream-role published_language \
    --downstream checkout --downstream-role conformist \
    --term price=catalog \
    --provenance "<your place and session>"
```

Boom writes it in one line:

```text
catalog -> checkout: open host service; catalog offers a published language; checkout conforms; price crosses, catalog defines it
```

## narrative and outline

Load the skill `writing-narratives`.
