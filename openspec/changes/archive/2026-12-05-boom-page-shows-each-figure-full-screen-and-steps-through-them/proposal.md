## Why

A person reads the design book on `boom page`
(`the-book-is-read-on-boom-page-and-render-book-waits-for-publishing`),
and its narratives lean on diagrams
(`a-narrative-shows-its-design-with-diagrams-and-examples`). A diagram
in the column of a page is small, and a person who wants to see a
narrative's diagrams must read or scroll past the text between them.

The user said on 2026-12-05: "When I view the Boom pages, I want to be
able to click on an image and have it show full screen, then easily
click Escape and have it go back. There should also be a way to
slideshow through the images without having to read the text or go and
hunt." The decision
`boom-page-shows-each-figure-full-screen-and-steps-through-them`
settles how, and takes mdBook's keys for the next page and the search.

## What Changes

- **A figure over the whole window.** On a narrative's page, a figure
  is each image and each Mermaid diagram of its paragraphs. A click on
  a figure shows it over the whole window, as large as the window
  holds. Escape, or a click outside the figure, closes it, and the page
  stays where it was.
- **A step through the figures.** While a figure is shown, the Left and
  Right arrow keys, a swipe on a touch screen, and the viewer's buttons
  show the figure before it and after it on the page. The viewer gives
  the figure's place, such as "3 of 7".
- **The Figures control.** A narrative's page that holds a figure gives
  a "Figures" control, which shows the first figure.
- **mdBook's keys.** While no figure is shown, the Left and Right arrow
  keys open the narrative before and after the page in the book's
  order, and the `/` key and the `s` key put the cursor in the search.
- **One script of boom's own.** boom holds the script in its binary and
  serves it under the token at `<base>/page.js`, as it serves Mermaid's.
  Each narrative's page loads it, and no other page does. The policy
  header stays `script-src 'self'`, and the page still loads nothing
  from another host.
- **The page with the script off.** Each figure stays on the page, each
  link works, and the page shows no Figures control.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narrative-page`: a narrative's page loads boom's own script beside
  Mermaid's, shows each figure over the whole window and steps through
  them, gives a Figures control, and takes mdBook's keys for the
  narratives around it and the search.

## Impact

- `crates/boom`: `src/page.rs` (the route `<base>/page.js`, the
  script's tag on a narrative's page, the Figures control, the
  viewer's style), the new script `assets/page/page.js`, the tests in
  `src/tests/page.rs`, a test through the binary in
  `tests/end_to_end/page.rs`, and a browser test in
  `tests/browser/`, which the pinned Playwright runs in its Chromium.
- `crates/boom/moon.yml`: `boom:format` and `boom:lint` run Biome over
  the crate's JavaScript too; `biome.json` and `treefmt.nix` take its
  files.
- The open change `the-book-page-has-navigation`: its requirement "The
  shell runs no script" names the pages that hold no script, since a
  narrative's page now holds boom's own.
- `README.md`: the page's viewer and keys, in place of "The page runs
  no other script".
- No new crate, no new dependency in `Cargo.lock`, no new tool in
  `devenv.nix`, no new moon project, and no tool of `boom mcp`.
  Boomdrive Cloud's page of the drive's `boom` store gives the same
  viewer and keys in its own code, outside this repository.
