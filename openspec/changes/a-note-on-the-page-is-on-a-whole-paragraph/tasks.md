No task adds a part of the repository, a tool or a file type: the work
is in the crate `boom`, its page script and its browser test, so this
change adds no moon project. Each scenario of the delta spec is proved
by a test named in the task that proves it: a unit test, run as
`devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- <test>`,
or a browser test, run as
`devenv shell -- sluice exec main -- moon run boom:test-files -- --test end_to_end page::the_note_form_in_a_browser`,
and the whole suite by `boom:test`.

## 1. The note form

- [x] 1.1 `crates/boom/src/page.rs`: the note form holds one box and the hidden `paragraph`, with no `selected` and no quote; the `POST` of a note takes no selected words
- [x] 1.2 `crates/boom/src/page/touch.rs`: a kept note form holds its words alone, from `keep` and `keep-words`
- [x] 1.3 `crates/boom/assets/page/page.js`: no selection read, no quote and no Clear; the other open note forms kept by their words
- [x] 1.4 narrative-page's "The note form has one box" is proved by `tests::page::the_note_form_has_one_box`; "A note sent from the page is on its whole paragraph" by `tests::page::a_note_sent_from_the_page_is_on_its_whole_paragraph`; "Selected words in a note's box" by `tests::page::selected_words_in_a_notes_box`; "A note sent on a decision's paragraph" by `tests::page::a_note_sent_on_a_decisions_paragraph`; "A form kept by the page of the answer" by `tests::page_touch::a_form_kept_by_the_page_of_the_answer`
- [x] 1.5 narrative-page's "Words selected before the form opens", "The note form with the script off" and "The note form at a phone's width" are proved by the browser tests of the same names in `crates/boom/tests/browser/notes.spec.cjs`; "The touch asked at the form" and "An open form survives a waiting key" by "An open form survives a waiting key"

## 2. The checks and the pages

- [ ] 2.1 `devenv shell -- sluice exec main -- moon run boom:format boom:lint boom:typecheck boom:test` passes
- [ ] 2.2 `README.md` and `CLAUDE.md` say that a note from the page is on its whole paragraph. `devenv shell -- sluice exec main -- moon run root:format root:terms root:specs root:changes` passes
