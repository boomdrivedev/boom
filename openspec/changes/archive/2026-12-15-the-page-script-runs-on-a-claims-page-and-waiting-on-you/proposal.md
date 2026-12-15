## Why

boom page holds the page while a person's key waits for a touch on a
narrative's page alone. The page script shows the box that asks for the
touch at the form that was sent, disables the page's other forms, and
sends the words of each other open note form, which the page of the
answer draws open again
(`the-page-script-keeps-the-forms-that-the-person-opened`).

A claim's page and the view "Waiting on you" hold forms that the key
signs too: a note form on each paragraph of a claim's version, and the
Accept, Send back and Drop of each batch. They load no script
(`boom-pages-own-script-runs-on-a-narratives-page-alone`). While a key
waits there, the page shows nothing at the form, the other forms take
words that the page of the answer loses, and the reason that the person
wrote on another batch is gone once the answer comes
(`no-page-loses-what-a-person-has-typed`,
`a-wait-or-a-failure-shows-where-the-person-acted`).

The fix `a-waiting-key-keeps-the-pages-forms-and-is-freed-at-its-bound`,
which was not landed, held the page script on those two pages and their
browser test. This change carries those two pieces onto main's page as
it stands: a note on the page is on its whole paragraph
(`a-note-on-the-page-is-on-a-whole-paragraph`), and the key signs each
note.

## What Changes

- **A claim's page and "Waiting on you" load the page script.** Each
  holds the `<template>` of the box that asks for the touch where the
  page gives a form that the person's key signs.
- **The page script keeps a batch's reason.** It sends the reason of
  each other batch's form that holds words, as `keep` and `keep-words`,
  and the page of the answer gives that form again with its reason, one
  time.
- **Try again is a batch's form.** The form that a batch's box gives
  again after a timeout or a failure names the batch's place and act,
  so the page script holds the page for it as for the batch's own form.
- **The browser proves the two pages.** `forms.spec.cjs` drives a
  claim's page and "Waiting on you" at a phone's width and a desktop's,
  with a key, `key.mjs`, that signs once the test touches it and starts
  a program of its own, as `ssh-keygen` starts `ssh-sk-helper`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narrative-page`: the pages that load the page script, what the
  script keeps while a key waits, and the view "Waiting on you", which
  now loads it.

## Impact

- `crates/boom/src/page/claims.rs`, `crates/boom/src/page/waiting.rs`:
  the page script and its `<template>`, and a batch's reason drawn again.
- `crates/boom/src/page/touch.rs`: a kept form at a batch's place, and
  Try again as a batch's form.
- `crates/boom/assets/page/page.js`: each other batch's reason kept.
- `crates/boom/tests/browser/forms.spec.cjs`,
  `crates/boom/tests/browser/key.mjs` and
  `crates/boom/tests/end_to_end/page.rs`: the browser test of the two
  pages; `crates/boom/src/tests/support.rs` writes the soft key's seed
  for `key.mjs`; `treefmt.nix` formats the crate's `.mjs`.
- `README.md`: which pages run the script.

No dependency, part of the repository or version of the store's schema
is added. The file type `.mjs` of the crate is formatted by Biome, as
the judge's is.
