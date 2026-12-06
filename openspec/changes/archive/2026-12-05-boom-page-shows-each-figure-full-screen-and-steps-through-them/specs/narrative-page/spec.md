## MODIFIED Requirements

### Requirement: The page runs nothing from a body or another host

The page SHALL give each raw HTML of a body as text. Each response SHALL have the header `Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; form-action 'self'`. The page SHALL hold its own style, SHALL load nothing from another host, and SHALL hold no script but boom's page script and Mermaid's, each of which boom serves.

#### Scenario: A script in a body

- **WHEN** a narrative's body holds `<script>alert(1)</script>`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text, and the one `<script>` element of the page is boom's page script, whose source is `/<token>/page.js`

#### Scenario: Nothing from another host

- **WHEN** the page of a narrative is asked for
- **THEN** its HTML holds no URL of another host, and the response has the policy header

#### Scenario: A script in a diagram

- **WHEN** a narrative's body holds a fenced `mermaid` code block with `a["<script>alert(1)</script>"] --> b`
- **THEN** the page gives the characters `<script>alert(1)</script>` as text in the block, and the HTML of the page holds two `<script>` elements, boom's page script and Mermaid's

### Requirement: The page draws a diagram

The page SHALL give a fenced code block whose language is `mermaid` as `<pre class="mermaid">`, with its source as text. A page that holds one SHALL load Mermaid's script, `<base>/mermaid-<version>.min.js`, and SHALL link to `<base>/mermaid-<version>.LICENSE`. A page that holds none SHALL load no script of Mermaid's and SHALL give no link to Mermaid's license.

#### Scenario: A diagram in a body

- **WHEN** a narrative's body holds a fenced `mermaid` code block with `a --> b`, and its page is asked for
- **THEN** the page gives `<pre class="mermaid">` with the text `a --&gt; b`, one `<script>` element whose source is `/<token>/mermaid-11.17.2.min.js`, and a link to `/<token>/mermaid-11.17.2.LICENSE`

#### Scenario: A body with no diagram

- **WHEN** a narrative's body holds a fenced `rust` code block and no `mermaid` block, and its page is asked for
- **THEN** the page holds no `<script>` element whose source is Mermaid's script, and no link to Mermaid's license

## ADDED Requirements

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

### Requirement: A narrative's page loads the page script

Each narrative's page SHALL load boom's page script once, as `<script src="<base>/page.js">`, whether or not it holds a figure. No other page that boom serves SHALL load it.

#### Scenario: A narrative's page with no figure

- **WHEN** a narrative's body holds no `mermaid` block and no image, and its page is asked for
- **THEN** the page holds one `<script>` element, whose source is `/<token>/page.js`

#### Scenario: A narrative's page with a diagram

- **WHEN** a narrative's body holds a fenced `mermaid` code block, and its page is asked for
- **THEN** the page holds two `<script>` elements, whose sources are `/<token>/page.js` and `/<token>/mermaid-11.17.2.min.js`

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
