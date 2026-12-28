No task adds a part of the repository, a tool or a file type: the work
is in the crate `boom`, its page script and its browser tests, so this
change adds no moon project. Each scenario of the delta spec is proved by
a test named in the task that proves it: a unit test, run as
`devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- <test>`,
or a browser test, run as
`devenv shell -- sluice exec main -- moon run boom:test-files -- --test end_to_end page::the_note_form_in_a_browser`,
and the whole suite by `boom:test`.

## 1. The bound ends what the act started

- [x] 1.1 `crates/boom/src/sign.rs`: `Touch` holds a `weir_bounded::Halt`, which its bound sets once it lets the signature go; `Keys::bounded` gives a signer bound to a wait, its own signer for keys that start no program
- [x] 1.2 `crates/boom/src/sign.rs`: the person's `ssh-keygen` signs, bound, as `boom sign <key> --program <ssh-keygen> [--askpass <program>]`, run by `weir_bounded::output_given` in a process group of its own, the act on its standard input and its answer, one JSON object, on its standard output; `sign_apart` signs through weir-sign's signer
- [x] 1.3 `crates/boom/src/cli.rs`: the hidden command `boom sign`, and the hidden option `boom page --touch-for <seconds>`, 120 by default
- [x] 1.4 narrative-page's "The page signs through a process that it ends" and "The key free after the timeout" are proved by the browser test "The key free after the timeout", whose stand-in `ssh-keygen` holds the key while it runs: with the group left running, the next note fails with "device not found"

## 2. The form's answer waits for the act

- [x] 2.1 `crates/boom/src/page/touch.rs`: `Signing::run` starts the act on a thread of its own, one at a time, lets the signature go at the bound, waits for the act's thread to end, and gives how it ended; `shown` gives the box of the place while the key waits, and once how the act ended, with the note forms drawn open
- [x] 2.2 `crates/boom/src/page.rs`: `serve` answers each `POST` on a thread of its own; the shell holds no refresh; `Server::signed` answers 303 to the place, 400 or 500 for a refusal before the key, and 409 while another key waits; the key of Boom's settings as the person knows it
- [x] 2.3 narrative-page's "A key that waits for a touch", "A key that never answers", "Another note after the timeout" and "The key named while it waits" are proved by `tests::page_touch::a_key_that_never_answers_asks_for_the_touch_then_times_out`; "A touch after the bound" by `tests::page_touch::a_touch_after_the_bound_writes_nothing`; "A key that answers while the page asks" and "Another act while the key waits" by `tests::page_touch::a_key_that_answers_records_the_note_once`; "An accept whose key never answers" by `tests::page_touch::an_accept_whose_key_never_answers_times_out_at_its_batch`; "The passphrase program named while the key waits" by `tests::page_touch::the_passphrase_program_named_while_the_key_waits`
- [x] 2.4 narrative-page's "A key that is not plugged in" and "Another failure of the key's program" are proved by `tests::page_touch::a_key_that_is_not_plugged_in_says_what_to_do` and `tests::page_touch::another_failure_of_the_keys_program`, and in a browser by "A key that is not plugged in"
- [x] 2.5 narrative-page's "A form kept by the page of the answer" is proved by `tests::page_touch::a_form_kept_by_the_page_of_the_answer`
- [x] 2.6 narrative-page's "A form says that the key will ask" is proved by `tests::page::the_note_form_has_one_box` and `tests::page_acts::three_acts_under_a_narrative_batch`

## 3. The note form and the page script

- [x] 3.1 `crates/boom/src/page.rs` and `crates/boom/src/page/waiting.rs`: the note form's one box with its label, its hidden `selected` and quote, and the words beside each form's button; the `<template>` of the box that the page script shows
- [x] 3.2 `crates/boom/assets/page/page.js`: the selection read on the press of a form's summary and when it opens, the quote and Clear; at a send, the box at the form, the other forms disabled, and the kept note forms sent with it
- [x] 3.3 narrative-page's "The note form has one box" is proved by `tests::page::the_note_form_has_one_box`; "Words selected in paragraph 3", "Clear", "A selection outside the paragraph" and "The note form with the script off" by the browser tests of the same names
- [x] 3.4 narrative-page's "The touch asked at the form" and "An open form survives a waiting key" are proved by the browser test "An open form survives a waiting key": the page loads nothing and asks for nothing but the form's request while the key waits
- [x] 3.5 `crates/boom/tests/end_to_end/page.rs`: `the_figures_in_a_browser` runs `figures.spec.cjs` alone, and `the_note_form_in_a_browser` serves `boom page --touch-for 6` with the stand-in `ssh-keygen` and runs `notes.spec.cjs`

## 4. The checks and the pages

- [x] 4.1 `devenv shell -- sluice exec main -- moon run boom:format boom:lint boom:typecheck boom:test` passes
- [x] 4.2 `README.md` and `CLAUDE.md` say that the form's answer waits while no page reloads, that the bound ends the key's program, and that a note form has one box. `devenv shell -- sluice exec main -- moon run root:format root:terms root:specs root:changes` passes
