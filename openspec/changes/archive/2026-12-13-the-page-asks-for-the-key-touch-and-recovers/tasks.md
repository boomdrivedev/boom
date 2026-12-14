No task adds a part of the repository, a tool or a file type: the work
is in the crate `boom` and its pages, so this change adds no moon
project. Each scenario of the delta specs is proved by a test named in
the task that proves it, run as
`devenv shell -- sluice exec main -- moon run boom:test-files -- --lib -- <test>`,
and the whole suite by `boom:test`.

## 1. A signature holds no store and ends at its bound

- [x] 1.1 `crates/boom/src/sign.rs`: `Touch`, a signature's wait that its waiter may bound, shared by its clones: `begin` before the key asks, `end` once it has signed, refused at or after the bound or once let go, and `abandon_if_due`; `TOUCH_FOR`, 120 seconds
- [x] 1.2 `crates/boom/src/store.rs`: `Store::sign` lets go of a store held alone that no other opening of the thread shares, as it closes a connection to `boom host` or to the holder, begins and ends the store's `Touch` around the signature, and opens the store again once the key has signed; `Store::waits_with` sets the wait. boom-host's "A command that holds the store alone lets it go while the key signs" is proved by `tests::host::an_accept_lets_go_of_the_store_that_it_holds_alone_while_the_key_signs`, which fails with the store held alone by the accept, "the store ... is held by another process", where `Store::sign` holds it on
- [x] 1.3 `crates/boom/src/tests/support.rs`: the test keys are shared between threads, as the page's thread and a second command's take them. boom-host's other scenarios hold: `tests::host::` passes

## 2. The page signs on a thread of its own

- [x] 2.1 `crates/boom/src/page/touch.rs`: `Signing` starts an act on a thread of its own, one at a time, and returns once it has ended or its key waits; `shown` gives the box of the place of the act made on a page: the touch while the key waits, with the page's refresh, and once, the timeout or the refusal with the act's form and Try again
- [x] 2.2 `crates/boom/src/page.rs`: the server holds its keys, shared between threads, and its bound; `Server::signed` answers 303 to the place, 400, 500, or 409 while another key waits; a note and a batch's act sign through `write_note` and `write_act` on the act's thread, each on a store whose wait is the server's bound; each page draws the box at its place and the refresh in its head
- [x] 2.3 `crates/boom/src/page/waiting.rs`: a batch's form names its page in `back`, and its act answers 303 to `<base><back>#<batch>`; a narrative's page holds its batch's acts under the batch's anchor. narrative-page's modified "An act sent from the page" is proved by `tests::page_acts::send_back_from_the_page`, `accept_from_the_page`, `drop_from_the_page`, `a_batch_that_waits_no_more` and `an_act_from_another_site`
- [x] 2.4 narrative-page's "A key that waits for a touch", "A key that never answers", "Another note after the timeout" and "A touch after the bound" are proved by `tests::page_touch::a_key_that_never_answers_asks_for_the_touch_then_times_out`, with a stand-in key that waits for the test and a bound of 400 ms
- [x] 2.5 narrative-page's "A key that answers while the page asks" and "Another act while the key waits" are proved by `tests::page_touch::a_key_that_answers_records_the_note_once`
- [x] 2.6 narrative-page's "An accept whose key never answers" is proved by `tests::page_touch::an_accept_whose_key_never_answers_times_out_at_its_batch`
- [x] 2.7 The page's harness waits for the acts that a `POST` started before it reads the log, as a browser that the page asks again does; each other test of the page holds: `tests::page` passes

## 3. The checks and the pages

- [x] 3.1 `devenv shell -- sluice exec main -- moon run boom:format boom:lint boom:typecheck boom:test` passes
- [x] 3.2 `README.md` and `CLAUDE.md` say that a command lets go of the store while a person's key signs, and that the page asks for the touch where the act was made and lets the signature go after 120 seconds. `devenv shell -- sluice exec main -- moon run root:format root:terms root:specs root:changes` passes
