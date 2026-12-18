# Design

## Context

See proposal.md, Why, for the failure of 2026-12-13.

`boom page` serves its requests on one thread, with `tiny_http`. A note
(`write_note`) and a batch's act (`cli::write_act`) read the store,
have the key of Boom's settings sign, and append, inside the request
of the form
(`boom-page-signs-the-acts-that-end-a-round-with-the-key-of-booms-settings`).
Each signature goes through `Store::sign`, which closes the command's
connection to `boom host` or to the holder while the key waits, and
opens the store again once it has signed
(`a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`,
the landed fix `a-persons-act-commits-where-boom-host-ends-while-the-key-signs`).
A command that holds the store alone held it on.

weir-sign runs `ssh-keygen -Y sign` in the caller's process, and passes
its standard error to the caller's, so the person sees the key ask for
a touch on the caller's terminal
(`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`).
Its decision says: "`ssh-keygen` waits for the touch with no limit of
weir's. The authenticator ends the wait when no one touches the key."
Boom signs through it and keeps no copy of that code
(`boom-signs-and-checks-a-persons-act-through-weir-sign`).

## How long a key waits for a touch

Read on 2026-12-13:

- **ssh-keygen(1)**, <https://man.openbsd.org/ssh-keygen.1>: no time
  limit for the touch. `-Y sign` names none, and FIDO authenticators
  "generally require the user to explicitly authorise operations by
  touching or tapping them".
- **OpenSSH's FIDO middleware**, `sk-usbhid.c` of openssh-portable
  (`$OpenBSD: sk-usbhid.c,v 1.51`): `sk_sign` calls
  `fido_dev_get_assert` with user presence asked, and the file never
  calls `fido_dev_set_timeout`. Its one limit, `SELECT_MS` of 15000
  ms, bounds the choice of a key by touch where several are plugged in.
- **libfido2**, `fido_dev_set_timeout(3)`: "If ms is -1, then libfido2
  may block indefinitely. This is the default behaviour."
- **CTAP 2.1**, <https://fidoalliance.org/specs/fido-v2.1-ps-20210615/fido-client-to-authenticator-protocol-v2.1-ps-20210615.html>,
  User action timeout: "The duration of this timeout is chosen by the
  authenticator but MUST be at least 10 seconds. Thirty seconds is a
  reasonable value." Over NFC, "There is an associated NFC user
  presence maximum time limit of two minutes (120 seconds)." A CTAP1
  (U2F) key asks the host to poll while presence is not yet given, and
  the spec names no limit on that poll.
- **Yubico**: its FIDO pages give no time for a touch; the one time
  that they give, five seconds, is the long touch of a reset.

So OpenSSH and libfido2 put no bound on the wait. A FIDO2 key ends it
after at least 10 seconds, likely 30, and a U2F key polled by libfido2
never does. The passphrase program, 1Password here, runs before the
key and has no bound either.

## Goals / Non-Goals

**Goals:**

- The page says, at the place of the act, that the key waits for a
  touch, and names the key.
- The page answers while the key waits, and takes another act once the
  wait has ended.
- The wait is bounded: past it, no act is written, the page says the
  signature timed out, and offers to try again.
- Every act of the page that signs takes the path that the commands
  take.

**Non-Goals:**

- Ending `ssh-keygen` at the bound. weir-sign runs it and waits for its
  end, and the authenticator ends a FIDO2 key's wait. A bounded run of
  `ssh-keygen` belongs to weir-sign, for each tool that signs through
  it, as a change of weir's.
- A bound on a command's wait in a terminal. The person sees
  `ssh-keygen`'s prompt there, and ends the command themselves.
- A passphrase asked on the page. The key's passphrase program asks.

## Decisions

### 1. The page signs each act on a thread of its own, one at a time

`Server::signed` starts the act on a thread, `boom-page-sign`, which
opens the store, reads and judges the act, and has the key sign it
through `write_note` or `write_act`, as `boom note`, `boom accept` and
`boom reject` do. The thread that serves the page waits until the act
has ended or its key waits on the person, and answers the form then:

- ended and written, or its key waits: 303 to the place of the act;
- refused before the key: 400 with the words, as before; not run: 500;
- another act's key waits: 409, and nothing is written.

The server holds its keys as `Arc<dyn Keys + Send + Sync>`, so the
thread takes them. One act at a time: a security key signs one act at
a time.

Options not taken:

- **A script on the form**, which shows the words and waits on `fetch`.
  The page's notes are plain forms, its script runs on a narrative's
  page alone (`boom-pages-own-script-runs-on-a-narratives-page-alone`),
  and the view "Waiting on you" holds no script.
- **A response that streams the words, then the result.** The request's
  thread waits on the key, so the one thread that serves the page is
  held, and a server of many threads holds the store for each.
- **The page runs the command of the act as its own process**, in a
  group of its own under weir-bounded, killed at the bound. Each act
  would pass its words on a command line, `ssh-keygen` would lose the
  terminal's passphrase prompt, and the page's tests would need the
  binary.

### 2. The page asks for the touch at the place of the act

The place is the paragraph, `<page>#p<n>`, or the batch,
`<back>#<shape>-<name>`, on the page that the form is on. Each page
that the place is on draws, at it, one box from `Server::viewing`:

- while the key waits: "Touch your security key to sign the note.",
  the key of Boom's settings as the settings write it, under `~/` where
  it is in the home, that its passphrase program may ask first, and the
  bound. The page holds `<meta http-equiv="refresh" content="2;
  url=<place>">`, which the page's policy lets run with no script.
- once the signature timed out: "The signature timed out. No touch came
  within 120s, so the signature was abandoned, and no note was
  written.", with the act's form again, its fields as sent, the note's
  words in a text area, and Try again.
- once the act was refused or not run after the key: "The note was not
  written." with why, and Try again.
- once it was written: nothing; the page shows the note.

A box that ends is shown once. "Touch your security key" are the
family's words: timber's and Boomdrive's consoles say them.

### 3. The bound is 120 seconds, and a signature past it writes nothing

`sign::Touch` is a signature's wait. `Store::sign` begins it before the
key asks for the person and ends it once the key has signed; the page
lets it go once the key has waited its bound. Each step takes one lock,
so a signature counts only where it came within the bound and the page
had not let it go: a late one is refused, and nothing is written. The
page lets it go when it draws the place past the bound, or when another
act comes.

`sign::TOUCH_FOR` is 120 seconds, the NFC presence limit of CTAP 2.1,
the longest that the spec gives an authenticator. It is four times the
30 seconds that CTAP calls reasonable for a key's own wait, which leaves
the passphrase program its time before `ssh-keygen` reaches the key, so
the page never cuts a touch that a FIDO2 key would still take. A wait
past it is a U2F key that libfido2 polls with no end, a passphrase
program left open, or a person who has gone.

The thread of a signature let go runs on until `weir-sign`'s
`ssh-keygen` ends, as its decision says: the authenticator ends a
FIDO2 key's wait. Its store is let go (decision 4), so the page's next
act writes meanwhile.

Options not taken:

- **30 seconds**, CTAP's reasonable value: a passphrase program that
  takes 20 seconds leaves the key 10.
- **The authenticator's own end alone**: a U2F key and a passphrase
  program never end.

### 4. A signature holds no store

`Store::sign` lets go of a store that the command holds alone, as it
closes a connection to `boom host` or to the holder, and opens it again
as a write opens it once the key has signed. A store held alone that
another opening of the thread shares is held on. Each other command
then reads and writes the store while the key waits, and the act
commits at the base that it then reads
(`a-signed-act-links-only-what-is-fixed-when-it-is-signed`).

This departs from decision 2 of the change
`a-persons-act-commits-where-boom-host-ends-while-the-key-signs`, which
held the store on, since no other process ends that hold. The page's
thread holds it now: a key that never answers would hold the store, and
each write of the page and of each other command would wait on it.

### 5. A batch's act goes back to its batch

The form of a batch's acts names its page in `back`, as the bar's Send
does, and the act answers 303 to `<base><back>#<shape>-<name>`;
`<base>/waiting#<shape>-<name>` where the form names none. A narrative's
page holds its batch's acts under `id="<shape>-<name>"`.

## Risks / Trade-offs

- A thread of a signature let go, and its `ssh-keygen`, run on until
  the key's program ends. A second `ssh-keygen` may then find the key
  busy, and the page says why it did not sign, with Try again.
- The page asks itself again every 2 seconds while a key waits, and
  draws the page each time from the views.

## The claims

- `the-page-asks-for-the-touch-where-the-act-was-made`, a new
  invariant: decisions 1 and 2.
- `the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes`,
  a new decision: decision 3, with the sources above.
- `a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`,
  a new version: decision 4.
