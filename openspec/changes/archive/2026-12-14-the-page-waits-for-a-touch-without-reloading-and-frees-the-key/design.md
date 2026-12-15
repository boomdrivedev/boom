# Design

## Context

See proposal.md, Why, for the person's test of 2026-12-14.

`boom page` serves its requests on one thread, with `tiny_http`. Each
act that the person's key signs, a note and a batch's Accept, Send back
and Drop, signs on a thread of its own, one at a time
(`the-page-asks-for-the-touch-where-the-act-was-made`), through
`Store::sign`, which holds no store while the key waits
(`a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`).
The page answered the form as soon as the key waited, 303 to the place,
and the place then asked the page again every 2 seconds with
`<meta http-equiv="refresh">`. After 120 seconds the page let the
signature go
(`the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes`),
but the thread of the signature ran on in weir-sign, which runs
`ssh-keygen` in its caller's process and waits for its end
(`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`,
`boom-signs-and-checks-a-persons-act-through-weir-sign`).

`ssh-keygen -Y sign` with a security key starts `ssh-sk-helper`, which
holds the authenticator through libfido2 until it answers. libfido2
waits with no limit unless its caller sets one, and OpenSSH sets none.
Each starts in the process group of its parent.

The claims that this design follows, each accepted on 2026-12-14:

- `no-page-loses-what-a-person-has-typed`
- `a-wait-or-a-failure-shows-where-the-person-acted`
- `each-field-says-what-it-takes-in-the-persons-words`
- `an-act-a-page-lets-go-leaves-nothing-running`
- `what-a-person-does-on-a-page-is-proved-in-a-browser`
- `a-note-is-on-a-paragraph-of-any-claims-version`, and
  `a-notes-selected-words-are-found-in-its-paragraphs-words`, which
  this change keeps as it is

## Goals / Non-Goals

**Goals:**

- No page reloads itself while a key waits, and no answer to one form
  wipes another form that the person has open.
- The note form has one box, and the person marks words by selecting
  them.
- At the bound, nothing that the act started runs on.
- The wait and the failure say, where the person acted, what the key
  wants and what to do next.

**Non-Goals:**

- A script on the claims' pages or the view "Waiting on you"
  (`boom-pages-own-script-runs-on-a-narratives-page-alone`). There a
  note is on its whole paragraph, and the form says beside its button
  that the key will ask for a touch.
- A bound on a command's wait in a terminal. The person sees
  `ssh-keygen`'s prompt there, and ends the command.
- A passphrase asked on the page. The passphrase program of Boom's
  settings asks.

## Decisions

### 1. The form's answer waits for the act

`serve` answers each `POST` of a note and of a batch's act on a thread
of its own, and every other request on the thread that serves, so the
page answers while a key waits. `Server::signed` starts the act as
before and then waits for it:

- written: 303 to the place, which shows the note, or the batch's new
  state;
- refused before the key waited, as selected words that the paragraph
  does not hold: 400 with Boom's words, as before; not run: 500;
- the key's program failed after the key began to wait, or the bound
  passed: 303 to the place, which says so once, with the act's form and
  its words again (decisions 4 and 5);
- another act's key waits: 409, and nothing is written.

The shell holds no refresh. While the act waits, a page asked for from
elsewhere, another tab or a reload, says at the place that the key
waits, with no refresh.

Options not taken:

- **The page asks itself again, by a refresh or a script's timer.** A
  reload wipes an open form (`no-page-loses-what-a-person-has-typed`).
- **A script that sends the form with `fetch` and draws the answer.**
  It needs `connect-src` in the page's policy, and the script asks for
  a resource, which narrative-page's "boom serves its page script from
  itself" refuses.

### 2. The page script holds the page while the key waits

On a narrative's page, the script listens for the submit of each note
form and each act form of `<main>`:

- It shows, at the form, the box that the page draws hidden in it:
  "Touch your security key to sign the <act>." with the words of the
  key (decision 6).
- It disables each other note form and act form of the page until the
  answer comes, so nothing that the person starts meanwhile is lost.
- Before the browser sends the form, it adds to it, for each other note
  form that is open, the fields `keep`, its place `p<n>`, `keep-words`
  and `keep-selected`. The server keeps them with the act, and the page
  that the answer sends the browser to draws those forms open, with
  their words and their quote. So a form that the person opened on
  another paragraph is still open, with its words, after the first note
  signs.

The `POST` is the browser's own request: the script reads the page and
asks for no resource, and the page's policy is unchanged. Without a
script, each form says beside its button "Your security key will ask
for a touch.", and a form that the person types in while another waits
is lost when the answer comes, as before.

Options not taken:

- **The form's answer in a frame of the page,** which the script reads
  and splices into the page. The policy then needs `frame-src 'self'`,
  each answer draws the whole page a second time in the frame, and the
  script must choose the parts of the page to replace.

### 3. The note form has one box

Each note form holds the hidden `paragraph` and `selected`, a quote of
the selected words, hidden while it is empty, with Clear, and one
`textarea`, `words`, labelled "Your note on ¶<n>". On a narrative's
page, the script reads the selection when the person opens a form, by
its summary, and where the selection lies inside the words of that
paragraph, the statement's `<h1>` or the paragraph's `.text`, it puts
the selected words in `selected`, each run of white space one space, and
shows them in the quote. Clear empties both. A selection outside the
paragraph puts nothing there. The judge's matching of the words stays
(`a-notes-selected-words-are-found-in-its-paragraphs-words`).

A click on the summary takes the selection away in some browsers before
the form opens, so the script reads it on the `pointerdown` of the
summary too, before it goes.

### 4. The bound ends what the act started

`sign::Touch`, a signature's wait, holds a `weir_bounded::Halt`, which
its bound sets once it lets the signature go. boom's seam of keys
gives a signer bound to a wait, `Keys::bounded`. For the person's
`ssh-keygen`, that signer runs `boom sign --key <key> [--askpass
<program>] [--program <ssh-keygen>]` as its own process, through
`weir_bounded::output_given`: the act on its standard input, the
signature on its standard output, in a process group of its own. That
process signs through weir-sign, as a command does, so boom keeps no
copy of its code. At the halt weir-bounded asks the group to end, gives
it 2 seconds, and kills what is left: `boom sign`, `ssh-keygen`,
`ssh-sk-helper` and the passphrase program. The thread of the act ends,
and the form's answer comes once it has. The key is then free for the
next act.

The waiter sets the halt: the thread that answers the form looks at the
act every 5 ms, and lets the signature go at the bound itself, so no
page needs to be asked for it.

A command in a terminal signs as before, in its own process, with no
bound. A test's keys in software take the halt as a key's end: the
stand-in of a key that waits returns once the halt is set.

Options not taken:

- **weir-sign ends `ssh-keygen` at a halt.** It belongs there for each
  tool that signs through it, as a change of weir's that each tool then
  takes. Until then boom composes weir-sign and weir-bounded, each the
  family's one owner of what it does, and ends the group itself.
- **boom finds the children of its own process and kills them.** It
  races with each new process, and needs `ps` or each system's own
  call.

A key with a passphrase and no passphrase program in Boom's settings
reads the passphrase from the terminal. In a process group of its own,
`ssh-keygen` stops when it reads the terminal, and the page lets it go
at the bound. On the page, such a key signs only through a passphrase
program of the settings.

### 5. A failure of the key's program says what to do

Where the act's key began to wait and its program then failed, the
place says, once, in the person's words, that the act was not written:

- for "device not found": "Boom couldn't reach your security key.
  Check that it's plugged in, then try again.";
- otherwise: "Your security key did not sign the <act>.";

then the program's own words under them, and the act's form again with
its words and Try again: a note's form open with its words and its
quote, a batch's act form with its reason.

### 6. The wait names the key as the person knows it

The box says "Touch your security key to sign the <act>.", then "Touch
your security key when it blinks", the key's kind, `ECDSA-SK` or
`ED25519-SK` as `ssh-keygen` names it in "Confirm user presence for key
ECDSA-SK SHA256:…", its fingerprint, and the key of Boom's settings by
its path. Where the settings name a passphrase program, it names it,
and says that it may ask first and that the touch of the key signs.
Where they name none, it says that a prompt of another program, such as
1Password, is not Boom's. It then gives the bound.

Ruling 5 said that a prompt of another program, such as 1Password, is
not Boom's. Where Boom's settings name a passphrase program, that
program's prompt is Boom's, and it may be 1Password's: the page then
names that program, and says that only the touch signs.

### 7. A test's bound

`boom page --touch-for <seconds>`, hidden from the help, sets the page's
bound, 120 seconds by default
(`the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes`),
so the browser test meets the bound in seconds.

## Risks / Trade-offs

- While a `POST` waits, its browser tab shows that it loads. A page
  with no script then shows the form as the person sent it, and the
  hint beside its button.
- Each `POST` that signs holds one thread until its act ends, at most
  the bound and the group's end, and the page takes one act at a time.
- A form that the person opened is drawn open again by the page of the
  answer, from the words that the script sent: the page reloads once,
  at the answer, and puts the person at the place of the act.

## The claims

- `the-page-asks-for-the-touch-where-the-act-was-made`, a new version of
  the proposed invariant: decisions 1, 2 and 6.
- `the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes`,
  a new version of the proposed decision: decision 4.
- `the-page-script-keeps-the-forms-that-the-person-opened`, a new
  decision: decision 2, with the option not taken.
- `boom-page-signs-through-a-process-of-its-own-that-it-ends-at-the-bound`,
  a new decision: decision 4, with the options not taken.
