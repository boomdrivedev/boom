## Context

See proposal.md, Why. The claims that this design follows, each
accepted:

- `a-note-on-the-page-is-on-a-whole-paragraph`: a note on every page is
  on one whole paragraph, the page selects no words, and the form has
  one box labelled with its paragraph.
- `each-field-says-what-it-takes-in-the-persons-words`: the box keeps
  its visible label.
- `no-page-loses-what-a-person-has-typed`: the page script still keeps
  each other open note form, by its words.
- `what-a-person-does-on-a-page-is-proved-in-a-browser`: the browser
  test proves the form, with the script on and off and at a phone's
  width.
- `a-note-is-on-a-paragraph-of-any-claims-version`: `boom note
  --selected` still writes a note on selected words, and the judge
  still finds them in the paragraph's words.

## Goals / Non-Goals

**Goals:**

- The note form of boom page has one box, and nothing that takes
  selected words.
- A note sent from the page holds no selected words.

**Non-Goals:**

- The note's touch. The key signs each note of the page, as before.
  `a-note-takes-no-touch-and-the-end-of-a-round-takes-one` is the work
  of a change of its own.
- The keys of a review (`one-cursor-walks-a-review-by-keys-on-every-page`)
  and the lines of a key's wait
  (`the-wait-for-a-key-reads-the-same-on-every-page`).

## Decisions

1. **boom takes no field `selected` from the page's form.** The `POST`
   of a note writes it on its whole paragraph, whatever fields come
   with it. Not taken: refuse a form with `selected`, 400. The page
   sends no such field, so a refusal guards nothing a person meets.
2. **The page script reads no selection.** It keeps each other open
   note form by `keep` and `keep-words` alone.
3. **A note on selected words keeps its box.** A note that `boom note
   --selected` wrote gives its words marked in the note's box, as the
   judge's page gives them. The page marks no words in a paragraph's
   own text.

## Risks / Trade-offs

- A note on a long code block or table points at the whole block; its
  writer quotes the line they mean, as the accepted decision says.

## The claims

Each claim that the fix
`the-page-waits-for-a-touch-without-reloading-and-frees-the-key`
proposed, held to the claims that the person accepted in entry 5287:

- `the-page-asks-for-the-touch-where-the-act-was-made`, a new version.
  The acts that the key signs end a round
  (`a-note-takes-no-touch-and-the-end-of-a-round-takes-one`). The place
  shows the lines of `the-wait-for-a-key-reads-the-same-on-every-page`.
  The key is the one of
  `timbers-key-store-decides-which-key-signs-and-an-ssh-key-is-the-fallback`.
- `the-page-script-keeps-the-forms-that-the-person-opened`, a new
  version: no `keep-selected` and no quote (decision 2), and the lines
  of the wait at each form whose act the key signs.
- `boom-page-signs-through-a-process-of-its-own-that-it-ends-at-the-bound`,
  a new version: it holds where boom page signs with an SSH key of
  Boom's settings.
- `the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes`
  and `a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`:
  their words, under the new version of their cause.
