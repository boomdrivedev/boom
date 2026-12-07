# Verify

The verify stage of `booms-judge-gives-a-narratives-page`, on
`change/booms-judge-gives-a-narratives-page` at `7a2f1a0`, cut from
`bolt/booms-judge-gives-a-narratives-page-to-the-cloud`, 2026-12-07.

The work holds: the whole checks pass, every task is done, the change
is valid under `--strict`, and each requirement and scenario of its
three delta specs is met by a test that passed in the run below.

## The whole checks

`sluice exec main -- moon run :#check-static :#check-fast`, run once,
exit 0: 31 tasks completed, 10 of them replayed from the cache of a run
with the same inputs that passed on this host.

| project | tasks | outcome |
|---|---|---|
| `boom` | format, lint, typecheck, test | pass; test 903 passed, 0 failed, 1 ignored (`write_examples`, run by hand) |
| `judge` | format, lint, typecheck, test | pass; Rust 62 passed, 0 failed; bun 18 pass, 0 fail, across `examples.test.mjs` |
| `claude-code` | format, lint, typecheck, test | pass; the session and write hooks pass every case |
| `nix` | lint, typecheck, test | pass; every case holds |
| `site` | install, format, lint, typecheck, build, test | pass |
| `models` | typecheck | pass |
| `root` | format, toolchain, terms, specs, changes, changes-cases, versions, release, marketplace | pass; specs 31 passed, 0 failed; changes 4 open, each valid under `openspec validate --strict` |

## OpenSpec

- `openspec instructions apply --change booms-judge-gives-a-narratives-page --json`:
  state `all_done`, 11 of 11 tasks done, 0 remaining.
- `openspec validate booms-judge-gives-a-narratives-page --strict`:
  `Change 'booms-judge-gives-a-narratives-page' is valid`.

## Requirements and scenarios

### judge

| requirement | scenario | met by |
|---|---|---|
| The crate builds for the machine and as WebAssembly from one source | Both builds type-check | `judge:typecheck`, both targets |
| | The module's exports | bun: "… exports the materializer, the read of rows, the batches that wait, the closed batches and a narrative's page", which holds `narrative` a function |
| The judge gives a narrative's page | The paragraphs of a page | `tests::narratives::the_judges_page_gives_its_paragraphs`: four paragraphs 1 to 4, `heading`, `text`, `item`, `item`, each fingerprint as `boom show --json` gives it |
| | A claim at its paragraph | `tests::narratives::the_judges_page_gives_a_claim_at_its_paragraph`: after paragraph 2 alone, not `unnamed` |
| | A claim that two paragraphs name | `tests::narratives::the_judges_page_gives_a_claim_that_two_paragraphs_name_after_the_first`: after paragraph 2 alone |
| | A claim that no paragraph names | `tests::narratives::the_judges_page_gives_a_claim_that_no_paragraph_names_as_unnamed` |
| | A version that is no narrative | `tests::narratives::the_judges_page_of_a_version_that_is_no_narrative`: an invariant's version, and a version the narrative lacks, each `null` |
| | An example's pages by the native judge | `tests::examples::the_pages_of_an_example_replayed`, and `an_example_replayed` with `pages` carried |
| | An example's pages by the WebAssembly judge | bun: "makes the rows of each table, the batches that wait, the closed batches and the pages of the example …", one test for each of the seven examples; `difference` names each version of a narrative that `pages` lacks, proved by "names the version of a narrative whose page an example lacks" |
| | A page that the WebAssembly judge does not make | bun: "names the example, pages and the page where a page is not the judge's", starting `narratives: pages differs at its page 0: ` |
| A page's included claim gives its version, kind, statement and status | An included claim as JSON | `tests::narratives::the_judges_page_gives_an_included_claim_as_json`: `claim`, `version`, `kind` `invariant`, `statement`, `status` `accepted` |
| | An included version that a later version superseded | `tests::narratives::the_judges_page_gives_an_included_version_that_a_later_version_superseded`: `version` `<v1>`, `status` `superseded` |
| | No page as JSON | bun: "gives null for the page of an invariant's version", `status-read-from-events` in `narratives` |
| The judge writes a paragraph's HTML | A script in a paragraph | `html::tests::a_script_in_a_paragraph` |
| | A diagram in a paragraph | `html::tests::a_diagram_in_a_paragraph`: exactly `<pre class="mermaid">a --&gt; b\n</pre>\n` |
| | An image at the host's address | `html::tests::an_image_at_the_hosts_address`: `<img src="/drives/d1/files/<hex>" alt="The parts">` |
| | An image that the version does not name | `html::tests::an_image_that_the_version_does_not_name` |
| | An image of another host | `html::tests::an_image_of_another_host` |

`html::tests::raw_html_is_text` moved from `crates/boom/src/page.rs`
with the writer, and `html::tests::the_hosts_address_is_escaped` holds
that the host's address is written as an attribute (design,
decision 1).

### ledger-examples

| requirement | scenario | met by |
|---|---|---|
| Boom publishes its examples beside its schema | The examples' folder | `tests::examples::the_examples_folder`: the seven keys, `pages` an array |
| An example's pages are the pages of its narratives | The pages of an example replayed | `tests::examples::the_pages_of_an_example_replayed`; the order is by `proposed_in`, and each example with no narrative (`claims`, `lineage`, `older-forms`, `refused`) gives `pages: []` |
| The examples hold a page of each part | What the examples' pages hold | `tests::examples::what_the_examples_hold`; `examples/pages.json` holds `heading`, `text`, `image`, `code`, `quote`, `table`, `html`, `item`, a diagram, an image, `status-read-from-events` after paragraph 2 and `persons-sign-their-acts` in `unnamed` |
| | A kind of paragraph that no page holds | `tests::examples::a_kind_of_paragraph_that_no_page_holds`: `["a paragraph of the kind table"]` |

The examples that stood before the change, `accepts-and-rejects` and
`narratives` among them, gain only `pages`: the diff of each removes no
line, so no event, row, batch that waits or closed batch changed
(`events-are-appended-never-changed`).

### narrative-page

| requirement | scenario | met by |
|---|---|---|
| boom page draws a narrative's paragraphs from the judge's page | The paragraphs of the judge's page | `tests::page::the_paragraphs_of_the_judges_page`: each `#p<n>` holds the judge's `html` at `/t/images/sha256-`, each claim follows the paragraph the judge gives it, and the `unnamed` claim follows the body |

Every other test of `tests::page` passed as written, so `boom page`
reads as it did (design, decision 4).

## Claims

The design proposes two claims, both waiting on a person:
`booms-judge-crate-gives-a-narratives-page@27ceba8f9a22`, a decision
with no version accepted, and
`boom-publishes-example-ledgers-that-its-tests-replay@2e684860cd1b`,
which amends the accepted `feb928d4b095`. Neither binds this archive.
