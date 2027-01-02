---
name: writing-narratives
description: Write a narrative for Boom, the explanation of a design that shows it with diagrams and examples and includes its claims at their paragraphs, and the outline of the design book. Use when a design, an elaboration or a research ends with findings, when many claims come from one design, when a person's note on a narrative waits for an answer, or when asked to write, revise or order a narrative. Load proposing-claims too for the claims that it includes.
---

# Writing narratives

Load `using-boom` and `proposing-claims` first if your session does not
have them. A narrative explains a design in its author's words. A person
reads it and accepts it with a key, or writes a note on a paragraph. No
one checks a narrative against the code. The claims that it includes
are what binds work.

## What a narrative is

- A **title** of one line, as its statement.
- A **body** of Markdown, kept by its fingerprint. Boom numbers its
  paragraphs from 1: each heading, paragraph of text, image alone on its
  line, code block, block quote, table, and each item of a top-level
  list.
- The **images** of the body, each kept by its fingerprint and signed
  with the version.
- The **claims that it includes**, each at the version that it meant,
  with `--includes <name>`. A narrative includes claims of the other
  kinds, never another narrative.
- **One level** that it binds: the whole system (`--system`), one
  repository (`--repository`), or one context (`--context`). Boom
  refuses a narrative that binds two.

A narrative names no book, part or chapter. An outline holds it.

## Read the contents first

The design book is one book, written by many sessions. A reader opens it
at a subject, never at an elaboration. So before you write a line, find
where your findings belong.

1. Read the contents. `boom outline --repository <name>`, or `boom
   outline` for the whole system, gives the headings of that chapter,
   what belongs under each, its accepted pages, the sections that no page
   covers, and the instructions to write by. `boom query` names the
   outline of the book, and `boom show <outline>` lists its pages in
   order, each with its title.
2. List the subjects that your findings change. A subject is a thing of
   the system that a reader would look up: a gate, a store, a screen.
3. For each subject, name the page that owns it, and read that page
   whole with `boom show <page>`. Amend it. One elaboration often
   amends three or four pages.
4. Write a new page only for a subject that no page owns.
5. Say what you did: the pages that you amend, each new page, and where
   it stands in the contents. Propose the outline's next version in the
   same batch as a new page.

A new page is right when all three hold:

- A reader would look for it by its own name.
- It answers one question, and no other page answers it.
- It has a picture of its own.

Where one of them fails, the words belong on a page that stands already.
A page that answers two questions is two pages.

A page is named for a thing of the system, never for the work that made
it: "How a version goes out", never "Findings on deploys".

## How to write it

1. Write for one level: the whole system, one repository or one context.
   A design across two tools changes a page of the whole system, and the
   page of each tool where the reader sees more than the whole tells.
2. Open with two sentences that say what the thing is and what it does
   for the reader. Then the picture of the whole. Then its parts, one
   after the other.
3. Walk one example through the page, from its first line to its last.
   Use the example that the pages beside it use, with the same names, so
   that a reader meets one shop and not five.
4. Give each subject its own paragraph. A paragraph explains why the
   system does what it does, then names the claims that hold it, by
   name, in parentheses at its end:
   `(`an-order-is-paid-one-time`)`.
5. Include each claim that a paragraph names, with `--includes`.
6. Show the design with a diagram, and each configuration, command or
   code concept with an example (below).
7. Write in Plain, and say what the system is, never the plan
   (`proposing-claims`). A narrative never holds a list of versions, a
   section of open questions, or a list of work.

## Show the design

A reader understands a design fastest from a picture of its parts, and
from the text that a person writes in a file or a shell. Prose alone
makes the reader build the picture in their head. So a narrative shows
its design:

- **A diagram of each design that it explains.** Draw the parts and how
  they connect, the path of a request, the states of a thing, or the
  difference between two options.
- **An example of each configuration, command, record or code concept
  that it names.** Show the file as a person writes it, the command and
  what it prints, or the few lines of code that hold the concept.
- **Prose that explains why.** A paragraph says what the diagram and the
  example cannot say. It does not tell the diagram again in words.

Draw each diagram by the guide that your session gives, where it gives
one: it says which type answers which question, and how it looks. Where
your session gives none, a fenced `mermaid` block shows parts and their
links, a sequence or the states of a thing, and an SVG image shows what
Mermaid can't.

Show each screen that the design changes: a cut picture of the mockup or
of the page, as PNG or WebP.

A page shows each of these where it has it:

| The page names | It shows |
|---|---|
| A setting | The lines of the file, as a person writes them, with one value that a reader would change |
| A command | The command and what it prints |
| A screen | The screen, cut to the part that the paragraph explains |
| A record or an event | One of them, with real fields and made-up values |
| A decision between two ways | Both, side by side, and which one holds |

An example that two pages show is a claim of its own, and both name it.

A narrative that draws a context map follows `context-maps.md`, the guide
of the skill `proposing-claims`: each arrow runs from upstream to
downstream and names the pattern.

Write each diagram with few words:

- A box holds a name, never a sentence.
- Each arrow says what moves along it: a request, an event, a file.
- Shapes, arrows and colors carry the point. One color has one meaning.
- Put the diagram after the paragraph that it shows. It counts as one
  paragraph of its own.

`boom page` shows a figure over the whole window on a click, and steps
through the figures of a page with the arrow keys. So a person can read
the figures without the text between them. Give each image alt words that
say what it shows, and give each figure one point.

Write each example so that a reader can copy it:

- Cut it to the lines that hold the concept. Keep each name real:
  a real file, flag, table or type of the system. A record or an event
  has real fields and made-up values.
- Name the language of each code block: `toml`, `json`, `rust`,
  `console`. A command is a `console` block, with `$` before the
  command and its output after it.
- Put the example after the paragraph that names the concept. A
  paragraph names the concept in backticks, as the example writes it.

A narrative does not show its design when it explains a design with no
diagram, names a configuration or a command and shows no example of it,
or holds a diagram whose boxes hold sentences.

## Images

Put each image file in the folder of the body, or in a folder under it,
and name it by its relative path: `![The parts](parts.svg)`. Boom
proposes the image with the body. It keeps the image by the SHA-256 of
its bytes, writes its address as `blob:sha256-<hex>` in the body that
it keeps, and names the image in the version. The file on the disk does
not change. To name an image that this machine keeps already, such as
in the body that `boom show` gives, keep its `blob:sha256-<hex>`
address.

```console
$ ls how-an-order-is-paid/
how-an-order-is-paid.md  parts.svg
$ boom propose narrative how-an-order-is-paid "How an order is paid" \
    --body how-an-order-is-paid/how-an-order-is-paid.md \
    --repository shop \
    --includes an-order-is-paid-one-time \
    --provenance "<your place and session>"
narrative how-an-order-is-paid@<version> is proposed, by entry <entry>
it binds shop
includes: an-order-is-paid-one-time@<version>
image: sha256-<hex>
a person accepts it with: boom accept how-an-order-is-paid@<version> --key <key>
```

- An image is SVG, PNG, JPEG or WebP, by its bytes, and of 1 MiB or
  less.
- Boom refuses an address of another host, an absolute path and a path
  that leaves the folder of the body.
- Boom keeps each image beside the store, by its fingerprint, and the
  event of the version only lists it, so a version can name many images.
  Keep each image small all the same, so each copy shows it fast: SVG
  for a diagram, and a cut PNG or WebP for a screenshot.
- `boom page` shows each image of the version.

## An open question is a proposed decision

A narrative holds no open question. For each question:

1. Propose a decision, as the skill `writing-decisions` says. Its
   statement gives the answer that you recommend, and its body the
   options and why you recommend one.
2. Include the decision in the narrative, and name it in the paragraph
   where the question comes up.

The person accepts the decision with the narrative, or writes a note on
that paragraph to choose another option.

## The batch

A narrative with its claims is one batch. One accept of the narrative
accepts each proposed version that it includes. Boom refuses that
accept while the narrative includes a rejected, withdrawn, superseded
or deprecated version, and names each one.

So, in this order:

1. Propose each claim, or amend the claim that exists.
2. Propose the narrative with `--includes` for each claim. A name stores
   the accepted version, or the newest version when none is accepted.
3. When you propose a new draft of an included claim, propose a new
   version of the narrative that includes the new draft.
4. Tell the person the narrative's `<name>@<version>` and the claims in
   it. The person reads it with `boom page <name>`.

## A note and its answer

A person writes a note on one paragraph of a version of any claim: its
statement, paragraph 0, or a paragraph of its body. A note may hold the
words that the person selected in the paragraph. The note stays open
until a later version of its claim answers it. Boom refuses a new
version of any claim that leaves a note open, and names each open note.

1. Run `boom show <narrative>` to read the open notes, or `boom query
   --elaboration <repository>/<name>` for the open notes on every claim
   of the elaboration. `boom show <name>@<version> --paragraphs` gives
   the words of each paragraph that a note names.
2. Change the body, the title, and the claims that the note is about.
3. Propose the new version of each claim with a note, the narrative and
   each included claim, with `--amends <version>` and one
   `--answers <note>=<words>` for each open note on it. The words say in
   one line what the new version does about the note.

## The outline of the design book

An outline is a claim of the kind `outline` that holds the order of a
view. A store has one design book, and one outline holds its order. An
outline binds the whole system.

```console
$ boom propose outline the-design-book "The design book" \
    --view book \
    --narrative what-the-shop-sells \
    --narrative how-an-order-is-paid \
    --narrative how-an-order-is-sent \
    --provenance "<your place and session>"
```

Its body, with `--body outline.toml`, lays the book out under headings.
A template is a named list of headings. The drive takes one, a repository
can take its own, and where neither is named, Boom's own holds: Overview,
Conceptual design, Logical design and Physical design.

```toml
template = "boom"
instructions = "Name each price."

[repositories]
till = { template = "tool", instructions = "Show the till." }

[templates.tool]
instructions = "Show each command with what it prints."

[[templates.tool.headings]]
title = "Commands"
description = "What a person types"
sections = ["Every command", "When it says no"]

[pages]
Overview = ["what-the-shop-sells"]
Commands = ["selling-a-thing"]
```

`[pages]` names each page by its name alone, under a heading's title. Boom
stores each at its accepted version, or its newest. Give `--narrative` for
a page under no heading, which stands first in its chapter, and never for a
page that `[pages]` names. Boom refuses a fault in the text and names its
line.

Boom computes the book from the log. Part I holds the narratives of the
whole system and of the contexts of two repositories or more. Part II
holds a chapter for each repository, with its contexts. Each chapter
gives its headings in the order of its template, and shows none that has
no page. A page whose heading the chapter lacks comes last, marked, and
then the narratives that the outline does not hold, marked. To add a narrative to the book, amend the outline.

Add a page to the outline beside the pages that a reader opens before
and after it, never at the end because it is new. When you take a page
out of force, take it out of the outline in the same batch.

## Example

`how-an-order-is-paid` binds the repository `shop`. One of its
paragraphs, then the diagram and the example that show it:

````markdown
A payment can arrive two times, because the bank sends it again when it
gets no answer. So checkout keeps the number of each payment, and answers
a number that it holds with the first result. Thus a customer pays one
time. (`an-order-is-paid-one-time`)

```mermaid
flowchart LR
  bank["Bank"] -->|payment| checkout["Checkout"]
  checkout -->|payment number| payments[("Payments")]
  checkout -->|paid order| orders[("Orders")]
```

Checkout keeps each payment by its `number`:

```json
{ "number": "pay-1042", "order": "order-311", "amount": "24.00" }
```
````
