---
name: writing-decisions
description: Write a rule or a decision for Boom. A rule is one or two sentences with examples alone. A decision is in the form of MADR, with its context, two or more options with their good and bad sides, the outcome with because, and its consequences. Use before you propose or amend a claim of the kind invariant or decision, when a person chooses between ways to do something, when you cannot tell whether a finding is a rule, a decision or part of a spec, when a design has an open question, or when `boom propose` refuses a rule or a decision. Load proposing-claims too for the level, the links and the batch.
---

# Writing rules and decisions

Load `using-boom` and `proposing-claims` first if your session does not
have them. They say how a claim is read, bound, linked and proposed. This
skill says what stands in a rule and in a decision.

## A rule, a decision or a spec

- A **rule** says what must always be true. It is an `invariant`.
- A **decision** says what was chosen, over what, and why. It is in the
  form of MADR.
- A **spec** says how it works today. It is OpenSpec's, and never Boom's.

Ask which question the sentence answers. "May this ever be false?" makes a
rule. "Why this way and not the other?" makes a decision. "What does it do
when I press the button?" makes a spec.

One finding can hold more than one of them. Part them. "Each loaf on the
shelf is baked that day" is a rule. "We bake a second batch at noon" is the
decision that keeps it. "The oven beeps when the batch is done" is a spec.

## Writing a rule

An agent holds many rules in mind at once and keeps each one true. So a
rule is short: one sentence, or two at most.

- Say what is always true, in the present tense. A reviewer can point at a
  change and say that it breaks the sentence.
- Say nothing of how it works. That is a spec.
- Give no reasons. They stand in the decision that the rule comes from,
  which `--source` links.
- Where two sentences are not enough, you hold two rules or a spec.

The body holds examples alone. Leave it out where nobody can misread the
rule. Give first what breaks it, then what does not, one example to an
item. An example asks for no more than the sentence does.

The name is `each-loaf-on-the-shelf-is-baked-that-day`. The statement is
"Each loaf on the shelf is baked that day." The body:

```markdown
Breaks the rule:
- a loaf of yesterday on the shelf
- a loaf of yesterday on the shelf at half the price

Does not break it:
- a loaf of yesterday in the staff room
```

Before you propose it, take out each sentence that says "because", "so
that" or what a part does next. What is left is the rule.

## When something deserves a decision

Write one where all three hold:

- Somebody could have chosen otherwise, with good reason.
- An agent or a person who does other work would ask why, or would choose
  the other way.
- It binds the whole system or a context, or the person wants it kept
  outside OpenSpec (`proposing-claims`, "What Boom holds").

A "no" can deserve one too. Where people propose the same thing again and
again, write why it is not done.

Write none where:

- there was one way alone;
- it holds for one change, which keeps it in its design;
- it says what must always be true, which is a rule;
- a claim says it already, which you amend.

## One decision to a record

A record answers one question. Where the outcome needs the word "also" for
a second choice, write a second record. A person can then accept one and
send back the other.

Points that follow from the one choice stay with it.

## The title names the choice

The statement is the title, and the name says it in short. Both give what
was chosen, and never the question or the subject.

| Write | Not |
|---|---|
| The bakery bakes a second batch at noon. | How many batches does the bakery bake? |
| The bakery bakes a second batch at noon. | Batches |

## The parts

### Context and problem statement

- Give the facts that forced the choice: a number, an event, a limit.
- Quote the person with the date of their words.
- List what pulls each way, one thing to a line, where there are several.
- End with the question.
- Praise no option here. A reader who wants another option must find each
  sentence true.
- Where the decision takes the place of another, say what has changed
  since.

### Considered options

- Give two options or more that somebody could really choose. To change
  nothing is often one.
- Write each as an item of one list, in a few words. Number them, so that
  the outcome can name one.
- Under each, give what speaks for it and what speaks against it, `Good:`
  and `Bad:`. Boom does not check this. Give both where you know them,
  and the bad side of the chosen option above all.

### Decision outcome

- Open with the option and the reason: "Chosen option: 1, because …".
- The reason says why this one wins. It is not enough to say why the
  others lose.
- Then give what follows from the choice, in a few points.

### Consequences

- Give what gets better and what gets worse, `Good:` and `Bad:`. Each
  choice costs something.
- Say what is then true, and not what somebody must still do. A claim
  holds no plan.

### How we know that it is kept

Name the check, the list or the person that shows it. Write this under the
outcome, with a heading one level deeper. Boom does not ask for it.

### When we look at it again

Name the fact that would reopen the choice, such as a number that is
passed. A date alone is no fact. Boom does not ask for it.

## Never invent a part: ask

Write only what you know. A context, an option, a reason or a consequence
that you made up reads like a fact, and a person signs it.

- Look first: the person's words, the design, the log, the code.
- Where a part is still missing, ask the person for it in one question.
  Where your session may not ask, say what is missing to whoever gave you
  the work, and propose nothing until you have it.
- Never add an option that nobody weighed, only to have two. Where there
  was one way alone, it is no decision.
- An old decision can lack its options. When you amend it, its new text
  needs them. Find them or ask.

## No longer than a page

A person reads it in two minutes. Link to long material with `--origin`,
and do not copy it. Take out each line of a template that you did not
fill. Inside a part, use headings of a deeper level than its own.

## A whole example

The name is `the-bakery-bakes-a-second-batch-at-noon`. The statement is
"The bakery bakes a second batch at noon." The body:

```markdown
## Context and problem statement

The oven holds 40 loaves, and a baker fills it once, at dawn. The shop
sells 60 loaves on a weekday, and the shelf is empty by noon. The owner
said on 4 May: "People come after work and find no bread."

How does the shop have bread until it closes?

## Considered options

1. Bake a second batch at noon.
   - Good: the bread of the afternoon is fresh.
   - Good: it needs no new oven.
   - Bad: one baker stays until two o'clock.
2. Buy a second oven.
   - Good: one shift bakes the bread of the whole day.
   - Bad: it costs 9,000, and the kitchen has no room for it.
3. Bake one batch, as today.
   - Good: nobody changes their hours.
   - Bad: 20 customers a day leave with nothing.

## Decision outcome

Chosen option: 1, because it gives bread until the shop closes and needs
nothing that the bakery lacks.

- Each batch is 30 loaves.
- The second batch is on the shelf by one o'clock.

### How we know that it is kept

The shelf list of each day gives the hour of each batch.

### When we look at it again

The shop sells more than 80 loaves a day, or it moves to a larger
kitchen.

## Consequences

- Good: a customer after work finds bread of the same day.
- Good: a batch that fails costs half a day's bread.
- Bad: the bakery pays two more hours of work a day.
- Bad: the oven is not free for cakes at noon.
```

## What Boom refuses

`boom propose` and the MCP tool `propose` refuse a decision, and write
nothing, where its body has:

- no context;
- fewer than two options;
- no outcome, or one that names its option and says nothing else, such as
  "Option 1.";
- no consequences;
- a list of what breaks it. That list belongs to a rule. Where something
  must always be true, propose it as an invariant of its own.

Boom finds a part by its heading and by something that stands under it. It
does not judge what you wrote there, so you do. Where the outcome gives
more than its option and does not say "because", Boom says so and takes the
decision.

The refusal names every fault at once, with an example of each. Mend them
all, and propose again. Do not fill a part with words only to pass: a
person reads it.

Boom takes other common headings too, in any case, such as `## Context`,
`## Options` and `## Outcome`, and options as bullets, in a table or under
headings of their own. A line in bold is no heading. `TBD` alone, or a
template's own text, counts as nothing. Boom asks for no length. A decision
that is accepted or waits already stays as it is.

They refuse a rule too, where:

- its statement is more than two sentences;
- its body holds anything but what breaks it and what does not. A line
  `Source:` with the claims that it comes from passes.

Move how it works into the spec of its part, and the reasons to a
decision. An old rule that says more stays as it is. When you amend it, its
new words are read: write it in this form, and put what it loses into the
spec of its part in the same change.

## The command

```console
$ boom propose decision the-bakery-bakes-a-second-batch-at-noon \
    "The bakery bakes a second batch at noon." \
    --body second-batch.md \
    --repository bakery \
    --provenance "<your place and session>: the owner, 4 May: \"<their words>\""
```

- `--changes <rule>` names a rule that the decision changes. The body then
  says Before and Now in plain words.
- An open question of a design is a decision too. Its statement gives the
  answer that you recommend, and its body the options.
