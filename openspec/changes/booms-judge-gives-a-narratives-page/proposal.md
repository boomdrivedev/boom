# Proposal

## Why

The cloud's drive page opens a narrative batch's card to the narrative's
page, and the person reads the narrative there before they accept it
with their key
(`a-narrative-batchs-card-opens-its-narratives-page-in-the-drawer`).
Only `boom page` writes that page today: Boom's judge splits a body into
paragraphs, but `boom page` writes each paragraph's HTML and places each
included claim. The page runs the judge as WebAssembly, and no other
language holds a copy of the judge
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`), so the
page has no way to draw a narrative as `boom page` draws it.

## What Changes

- `boom-judge` gives a narrative's version as its page, from the store's
  tables alone: each paragraph of its body with its number, its kind,
  its fingerprint and its HTML, and after each paragraph the included
  claims that it names first, each with its claim, the version that the
  narrative includes, its kind, its statement and its status. The
  included claims that no paragraph names follow the last paragraph.
  A version that the tables do not hold as a narrative's gives no page.
- The writer of a paragraph's HTML moves from `boom page` into the
  judge, unchanged: raw HTML as text, each `mermaid` block as
  `<pre class="mermaid">` with its source as text, each image that the
  version names as `<img>`, and each other image as its words. The
  host gives the address that the judge puts before an image's
  fingerprint, so `boom page` and the cloud each serve the image from
  their own path.
- The WebAssembly module exports `narrative(claim, version, address,
  read)`, which gives the page as JSON text through the host's read,
  or `null`.
- `boom page` writes a narrative's paragraphs and places its included
  claims from the judge's page. Its page reads as it did.
- Each example of `examples/` gives `pages`, the page of each version of
  a narrative that its tables hold. A new example, `pages`, holds a
  narrative whose page has a paragraph of each kind, a diagram, raw
  HTML, an image, a claim that two paragraphs name and a claim that no
  paragraph names. boom's test holds the native build to each
  example's `pages`, and bun holds the WebAssembly build to it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `judge`: the judge gives a narrative's page and writes its paragraphs'
  HTML, and the WebAssembly module exports the page.
- `ledger-examples`: each example also gives `pages`, and together the
  examples hold a page with a paragraph of each kind, a diagram, an
  image, a claim at its paragraph and a claim that no paragraph names.
- `narrative-page`: `boom page` writes a narrative's paragraphs and
  places its included claims from the judge's page.

## Impact

- Code: `crates/judge/src/html.rs` (new, the writer of a paragraph's
  HTML), `crates/judge/src/page.rs` (new, a narrative's page),
  `crates/judge/src/narrative.rs` (the address of an image in a body),
  `crates/judge/src/host.rs` and
  `crates/judge/src/wasm.rs` (the export `narrative`),
  `crates/boom/src/page.rs` (draws from the judge's page) and
  `crates/boom/src/image.rs` (takes the address of an image from the
  judge).
- Tests: `crates/boom/src/tests/narratives.rs`,
  `crates/boom/src/tests/page.rs`, `crates/boom/src/tests/examples.rs`
  and `crates/judge/tests/wasm/examples.test.mjs`.
- Examples: each file of `examples/` gains `pages`, and
  `examples/pages.json` is new. No event, table, batch that waits or
  closed batch changes in an example that stands.
- Pages: `README.md`, `CLAUDE.md` and the description of
  `crates/judge/Cargo.toml`.
- The cloud's page reads the export once its pin of boom moves to a
  revision that holds it. No command's answer changes, and the store's
  schema and tables stay as they are.
