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

Boom SHALL compute each response from the views at the last entry of the log. Boom SHALL write no file of the page.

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

- **WHEN** the page of a proposed version is asked for
- **THEN** the page gives `boom accept <name>@<version> --key <key>`, and no form that accepts

### Requirement: The notes on the page

The page SHALL give each note of the version after its paragraph, with its name, person, time, words, and `open` or its answer. It SHALL give the notes of the earlier versions after the body, each with its paragraph's words and its answer.

#### Scenario: A note at its paragraph

- **WHEN** chuck wrote a note on paragraph 3, and the page of the version is asked for
- **THEN** the page gives the note after paragraph 3, with `chuck`, its words and `open`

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

Each paragraph SHALL have a form that sends a note on it. A `POST` of the form SHALL append the entry that `boom note` appends for the person of the page, signed by the key of Boom's settings. Boom SHALL then send the browser to `#p<n>`. The person of the page SHALL be `--person <name>`, or the one person that the store registers. Where boom knows no person or no key, the page SHALL give no form and say why. Boom SHALL refuse a `POST` whose `Origin` is not the page's own.

#### Scenario: A note sent

- **WHEN** the store registers chuck only, Boom's settings name chuck's key, and the form of paragraph 3 sends the words "Say what a drive is."
- **THEN** the log gets one `noted` entry of chuck for paragraph 3, signed by chuck's key, and boom answers 303 to the page at `#p3`

#### Scenario: A form from another site

- **WHEN** a `POST` with the token gives the header `Origin: https://example.com`
- **THEN** boom answers 403, and appends nothing

#### Scenario: Two persons and no --person

- **WHEN** the store registers ada and bo, and `boom page <name>` runs with no `--person`
- **THEN** the page gives no form, and names `boom page <name> --person <name>`

#### Scenario: No key in the settings

- **WHEN** the store registers chuck only, Boom's settings name no key, and `boom page <name>` runs
- **THEN** the page gives no form, and says that Boom's settings name the key that signs a note

### Requirement: The page runs nothing from a body or another host

The page SHALL give each raw HTML of a body as text. Each response but an image's SHALL have the header `Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'`. The page SHALL hold its own style, SHALL load nothing from another host, and SHALL hold no script but Mermaid's, which boom serves.

#### Scenario: A script in a body

- **WHEN** a narrative's body holds `<script>alert(1)</script>`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text, and the HTML of the page holds no `<script>` element

#### Scenario: Nothing from another host

- **WHEN** the page of a narrative is asked for
- **THEN** its HTML holds no URL of another host, and the response has the policy header

#### Scenario: A script in a diagram

- **WHEN** a narrative's body holds a fenced `mermaid` code block with `a["<script>alert(1)</script>"] --> b`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text in the block, and the HTML of the page holds one `<script>` element, Mermaid's

#### Scenario: The image of a page loads

- **WHEN** the page of a version that names an image is asked for
- **THEN** the response has the policy header with `img-src 'self'`

### Requirement: The design book on the page

The page of the design book SHALL give the outline's title, body, `<name>@<version>` and status. It SHALL give each part, chapter and section of the book as a heading, in the book's order. Under each heading, it SHALL give each narrative with its title, `<name>@<version>`, status and count of open notes, as a link to its page. It SHALL mark each narrative that the outline does not hold. With no outline of the view `book`, it SHALL say how to propose one.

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

The page SHALL give a fenced code block whose language is `mermaid` as `<pre class="mermaid">`, with its source as text. A page that holds one SHALL load one script, `<base>/mermaid-<version>.min.js`, and SHALL link to `<base>/mermaid-<version>.LICENSE`. A page that holds none SHALL hold no `<script>` element.

#### Scenario: A diagram in a body

- **WHEN** a narrative's body holds a fenced `mermaid` code block with `a --> b`, and its page is asked for
- **THEN** the page gives `<pre class="mermaid">` with the text `a --&gt; b`, one `<script>` element, whose source is `/<token>/mermaid-11.17.2.min.js`, and a link to `/<token>/mermaid-11.17.2.LICENSE`

#### Scenario: A body with no diagram

- **WHEN** a narrative's body holds a fenced `rust` code block and no `mermaid` block, and its page is asked for
- **THEN** the page holds no `<script>` element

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

Boom SHALL compute the batches that wait on a person from the views. A batch SHALL be a narrative, a proposed narrative with each proposed version it includes; a revision, a cause with each proposed version that names it and the cause where proposed; or a ruling, each other proposed version alone. Each batch SHALL have one command. A batch with a closed version that refuses it SHALL name it and give no command. The batches SHALL be the oldest first.

#### Scenario: The three shapes

- **WHEN** the narrative `boom-end-to-end` includes `status-read-from-events`, proposed, `money-has-currency` names the cause `names-no-plan`, proposed, and `amounts-in-cents` is proposed alone
- **THEN** Boom gives a narrative batch of `boom-end-to-end` and `status-read-from-events`, a revision batch of `names-no-plan` and `money-has-currency`, and a ruling of `amounts-in-cents`

#### Scenario: A version that a narrative includes is no ruling

- **WHEN** `status-read-from-events` is proposed and only the proposed narrative `boom-end-to-end` includes it
- **THEN** Boom gives no ruling of `status-read-from-events`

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

Where more than one batch waits, the view SHALL give one command for each batch that Boom does not refuse, in one sign. It SHALL give the heads of the narratives and the rulings in the order of the batches, then `--cause` with the head of each revision. It SHALL say that `boom accept --waiting` lists the batches. `boom accept --waiting` SHALL give the same command, as `command`.

#### Scenario: Three batches in one command

- **WHEN** a narrative batch, a revision and a ruling wait, and `<base>/waiting` is asked for
- **THEN** the view gives `boom accept <narrative>@<v> <ruling>@<v> --cause <cause>@<v>`, and `boom accept --waiting --json` gives it as `command`

### Requirement: The person picks batches into one command

Each batch that Boom does not refuse SHALL have a box, `pick`, whose value is `<shape>-<name>` of its head. A form SHALL send `GET` to `<base>/waiting` with each box checked. Above the batches, the view SHALL then give the one command for the picked batches, in their order. Each picked box SHALL stay checked. A value that names no batch that waits SHALL be passed over. The view SHALL hold no `<script>` element.

#### Scenario: Two batches picked

- **WHEN** `<base>/waiting?pick=narrative-<narrative>&pick=revision-<cause>&pick=ruling-gone` is asked for
- **THEN** the view gives "The 2 batches you picked, in one sign" and `boom accept <narrative>@<v> --cause <cause>@<v>`, the two boxes checked and the box of the ruling not checked

#### Scenario: Nothing picked

- **WHEN** `<base>/waiting` is asked for with no `pick`
- **THEN** the view gives a box on each batch that Boom does not refuse, no command of picked batches, and no `<script>` element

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
