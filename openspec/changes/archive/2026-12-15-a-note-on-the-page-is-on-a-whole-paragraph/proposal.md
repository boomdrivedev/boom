## Why

On 2026-12-14 the person accepted
`a-note-on-the-page-is-on-a-whole-paragraph`, in
`how-a-page-of-the-family-treats-a-person`. A note on every page is on
one whole paragraph of a version. The page selects, anchors and
highlights no words, and a person who means a few words quotes them in
the note. The person's words: "I personally think the whole paragraph
should start. We could come back and add all of the fancy annotations
later but I'm more focused on fast keyboard navigation".

boom page's note form holds one box and a hidden field `selected`. On a
narrative's page, the page script fills `selected` from the person's
selection when they open a form, and shows the words above the box as a
quote with Clear. The accepted decision rules that out.

## What Changes

- **A note form is on a whole paragraph.** The form holds one box, the
  note, labelled "Your note on ¶<n>", and no field `selected` and no
  quote. A note sent from the page holds no selected words: boom takes
  no field `selected` from the form.
- **The page script reads no selection.** It shows no quote and no
  Clear, and keeps each other open note form by its words alone,
  `keep` and `keep-words`.
- **A note that the command wrote keeps its words.** `boom note
  --selected` still writes a note on selected words, and the page gives
  them in the note's box, marked between the words before and after
  them.

The note's touch is unchanged: the key signs each note.
`a-note-takes-no-touch-and-the-end-of-a-round-takes-one` is the work of
a change of its own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narrative-page`: the note form, the `POST` of a note, and the forms
  that the page script keeps while a key waits.

## Impact

- `crates/boom/src/page.rs`, `crates/boom/src/page/touch.rs`: the note
  form, its `POST` and the forms that the page of the answer draws open.
- `crates/boom/assets/page/page.js`: no selection, quote or Clear.
- `crates/boom/src/tests/page.rs`, `crates/boom/src/tests/page_touch.rs`
  and `crates/boom/tests/browser/notes.spec.cjs`: the note form's tests,
  and a browser test at a phone's width.
- `README.md` and `CLAUDE.md`: a note from the page is on its whole
  paragraph.

No dependency, part of the repository, file type or version of the
store's schema is added.
