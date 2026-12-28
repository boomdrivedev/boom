## Why

On 2026-12-14 the person tested `boom page` on deneb at `de6286a1`
(the fix `the-page-asks-for-the-key-touch-and-recovers`). Their words:
"the page seems to be constantly refreshing and the opened-up place to
put a note disappears after the refresh ... I don't know why there are
two text boxes or how I'm supposed to use them".

- While a person's key waited for a touch, the page reloaded itself
  every 2 seconds, for up to 120 seconds, and each reload wiped the
  note form that the person had opened. narrative-page's requirement
  "The page asks for the key's touch where the act was made" asks for
  that reload.
- The note form held two boxes: a typed quote, "the words you mean, as
  the paragraph writes them", and the note.
- The first note's key timed out at 120 seconds. boom let the signature
  go, but the `ssh-keygen` that it started kept waiting and held the
  YubiKey, so each later note failed with "Couldn't sign message: device
  not found". The person never saw that the key wanted a touch: they
  answered a 1Password prompt, and the page's words read to them as an
  error.

Design (boomdrive-design) ruled on each, and the person accepted the
claims of its rulings in entry 5168:
`no-page-loses-what-a-person-has-typed`,
`a-wait-or-a-failure-shows-where-the-person-acted`,
`each-field-says-what-it-takes-in-the-persons-words`,
`an-act-a-page-lets-go-leaves-nothing-running` and
`what-a-person-does-on-a-page-is-proved-in-a-browser`.

## What Changes

- **A waiting key never reloads the page.** No meta refresh. The
  form's `POST` waits for the key, on a thread of its own, while the
  page answers each other request. boom answers it once the key signs,
  303 to the place, which shows the note; or once the bound passes, 303
  to the place, which says "The signature timed out." with the form and
  its words again. The bound, the thread of each act and the 409 for a
  second act stay.
- **The page script holds the page while the key waits.** On a
  narrative's page, when a form is sent, the script shows "Touch your
  security key to sign the <act>." at that form, and disables the
  page's other note and act forms until the answer comes. It sends,
  with the form, the words of each other note form that is open, and
  the page of the answer gives those forms open with their words.
  It reads only the page and asks for no resource: the `POST` is the
  browser's own request, and the policy of the page is unchanged.
- **Without a script,** each form says beside its button that the key
  will ask for a touch.
- **The note form has one box.** The note box, labelled "Your note on
  ¶<n>", and a hidden field `selected`. On a narrative's page, the
  script puts the words that the person selected inside a paragraph in
  `selected` when they open its form, and shows them above the box as a
  quote with Clear. Without a script, the note is on the whole
  paragraph.
- **The bound frees the key.** boom page signs each act through its own
  program, `boom sign`, run in a process group of its own under
  weir-bounded, which signs through weir-sign. At the bound boom ends
  that group, `ssh-keygen` and each program that it started with it,
  and answers the form once the group has gone.
- **A key's failure says what to do.** Where the key's program fails,
  the place says so in the person's words, keeps the form with their
  words, and gives the program's own words under them. For "device not
  found": "Boom couldn't reach your security key. Check that it's
  plugged in, then try again."
- **The wait names the key as the person knows it.** "Touch your
  security key when it blinks", with its kind, as `ECDSA-SK`, and its
  fingerprint, as `ssh-keygen` names it, and the passphrase program of
  Boom's settings where they name one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narrative-page`: the note form, the wait for the key's touch, the
  bound that ends the key's program, and the failure of the key's
  program.

## Impact

- `crates/boom/src/sign.rs`: a signature's wait holds a halt that its
  bound sets; boom's seam of keys gives a signer bound to a wait, and
  the person's `ssh-keygen` signs as `boom sign`, a process of its own.
- `crates/boom/src/cli.rs`: the hidden command `boom sign`, and the
  hidden option `boom page --touch-for <seconds>`, which a test sets.
- `crates/boom/src/page.rs`, `crates/boom/src/page/touch.rs`,
  `crates/boom/src/page/waiting.rs`, `crates/boom/src/page/claims.rs`:
  the form's answer once the act ends, no refresh, the note form, the
  words of the wait and of a failure, and the forms kept open.
- `crates/boom/assets/page/page.js`: the selection, the quote, the wait
  at the form and the forms kept open.
- `crates/boom/src/tests/`, `crates/boom/tests/end_to_end/page.rs` and
  `crates/boom/tests/browser/`: the page's tests, and Playwright tests
  of the note form and of the wait, against a stand-in `ssh-keygen`
  that holds the key until it is touched.
- `README.md` and `CLAUDE.md`: what the page does while the key waits.

No dependency, part of the repository, file type or version of the
store's schema is added: weir-bounded is a dependency already.
