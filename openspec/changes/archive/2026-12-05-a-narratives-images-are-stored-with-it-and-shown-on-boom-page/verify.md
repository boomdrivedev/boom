# Verify: a-narratives-images-are-stored-with-it-and-shown-on-boom-page

Verified on `change/a-narratives-images-are-stored-with-it-and-shown-on-boom-page`
at `9b5a3f1`, cut from `bolt/boom-page-shows-a-narratives-pictures`,
2026-12-05. The branch holds that base at `73d3f2c`, where the figure
viewer's change landed.

## Outcome

**Ready to archive.** The whole checks pass. OpenSpec counts every task
as done, and the change validates strictly. Each requirement and
scenario of the delta specs has a test, each of those tests passes, and
the code holds the values that the specs name.

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`devenv shell -- sluice exec main -- moon run :#check-fast`. The
`check-fast` layer holds every `check-static` task. It exited 0:

```
Tasks: 27 completed (15 cached)
 Time: 2m 49s 339ms
```

| Project | Tasks that passed |
|---|---|
| `boom` | `format`, `lint`, `typecheck`, `test` |
| `claude-code` | `format`, `lint`, `typecheck`, `test` |
| `nix` | `lint`, `typecheck`, `test` |
| `site` | `install`, `format`, `lint`, `typecheck`, `test`, `build` |
| `models` | `typecheck` |
| `root` | `format`, `toolchain`, `terms`, `specs`, `changes`, `changes-cases`, `versions`, `release`, `marketplace` |

- `boom:format`, `boom:lint`, `boom:typecheck` and `boom:test` ran, none
  from the cache. `boom:test` gave `test result: ok. 875 passed; 0
  failed` for the crate's unit tests and `18 passed; 0 failed` for
  `tests/end_to_end`, `page::the_page_served` and
  `page::the_figures_in_a_browser` among them.
- `claude-code:test` said "the session hook passes every case" and "the
  write hook passes every case". `nix:typecheck` and `nix:test` said
  "every case holds".
- `root:specs` gave `Totals: 29 passed, 0 failed (29 items)`.
- `root:changes` gave "3 open, each valid under openspec validate
  --strict and archiving to specs that are" valid.
- `root:terms` said "no store, so no term of boom is accepted, and
  nothing is checked": the sandbox holds no store.
- moon warned that it could not write its caches, the shared blobs and
  the archives of task outputs. The warnings fail no task.

## OpenSpec

- `openspec instructions apply --change a-narratives-images-are-stored-with-it-and-shown-on-boom-page --json`
  gives `"state": "all_done"`: all 15 tasks are done, 5.4 among them.
- `openspec validate a-narratives-images-are-stored-with-it-and-shown-on-boom-page --strict`
  gives "Change 'a-narratives-images-are-stored-with-it-and-shown-on-boom-page'
  is valid".

## Requirements and scenarios against the work

Each scenario has a test named by the scenario, or a case named by it
in a table of cases, and each test passed in the run above.

| Spec | Requirement | Scenarios and their tests |
|---|---|---|
| claim-versions | A narrative's images are part of its version's content | "A version from before images", "Another image": `tests::images` |
| ledger-events | An event fits one push of the sync | "Three images that do not fit one event", "An image of less than 1 MiB that does not fit", "An image that fits": `tests::images`. "An event too large through boom host": `tests::host`. Also `a_persons_proposal_too_large_asks_the_key_for_nothing` |
| narrative-page | The page shows a narrative's image | "An image on the page", "An image that the version does not name", "An image of another host in an included claim": `tests::page` |
| narrative-page | boom serves an image under the token | "A PNG served", "An SVG with a script", "A blob that is no image", "An image with no token": `tests::page` |
| narrative-page | The page runs nothing from a body or another host (modified) | "A script in a body": `tests::page::a_script_in_a_body` finds one `<script>` element, `<script src="/t/page.js"></script>`. "A script in a diagram": `tests::page::a_script_in_a_diagram` finds two, boom's page script and Mermaid's. "Nothing from another host", "The image of a page loads": `tests::page`. Also `the_page_served` in `tests/end_to_end/page.rs` |
| narratives | A narrative's image is read beside its body | "An image beside the body", "An image in a folder under the body's", "One image named two times": `tests::images` |
| narratives | An image is SVG, PNG, JPEG or WebP of 1 MiB or less | "An image of another type", "An image larger than 1 MiB", "A file that is not there": cases of `tests::images::each_wrong_image_is_refused`. "A PNG with the name of an SVG": `tests::page`. The kind of the bytes: `image::tests::each_kind_of_bytes` |
| narratives | A narrative's image is a path beside its body or a kept image | "A path that leaves the folder of the body" (`../parts.svg` and an absolute path), "An image of another host", "A kept image that the store does not hold": cases of `each_wrong_image_is_refused`. "A kept image named again": `tests::images` |
| narratives | A narrative's version names its images | "The images of a version", "Each image carried by its event", "An image that two versions name", "A decision's body with an image": `tests::images` |
| narratives | An image alone is a paragraph of the kind image | "An image alone", "An image in a sentence": `tests::narratives` |
| record-log | Rule set 3 names images on a narrative alone | "A decision that names images", "A narrative that names images under rule set 2", "A narrative of rule set 2 with no images": `tests::rules` |
| record-log | An entry names its rule set (modified) | "A new entry names its rule set", "A rule set that this boom does not hold": `tests::signatures`. A signed act of rule set 2 still signs as rule set 2: `tests::persons::a_signed_act_of_rule_set_2_with_no_read` |

The code holds the values that the specs name:

- `page::POLICY` is `default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'`,
  and its comment names boom's page script and Mermaid's as the scripts
  of the page's own origin.
- `page::IMAGE_POLICY` is `default-src 'none'; style-src 'unsafe-inline'; sandbox`.
- `entry::EVENT_LIMIT` is `livestore_sync_cf::MAX_TRANSPORT_PAYLOAD_BYTES - 16 * 1024`.
- `judge::RULES` is 3, `judge::IMAGES` is 3, and `judge::READS` is 2.
- `image::LARGEST` is 1 048 576.

`README.md` says that the page shows each image that the version names,
served under the token, and that the Left and Right arrow keys, a swipe
or the Figures control step through the figures of the page.

`crates/boom/Cargo.toml` takes `livestore-sync-cf` at LiveStore's git
source and revision, with a comment that names
`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`
and `boom-commits-no-event-larger-than-one-push-of-the-sync`.
