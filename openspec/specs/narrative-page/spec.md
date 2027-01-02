# narrative-page Specification

## Purpose
The page where a person reads a narrative with the claims that it
includes, and writes a note on a paragraph. boom serves the page on
the person's machine, and computes it from the log for each request.
No file and no commit holds it
(`views-computed-from-the-ledger`, `no-credential-in-the-repository`,
`nothing-commercial`).

## Requirements

### Requirement: boom page serves the page on the machine

`boom page [<name>[@<version>]] [--view <outline>]` SHALL serve the page on `127.0.0.1`, on `--port <port>` or on a free port. With no name and no `--view`, the page SHALL be the design book. Boom SHALL print one line, `Boom: page of <target> at <URL>`, and SHALL then open the URL in the browser, unless `--no-open`. Boom SHALL refuse a name that is not a narrative, a `--view` that is not an outline, and a name with `--view`.

#### Scenario: The page served

- **WHEN** `boom page boom-end-to-end --no-open --port <port>` runs
- **THEN** boom prints one line with a URL on `127.0.0.1:<port>`, and a `GET` of that URL gives the page of the newest version, with status 200

#### Scenario: Not a narrative

- **WHEN** `boom page status-read-from-events` runs
- **THEN** boom exits 2 and says that `boom page` gives a narrative, and serves nothing

#### Scenario: The design book served

- **WHEN** `boom page --no-open --port <port>` runs
- **THEN** boom prints `Boom: page of the design book at <URL>`, and a `GET` of that URL gives the page of the design book, with status 200

#### Scenario: A view served

- **WHEN** `boom page --view boomdrive-design-book --no-open` runs
- **THEN** boom prints `Boom: page of boomdrive-design-book@<version> at <URL>`, and a `GET` of that URL gives the page of the design book

#### Scenario: A view that is not an outline

- **WHEN** `boom page --view boom-end-to-end` runs, and `boom-end-to-end` is a narrative
- **THEN** boom exits 2 and says that `--view` names an outline, and serves nothing

### Requirement: Only the browser of the person reads the page

Boom SHALL make a token of 128 random bits for each run of `boom page`. Each path of the page SHALL start with the token. Boom SHALL refuse a request with a `Host` other than `127.0.0.1:<port>`.

#### Scenario: No token

- **WHEN** a request asks for the page with no token, or with another token
- **THEN** boom answers 404, and gives no part of the store

#### Scenario: Another host name

- **WHEN** a request with the token gives the header `Host: example.com`
- **THEN** boom answers 403

### Requirement: boom page stops

Boom SHALL serve the page until it is stopped, or until `--idle <minutes>` pass with no request, 60 by default. Boom SHALL then exit 0.

#### Scenario: Idle

- **WHEN** `boom page boom-end-to-end --no-open --idle 1` runs, and no request comes for one minute
- **THEN** boom exits 0

### Requirement: The page is computed from the log for each request

Boom SHALL compute each response from the views at the last entry that they hold. Boom SHALL write no file of the page.

#### Scenario: A note from the terminal

- **WHEN** the page is served, `boom note` then writes a note on paragraph 2, and the browser asks for the page again
- **THEN** the page gives the note at paragraph 2

#### Scenario: No file written

- **WHEN** `boom page` serves 10 requests
- **THEN** the folder of the store and the working folder hold the same files as before

### Requirement: What the page gives

The page of a version SHALL give these:

- The title, `<name>@<version>`, the status, the proposer, the base and what the version binds.
- Each version of the narrative with its status, as a link.
- Each paragraph with its number and the anchor `#p<n>`.
- The command line `boom accept <name>@<version> --key <key>` while the version is proposed.

#### Scenario: The accept of a proposed version

- **WHEN** Boom's settings name no key, and the page of a proposed version is asked for
- **THEN** the page gives `boom accept <name>@<version> --key <key>`, and no form that accepts

#### Scenario: The accept of a proposed version with the key in the settings

- **WHEN** Boom's settings name chuck's key, and the page of a proposed version that heads a waiting batch is asked for
- **THEN** the page gives `boom accept <name>@<version>` and the form of the batch's acts, with Accept

### Requirement: The notes on the page

The page SHALL give each note of the version after its paragraph, and a note on paragraph 0 after the statement, with its name, person, time, selected words, words, and `open` or its answer. It SHALL give the notes of the earlier versions after the body, each with its paragraph's words and its answer.

#### Scenario: A note at its paragraph

- **WHEN** chuck wrote a note on paragraph 3, and the page of the version is asked for
- **THEN** the page gives the note after paragraph 3, with `chuck`, its words and `open`

#### Scenario: A note on the statement

- **WHEN** chuck wrote a note on paragraph 0 of a narrative's version, and the page of the version is asked for
- **THEN** the page gives the note after the narrative's title, with `chuck`, its words and `open`

#### Scenario: A note answered by the next version

- **WHEN** a note on `<v1>` is answered by `<v2>`, and the page of `<v2>` is asked for
- **THEN** the page gives the note after the body, with the words of its paragraph in `<v1>` and the answer of `<v2>`

### Requirement: The included claims on the page

The page SHALL give each included claim after the first paragraph whose words name it, with its kind, `<name>@<version>`, status, statement and body. It SHALL give the other included claims after the body. It SHALL mark an included version out of date when its claim has another accepted version.

#### Scenario: A claim at its paragraph

- **WHEN** a narrative includes `status-read-from-events`, and its paragraph 3 holds the words `status-read-from-events`
- **THEN** the page gives the claim with its statement after paragraph 3, and not after the body

#### Scenario: A claim that no paragraph names

- **WHEN** a narrative includes a claim whose name no paragraph holds
- **THEN** the page gives the claim after the body

### Requirement: A note written on the page

The statement and each paragraph SHALL have a form that sends a note on it. A `POST` of the form SHALL append the entry that `boom note` appends for the page's person, with no key, and Boom SHALL then send the browser to `#p<n>`. That person SHALL be the holder of the key of Boom's settings, else the one person registered. `boom page` SHALL refuse `--person`. Where the page knows no person, it SHALL give no form and say why. Boom SHALL refuse a `POST` whose `Origin` is not the page's own.

#### Scenario: A note sent

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of paragraph 3 sends the words "Say what a drive is."
- **THEN** the log gets one `noted` entry of ada for paragraph 3 with no signature, ada's key signs nothing, and boom answers 303 to the page at `#p3`

#### Scenario: A note sent on the statement

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of the narrative's title sends the words "Say which drive."
- **THEN** the log gets one `noted` entry of ada for paragraph 0, and boom answers 303 to the page at `#p0`

#### Scenario: A form from another site

- **WHEN** a `POST` with the token gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

#### Scenario: Two persons

- **WHEN** the store registers ada and bo, Boom's settings name bo's key, and `boom page <name>` runs
- **THEN** the page gives its forms, and a note that one sends is bo's

#### Scenario: Two persons and no key

- **WHEN** the store registers ada and bo, Boom's settings name no key, and `boom page <name>` runs
- **THEN** the page gives no form, and says that boom does not know who writes here until Boom's settings name the person's key

#### Scenario: A person named

- **WHEN** `boom page <name> --person ada` runs
- **THEN** boom exits 2, says in one line that the key of Boom's settings says who writes on the page, and serves nothing

#### Scenario: No key in the settings

- **WHEN** the store registers ada only, Boom's settings name no key, and the form of paragraph 3 of a narrative's page sends a note
- **THEN** the page gives its forms, and the log gets one `noted` entry of ada with no signature, which counts

### Requirement: The page runs nothing from a body or another host

The page SHALL give each raw HTML of a body as text. Each response but an image's SHALL have the header `Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'`. The page SHALL hold its own style, SHALL load nothing from another host, and SHALL hold no script but boom's page script and Mermaid's, each of which boom serves.

#### Scenario: A script in a body

- **WHEN** a narrative's body holds `<script>alert(1)</script>`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text, and the one `<script>` element of the page is boom's page script, whose source is `/<token>/page.js`

#### Scenario: Nothing from another host

- **WHEN** the page of a narrative is asked for
- **THEN** its HTML holds no URL of another host, and the response has the policy header

#### Scenario: A script in a diagram

- **WHEN** a narrative's body holds a fenced `mermaid` code block with `a["<script>alert(1)</script>"] --> b`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text in the block, and the HTML of the page holds two `<script>` elements, boom's page script and Mermaid's

#### Scenario: The image of a page loads

- **WHEN** the page of a version that names an image is asked for
- **THEN** the response has the policy header with `img-src 'self'`

### Requirement: The design book on the page

The page of the design book SHALL give the outline's title, body, `<name>@<version>` and status. It SHALL give each part, chapter and section of the book as a heading, in the book's order. Under each heading, it SHALL give each narrative with its title, `<name>@<version>`, status and count of open notes, as a link to its page. It SHALL mark each narrative that the outline does not hold. With no outline of the view `book`, it SHALL say how to propose one.

#### Scenario: The headings of a chapter on the page

- **WHEN** the outline holds `boom-end-to-end` under Logical design and `change-records` under Physical design, both of which bind `boom`, and the page with no name is asked for
- **THEN** the chapter `boom` gives each of the two headings with its narrative, gives no heading Overview, and the page gives the outline's text as written

#### Scenario: The book on the page

- **WHEN** the outline holds `the-drives-log`, which binds the whole system, and `boom-end-to-end`, which binds `boom` and has two open notes, and the page with no name is asked for
- **THEN** the page gives `Part I. The system` with `the-drives-log`, then `Part II. The repositories` with the chapter `boom` and `boom-end-to-end`, the count 2, and a link to the page of `boom-end-to-end`

#### Scenario: A narrative marked on the page

- **WHEN** a narrative binds `boom`, the outline does not hold it, and the page with no name is asked for
- **THEN** the page gives the narrative last in the chapter `boom`, marked as not in the outline

#### Scenario: No outline

- **WHEN** the store holds two narratives that bind `boom` and no outline, and the page with no name is asked for
- **THEN** the page gives both narratives in the chapter `boom` by name, each marked as not in the outline, and names `boom propose outline`

### Requirement: A narrative's place in the book

The page of a narrative that the design book gives SHALL link to the book, to the narrative before it in the book, and to the narrative after it. The book's order SHALL run through Part I, then each chapter of Part II.

#### Scenario: The narratives around one

- **WHEN** the book gives `the-drives-log`, `boom-end-to-end` and `change-records` in that order, and the page of `boom-end-to-end` is asked for
- **THEN** the page links to the book, to `the-drives-log` as the one before, and to `change-records` as the one after

#### Scenario: The first narrative

- **WHEN** the page of `the-drives-log` is asked for
- **THEN** the page links to the book and to `boom-end-to-end` as the one after, and gives no link to a narrative before

### Requirement: The page draws a diagram

The page SHALL give a fenced code block whose language is `mermaid` as `<pre class="mermaid">`, with its source as text. A page that holds one SHALL load Mermaid's script, `<base>/mermaid-<version>.min.js`, and SHALL link to `<base>/mermaid-<version>.LICENSE`. A page that holds none SHALL load no script of Mermaid's and SHALL give no link to Mermaid's license.

#### Scenario: A diagram in a body

- **WHEN** a narrative's body holds a fenced `mermaid` code block with `a --> b`, and its page is asked for
- **THEN** the page gives `<pre class="mermaid">` with the text `a --&gt; b`, one `<script>` element whose source is `/<token>/mermaid-11.17.2.min.js`, and a link to `/<token>/mermaid-11.17.2.LICENSE`

#### Scenario: A body with no diagram

- **WHEN** a narrative's body holds a fenced `rust` code block and no `mermaid` block, and its page is asked for
- **THEN** the page holds no `<script>` element whose source is Mermaid's script, and no link to Mermaid's license

### Requirement: boom serves Mermaid's script from itself

Boom SHALL hold Mermaid's script and Mermaid's license in its binary, at the version of the file `crates/boom/assets/mermaid/mermaid.min.js`. `GET <base>/mermaid-<version>.min.js` SHALL answer the script, with `Content-Type: text/javascript`. `GET <base>/mermaid-<version>.LICENSE` SHALL answer the license, with `Content-Type: text/plain`. Boom SHALL need no network for either.

#### Scenario: The script served

- **WHEN** `boom page` runs, and a request with the token asks for `mermaid-11.17.2.min.js`
- **THEN** boom answers 200 with `Content-Type: text/javascript`, and the bytes of `crates/boom/assets/mermaid/mermaid.min.js`

#### Scenario: The license served

- **WHEN** `boom page` runs, and a request with the token asks for `mermaid-11.17.2.LICENSE`
- **THEN** boom answers 200 with `Content-Type: text/plain`, and the bytes of `crates/boom/assets/mermaid/LICENSE`

#### Scenario: The script with no token

- **WHEN** a request asks for `/mermaid-11.17.2.min.js` with no token
- **THEN** boom answers 404

#### Scenario: The pinned script

- **WHEN** the tests of the crate run
- **THEN** the SHA-256 of the script that boom holds is the one that the code names, and the script names the version `11.17.2`

### Requirement: A browser sends the page's own origin with its form

Each response SHALL give the header `Referrer-Policy: same-origin`, and each page SHALL give the same policy in `<meta name="referrer">`. A browser then sends the page's own `Origin` with the page's form, and sends no URL of the page to another host. Boom SHALL refuse a `POST` with `Origin: null`.

#### Scenario: A note sent from the page's form

- **WHEN** a browser sends the form of paragraph 3 of the page, with the `Origin` that it sends under the page's referrer policy
- **THEN** the log gets one `noted` entry for paragraph 3, and the page at `#p3` gives the note

#### Scenario: A form of another site with no referrer

- **WHEN** a `POST` with the token gives the header `Origin: null`
- **THEN** boom answers 403, and appends nothing

### Requirement: The batches that wait on a person

Boom SHALL compute the batches that wait on a person from the views: an elaboration, two proposed versions or more of one correlation id; a narrative with each proposed version it includes; a revision, a cause with each proposed version that names it and the cause where proposed; or a ruling, each other proposed version alone. Each SHALL have one command. A batch that a closed version refuses SHALL name it and give no command. The oldest SHALL be first.

#### Scenario: The three shapes

- **WHEN** the narrative `boom-end-to-end` includes `status-read-from-events`, proposed, `money-has-currency` names the cause `names-no-plan`, proposed, and `amounts-in-cents` is proposed alone
- **THEN** Boom gives a narrative batch of `boom-end-to-end` and `status-read-from-events`, a revision batch of `names-no-plan` and `money-has-currency`, and a ruling of `amounts-in-cents`

#### Scenario: A version that a narrative includes is no ruling

- **WHEN** `status-read-from-events` is proposed and only the proposed narrative `boom-end-to-end` includes it
- **THEN** Boom gives no ruling of `status-read-from-events`

#### Scenario: An elaboration

- **WHEN** three versions of one correlation id wait, a narrative among them
- **THEN** Boom gives one batch of the three, whose command is `boom accept --correlation <id>`

### Requirement: The view "Waiting on you"

`boom page` SHALL give the view "Waiting on you" at `<base>/waiting`, first in the bar, with the number of batches that wait. The view SHALL give each batch in its order: its shape in words, its title, why it exists, its counts, a link to read it, and its one command, or the versions that refuse it. Above the batches, it SHALL give the number of batches and versions, and the command `boom accept --waiting`. When nothing waits, it SHALL say so.

#### Scenario: The view of three batches

- **WHEN** a narrative batch, a revision batch and a ruling wait, and `<base>/waiting` is asked for
- **THEN** the page gives the three, each with its shape, its counts, a link to its page and its command, and the bar gives "Waiting on you" with `3`, marked `aria-current="page"`

#### Scenario: A narrative batch refused

- **WHEN** a narrative includes a rejected version, and `<base>/waiting` is asked for
- **THEN** its batch names the rejected version, and gives no command

#### Scenario: Nothing waits

- **WHEN** no version is proposed, and `<base>/waiting` is asked for
- **THEN** the page says that nothing waits on you, and the bar gives "Waiting on you" with no number

### Requirement: A batch says what its accept leaves waiting

Under each batch that Boom does not refuse, the page SHALL name each version that the accept leaves waiting, with why, and each closed version that a version of the batch rests on. The form of an elaboration's batch SHALL give each such version in a field `remains`. An accept that would leave a version waiting that no such field gives SHALL ask no key and write nothing, and the page SHALL say that the batch's versions changed.

#### Scenario: The rest of an elaboration from the page

- **WHEN** ada dropped a rule that the elaboration's narrative includes, and `<base>/waiting` is asked for
- **THEN** the batch keeps Accept and names the narrative and the dropped rule, and the form's accept takes the other versions

#### Scenario: A form drawn before the drop

- **WHEN** the accept is sent with no field `remains`
- **THEN** no key is asked, and the log is as before

### Requirement: A narrative's page lists what its accept takes

The page of a proposed version of a narrative SHALL give, under "To accept", the command and each version that the accept takes: the narrative, then each proposed version that it includes. Where it includes a rejected, superseded or deprecated version, it SHALL name each one and give no command.

#### Scenario: What the accept takes

- **WHEN** `boom-end-to-end@<v>` is proposed and includes `status-read-from-events@<v>`, proposed, and its page is asked for
- **THEN** "To accept" gives `boom accept boom-end-to-end@<v> --key <key>` and lists `boom-end-to-end@<v>` and `status-read-from-events@<v>`

#### Scenario: An include that refuses the accept

- **WHEN** `boom-end-to-end@<v>` includes a rejected version, and its page is asked for
- **THEN** "To accept" names the rejected version, and gives no command

### Requirement: The view "Waiting on you" gives the person's own command

Each command SHALL be the one that the person runs. This SHALL hold on the view "Waiting on you", on the page of a proposed claim and on the page of a narrative. It SHALL have no `--key` where Boom's settings name a key that the store registers to a person, and `--key <key>` otherwise. With no such key, the view SHALL give the line of the settings that names one. Boom SHALL read the settings for each request.

#### Scenario: A key in the settings

- **WHEN** the settings name chuck's key, a narrative batch, a revision and a ruling wait, and `<base>/waiting` is asked for
- **THEN** the view gives `boom accept <narrative>@<v>` and `boom accept --cause <cause>@<v>`, each with no `--key`, and says that the key is chuck's

#### Scenario: No key in the settings

- **WHEN** the settings name no key, or a key that the store does not register, and `<base>/waiting` is asked for
- **THEN** each command ends with `--key <key>`, and the view gives the line `key = { path = "~/.ssh/<your key>", askpass = "<program>" }`

### Requirement: The view "Waiting on you" gives one command for every batch

Where more than one batch waits, the view SHALL give one command for each batch that Boom does not refuse, in one sign. It SHALL give the heads of the narratives and the rulings in the order of the batches, then `--cause` with the head of each revision, then `--correlation` with the id of each elaboration. It SHALL say that `boom accept --waiting` lists the batches. `boom accept --waiting` SHALL give the same command, as `command`.

#### Scenario: Three batches in one command

- **WHEN** a narrative batch, a revision and a ruling wait, and `<base>/waiting` is asked for
- **THEN** the view gives `boom accept <narrative>@<v> <ruling>@<v> --cause <cause>@<v>`, and `boom accept --waiting --json` gives it as `command`

### Requirement: The person picks batches into one command

Each batch that Boom does not refuse SHALL have a box, `pick`, whose value is `<shape>-<name>` of its head. A form SHALL send `GET` to `<base>/waiting` with each box checked. Above the batches, the view SHALL then give the one command for the picked batches, in their order. Each picked box SHALL stay checked. A value that names no batch that waits SHALL be passed over.

#### Scenario: Two batches picked

- **WHEN** `<base>/waiting?pick=narrative-<narrative>&pick=revision-<cause>&pick=ruling-gone` is asked for
- **THEN** the view gives "The 2 batches you picked, in one sign" and `boom accept <narrative>@<v> --cause <cause>@<v>`, the two boxes checked and the box of the ruling not checked

#### Scenario: Nothing picked

- **WHEN** `<base>/waiting` is asked for with no `pick`
- **THEN** the view gives a box on each batch that Boom does not refuse, and no command of picked batches

### Requirement: boom serves its page script from itself

Boom SHALL hold its page script, the file `crates/boom/assets/page/page.js`, in its binary. `GET <base>/page.js` SHALL answer the script, with `Content-Type: text/javascript`, and boom SHALL need no network for it. The script SHALL read the page that it runs on and nothing else: it SHALL ask for no other resource, and SHALL write nothing to the browser's storage or cookies.

#### Scenario: The page script served

- **WHEN** `boom page` runs, and a request with the token asks for `page.js`
- **THEN** boom answers 200 with `Content-Type: text/javascript`, and the bytes of `crates/boom/assets/page/page.js`

#### Scenario: The page script with no token

- **WHEN** a request asks for `/page.js` with no token
- **THEN** boom answers 404

#### Scenario: The script reads the page alone

- **WHEN** a browser opens the page of a narrative that holds three diagrams, and a reader shows each figure in turn and closes the viewer
- **THEN** the browser has asked for the page, `page.js` and Mermaid's script alone, and its storage and its cookies for the page's origin are empty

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

### Requirement: A figure shown over the whole window

A figure SHALL be each image and each Mermaid diagram of a narrative's page, in the page's order. A click on a figure SHALL show it in a viewer over the whole window, as large as the window holds with its proportions kept. Escape, a click outside the figure, or the viewer's close button SHALL close the viewer, and the page SHALL stay scrolled where it was.

#### Scenario: A click on a figure

- **WHEN** a narrative's page holds three diagrams, and a reader clicks the second
- **THEN** the viewer covers the whole window and shows the second diagram, whose width or height fills the viewer's

#### Scenario: Escape closes the viewer

- **WHEN** a reader scrolls the page to the second diagram, clicks it, and presses Escape
- **THEN** the viewer is closed, and the page is scrolled where it was before the click

#### Scenario: A click outside the figure

- **WHEN** the viewer shows a figure, and the reader clicks the viewer outside the figure
- **THEN** the viewer is closed

#### Scenario: The close button

- **WHEN** the viewer shows a figure, and the reader clicks its close button
- **THEN** the viewer is closed

### Requirement: A step through a page's figures

While the viewer shows a figure, the Right arrow key, a swipe to the left on a touch screen and the viewer's next button SHALL show the figure after it on the page, and the Left arrow key, a swipe to the right and the previous button SHALL show the figure before it. The viewer SHALL give the figure's place as `<n> of <count>`. A step past the last or the first figure SHALL change nothing.

#### Scenario: The arrow keys in the viewer

- **WHEN** a narrative's page holds three diagrams, the viewer shows the first, and the reader presses Right twice and then Left
- **THEN** the viewer shows the second diagram and gives `2 of 3`

#### Scenario: A swipe

- **WHEN** a touch screen shows the first of three diagrams in the viewer, and the reader swipes from right to left
- **THEN** the viewer shows the second diagram and gives `2 of 3`

#### Scenario: The viewer's buttons

- **WHEN** the viewer shows the second of three diagrams, and the reader clicks its next button and then its previous button twice
- **THEN** the viewer shows the first diagram and gives `1 of 3`

#### Scenario: A step past the last figure

- **WHEN** the viewer shows the third of three diagrams on the page of a narrative that has a narrative after it in the book, and the reader presses Right
- **THEN** the viewer still shows the third diagram and gives `3 of 3`, and the browser opens no other page

### Requirement: The Figures control

A narrative's page that holds a figure SHALL give a "Figures" control in its head, hidden until the page script shows it. The control SHALL show the first figure of the page in the viewer. A narrative's page that holds no figure SHALL give no such control.

#### Scenario: The control in the page

- **WHEN** a narrative's body holds a fenced `mermaid` code block, and its page is asked for
- **THEN** the page gives one button with the words `Figures` and the attribute `hidden`

#### Scenario: No figure and no control

- **WHEN** a narrative's body holds no `mermaid` block and no image, and its page is asked for
- **THEN** the page gives no button with the words `Figures`

#### Scenario: The control shows the first figure

- **WHEN** a browser opens the page of a narrative that holds three diagrams, the reader scrolls to its foot, and clicks "Figures"
- **THEN** the viewer shows the first diagram and gives `1 of 3`

### Requirement: The keys of a narrative's page

While no figure is shown, the Left arrow key SHALL open the narrative before the page in the book's order, and the Right arrow key the narrative after it, as the page's links to them do. The `/` key and the `s` key SHALL put the cursor in the search field, and SHALL write nothing in it. No key SHALL do any of these while the cursor is in a field, or while Alt, Control or Meta is held.

#### Scenario: Right opens the narrative after

- **WHEN** the book gives `the-drives-log`, `boom-end-to-end` and `change-records` in that order, the page of `boom-end-to-end` shows no figure, and the reader presses Right
- **THEN** the browser opens the page of `change-records`

#### Scenario: Left opens the narrative before

- **WHEN** the page of `boom-end-to-end` shows no figure, and the reader presses Left
- **THEN** the browser opens the page of `the-drives-log`

#### Scenario: Left on the first narrative

- **WHEN** the page of `the-drives-log` shows no figure, and the reader presses Left
- **THEN** the browser stays on the page of `the-drives-log`

#### Scenario: The keys of the search

- **WHEN** a narrative's page shows no figure, and the reader presses `/`, and then, on the page opened again, presses `s`
- **THEN** each time the cursor is in the search field, and the field is empty

#### Scenario: A key in a field

- **WHEN** the cursor is in the search field of the page of `boom-end-to-end`, and the reader types `s` and presses Right
- **THEN** the field holds `s`, and the browser stays on the page of `boom-end-to-end`

#### Scenario: A key with Control held

- **WHEN** the page of `boom-end-to-end` shows no figure, and the reader presses Control and Right together
- **THEN** the browser stays on the page of `boom-end-to-end`

### Requirement: A narrative's page with the script off

With the browser's scripts off, a narrative's page SHALL give each figure in its place on the page, each link of the page SHALL work, and the page SHALL show no Figures control.

#### Scenario: The page with the script off

- **WHEN** a browser with its scripts off opens the page of `boom-end-to-end`, whose body holds a `mermaid` block
- **THEN** the block's source shows in its place as text, no Figures control shows, and the link to `change-records` opens its page

### Requirement: The page shows a narrative's image

The page of a version SHALL give each image whose address is `blob:sha256-<hex>`, and whose fingerprint the version names in its images, as `<img>` with the source `<base>/images/sha256-<hex>` and the image's words as `alt`. The page SHALL give each other image as its words, `[image: <words>]`, with no address.

#### Scenario: An image on the page

- **WHEN** a version names the image `<hex>` and its body holds `![The parts](blob:sha256-<hex>)`, and its page is asked for
- **THEN** the page gives `<img src="/<token>/images/sha256-<hex>" alt="The parts">`

#### Scenario: An image that the version does not name

- **WHEN** another program commits a narrative's version whose body holds `![The parts](blob:sha256-<hex>)` and whose images are empty, and its page is asked for
- **THEN** the page gives `[image: The parts]` as text, and its HTML holds no `<img>` element

#### Scenario: An image of another host in an included claim

- **WHEN** a narrative includes a decision whose body holds `![The parts](https://example.com/parts.svg)`, and the narrative's page is asked for
- **THEN** the page gives `[image: The parts]` as text, and its HTML holds no URL of another host

### Requirement: boom serves an image under the token

`GET <base>/images/sha256-<hex>` SHALL answer the bytes of the blob `<hex>`, with the type that its bytes give: `image/svg+xml`, `image/png`, `image/jpeg` or `image/webp`. Boom SHALL answer 404 where no version of a narrative names `<hex>` in its images, or where its bytes are not an image of the four types of 1 MiB or less. The response SHALL have the header `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; sandbox`.

#### Scenario: A PNG served

- **WHEN** a version names the PNG `<hex>`, and a request with the token asks for `images/sha256-<hex>`
- **THEN** boom answers 200 with `Content-Type: image/png` and the bytes of the image

#### Scenario: An SVG with a script

- **WHEN** a version names an SVG that holds `<script>alert(1)</script>`, and a request with the token asks for it
- **THEN** boom answers 200 with `Content-Type: image/svg+xml`, the bytes of the SVG, and the policy `default-src 'none'; style-src 'unsafe-inline'; sandbox`

#### Scenario: A blob that is no image

- **WHEN** a request with the token asks for `images/sha256-<hex>`, where `<hex>` is the fingerprint of a narrative's body
- **THEN** boom answers 404

#### Scenario: An image with no token

- **WHEN** a request asks for `/images/sha256-<hex>` with no token
- **THEN** boom answers 404

### Requirement: boom page draws a narrative's paragraphs from the judge's page

`boom page` SHALL write each paragraph of a narrative's version, and SHALL place each included claim after its paragraph or after the body, as the page that Boom's judge gives for that version, with the image address `<base>/images/sha256-`. On the page of a narrative's or a claim's version, it SHALL give each note after its paragraph, and each note of another version after the body, as the judge's page gives them.

#### Scenario: The paragraphs of the judge's page

- **WHEN** a narrative's body holds a heading, a paragraph that names an included claim, an image that the version names and a fenced `mermaid` block, the narrative includes a claim that no paragraph names, and its page is asked for
- **THEN** each paragraph `#p<n>` of the page holds the `html` that the judge's page gives for paragraph `<n>` with the image address `/<token>/images/sha256-`, each included claim follows the paragraph after which the judge's page gives it, and the claim of `unnamed` follows the body

#### Scenario: The notes of the judge's page

- **WHEN** ada's note on paragraph 2 of a narrative's `<v1>` is answered by `<v2>`, chuck writes a note on paragraph 3 of `<v2>`, and the page of `<v2>` is asked for
- **THEN** chuck's note follows paragraph 3, as paragraph 3 of the judge's page gives it, and ada's note follows the body with the `paragraph_words` and the answer that the judge's `others` gives

#### Scenario: The notes of a claim's page

- **WHEN** chuck writes a note on paragraph 0 of `status-read-from-events@<version>`, and the page `<base>/claims/status-read-from-events@<version>` is asked for
- **THEN** the note follows the statement, as paragraph 0 of the judge's page gives it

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

### Requirement: An act sent from the page

A `POST` of `<base>/waiting/act` SHALL append, for the batch that it names, the entry that the batch's accept command appends, or a reject of each proposed version of the batch that `--send-back` or `--drop` appends, with the reason given. The key of Boom's settings SHALL sign it. Boom SHALL then answer 303 to `<base><back>#<batch>`, `back` the page that the form names, else `/waiting`. Boom SHALL answer 400 for a refusal or a batch that waits no more, and 403 for another `Origin`.

#### Scenario: Send back from the page

- **WHEN** the settings name chuck's key, and the form of a narrative batch with two open notes sends `act=send-back`
- **THEN** the log gets one `rejected` entry of chuck that says `send_back`, names each version of the batch and the two notes, and boom answers 303 to `<base>/waiting#narrative-<name>`, whose view gives the batch no more

#### Scenario: Accept from the page

- **WHEN** the settings name chuck's key, and the form of a ruling sends `act=accept`
- **THEN** the log gets one `accepted` entry of chuck that names the ruling's version, and boom answers 303 to `<base>/waiting#ruling-<name>`

#### Scenario: Drop from the page

- **WHEN** the settings name chuck's key, and the form of a revision sends `act=drop` with `reason=Not now.`
- **THEN** the log gets one `rejected` entry of chuck that says `drop`, with the reason `Not now.`, for each proposed version of the revision

#### Scenario: A batch that waits no more

- **WHEN** the form of a ruling sends `act=accept` after the ruling was accepted in a terminal
- **THEN** boom answers 400 and says that the batch waits no more, and appends nothing

#### Scenario: An act from another site

- **WHEN** a `POST` of `<base>/waiting/act` gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

### Requirement: The view gives the commands of a round where the page cannot sign

Where Boom's settings name no key that the store registers, each batch SHALL give no form of its acts. It SHALL give, after its accept command, `boom reject <versions> --send-back --key <key>` and `boom reject <versions> --drop --key <key>`, each naming each proposed version of the batch.

#### Scenario: No key in the settings

- **WHEN** the settings name no key, a ruling `money-has-currency@<v>` waits, and `<base>/waiting` is asked for
- **THEN** its batch gives no form, and gives `boom reject money-has-currency@<v> --send-back --key <key>` and `boom reject money-has-currency@<v> --drop --key <key>`

### Requirement: A narrative's page gives the acts of its batch

The page of a proposed version of a narrative that heads a waiting batch SHALL give, under "To accept", the form of that batch's acts as the view "Waiting on you" gives it, or its commands where the page cannot sign.

#### Scenario: The acts on a narrative's page

- **WHEN** the settings name chuck's key, chuck wrote one note on `boom-end-to-end@<v>`, which waits, and its page is asked for
- **THEN** under "To accept" the page gives the form that sends `POST` to `<base>/waiting/act` with `batch` `narrative-boom-end-to-end`, with Accept, "Send back, 1 open note" and Drop

### Requirement: A note written on a claim's page

The page of a version of a claim, `<base>/claims/<name>@<version>`, SHALL give its statement and each paragraph of its body with the anchor `#p<n>`, each with the notes of the version on it and the note form that a narrative's page gives. A `POST` of the form SHALL write the note as a narrative's page writes it, and Boom SHALL then send the browser to the claim's page at `#p<n>`.

#### Scenario: A note sent on an invariant's statement

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of the statement on the page of `status-read-from-events@<version>` sends the words "Say which record."
- **THEN** the log gets one `noted` entry of ada for paragraph 0 of that version, and boom answers 303 to `<base>/claims/status-read-from-events@<version>#p0`

#### Scenario: A note sent on a decision's paragraph

- **WHEN** the form of paragraph 2 on the page of a decision's version sends the words "Name it."
- **THEN** the log gets one `noted` entry for paragraph 2 that holds no selected words, and boom answers 303 to the claim's page at `#p2`, which gives the note after paragraph 2

#### Scenario: A claim's page with no key

- **WHEN** the store registers ada only, Boom's settings name no key, and the page of an invariant's version is asked for
- **THEN** the page gives the form of its statement, and a note that it sends is ada's

#### Scenario: A claim's page that knows no person

- **WHEN** the store registers ada and bo, Boom's settings name no key, and the page of an invariant's version is asked for
- **THEN** the page gives no form, and says that boom does not know who writes here until Boom's settings name the person's key

#### Scenario: A note on a version that no round waits on

- **WHEN** the form of the statement on the page of a superseded, a rejected or a withdrawn version sends a note
- **THEN** the log gets one `noted` entry for that version, which counts

### Requirement: The bar counts the person's notes not yet sent

Where the page knows its person and that person has notes not yet sent, the bar of each page that boom page serves SHALL give their count and a form that sends `POST` to `<base>/send`, with the button Send and a field `back`, the page's path under the base. The form needs no key of Boom's settings. Where the person has no note not yet sent, or the page knows no person, the bar SHALL give no count and no form.

#### Scenario: The book with two notes not yet sent

- **WHEN** the store registers ada only, ada wrote notes on two accepted versions, and the book, `<base>/`, is asked for
- **THEN** the bar gives "2 notes not yet sent" and a form with Send whose `back` is `/`

#### Scenario: A claim's page with a note not yet sent

- **WHEN** ada wrote one note on an accepted version, and the page of `status-read-from-events@<v1>` is asked for
- **THEN** the bar gives "1 note not yet sent" and Send

#### Scenario: No note to send

- **WHEN** ada's notes are all sent or on versions that wait, and the book is asked for
- **THEN** the bar gives no count of notes and no Send

#### Scenario: No key in the settings

- **WHEN** the store registers ada only, Boom's settings name no key, ada wrote a note on an accepted version with `boom note`, and the book is asked for
- **THEN** the bar gives "1 note not yet sent" and Send

#### Scenario: Two persons and no key

- **WHEN** the store registers ada and bo, each wrote a note on an accepted version, Boom's settings name no key, and `boom page` runs
- **THEN** the bar gives no count of notes and no Send

### Requirement: A send from the page

A `POST` of `<base>/send` SHALL append the entry that `boom send` appends for the person of the page, with no signature, and answer 303 to `<base><back>`, or to `<base>/` where `back` is not a path that starts with one `/`. Where no note waits to be sent, it SHALL append nothing and answer the same. Boom SHALL answer 400 with its words where the page knows no person, and 403 for an `Origin` that is not the page's own.

#### Scenario: A send from the book

- **WHEN** chuck wrote notes on two accepted versions, and the bar's form of the book sends Send
- **THEN** the log gets one `sent` entry of chuck with no signature that names the two notes, boom answers 303 to `<base>/`, and the book's bar gives no count of notes

#### Scenario: A send from a claim's page

- **WHEN** the bar's form of the page of `status-read-from-events@<v1>` sends Send
- **THEN** boom answers 303 to `<base>/claims/status-read-from-events@<v1>`

#### Scenario: A send with nothing to send

- **WHEN** a `POST` of `<base>/send` comes after chuck's notes were sent
- **THEN** boom appends nothing, and answers 303 to the page

#### Scenario: A back that leaves the page

- **WHEN** a `POST` of `<base>/send` gives `back` `//example.com/`
- **THEN** boom answers 303 to `<base>/`

#### Scenario: A send where the page knows no person

- **WHEN** the store registers ada and bo, Boom's settings name no key, `boom page` runs, and a `POST` of `<base>/send` comes
- **THEN** boom answers 400, says to set `key` in Boom's settings to the person's security key, and appends nothing

#### Scenario: A send from another site

- **WHEN** a `POST` of `<base>/send` gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

### Requirement: The page's act is the one that the judge writes

The entry that a `POST` of `<base>/waiting/act` appends SHALL hold, as written, the signed part that boom's judge writes for that act of the person of the settings' key on that batch, at the time of the request, read up to the newest event that the store had fixed, with the reason given. The key of Boom's settings SHALL sign that signed part.

#### Scenario: An accept from the page is the judge's

- **WHEN** the settings name chuck's key, a ruling waits, boom's test asks the judge for chuck's accept of it at the clock's time, read up to the log's last entry, and the form of that ruling then sends `act=accept`
- **THEN** the entry appended holds the signed part that the judge gave, and it counts

#### Scenario: A send back from the page is the judge's

- **WHEN** the settings name chuck's key, a narrative batch with two open notes waits, boom's test asks the judge for chuck's send back of it at the clock's time, read up to the log's last entry, and the form of that batch then sends `act=send-back`
- **THEN** the entry appended holds the signed part that the judge gave, and it counts

### Requirement: The page asks for the key's touch where the act was made

Each act of the page that the person's key signs SHALL sign on a thread of its own, one at a time, and boom SHALL answer its form once the act has ended, while it answers each other request. No page SHALL reload itself while a key waits. Each form of such an act SHALL say beside its buttons "Your security key will ask for a touch." While the key waits, the act's place SHALL say "Touch your security key to sign the <act>." Another such act meanwhile SHALL be answered 409, and append nothing.

#### Scenario: A key that waits for a touch

- **WHEN** the settings name ada's key, the form of a ruling on "Waiting on you" sends `act=accept`, and the key waits for a touch
- **THEN** boom has not answered the form, the view asked for meanwhile says at the ruling "Touch your security key to sign the accept.", names the key, and holds no `http-equiv="refresh"`, and the log gets no `accepted` entry

#### Scenario: A key that answers while the page asks

- **WHEN** the accept's key waits for a touch, and then signs within the bound
- **THEN** boom answers the form 303 to the view at the ruling, the log gets one `accepted` entry, signed by the key once, and the view shows no box

#### Scenario: Another act while the key waits

- **WHEN** an accept's key waits for a touch, and the form of another batch sends `act=drop`
- **THEN** boom answers 409, and appends nothing

#### Scenario: A form says that the key will ask

- **WHEN** the settings name ada's key, and the page of a narrative's version that heads a waiting batch is asked for
- **THEN** the form of its acts says "Your security key will ask for a touch." beside its buttons, and no note form says it

#### Scenario: A form sent with the script off

- **WHEN** a browser with its scripts off sends Accept from the form of a ruling on "Waiting on you", and the key signs after a touch
- **THEN** the form says "Your security key will ask for a touch." beside its buttons, the browser waits on the `POST`, and then shows the view with the ruling no more

### Requirement: The page lets a signature go at its bound

Once the key of an act of the page has waited its bound, 120 seconds or the seconds of `boom page --touch-for`, boom SHALL let its signature go, end each program that it started for the act, append nothing, and answer the act's form 303 to its place. The place SHALL say "The signature timed out." once, with the act's form again, its words, and Try again. A signature that the key makes after the bound SHALL append nothing. The page SHALL then take another act.

#### Scenario: A key that never answers

- **WHEN** the key of a narrative batch's send back, sent with a reason from the narrative's page, waits past the bound
- **THEN** boom answers the form 303 to its place, which says "The signature timed out." and that no send back was written, gives the reason in a form that sends it again with Try again, holds no refresh, and the log gets no `rejected` entry

#### Scenario: Another note after the timeout

- **WHEN** the signature of an accept timed out, the form of a claim's paragraph sends a note, and the form of another ruling sends `act=accept` whose key signs
- **THEN** the log gets that `noted` entry and that `accepted` entry

#### Scenario: A touch after the bound

- **WHEN** the key of an accept that timed out signs after the bound
- **THEN** the log gets no `accepted` entry for it

#### Scenario: An accept whose key never answers

- **WHEN** the form of a ruling on the view "Waiting on you" sends `act=accept`, and its key waits past the bound
- **THEN** the ruling's batch first says "Touch your security key to sign the accept.", then boom answers the form 303 to the batch, which says that no accept was written, with Try again and the form's `batch`, `act` and `back`, and the log gets no entry

### Requirement: The wait names the key as the person knows it

While a key waits, the place of the act SHALL say "Touch your security key when it blinks", with the key's kind as `ssh-keygen` names it, such as `ECDSA-SK`, its fingerprint, `SHA256:<base64>`, and the key of Boom's settings by its path. Where the settings name a passphrase program, the place SHALL name it and say that the touch signs; where they name none, it SHALL say that a prompt of another program, such as 1Password, is not Boom's. It SHALL give the bound.

#### Scenario: The key named while it waits

- **WHEN** Boom's settings name ada's key, a security key of the type `sk-ssh-ed25519@openssh.com`, with no passphrase program, and its accept of a ruling waits for a touch
- **THEN** the ruling's batch says "Touch your security key when it blinks", `ED25519-SK`, the key's fingerprint and its path, that a prompt of another program, such as 1Password, is not Boom's, and the bound

#### Scenario: The passphrase program named while the key waits

- **WHEN** Boom's settings name ada's key with the passphrase program `~/bin/askpass`, and its accept of a ruling waits for a touch
- **THEN** the ruling's batch names `~/bin/askpass`, says that it may ask first, and that only the touch of the key signs the accept

### Requirement: The page signs through a process that it ends

boom page SHALL sign each act with the person's `ssh-keygen` through `boom sign`, a process of boom's own in a process group of its own, which signs through weir-sign the act on its standard input and writes the signature on its standard output. At the bound, boom SHALL end that group, with each program that it started, before it answers the act's form, so the person's key is free for the next act.

#### Scenario: The key free after the timeout

- **WHEN** `boom page --touch-for 3` signs through an `ssh-keygen` that holds the security key until it is touched, and an accept's key waits past the bound
- **THEN** boom ends that `ssh-keygen` and each program that it started, and the next accept's key signs, and the log gets that `accepted` entry

#### Scenario: Nothing left after a timeout on a claim's page

- **WHEN** `boom page --touch-for 4` signs through an `ssh-keygen` that starts a program of its own and waits for a touch, the key of a claim's accept waits past the bound, and a note is then sent on the claim's page
- **THEN** the claim's batch says "The signature timed out." with Try again, neither that `ssh-keygen` nor the program that it started is left, the claim's page shows the note, and Try again with a touch writes the accept

### Requirement: The page says what failed where the key's program failed

Where the key's program fails after the key began to wait, boom SHALL answer the act's form 303 to its place. The place SHALL say once, in the person's words, that the act was not written, with the program's own words under them, and the act's form again with its words and Try again. For "device not found" it SHALL say "Boom couldn't reach your security key. Check that it's plugged in, then try again."; for another failure, "Your security key did not sign the <act>."

#### Scenario: A key that is not plugged in

- **WHEN** the key program of a ruling's drop, sent with a reason, ends with "Couldn't sign message: device not found"
- **THEN** boom answers the form 303 to the ruling's batch, which says "Boom couldn't reach your security key. Check that it's plugged in, then try again.", gives `device not found` under it, gives the reason in a form with Try again, and the log gets no `rejected` entry

#### Scenario: Another failure of the key's program

- **WHEN** the key program of an accept ends with "Couldn't sign message: invalid format"
- **THEN** the batch says "Your security key did not sign the accept.", gives `invalid format` under it, and gives a form with Try again

### Requirement: The page script holds the page while a key waits

On each page that loads the page script, when an act form is sent, the script SHALL show at it the box that asks for the touch, and disable each note form and each other act form until the answer comes. When a note form is sent, it SHALL show no box. With each it SHALL send, as `keep` and `keep-words`, the words of each other open note form and the reason of each other batch's form that holds one. The page of the answer SHALL give each such form again with them, one time.

#### Scenario: The touch asked at the form

- **WHEN** in a browser the person sends Drop from the form of a narrative's page whose note form of paragraph 2 is open, and the key waits for a touch
- **THEN** the acts' form says "Touch your security key to sign the drop.", the form of paragraph 2 is disabled, and after 3 seconds the page has not reloaded

#### Scenario: An open form survives a waiting key

- **WHEN** in a browser the person opened the note form of paragraph 2 of a narrative that waits and typed words in it, and then sent Drop from the page's acts, whose key waits and then signs
- **THEN** the page of the answer gives the form of paragraph 2 open, with its words

#### Scenario: A form kept by the page of the answer

- **WHEN** the form of paragraph 3 sends a note with `keep` `p2` and `keep-words` "Name it."
- **THEN** the page at `#p3` gives the form of paragraph 2 open, with "Name it." in its box, and the page asked for after it gives that form closed and empty

#### Scenario: A note on a claim's page whose key waits

- **WHEN** in a browser the key of an accept waits in one tab, and in another the person opened the form of paragraph 2 of a claim's page, typed words in it, and then sent a note on paragraph 3
- **THEN** no box of that page asks for a touch, it shows the note at paragraph 3, and the form of paragraph 2 is open with its words

#### Scenario: An accept whose key waits

- **WHEN** in a browser the person wrote a reason on the form of one batch of "Waiting on you", and sent Accept from the form of a ruling whose key waits
- **THEN** the ruling's batch says "Touch your security key to sign the accept.", inside the window's width, and each other batch's form is disabled; once the key signs, the view gives the ruling no more, and the other batch's form holds its reason

#### Scenario: A reason kept by the view of the answer

- **WHEN** the form of a ruling sends `act=accept` with `keep` `ruling-<other>` and `keep-words` "Not yet: name the owner.", and its key signs
- **THEN** the view gives the form of `<other>` with "Not yet: name the owner." in its reason, and the view asked for after it gives that reason empty

#### Scenario: Try again holds the page

- **WHEN** in a browser the accept of a ruling on "Waiting on you" timed out, and the person presses Try again in the ruling's box, and the key waits
- **THEN** the ruling's batch says "Touch your security key to sign the accept.", the other batches' forms are disabled, and once the key signs the view gives the ruling no more

#### Scenario: An open form survives a sent note

- **WHEN** in a browser the person opened the form of paragraph 2 and typed words in it, and then sent a note on paragraph 3
- **THEN** the page shows the note after paragraph 3 and asked for no touch, and the form of paragraph 2 is open, with its words

### Requirement: A note form is on a whole paragraph

Each note form SHALL hold one text box, the note, with the visible label "Your note on ¶<n>", and no field `selected` and no quote. A note sent from the page SHALL be on its whole paragraph: boom SHALL take no selected words from the form. The page SHALL select, anchor and highlight no words of a paragraph's text. The box of a note that holds selected words, which `boom note --selected` writes, SHALL give them marked, with the words before and after them.

#### Scenario: The note form has one box

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the page of a narrative's version is asked for
- **THEN** the form of paragraph 2 holds one `textarea`, `words`, labelled "Your note on ¶2", the hidden `paragraph`, and no field `selected` and no quote

#### Scenario: A note sent from the page is on its whole paragraph

- **WHEN** the store registers ada only, Boom's settings name ada's key, and the form of paragraph 2 sends the words "Say who could change it." with `selected` `never changed`, words that paragraph 2 holds
- **THEN** the log gets one `noted` entry of ada for paragraph 2 that holds no selected words, boom answers 303 to the page at `#p2`, and the note's box marks no words

#### Scenario: Words selected before the form opens

- **WHEN** in a browser the person selects words of paragraph 1, opens its note form, and sends a note from it
- **THEN** the form shows its one box and no quote, and the note's box after paragraph 1 marks no words

#### Scenario: The note form with the script off

- **WHEN** a browser with its scripts off opens a narrative's page and the note form of paragraph 3
- **THEN** the form shows one text box, labelled "Your note on ¶3", and no field `selected` and no quote

#### Scenario: The note form at a phone's width

- **WHEN** in a browser 390 pixels wide the person opens the note form of the statement, and sends a note
- **THEN** the form shows its one box, the box and its button lie inside the window's width, with no scroll across the page, no box asks for a touch, and the page then shows the note at the statement

#### Scenario: Selected words in a note's box

- **WHEN** ada wrote a note on paragraph 2 with `boom note --selected "never changed"`, and the page of the version is asked for
- **THEN** the note's box gives `<mark>never changed</mark>` between the words before and after it

### Requirement: boom page says that the tables are stale

Where the store's tables stopped before an event that boom does not read, each page of `boom page` SHALL say at its top that it is stale, naming the entry and its event. Where such a store has no claim, version, narrative or outline that a page is asked for, the 404 SHALL say the same before it says what is not there. An act or a note sent from a page SHALL be refused with those words, and the form SHALL keep what the person typed.

#### Scenario: A page of a stopped store

- **WHEN** the store stopped at entry 3, and a browser asks `boom page` for a narrative
- **THEN** the page shows the narrative as it stood at entry 2, and says at its top that it is stale, naming entry 3 and its event

#### Scenario: The page of a claim proposed after the stop

- **WHEN** the store stopped at entry 3, entry 4 of its log proposes `after-the-stop`, and a browser asks `boom page` for the claim, the narrative or the outline `after-the-stop`
- **THEN** boom answers 404, and the page says that it is stale, naming entry 3 and its event, and then that the store has no such claim

#### Scenario: A note sent from a page of a stopped store

- **WHEN** a person sends a note from that page
- **THEN** no key is asked for, the page names entry 3 and its event, the form holds the note's words, and the log holds the same events as before

### Requirement: A note from the page asks for no key

Boom SHALL write a note that a form of the page sends while it answers the `POST`, ask no key for it, and answer 303 to its place, also while the key of an act waits. No note form SHALL speak of a touch. Where the note is not written, Boom SHALL append nothing, and the place SHALL say why once, with the form open and the person's words in it.

#### Scenario: A note while the key of an act waits

- **WHEN** the key of a ruling's accept waits for a touch, and the form of paragraph 2 of a narrative's page sends a note
- **THEN** boom answers 303 to the page at `#p2`, the log gets the `noted` entry with no signature, and the accept still waits and, once its key signs, counts

#### Scenario: A note that boom refuses

- **WHEN** the form of paragraph 3 sends words that are only spaces, or words that hold an issuer's token
- **THEN** boom answers 303 to the page at `#p3`, which says once why no note was written, with the form open and the words in it, and the log is as before

#### Scenario: A note sent with the script off

- **WHEN** a browser with its scripts off sends a note from the form of paragraph 2 of a claim's page
- **THEN** the form says nothing of a touch, no key is asked, and the page shows the note at paragraph 2

### Requirement: A batch's form gives each note that its send back carries

Each form of a batch's acts SHALL give, above its buttons, each note that the batch's send back names, with its claim and version, its paragraph, its person and its words, and SHALL send the name of each in a field `note`. Where the batch has no such note, it SHALL give none.

#### Scenario: The notes at the form

- **WHEN** the settings name ada's key, ada wrote notes on paragraphs 2 and 3 of a narrative that waits, and `<base>/waiting` or the narrative's page is asked for
- **THEN** the batch's form gives the two notes, each with its paragraph, `ada` and its words, above "Send back, 2 open notes", and holds a field `note` for each

#### Scenario: A note on an earlier version

- **WHEN** a note on a narrative's `<v1>` is answered by no version that stands, `<v2>` answers it and waits, and `<base>/waiting` is asked for
- **THEN** the form of the batch of `<v2>` gives that note, with `<v1>` as its version

### Requirement: The page signs no send back with a note that its form did not give

Where the send back that a form asks for would name a note that no field `note` of the form gives, Boom SHALL ask no key and append nothing. It SHALL answer 303 to the batch's place, which SHALL say once that the batch's open notes changed, and give the batch's form as it now stands, with the reason that the person typed.

#### Scenario: A note written after the page was drawn

- **WHEN** a narrative batch's form gives one note, `boom note` then writes a second note on the narrative, and the form sends `act=send-back` with a reason
- **THEN** no key is asked, nothing is appended, and the batch says that its open notes changed and gives a form with both notes and the reason

#### Scenario: A send back of the notes that the form gave

- **WHEN** a narrative batch's form gives two notes with no signature, sends `act=send-back`, and the key signs
- **THEN** the log gets one `rejected` entry that says `send_back`, names the two notes and carries ada's signature, and it counts

#### Scenario: A note answered after the page was drawn

- **WHEN** a form gives a note that its send back would name no more, and sends `act=send-back` with a reason
- **THEN** the key is asked, and the entry names only the notes that the judge gives

### Requirement: The view "Waiting on you" gives an elaboration as one batch

The view SHALL give an elaboration's batch with its title, its counts, a link to the page of its correlation id, and one form of its acts, or its commands where the page cannot sign. `elaboration-<id>` SHALL name the batch in the box `pick`, in the field `batch` and in the batch's place. The view SHALL write the id as text, and never as HTML.

#### Scenario: An elaboration of three versions

- **WHEN** the settings name ada's key, three versions of the id `run-a` wait, and `<base>/waiting` is asked for
- **THEN** the view gives one batch, whose form has `batch` `elaboration-run-a` and Accept, Send back and Drop

#### Scenario: An accept of the whole elaboration

- **WHEN** that form sends `act=accept`
- **THEN** ada's key signs one time, and the log gets one `accepted` entry that names the three versions

### Requirement: The page signs no act on a version that its form did not give

The form of an elaboration's batch SHALL give each version that its act takes, as a field `version`. Where the act would take a version that the form did not give, Boom SHALL ask no key and append nothing. It SHALL answer 303 to the batch's place, which SHALL say once that the batch's versions changed, and give the form as it now stands, with the reason that the person typed.

#### Scenario: A version proposed after the page was drawn

- **WHEN** the form of an elaboration's batch gives two versions, its agent then proposes a third, and the form sends `act=accept`
- **THEN** no key is asked, nothing is appended, and the batch says that its versions changed and gives a form with three

### Requirement: A batch's form gives each narrative that its send back takes too

Where the send back of a batch takes a narrative of another batch, the batch's acts SHALL name the narrative and why, and its form SHALL send it in a field `goes-back`. Where a send back would take a narrative that the form did not give, Boom SHALL ask no key, append nothing, and say that the batch's versions changed, as for a version that an elaboration's form did not give.

#### Scenario: A narrative of another batch

- **WHEN** a narrative of `run-b`, with a note, includes a version of the batch of `run-a`, and `<base>/waiting` is asked for
- **THEN** the form of `run-a` names the narrative and gives its note above "Send back, 1 open note", and its send back signs both

#### Scenario: A narrative proposed after the page was drawn

- **WHEN** the form of a revision gives no narrative, an agent then proposes one that includes a version of it, and the form sends `act=send-back`
- **THEN** no key is asked, nothing is appended, and the batch says that its versions changed and names the narrative

### Requirement: The page of a correlation id gives its batch

The page that lists the versions of a correlation id SHALL give, where they wait as an elaboration's batch, the acts of that batch as the view "Waiting on you" gives them. The page of a version in that batch SHALL link there. `boom page --correlation <id>` SHALL open it, SHALL take no claim and no `--view`, and SHALL exit 2 where no version carries the id.

#### Scenario: The page of an elaboration that waits

- **WHEN** an elaboration has an accepted version and two that wait, and ada runs `boom page --correlation <id>`
- **THEN** the page lists the three, each with its status and its link, and gives one form that accepts the two

#### Scenario: An id that no version carries

- **WHEN** ada runs `boom page --correlation run-z`, and no version carries `run-z`
- **THEN** boom exits 2 and names `run-z`

### Requirement: The page names each claim that an accept takes out of force

`boom page` SHALL name each claim that leaves force by the accept of a proposed version, as a link to `<name>@<version>` with its statement and its reason, beside the version that supersedes it: under its batch in the view "Waiting on you", under "To accept" on the page of a narrative, and on the page of the claim's version. The page of a version that a person accepted SHALL still give each claim that it superseded.

#### Scenario: A ruling that retires three claims

- **WHEN** `refund-within-payment@<r1>` supersedes three claims and waits, and `<base>/waiting` is asked for
- **THEN** its batch says that the accept takes 3 claims out of force, and gives each as a link with its statement and its reason, above the batch's acts

#### Scenario: A narrative's accept that retires a claim

- **WHEN** a proposed narrative includes `refund-within-payment@<r1>`, and the page of the narrative is asked for
- **THEN** "To accept" gives each claim that leaves force, with its reason, beside `refund-within-payment@<r1>`

#### Scenario: The page of the version

- **WHEN** `<base>/claims/refund-within-payment@<r1>` is asked for while the version waits, and again after a person accepted it
- **THEN** each page gives the three claims that it supersedes, each with its reason

#### Scenario: A reason that holds markup

- **WHEN** a reason is `<b>It follows.</b>`, and `<base>/waiting` is asked for
- **THEN** the page gives those characters as text

#### Scenario: A batch that retires nothing

- **WHEN** a ruling that supersedes no claim waits, and `<base>/waiting` is asked for
- **THEN** its batch says nothing of a claim that leaves force

### Requirement: The page marks a link to a claim that left force

Wherever `boom page` marks a link to a claim out of date, it SHALL mark a link to a claim that left force so too, and SHALL name the version that superseded it. This SHALL hold for a claim that a narrative includes, for each edge of a claim's version, and for each claim that names the claim shown.

#### Scenario: An included claim that left force

- **WHEN** an accepted narrative includes `no-refund-over-the-total@<n1>`, `refund-within-payment@<r1>` supersedes it, and the narrative's page is asked for
- **THEN** the box of the included claim says that it is out of date and names `refund-within-payment@<r1>`

#### Scenario: The edges of a claim's page

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, the claim left force, and the page of the decision and the page of `no-refund-over-the-total@<n1>` are asked for
- **THEN** the first marks the source out of date, and the second marks the decision's link out of date, each naming `refund-within-payment@<r1>`
