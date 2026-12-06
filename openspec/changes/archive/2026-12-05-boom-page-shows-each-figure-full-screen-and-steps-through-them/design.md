## Context

`boom page` serves the design book, the page of each narrative, the
page of a search and the claims' views on `127.0.0.1`, each path under
a token, each response computed from the log for its request
(`narrative-page`). Each response has the policy `script-src 'self'`
and `Cache-Control: no-store`. The page's one script is Mermaid's,
which boom holds in its binary and serves under the token. Only a page
that draws a diagram loads it. A narrative's page gives its paragraphs
in `<main>`, each as `<section class="p">`, with the box of each claim
that it includes. At its foot, `<nav class="book">` links to the
narrative before it with `rel="prev"` and to the one after it with
`rel="next"`, in the book's order. The bar at the top of each page
holds the search field, `<input name="q">`.

A body's image shows as its words today. The change
`a-narratives-images-are-stored-with-it-and-shown-on-boom-page`, in the
same bolt, gives each image as an `<img>` in its paragraph
(`a-narratives-images-are-blobs-signed-with-its-body`).

Two changes are built and still open: `the-book-page-has-navigation`
adds "The shell runs no script" to `narrative-page`, and
`boom-page-has-a-claims-view` adds "The views run no script" to
`claims-view`. Each says that its pages hold no `<script>` element.

No other tool of the family serves a page of the book from a binary:
flume, sluice, weir and timber hold none. Boomdrive Cloud's page of the
drive's `boom` store gives the same viewer and keys in its own code
(`boom-page-shows-each-figure-full-screen-and-steps-through-them`), on
its React UI
(`build-the-ui-on-react-aria-wouter-livestore-and-xterm-js`). boom's
page has no build step and no framework, so the two cannot share one
script. The requirements of `narrative-page` are the behavior that both
give.

This design keeps these claims of the store:

- `boom-page-shows-each-figure-full-screen-and-steps-through-them`: the
  decision that this change builds.
- `the-book-is-read-on-boom-page-and-render-book-waits-for-publishing`:
  the reader is on `boom page`, and mdBook's own keys stay with
  `boom render book`.
- `a-narrative-shows-its-design-with-diagrams-and-examples`: the
  figures that a reader steps through.
- `views-computed-from-the-ledger`: the script holds no state and reads
  nothing but the page, so the page is still computed for each request.
- `no-credential-in-the-repository`: the script's path is under the
  token, and the script sends nothing.
- `each-tracked-file-has-a-formatter`, `one-task-per-check` and
  `tools-at-their-pinned-versions`: Biome formats and lints the crate's
  JavaScript in the crate's own tasks, and the browser test runs the
  Playwright and the Chromium that `devenv.nix` pins.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: the server's
  part is tested in the crate, and one test through the binary drives
  the browser.
- `each-open-change-is-validated-as-it-would-archive-alone-against-the-trees-specs`
  and `a-change-rewrites-each-purpose-it-makes-false-in-its-branch`:
  why decision 8 rewrites one sentence of an open change.
- `no-task-reads-markdown`: no test reads the README or a spec.
- `names-use-the-domains-terms`: `figure`, `viewer` and `step` are a
  reader's words.

## Goals / Non-Goals

**Goals:**

- A reader sees each diagram of a narrative as large as the window
  holds, and steps through them with no need to read or scroll.
- A reader moves between the narratives of the book and into the
  search with mdBook's keys.
- The page keeps its policy, loads nothing from another host, and reads
  as it does now with the script off.
- A test in a real browser proves each behavior of the script.

**Non-Goals:**

- The keys or the viewer on the book page, the page of a search, or a
  claims' view (decision 2).
- A key for help, for the book page, or for the first and the last
  narrative.
- Zoom or pan inside the viewer, or a caption from a figure's words.
- The images themselves: their storage, their route and their `<img>`
  come from the change of the images.
- Boomdrive Cloud's viewer, which its repository builds.

## Decisions

1. **One script of boom's own, served from its binary.** The script is
   the file `crates/boom/assets/page/page.js`. `page.rs` holds it with
   `include_bytes!`, beside Mermaid's, and answers
   `GET <base>/page.js` with it, as `text/javascript`, under the token.
   The script is plain JavaScript in strict mode, in one function that
   it calls at once. It has no module, no build step and no
   dependency, and it defines no global name. The path has no version:
   each response has `Cache-Control: no-store`, so no browser keeps an
   old script.

   Not taken:
   - A script inside the page. The policy would need `'unsafe-inline'`
     or a hash, and the decision keeps `script-src 'self'`.
   - TypeScript compiled into the binary. It needs a build step in the
     crate for a short script.
2. **A narrative's page alone loads it.** The viewer and the keys
   belong to the reading of a narrative. The links to the narratives
   around a page are on a narrative's page alone. The book page, the
   page of a search, the claims' views and "Waiting on you" keep HTML
   and CSS alone, as "The shell runs no script" and "The views run no
   script" say. A narrative's page gives `<script src="<base>/page.js">`
   before Mermaid's script, whether or not it holds a figure.

   Proposed: `boom-pages-own-script-runs-on-a-narratives-page-alone`.

   Not taken:
   - The script on each page of the shell, so `/` and `s` work on each
     view, as in mdBook. It rewrites two requirements of built changes
     and their tests for one key, and the decision speaks of a
     narrative's page.
3. **A figure is each `img` and each `pre.mermaid` of `<main>`.** The
   script finds the figures when the reader acts, in the page's order.
   So a diagram that Mermaid draws after the script starts is a figure,
   and so is each image that the change of the images gives, with no
   change to the script. A diagram in the details of a claim's box is a
   figure too: it is on the narrative's page. Each figure gets the
   class `figure`, which the style gives a zoom cursor.

   The server gives the Figures control:
   `<button type="button" class="figures" hidden>Figures</button>`,
   after the head's meta line, where `<main>` holds a diagram or an
   `<img>`. The script removes `hidden`, so a reader with no script
   sees no control that does nothing.

   Not taken:
   - A control that the script makes. No test of the crate could see
     it.
   - A control that shows with no script. It does nothing there.
4. **The viewer is a `<dialog>`.** The script makes one
   `<dialog class="viewer">` and opens it with `showModal()`. The
   browser puts the dialog over the whole page, keeps the focus in it,
   and closes it on Escape. The dialog holds a stage with a copy of the
   figure (`cloneNode(true)`), the place `<n> of <count>`, and three
   buttons: the figure before, the figure after, and close, each with
   its words for a screen reader. The page's style fills the window
   with the dialog. The copy fills the stage's width or its height,
   with its proportions kept: an image with `object-fit: contain`, and
   a diagram's `<svg>` at the stage's size, with the `max-width` that
   Mermaid sets on it removed from the copy. A diagram keeps its light
   ground.

   A click on the stage outside the copy closes the dialog. The script
   removes the copy on each close. It never scrolls the page, and it
   gives the focus back with `preventScroll`. A step past the last or
   the first figure changes nothing.

   Not taken:
   - The figure itself moved into the viewer. The page's layout moves
     behind it, and Mermaid's ids move with it.
   - A step from the last figure to the first. The place `7 of 7` tells
     the reader that the figures end, and a wrap hides that.
5. **The keys.** The script listens for `keydown` on the document.
   - With the viewer open: Left and Right step through the figures.
     The dialog takes Escape.
   - With the viewer closed: Left and Right open the `href` of the
     page's `a[rel="prev"]` and `a[rel="next"]`. `/` and `s` put the
     focus in the search field, and the script prevents the key's
     default, so the field stays empty.
   - No key acts when its target is an `input`, a `textarea`, a
     `select` or an element that the reader edits, while Alt, Control
     or Meta is held, or while an input method composes. A key whose
     default another handler prevented does nothing.
6. **A swipe.** On `touchstart` and `touchend` in the dialog, a
   horizontal move of 50 CSS pixels or more, longer than the vertical
   move, steps: to the left shows the figure after, to the right the
   figure before. A shorter move is a tap, which the click handles.
7. **The tests.**
   - The server, in `src/tests/page.rs`: the script served, no token,
     the script's tag on a narrative's page, none on the book page and
     on the page of a search, and the Figures control. The tests of
     the requirements that this change modifies move to the new count
     of `<script>` elements.
   - The browser: `crates/boom/tests/browser/figures.spec.cjs`, a
     Playwright test for each scenario that a browser proves, named by
     its scenario. One test through the binary,
     `the_figures_in_a_browser` in `tests/end_to_end/page.rs`, builds a
     store with `Place`: `the-drives-log` binds the whole system, and
     `boom-end-to-end` and `change-records` bind `boom`, so the book's
     order is the three in that order with no outline.
     `boom-end-to-end` holds three `mermaid` blocks between paragraphs
     long enough to scroll. The test serves the store with
     `boom page --no-open --port <port>`, and runs `playwright test
     --config crates/boom/tests/browser/playwright.config.cjs` with
     `BOOM_PAGE_BASE=http://127.0.0.1:<port>/<token>`. It fails with
     Playwright's output where Playwright fails or is missing, and it
     never skips.
   - Playwright is `pkgs.playwright-test` 1.61.1 of `devenv.nix`, with
     the Chromium at `PLAYWRIGHT_BROWSERS_PATH`, in the channel
     `chromium`, as `site/scripts/shots.mjs` runs it: Nix's browsers
     hold no headless shell. The spec and its configuration are
     CommonJS: the `playwright` of `devenv.nix` gives `@playwright/test`
     through `NODE_PATH`, which `require` reads.
   - The crate's JavaScript: `biome.json` and `treefmt.nix` take
     `crates/boom/assets/page/` and `crates/boom/tests/browser/`.
     `boom:format` and `boom:lint` run Biome over them after rustfmt
     and clippy, with `/biome.json` in their inputs.

   Proposed:
   `a-script-of-booms-page-is-proved-in-chromium-by-a-playwright-test-that-cargo-test-runs`.

   Not taken:
   - A moon project for the script. The script is a file of the crate's
     binary, not a part of its own (`each-part-is-a-moon-project`).
   - A test that reads the script's words. It proves nothing that a
     reader sees.
   - The site's Playwright, from `site/node_modules`. The crate's test
     then needs the site's packages installed.
8. **The open change's sentence.** "The shell runs no script" of
   `the-book-page-has-navigation` says: "A page with no diagram SHALL
   hold no `<script>` element". A narrative's page with no diagram now
   holds boom's page script. A delta of this change cannot modify a
   requirement that only an open change adds, since each open change
   archives alone against the tree's specs. So this change rewrites
   that sentence in the open change's delta, in its own branch: "The
   book page and the page of a search SHALL hold no `<script>` element
   where they hold no diagram". The open change's scenarios hold as
   they are.

   Proposed:
   `a-change-rewrites-each-requirement-of-an-open-change-that-it-makes-false-in-its-branch`.

   Not taken:
   - A delta that modifies the open change's requirement. This change
     then fails `root:changes` until the open change archives.
   - The sentence left as it is. The specs then say two opposite things
     once both changes archive.
9. **The README.** Its paragraph on the page says the page runs no
   other script. It says now that a narrative's page shows each figure
   over the whole window, steps through them, and takes mdBook's keys.

## Risks / Trade-offs

- [Images reach the page in another change] → The script takes each
  `<img>` of `<main>` as a figure, and the server gives the control for
  one. This change's tests use diagrams. The change of the images tests
  its own `<img>`.
- [Mermaid draws its diagrams after the script runs] → The script finds
  the figures when the reader acts, and the click handler is on the
  document.
- [A copy of a diagram repeats its ids] → Mermaid's style names the
  diagram's id, so the copy keeps its look. The copy lives only while
  the viewer shows it.
- [A key that the browser or a reader's tool uses] → No key acts with
  a modifier or in a field, and the keys are mdBook's.
- [`require` does not find `@playwright/test`] → The `playwright` of
  `devenv.nix` sets `NODE_PATH` to its own packages. A failure there
  fails the test and names the module.
- [A browser test is slow] → One test drives the browser, in
  `boom:test`. No gate runs a test.
