# Design

## Context

See proposal.md for why. Boom's judge already holds Boom's rule of
paragraphs: `narrative::paragraphs` gives each paragraph of a body with
its number, its kind, its fingerprint and its Markdown events, and
`Paragraph::names` says whether a paragraph's bytes hold a claim's name
as a whole word. Notes name those paragraph numbers.

`boom page` does the rest in `crates/boom/src/page.rs`:

- `html_of` writes a paragraph's events as HTML. It writes each raw HTML
  as text, each fenced `mermaid` block as `<pre class="mermaid">` with
  its source as text, each image whose address is `blob:sha256-<hex>`,
  with `<hex>` among the version's images, as
  `<img src="<base>/images/sha256-<hex>">`, and each other image as
  `[image: <words>]`. `markdown` writes a claim's body by the same rule.
  `image::blob_of` and `image::BLOB` read an image's address.
- `narrative_page` places each included claim after the first paragraph
  that names it, in the order of the version's includes, and gives the
  claims that no paragraph names after the body. `claim_box` draws each
  with its kind, its version, its status, its statement, its body and a
  mark where another version of it is accepted.

The page serves under the policy
`default-src 'none'; script-src 'self'; ...`, so an author's HTML runs
nothing there. The judge's crate takes no SQLite, runtime or network
(`booms-judge-crate-takes-no-sqlite-runtime-or-network`). Its module
speaks JSON text to a JavaScript host and reads the tables through the
host's `read` (`booms-webassembly-judge-speaks-json-text-to-a-javascript-host`,
`booms-judge-crate-holds-the-stores-tables-and-reads-them-through-its-host`).
bun holds the module to the example ledgers, and boom's own test holds
the native build to them
(`booms-webassembly-judge-is-held-to-the-examples-by-bun`,
`boom-publishes-example-ledgers-that-its-tests-replay`).

The cloud's design draws the page in the drive page's one drawer. It
names each image by its fingerprint at `/drives/<drive>/files/<hex>`,
draws each diagram that the page marks with Mermaid, lets the HTML in
only through DOMPurify, and reads the export by the names that boom's
main gives it
(`a-narrative-batchs-card-opens-its-narratives-page-in-the-drawer`).
The design agent's ruling of 2026-12-07 sets the page's shape: "the
judge gives a narrative's version as its page, each paragraph with its
number, kind, fingerprint and HTML, and after each paragraph the
included claims it first names, each with its claim, version, kind,
statement and status. boom page and the WebAssembly build both draw from
it, and Boom's examples give each narrative's page."

## Goals / Non-Goals

**Goals:**

- One writer of a narrative's page, in `boom-judge`, for `boom page` on
  the machine and for the cloud's page through the module.
- `boom page` reads as it did: each response that it gave for a
  narrative before this change, it gives byte for byte after it.
- Both builds are held to each example's `pages`, and the examples
  together hold every part of a page.

**Non-Goals:**

- The page holds no head: no title, no status of the narrative, no
  versions and no notes. `boom page` writes these as before, and the
  cloud reads the version's title and status from the table `versions`.
- An included claim gives no body and no mark of another accepted
  version. `boom page` draws both from its own read of the tables, with
  the judge's writer for the body.
- No command, MCP tool or `boom show` gives the page.
- The writer keeps a link's address as the body gives it. A change to
  what a link may name is its own change, and each host keeps its own
  guard: `boom page` its content security policy, the cloud DOMPurify.
- No table, event or schema changes, so no store builds its tables
  again.

## Decisions

### 1. The writer of a paragraph's HTML moves into the judge

A new module, `crates/judge/src/html.rs`, holds `escape`, `DIAGRAM`,
`paragraph(events, images, address)` and `markdown(text)`, moved from
`page.rs` as they are. `narrative.rs` takes `BLOB` and `blob_of` from
`image.rs`, since the address of an image is part of a body's form.
boom keeps `image::BLOB`, `image::blob_of` and `page::escape` as names
of the judge's, so each other caller in boom stays as written. The unit
test `raw_html_is_text` moves with the writer.

The writer takes `address`, the address that the host serves an image
from, and writes each image that the version names as
`<img src="<address><hex>" alt="<words>">`, the address escaped as an
attribute. `boom page` gives `<base>/images/sha256-`, so its HTML stays
byte for byte. The cloud gives `/drives/<drive>/files/`, its path of a
drive's file by its fingerprint.

- Not taken: the judge writes `blob:sha256-<hex>`, and each host
  rewrites the address. `boom page` would rewrite HTML text that it did
  not write, and a browser asks for a `blob:` address that it cannot
  load before the host's code runs.
- Not taken: each paragraph lists its images and the host builds each
  `<img>`. The writer then stops being one: each host writes the
  element and its `alt` itself.

### 2. The judge gives a narrative's page from its tables

A new module, `crates/judge/src/page.rs`, gives
`narrative(db, claim, version, address) -> Result<Option<Page>, Failure>`.
It reads the claim through `tables::load_state_for`, and gives `None`
where the claim is not a narrative or has no version `version`. It
reads again with the names of the claims that the version includes,
reads the body through `tables::blob`, splits it with
`narrative::paragraphs`, writes each paragraph with
`html::paragraph(&events, &images, address)`, and places each included
claim after the first paragraph whose `names` holds it, in the order of
the version's includes. The included claims that no paragraph names are
`unnamed`, in the same order. Each included claim gives the version
that the narrative includes, not its claim's accepted version, so a
reader sees what the person accepts with the narrative
(`the-accept-of-a-narrative-accepts-the-claims-it-includes`).

An include always names a version that the store holds, since the judge
refuses a proposal whose edge names one it does not hold. Where the
tables still lack it, the page is not run and says which version it
lacks, as a missing blob is.

Boom proposes this as the decision
`booms-judge-crate-gives-a-narratives-page`.

- Not taken: the page as a table that the materializer writes for each
  event. A view kept as a table drifts from the log
  (`views-computed-from-the-ledger`), and each store builds its tables
  again for the new table.
- Not taken: `boom page` keeps its placement, and the cloud's page
  places the claims in TypeScript. The cloud's design rules it out, and
  two placements drift apart
  (`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`).

### 3. The form of a page

`Page::json` gives one JSON object:

| key | value |
|---|---|
| `claim`, `version` | the narrative's name and the version of the page |
| `paragraphs` | each paragraph, in order |
| `paragraphs[].number`, `.kind`, `.fingerprint` | as `boom show --json` gives the paragraph |
| `paragraphs[].html` | the paragraph's HTML, by decision 1 |
| `paragraphs[].claims` | each included claim that the paragraph names first |
| `unnamed` | each included claim that no paragraph names |
| claim's `claim`, `version` | the included claim's name and the version that the narrative includes |
| claim's `kind`, `statement`, `status` | that version's kind, statement and status, as `boom show` names them |

A diagram is marked by its element, `<pre class="mermaid">`, as
`boom page` marks it, so the paragraph's `kind` stays `code`
(the narratives spec, "A diagram in a body is its source").

`host::narrative(claim, version, address, db)` gives the JSON text of
the page, or `null`. `wasm.rs` exports `narrative(claim, version,
address, read)` over it, throwing an `Error` with the failure's words, as
`waiting` and `closed` do.

### 4. boom page draws from the judge's page

`narrative_page` keeps its head, its forms, its notes, its accept and
its neighbors. It takes the paragraphs and the placement from
`boom_judge::page::narrative(conn, name, &version, &format!("{base}/images/sha256-"))`:
each `<section class="p">` holds the paragraph's `html`, each claim box
follows the paragraph whose `claims` give it, and the claims of
`unnamed` follow the body under "Claims it includes that no paragraph
names". `claim_box` keeps reading the body and the accepted version of
each claim from its own state, and writes the body with
`html::markdown`. `boom page` refuses a name that is not a narrative
before it asks the judge, as it does now, so a `None` from the judge is
a version that the narrative does not have.

The page's tests in `crates/boom/src/tests/page.rs` stand as they are
written and pass, and a new test holds each paragraph of a page to the
judge's.

### 5. The examples give `pages`, and one example holds every part

Each example gains `pages`, written by `write_examples` from the replay
after `closed`: for each row of `versions` whose claim's `kind` is
`narrative`, by its `proposed_in`, the judge's page with the address
`blob:sha256-`. That address writes each image as the body names it, so
an example's HTML loads nothing from any host, and every reader asks the
module for the same page.

No example that stands holds a diagram, raw HTML, a table, a quote or a
claim that a paragraph names, and its events stay as written
(`events-are-appended-never-changed`). A new example, `pages`, from its
own scenario, holds one narrative whose body has a heading, a paragraph
that names an included claim, an image beside the body, a fenced
`mermaid` block, a block quote, a table, a `<script>` block, a list of
two items and a second paragraph that names the same claim, and which
includes a second claim that no paragraph names. `not_held` adds a
paragraph of each kind, a diagram, an image, a claim after its paragraph
and a claim that no paragraph names.

boom's `tests::examples` holds the native build to each example's
`pages`. `examples.test.mjs` asks the module for the page of each
version that the example's `pages` names, compares each, and holds that
`pages` names every version of a narrative in the example's `versions`.

Boom proposes a new version of
`boom-publishes-example-ledgers-that-its-tests-replay` that names the
narratives' pages among what an example holds.

### 6. The behaviors are proved in boom's narratives test

`tests::narratives` runs each behavior of the judge's page through a
place's commands and reads `boom_judge::host::narrative` on its store,
each test's name starting `the_judges_page_`, so one filter runs them.
The writer's scenarios are unit tests of `html` in the judge.

## Risks / Trade-offs

- [The cloud decodes the page by a schema that refuses a key that it
  does not hold] → The form is fixed by decision 3 and by each example's
  `pages`, which the cloud's tests read at its pin of boom. A later key
  is a change that names it.
- [A link's address that runs code, `javascript:`, reaches a host's
  page] → `boom page` serves under its policy, which runs no script but
  its own, and the cloud's page lets the HTML in only through DOMPurify,
  which drops such a link.
- [The module grows by the HTML writer] → pulldown-cmark's writer is
  already a part of the crate's dependency, and the module stays built
  for size (`booms-webassembly-judge-is-built-for-size`).
- [A reader of `examples/` that holds the keys of an example to a fixed
  list refuses `pages`] → `pages` is one more key of each file, and no
  key leaves. A reader in another repository meets it when it moves its
  pin of boom.

## Migration Plan

Nothing in a store changes. The cloud's page reads the export once its
pin of boom moves to a revision that holds it
(`the-clouds-shell-builds-booms-judge-from-booms-flake-at-the-pins-revision`).
