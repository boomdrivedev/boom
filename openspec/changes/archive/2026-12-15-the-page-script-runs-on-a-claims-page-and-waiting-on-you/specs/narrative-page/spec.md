## RENAMED Requirements

- FROM: `### Requirement: A narrative's page loads the page script`
- TO: `### Requirement: A page with a form that a key signs loads the page script`

## MODIFIED Requirements

### Requirement: A page with a form that a key signs loads the page script

Each narrative's page, each claim's page and the view "Waiting on you" SHALL load boom's page script once, as `<script src="<base>/page.js">`, whether or not it holds a figure or a form. Where the page gives a form that the person's key signs, it SHALL hold one `<template class="asking">` of the box that the script shows at that form. No other page that boom serves SHALL load the script.

#### Scenario: A narrative's page with no figure

- **WHEN** a narrative's body holds no `mermaid` block and no image, and its page is asked for
- **THEN** the page holds one `<script>` element, whose source is `/<token>/page.js`

#### Scenario: A narrative's page with a diagram

- **WHEN** a narrative's body holds a fenced `mermaid` code block, and its page is asked for
- **THEN** the page holds two `<script>` elements, whose sources are `/<token>/page.js` and `/<token>/mermaid-11.17.2.min.js`

#### Scenario: A claim's page and the view "Waiting on you"

- **WHEN** an invariant's version waits, and its page and `<base>/waiting` are asked for, first with no key in Boom's settings and then with chuck's key there
- **THEN** each page holds one `<script>` element, whose source is `/<token>/page.js`, first with no `<template class="asking">` and then with one

#### Scenario: The book page and the page of a search

- **WHEN** the book page and the page of the search `bolt` are asked for
- **THEN** neither page holds a `<script>` element whose source is `/<token>/page.js`

### Requirement: The person picks batches into one command

Each batch that Boom does not refuse SHALL have a box, `pick`, whose value is `<shape>-<name>` of its head. A form SHALL send `GET` to `<base>/waiting` with each box checked. Above the batches, the view SHALL then give the one command for the picked batches, in their order. Each picked box SHALL stay checked. A value that names no batch that waits SHALL be passed over.

#### Scenario: Two batches picked

- **WHEN** `<base>/waiting?pick=narrative-<narrative>&pick=revision-<cause>&pick=ruling-gone` is asked for
- **THEN** the view gives "The 2 batches you picked, in one sign" and `boom accept <narrative>@<v> --cause <cause>@<v>`, the two boxes checked and the box of the ruling not checked

#### Scenario: Nothing picked

- **WHEN** `<base>/waiting` is asked for with no `pick`
- **THEN** the view gives a box on each batch that Boom does not refuse, and no command of picked batches

### Requirement: The view "Waiting on you" gives the acts that end a round

Where Boom's settings name a key that the store registers to a person, each batch SHALL have a form that sends `POST` to `<base>/waiting/act`, with `batch`, its `<shape>-<name>`, a field `reason` and three buttons of the field `act`: `accept`, given only where the judge takes the batch; `send-back`, with the count of the notes that the judge's batch gives as `notes`; and `drop`.

#### Scenario: Three acts under a narrative batch

- **WHEN** the settings name chuck's key, a narrative batch with two open notes waits, and `<base>/waiting` is asked for
- **THEN** the batch has a form with Accept, "Send back, 2 open notes" and Drop, which says "Your security key will ask for a touch." beside its buttons, and the view loads boom's page script

#### Scenario: A batch that the judge refuses

- **WHEN** the settings name chuck's key, a narrative batch that includes a rejected version waits, and `<base>/waiting` is asked for
- **THEN** its form gives Send back and Drop, and no Accept

#### Scenario: A batch whose notes an accepted version answers

- **WHEN** the settings name chuck's key, a note on a narrative's `<v1>` is answered by its accepted `<v2>`, `<v3>` waits, and `<base>/waiting` is asked for
- **THEN** the batch of `<v3>` gives "Send back, 0 open notes"

### Requirement: The page asks for the key's touch where the act was made

Each act of the page that the person's key signs SHALL sign on a thread of its own, one at a time, and boom SHALL answer its form once the act has ended, while it answers each other request. No page SHALL reload itself while a key waits. Each form SHALL say beside its button "Your security key will ask for a touch." While the key waits, the place of the act SHALL say "Touch your security key to sign the <act>." Another act meanwhile SHALL be answered 409, and append nothing.

#### Scenario: A key that waits for a touch

- **WHEN** the settings name chuck's key, the form of paragraph 3 sends a note, and the key waits for a touch
- **THEN** boom has not answered the form, the page asked for meanwhile says at paragraph 3 "Touch your security key to sign the note.", names the key, and holds no `http-equiv="refresh"`, and the log gets no `noted` entry

#### Scenario: A key that answers while the page asks

- **WHEN** the note's key waits for a touch, and then signs within the bound
- **THEN** boom answers the form 303 to the page at `#p3`, the log gets one `noted` entry, signed by the key once, and the page shows the note and no box

#### Scenario: Another act while the key waits

- **WHEN** a note's key waits for a touch, and the form of paragraph 2 sends a note
- **THEN** boom answers 409, and appends nothing

#### Scenario: A form says that the key will ask

- **WHEN** the settings name chuck's key, and the page of a narrative's version is asked for
- **THEN** each note form says "Your security key will ask for a touch." beside its button

#### Scenario: A form sent with the script off

- **WHEN** a browser with its scripts off sends a note from the form of paragraph 2 of a claim's page, and Accept from the form of a ruling on "Waiting on you", and the key signs each after a touch
- **THEN** each form says "Your security key will ask for a touch." beside its button, the browser waits on each `POST`, and then shows the note at paragraph 2, and the view with the ruling no more

### Requirement: The page signs through a process that it ends

boom page SHALL sign each act with the person's `ssh-keygen` through `boom sign`, a process of boom's own in a process group of its own, which signs through weir-sign the act on its standard input and writes the signature on its standard output. At the bound, boom SHALL end that group, with each program that it started, before it answers the act's form, so the person's key is free for the next act.

#### Scenario: The key free after the timeout

- **WHEN** `boom page --touch-for 3` signs through an `ssh-keygen` that holds the security key until it is touched, and a note's key waits past the bound
- **THEN** boom ends that `ssh-keygen` and each program that it started, and the next note's key signs, and the log gets that `noted` entry

#### Scenario: Nothing left after a timeout on a claim's page

- **WHEN** `boom page --touch-for 4` signs through an `ssh-keygen` that starts a program of its own and waits for a touch, and a note's key on paragraph 1 of a claim's page waits past the bound
- **THEN** paragraph 1 says "The signature timed out." with the note's words and Try again, neither that `ssh-keygen` nor the program that it started is left, and Try again with a touch writes the note

### Requirement: The page script holds the page while a key waits

On each page that loads the page script, when a note form or an act form is sent, the script SHALL show at it the box that asks for the touch, and disable each other note form and act form until the answer comes. It SHALL send with the form, as `keep` and `keep-words`, the words of each other open note form and the reason of each other batch's form that holds one. The page of the answer SHALL give each such form again with them, one time.

#### Scenario: The touch asked at the form

- **WHEN** in a browser the person sends a note on paragraph 3, and the key waits for a touch
- **THEN** paragraph 3 says "Touch your security key to sign the note.", the form of paragraph 2 is disabled, and after 3 seconds the page has not reloaded

#### Scenario: An open form survives a waiting key

- **WHEN** in a browser the person opened the form of paragraph 2 and typed words in it, and then sent a note on paragraph 3 whose key waits and then signs
- **THEN** the page shows the note after paragraph 3, and the form of paragraph 2 is open, with its words

#### Scenario: A form kept by the page of the answer

- **WHEN** the form of paragraph 3 sends a note with `keep` `p2` and `keep-words` "Name it.", and its key signs
- **THEN** the page at `#p3` gives the form of paragraph 2 open, with "Name it." in its box, and the page asked for after it gives that form closed and empty

#### Scenario: A note on a claim's page whose key waits

- **WHEN** in a browser the person opened the form of paragraph 2 of a claim's page and typed words in it, and then sent a note on paragraph 3 whose key waits
- **THEN** paragraph 3 says "Touch your security key to sign the note." with the key's kind and fingerprint, inside the window's width, the form of paragraph 2 is disabled, and no page loads; once the key signs, the page shows the note at paragraph 3, and the form of paragraph 2 open with its words

#### Scenario: An accept whose key waits

- **WHEN** in a browser the person wrote a reason on the form of one batch of "Waiting on you", and sent Accept from the form of a ruling whose key waits
- **THEN** the ruling's batch says "Touch your security key to sign the accept.", inside the window's width, and each other batch's form is disabled; once the key signs, the view gives the ruling no more, and the other batch's form holds its reason

#### Scenario: A reason kept by the view of the answer

- **WHEN** the form of a ruling sends `act=accept` with `keep` `ruling-<other>` and `keep-words` "Not yet: name the owner.", and its key signs
- **THEN** the view gives the form of `<other>` with "Not yet: name the owner." in its reason, and the view asked for after it gives that reason empty

#### Scenario: Try again holds the page

- **WHEN** in a browser the accept of a ruling on "Waiting on you" timed out, and the person presses Try again in the ruling's box, and the key waits
- **THEN** the ruling's batch says "Touch your security key to sign the accept.", the other batches' forms are disabled, and once the key signs the view gives the ruling no more
