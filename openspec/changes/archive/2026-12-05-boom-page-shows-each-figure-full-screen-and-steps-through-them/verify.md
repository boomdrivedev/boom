# Verify: boom-page-shows-each-figure-full-screen-and-steps-through-them

The verify stage, 2026-12-05, on
`change/boom-page-shows-each-figure-full-screen-and-steps-through-them`
at `a9a9fe3`, cut from `bolt/boom-page-shows-a-narratives-pictures`.

Verdict: the whole checks pass, OpenSpec passes, and the work meets each
requirement and scenario of the delta spec. The change is ready to
archive.

## The whole checks

`devenv shell -- sluice exec main -- moon run :#check-fast`, run once.
The layer `check-fast` holds every task that `check-static` holds, and
each project's tests besides (`.moon/workspace.yml`), so it is the
repository's whole checks.

Outcome: exit 0. Tasks: 27 completed, 6 of them replayed from
`.moon/cache/outputs` (`nix:lint`, `claude-code:typecheck`,
`models:typecheck`, `site:typecheck`, `site:test`, `site:build`), whose
inputs this change does not touch.

| project | tasks | outcome |
|---|---|---|
| `boom` | format, lint, typecheck, test | pass; `boom:test` 843 unit tests and 18 end-to-end tests, `page::the_figures_in_a_browser` among them |
| `claude-code` | format, lint, typecheck, test | pass |
| `nix` | lint, typecheck, test | pass |
| `site` | install, format, lint, typecheck, test, build | pass |
| `models` | typecheck | pass |
| `root` | format, toolchain, terms, specs, changes, changes-cases, versions, release, marketplace | pass; `root:specs` 29 passed, 0 failed; `root:changes` 3 open changes, each valid under `openspec validate --strict` |

moon logged warnings that it could not write some task outputs into
`.moon/cache/outputs`. They concern the cache alone, and fail no task.

## OpenSpec

- `openspec instructions apply --change boom-page-shows-each-figure-full-screen-and-steps-through-them --json`:
  state `all_done`, 12 of 12 tasks done.
- `openspec validate boom-page-shows-each-figure-full-screen-and-steps-through-them --strict`:
  "Change 'boom-page-shows-each-figure-full-screen-and-steps-through-them' is valid".
- `root:changes` validates each open change as it would archive alone,
  `the-book-page-has-navigation` with its rewritten sentence among
  them: pass.

## The requirements and their scenarios

Each scenario has one test named by it: the server's in
`crates/boom/src/tests/page.rs`, and the browser's in
`crates/boom/tests/browser/figures.spec.cjs`, which
`page::the_figures_in_a_browser` runs against `boom page` through the
binary in the Chromium of `devenv.nix`. Each passed in `boom:test`.

| requirement | scenario | test | met |
|---|---|---|---|
| The page runs nothing from a body or another host | A script in a body | `a_script_in_a_body` | yes |
| | Nothing from another host | `nothing_from_another_host` (unchanged) | yes |
| | A script in a diagram | `a_script_in_a_diagram` | yes |
| The page draws a diagram | A diagram in a body | `a_diagram_in_a_body` | yes |
| | A body with no diagram | `a_body_with_no_diagram` | yes |
| boom serves its page script from itself | The page script served | `the_page_script_served` | yes |
| | The page script with no token | `the_page_script_with_no_token` | yes |
| | The script reads the page alone | "The script reads the page alone" | yes |
| A narrative's page loads the page script | A narrative's page with no figure | `a_narratives_page_with_no_figure` | yes |
| | A narrative's page with a diagram | `a_narratives_page_with_a_diagram` | yes |
| | The book page and the page of a search | `the_book_page_and_the_page_of_a_search` | yes |
| A figure shown over the whole window | A click on a figure | "A click on a figure" | yes |
| | Escape closes the viewer | "Escape closes the viewer" | yes |
| | A click outside the figure | "A click outside the figure" | yes |
| | The close button | "The close button" | yes |
| A step through a page's figures | The arrow keys in the viewer | "The arrow keys in the viewer" | yes |
| | A swipe | "A swipe" | yes |
| | The viewer's buttons | "The viewer's buttons" | yes |
| | A step past the last figure | "A step past the last figure" | yes |
| The Figures control | The control in the page | `the_control_in_the_page` | yes |
| | No figure and no control | `no_figure_and_no_control` | yes |
| | The control shows the first figure | "The control shows the first figure" | yes |
| The keys of a narrative's page | Right opens the narrative after | "Right opens the narrative after" | yes |
| | Left opens the narrative before | "Left opens the narrative before" | yes |
| | Left on the first narrative | "Left on the first narrative" | yes |
| | The keys of the search | "The keys of the search" | yes |
| | A key in a field | "A key in a field" | yes |
| | A key with Control held | "A key with Control held" | yes |
| A narrative's page with the script off | The page with the script off | "The page with the script off" | yes |

The code agrees with the design:

- `crates/boom/src/page.rs` holds `assets/page/page.js` with
  `include_bytes!`, answers `<base>/page.js` under the token, gives its
  tag before Mermaid's on a narrative's page alone (`script: true` there,
  `false` on the book page, a search, the claims' views and "Waiting on
  you"), and gives the hidden Figures control after the meta line where
  `<main>` holds a diagram or an `<img>`. The policy stays
  `script-src 'self'`.
- `assets/page/page.js` is one strict function called at once, with no
  global name. It takes `img` and `pre.mermaid` of `<main>` as figures
  when the reader acts, shows a copy in one `<dialog class="viewer">`
  with `showModal()`, steps without a wrap, swipes at 50 CSS pixels, and
  guards its keys against fields, Alt, Control, Meta, composition and a
  default already prevented.
- `crates/boom/moon.yml`, `biome.json` and `treefmt.nix` give the
  crate's JavaScript Biome's format and lint; `boom:format` and
  `boom:lint` passed.
- `the-book-page-has-navigation` says "The book page and the page of a
  search SHALL hold no `<script>` element where they hold no diagram",
  and its scenarios are as they were.
- `README.md` describes the viewer and mdBook's keys in place of "The
  page runs no other script"; `root:terms` passed.

## Claims

The change builds the accepted decision
`boom-page-shows-each-figure-full-screen-and-steps-through-them@bc124a046d34`.
The design proposed three decisions, each waiting on a person in Boom:
`boom-pages-own-script-runs-on-a-narratives-page-alone@e1788252a5c7`,
`a-script-of-booms-page-is-proved-in-chromium-by-a-playwright-test-that-cargo-test-runs@210b35dc85ee`
and
`a-change-rewrites-each-requirement-of-an-open-change-that-it-makes-false-in-its-branch@1fb20413d095`.
