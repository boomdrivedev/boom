No task adds a part of the repository or a tool: the work is in the
crate `boom`, its page script and its browser test, so this change adds
no moon project. Each scenario of the delta spec is proved by a test
named in the task that proves it: a unit test, run as
`devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- <test>`,
or a browser test, run as
`devenv shell -- sluice exec main -- moon run boom:test-files -- --test end_to_end page::the_forms_in_a_browser`,
and the whole suite by `boom:test`.

## 1. The pages and the script

- [x] 1.1 `crates/boom/src/page/claims.rs` and `crates/boom/src/page/waiting.rs`: a claim's page and "Waiting on you" load the page script, with the `<template>` of the box where the page gives a form that the key signs; a batch's form gives its reason again where the page keeps it
- [x] 1.2 `crates/boom/src/page/touch.rs`: a kept form at a batch's place, `<shape>-<name>`; Try again in a batch's box is a form of class `round` with the batch's place and act
- [x] 1.3 `crates/boom/assets/page/page.js`: the reason of each other batch's form kept as `keep` and `keep-words`
- [x] 1.4 narrative-page's "A claim's page and the view "Waiting on you"" is proved by `tests::page::a_claims_page_and_the_view_waiting_on_you`; "Three acts under a narrative batch" by `tests::page_acts::three_acts_under_a_narrative_batch`; "A reason kept by the view of the answer" by `tests::page_touch::a_batchs_reason_kept_by_the_page_of_the_answer`; Try again's form by `tests::page_touch::an_accept_whose_key_never_answers_times_out_at_its_batch`

## 2. The browser test

- [x] 2.1 `crates/boom/tests/browser/key.mjs`, run by bun in the place of `ssh-keygen`, signs with the soft key's seed, which `crates/boom/src/tests/support.rs` writes, once the test touches it, and starts a program of its own; `treefmt.nix` formats the crate's `.mjs`
- [x] 2.2 `crates/boom/tests/end_to_end/page.rs`: `page::the_forms_in_a_browser` serves `boom page --touch-for 4` with `key.mjs` and runs `crates/boom/tests/browser/forms.spec.cjs`
- [x] 2.3 narrative-page's "A note on a claim's page whose key waits", "An accept whose key waits", "Try again holds the page", "Nothing left after a timeout on a claim's page" and "A form sent with the script off" are proved by the browser tests of `forms.spec.cjs` of those subjects, at a phone's width and a desktop's

## 3. The checks and the pages

- [x] 3.1 `devenv shell -- sluice exec main -- moon run boom:format boom:lint boom:typecheck boom:test` passes
- [x] 3.2 `README.md` says that a claim's page and "Waiting on you" run the page script, and keep each other form's words while a key waits. `devenv shell -- sluice exec main -- moon run root:format root:terms root:specs root:changes` passes
