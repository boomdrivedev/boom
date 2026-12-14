## Why

On 2026-12-13 the person sent a note on `boom page`, boom 0.39.0, drive
`32eaa027-ca86-8bc8-aaa8-f77481c0a7c1`. Their words: "i tried submitting
a note on the boom page and it asked me to unlock 1password and then it
seemed to crash/lockup the boom page."

A note is signed with the person's key. `boom page` ran the key's
passphrase program, 1Password, and then `ssh-keygen` waited at "Confirm
user presence for key ECDSA-SK". That prompt goes only to the terminal
that runs `boom page`, here a background shell that the person could not
see. The page serves one request at a time and signed inside the
request of the form, so it showed nothing and answered nothing while the
key waited. Nothing told the person to touch the key, and nothing ended
the wait.

## What Changes

- **The page signs on a thread of its own.** Each act of the page that
  a person's key signs, a note and a batch's Accept, Send back and Drop,
  signs on its own thread, through the path that the commands take, one
  act at a time. The page answers each other request while the key
  waits.
- **The page asks for the touch where the act was made.** The form's
  answer comes once the act has ended or its key waits: 303 to the
  paragraph, or to the batch on the page that its form is on. While the
  key waits, that place says "Touch your security key to sign the
  note.", names the key of Boom's settings, and the page asks itself
  again every 2 seconds, with no script.
- **The wait is bounded.** Once the key has waited 120 seconds the page
  lets the signature go: no act is written, and the place says that the
  signature timed out, with Try again and the note's words. A touch that
  comes after it writes nothing. Another act while a key waits answers
  409.
- **A signature holds no store.** `Store::sign` lets go of a store that
  the command holds alone while the key waits, as it closes a connection
  to `boom host`, and opens the store again once the key has signed. A
  command in a terminal waits on the key with no bound, as before.
- **A batch's act goes back to its page.** The form of a batch's acts
  names its page, `back`, and its act answers 303 to `<back>#<batch>`,
  where it answered to `<base>/waiting`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narrative-page`: the page asks for the key's touch at the place of
  the act, lets the signature go at its bound, and sends an act back to
  its batch on the page that its form is on.
- `boom-host`: a command lets go of a store that it holds alone while a
  person's key signs.

## Impact

- `crates/boom/src/sign.rs`: `Touch`, a signature's wait that its
  waiter may bound, and `TOUCH_FOR`, the page's bound.
- `crates/boom/src/store.rs`: `Store::sign` lets go of every store and
  ends at its wait's bound; `Store::waits_with` sets the wait.
- `crates/boom/src/page.rs` and `crates/boom/src/page/touch.rs`: the
  page's acts sign on threads of their own, the box at the place, the
  page's refresh while the key waits, and the server's keys, shared
  between threads.
- `crates/boom/src/page/waiting.rs` and `crates/boom/src/page/claims.rs`:
  the box at a batch and at a paragraph, and the batch's `back`.
- `crates/boom/src/tests/`: `page_touch.rs`, a test in `host.rs`, the
  page's harness, and test keys shared between threads.
- `README.md` and `CLAUDE.md`: a signature holds no store, and the page
  asks for the touch.

No dependency, part of the repository, file type or version of the
store's schema is added.
