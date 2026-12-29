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

## How to write it

1. Write one narrative for each level of the design. A design across
   two tools is a narrative of the whole system and one for each tool.
2. Open with one paragraph that says what the part is and what the
   narrative explains.
3. Give each subject its own paragraph. A paragraph explains why the
   system does what it does, then names the claims that hold it, by
   name, in parentheses at its end:
   `(`a-starting-session-collects-its-owed-outcomes-first`)`.
4. Include each claim that a paragraph names, with `--includes`.
5. Show the design with a diagram, and each configuration, command or
   code concept with an example (below).
6. Write in Plain, and say what the system is, never the plan
   (`proposing-claims`). A narrative never holds a list of versions, a
   section of open questions, or a list of work.

## Show the design

A reader understands a design fastest from a picture of its parts, and
from the text that a person writes in a file or a shell. Prose alone
makes the reader build the picture in their head. So a narrative shows
its design (`a-narrative-shows-its-design-with-diagrams-and-examples`):

- **A diagram of each design that it explains.** Draw the parts and how
  they connect, the path of a request, the states of a thing, or the
  difference between two options.
- **An example of each configuration, command, record or code concept
  that it names.** Show the file as a person writes it, the command and
  what it prints, or the few lines of code that hold the concept.
- **Prose that explains why.** A paragraph says what the diagram and the
  example cannot say. It does not tell the diagram again in words.

Choose the form of each diagram:

| Form | Use it for |
|---|---|
| A fenced `mermaid` block | Parts and their links, the path of a request, a sequence of messages, the states of a thing |
| An SVG image | A diagram that Mermaid cannot draw, such as a layout or a drawn picture |
| A PNG or WebP image | A screenshot or a mockup, cut to the part that the paragraph explains |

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
through the figures of a page with the arrow keys
(`boom-page-shows-each-figure-full-screen-and-steps-through-them`). So a
person can read the figures without the text between them. Give each
image alt words that say what it shows, and give each figure one point.

Write each example so that a reader can copy it:

- Cut it to the lines that hold the concept. Keep each name and value
  real: a real file, flag, table or type of the system.
- Name the language of each code block: `toml`, `json`, `rust`,
  `console`. A command is a `console` block, with `$` before the
  command and its output after it.
- Put the example after the paragraph that names the concept. A
  paragraph names the concept in backticks, as the example writes it.

A narrative of a single rule, such as a term, needs no diagram. A
narrative breaks the rule when it explains a design with no diagram,
names a configuration or a command and shows no example of it, or holds
a diagram whose boxes hold sentences.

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
$ ls the-parts/
parts.svg  the-parts.md
$ boom propose narrative the-parts "The parts of boom" \
    --body the-parts/the-parts.md \
    --repository boom \
    --includes a-narratives-images-are-blobs-signed-with-its-body \
    --provenance "<your place and session>"
narrative the-parts@<version> is proposed, by entry <entry>
it binds boom
includes: a-narratives-images-are-blobs-signed-with-its-body@<version>
image: sha256-<hex>
a person accepts it with: boom accept the-parts@<version> --key <key>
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

1. Propose a decision. Its statement gives the answer that you
   recommend. Its body gives the context, the options and why you
   recommend one.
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
    --narrative what-boomdrive-delivers \
    --narrative the-lineage \
    --narrative sluices-merge-queue \
    --provenance "<your place and session>"
```

Boom computes the book from the log. Part I holds the narratives of the
whole system and of the contexts of two repositories or more. Part II
holds a chapter for each repository, with its contexts. Each part keeps
the order of the outline, and then the narratives that the outline does
not hold, marked. To add a narrative to the book, amend the outline.

## Example

`sluices-plugins` binds the context `sluice-plugins` and includes five
invariants. Run `boom show sluices-plugins`. Its third paragraph:

```text
A session can stop before its outcome arrives. So a session that starts
collects first, by `sluice inbox`, every outcome owed to its readers.
The plugins for Claude Code tell a new session to do so, and the board
runs the inbox when it first reads the overview. Thus no session must
wait for an outcome, and no carrier keeps a list of its own.
(`a-starting-session-collects-its-owed-outcomes-first`)
```

A paragraph that explains a design, then its diagram and its example:

````markdown
`boom propose` keeps each image that a body names by the SHA-256 of its
bytes. So the person's signature covers the image, and each copy of the
store gets the image by its fingerprint. The file on the disk does not
change. (`a-narratives-images-are-blobs-signed-with-its-body`)

```mermaid
flowchart LR
  file["parts.svg"] -->|bytes| propose["boom propose"]
  propose -->|"blob:sha256-…"| body["kept body"]
  propose -->|"image by fingerprint"| store[("boom store")]
  store -->|"image under a token"| page["boom page"]
```

The body names the image by its path. The body that boom keeps names it
by its address:

```markdown
![The parts and what moves between them](parts.svg)
![The parts and what moves between them](blob:sha256-9f86d081…)
```
````

More examples: `what-boomdrive-delivers` for the whole system,
`sluices-merge-queue` for one repository.
