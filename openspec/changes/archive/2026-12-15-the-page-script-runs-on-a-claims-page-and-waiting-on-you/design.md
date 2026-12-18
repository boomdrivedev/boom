## Context

See proposal.md, Why. The claims that this design follows:

- `no-page-loses-what-a-person-has-typed` (accepted): no page reloads,
  redraws or moves away from a form that a person has open.
- `a-wait-or-a-failure-shows-where-the-person-acted` (accepted): the
  wait shows at the form that was sent, and the rest of the page stays
  as it was.
- `what-a-person-does-on-a-page-is-proved-in-a-browser` (accepted):
  each behavior is driven in a browser, with the script on and off.
- `each-act-has-one-design-on-every-page` (accepted): the wait for a
  note or a batch's act reads the same on each page that offers it.
- `a-note-on-the-page-is-on-a-whole-paragraph` (accepted): the note
  form has one box, and the script reads no selection.
- `an-act-a-page-lets-go-leaves-nothing-running` (accepted): at the
  bound, the page ends the key's program and each program that it
  started.
- `the-page-script-keeps-the-forms-that-the-person-opened` (proposed):
  what the script sends with a form while the key waits.

It departs from `boom-pages-own-script-runs-on-a-narratives-page-alone`
(accepted), which keeps boom's page script off a claim's page and off
"Waiting on you". Those pages now hold forms that the person's key
signs, and only the script keeps their other forms while the key waits.
The decision
`boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you`
supersedes it, and waits on the person.

## Goals / Non-Goals

**Goals:**

- A claim's page and "Waiting on you" hold the page while a key waits,
  as a narrative's page does.
- The reason that the person wrote on another batch's form survives the
  answer to an act.
- A browser proves both pages at a phone's width and a desktop's.

**Non-Goals:**

- The note's touch. The key signs each note of the page, as before. The
  unit `boom-page-signs-only-the-end-of-a-round` of boomdrive-design
  owns `a-note-takes-no-touch-and-the-end-of-a-round-takes-one`.
- Selected words. A note from the page is on its whole paragraph.
- The book page, the page of a search and the claims' views: they hold
  no form that a key signs, and load no script.

## Decisions

1. **The script runs on each page that holds a form that the key
   signs.** A claim's page and "Waiting on you" load it, with the
   `<template>` of the box where the page gives such a form. Not taken:
   a second, smaller script for those pages. One script gives one
   design for the wait on every page, and the figures' viewer and
   mdBook's keys do no harm where a page has no figure.
2. **A batch's reason is kept by `keep` and `keep-words`.** The script
   sends the reason of each other batch's form that holds words, with
   the batch's place, `<shape>-<name>`, as it sends an open note form's
   words with `p<n>`. A kept place is kebab case, as both kinds of place
   are. Not taken: fields `keep:<place>:<field>` for each field. A
   batch's form has one field of words, so the pair that a note form
   uses carries it.
3. **Try again is a batch's form.** The form in a batch's box after a
   timeout or a failure has the class `round`, the batch's place and its
   act, so the script shows the wait at it and disables the page's other
   forms. Not taken: no script on Try again, where the box that says the
   signature timed out stays up while a new signature waits.
4. **The browser's key signs by itself.** `key.mjs`, run by bun in the
   place of `ssh-keygen`, signs with the soft key's seed once the test
   touches it, and starts a program of its own, so the test sees that
   the page ends both at the bound. Not taken: the note test's shell
   stand-in, whose signatures the Rust test writes, and which starts no
   program of its own.

## Risks / Trade-offs

- A claim's page answers the keys `/` and `s` with the search, and
  shows a figure of its body over the window, as a narrative's page
  does. The keys act in no field, so a person who types meets none of
  them.
- The path of Boom's settings on "Waiting on you" is given whole, with
  no place to break, so a long path reaches past a phone's window. The
  box that asks for the touch wraps its words, and the browser test
  holds only that box to the window's width.

## The claims

- `boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you`,
  a decision that supersedes
  `boom-pages-own-script-runs-on-a-narratives-page-alone`.
- `the-page-script-keeps-the-forms-that-the-person-opened`, a version
  that amends its newest draft: the script keeps each other batch's
  reason, on each page that loads it.
