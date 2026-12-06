# Verify: a-narratives-images-are-stored-with-it-and-shown-on-boom-page

Verified on `change/a-narratives-images-are-stored-with-it-and-shown-on-boom-page`
at `8d3f45e`, cut from `bolt/boom-page-shows-a-narratives-pictures`,
2026-12-05.

## Outcome

**Not ready to archive.** The whole checks fail: `boom:lint` refuses two
clippy findings in code that this change adds. `boom:lint` is a
`check-static` task, so the gate of `main` and of `bolt/*` fails too.
OpenSpec counts every task as done, and the change validates strictly.
Each requirement and scenario of the delta specs has a test, and the code
holds the values that the specs name. Because the lint failed, moon
stopped the run before `boom:test` gave its result, so this run does not
show that those tests pass. The change goes back to its code stage, and
nothing is archived.

## The whole checks

They ran once, as `CLAUDE.md` names them, through sluice:
`devenv shell -- sluice exec main -- moon run :#check-fast`. The
`check-fast` layer holds every `check-static` task. It exited 1:

```
task_runner::run_failed

  × Task boom:lint failed to run.
  ╰─▶ Process cargo failed: exit code 101
```

### What fails

`boom:lint`, clippy with `-D warnings` (Rust 1.99.1), gives two errors:

1. `crates/boom/src/lib.rs:87`, in `grouped`, added by `ef5ceb2`:

   ```
   error: manual implementation of `.is_multiple_of()`
     --> crates/boom/src/lib.rs:87:22
      |
   87 |         if at > 0 && (digits.len() - at) % 3 == 0 {
      |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: replace with: `(digits.len() - at).is_multiple_of(3)`
      = note: `-D clippy::manual-is-multiple-of` implied by `-D warnings`
   error: could not compile `boom` (lib) due to 1 previous error
   ```

2. `crates/boom/src/image.rs:331`, in the case table of
   `image::tests::each_kind_of_bytes`, added by `66f6721`:

   ```
   error: useless use of `format!`
      --> crates/boom/src/image.rs:331:17
       |
   331 | /                 format!(
   332 | |                     "\u{feff}<?xml version=\"1.0\"?>\n<!-- one -->\n<!DOCTYPE svg>\n\
   333 | |                      <!-- two -->\n<svg>\n</svg>"
   334 | |                 )
       = note: `-D clippy::useless-format` implied by `-D warnings`
   help: consider using `.to_string()`
   error: could not compile `boom` (lib test) due to 2 previous errors
   ```

### What passed before the run stopped

| Project | Tasks that passed |
|---|---|
| `boom` | `format`, `typecheck` |
| `claude-code` | `format`, `lint`, `typecheck` |
| `nix` | `lint`, `typecheck` |
| `site` | `install`, `format`, `lint`, `typecheck`, `test`, `build` |
| `models` | `typecheck` |
| `root` | `format`, `toolchain`, `terms`, `specs`, `changes`, `changes-cases`, `versions`, `release`, `marketplace` |

- `root:specs` gave `Totals: 29 passed, 0 failed (29 items)`.
- `root:changes` gave "3 open, each valid under openspec validate
  --strict and archiving to specs that are" valid.
- `root:terms` said "no store, so no term of boom is accepted, and
  nothing is checked": the sandbox holds no store.

### What did not finish

moon stopped `boom:test`, `claude-code:test` and `nix:test` when
`boom:lint` failed. `boom:test` had printed 272 tests as `ok` and no
failure, but no `test result` line. `claude-code:test` had printed "the
session hook passes every case". These tests are proved by no run of
this stage.

## OpenSpec

- `openspec instructions apply --change a-narratives-images-are-stored-with-it-and-shown-on-boom-page --json`
  gives `"state": "all_done"`: all 13 tasks are done.
- `openspec validate a-narratives-images-are-stored-with-it-and-shown-on-boom-page --strict`
  gives "Change 'a-narratives-images-are-stored-with-it-and-shown-on-boom-page'
  is valid".

## Requirements and scenarios against the work

Each scenario has one test named by the scenario. The run above did not
show these tests passing.

| Spec | Requirement | Scenarios and their tests |
|---|---|---|
| claim-versions | A narrative's images are part of its version's content | "A version from before images", "Another image": `tests::images` |
| ledger-events | An event fits one push of the sync | "Three images that do not fit one event", "An image of less than 1 MiB that does not fit", "An image that fits": `tests::images`. "An event too large through boom host": `tests::host`. Also `a_persons_proposal_too_large_asks_the_key_for_nothing` |
| narrative-page | The page shows a narrative's image | "An image on the page", "An image that the version does not name", "An image of another host in an included claim": `tests::page` |
| narrative-page | boom serves an image under the token | "A PNG served", "An SVG with a script", "A blob that is no image", "An image with no token": `tests::page` |
| narrative-page | The page runs nothing from a body or another host (modified) | "A script in a body", "Nothing from another host", "A script in a diagram", "The image of a page loads": `tests::page`. Also `the_page_served` in `tests/end_to_end/page.rs` |
| narratives | A narrative's image is read beside its body | "An image beside the body", "An image in a folder under the body's", "One image named two times": `tests::images` |
| narratives | An image is SVG, PNG, JPEG or WebP of 1 MiB or less | "An image of another type", "An image larger than 1 MiB", "A file that is not there": cases of `tests::images::each_wrong_image_is_refused`. "A PNG with the name of an SVG": `tests::page` |
| narratives | A narrative's image is a path beside its body or a kept image | "A path that leaves the folder of the body", "An image of another host", "A kept image that the store does not hold": cases of `each_wrong_image_is_refused`. "A kept image named again": `tests::images` |
| narratives | A narrative's version names its images | "The images of a version", "Each image carried by its event", "An image that two versions name", "A decision's body with an image": `tests::images` |
| narratives | An image alone is a paragraph of the kind image | "An image alone", "An image in a sentence": `tests::narratives` |
| record-log | Rule set 3 names images on a narrative alone | "A decision that names images", "A narrative that names images under rule set 2", "A narrative of rule set 2 with no images": `tests::rules` |
| record-log | An entry names its rule set (modified) | "A new entry names its rule set", "A rule set that this boom does not hold": `tests::signatures` |

The code holds the values that the specs name:

- `page::POLICY` is `default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'`.
- `page::IMAGE_POLICY` is `default-src 'none'; style-src 'unsafe-inline'; sandbox`.
- `entry::EVENT_LIMIT` is `livestore_sync_cf::MAX_TRANSPORT_PAYLOAD_BYTES - 16 * 1024`.
- `judge::RULES` is 3, and `judge::IMAGES` is 3.
- `image::LARGEST` is 1 048 576.

`crates/boom/Cargo.toml` takes `livestore-sync-cf` at LiveStore's git
source and revision, with a comment that names
`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`.

## What the code stage does again

1. In `crates/boom/src/lib.rs:87`, write `(digits.len() - at).is_multiple_of(3)`.
2. In `crates/boom/src/image.rs:331`, change the `format!` with no
   arguments to a string literal and `.to_string()` or `.to_owned()`.
3. Run `boom:lint` and `boom:test` again, so a run shows that the tests
   of the scenarios above pass.
