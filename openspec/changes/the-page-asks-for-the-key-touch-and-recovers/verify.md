# Verify: the-page-asks-for-the-key-touch-and-recovers

Verified on `fix/main--the-page-asks-for-the-key-touch-and-recovers` at
`e9787fb5`, on 2026-12-13.

## The forced orders

With `Store::sign` holding on to a store held alone, as before this
change, `devenv shell -- sluice exec main -- moon run boom:test-files --
--lib -- tests::host::an_accept_lets_go` failed its test with the store
held by the accept:

```text
Outcome { code: 3, stdout: "", stderr: "boom: not run: the store at .../boom/stores/boom_local is held by another process, and boom waited 0 seconds for it\n", bytes: None }
```

With the code of this change it passed.

The tests of `tests::page_touch` take the page's keys, shared between
threads, and its bound, which the page before this change did not have:
it signed inside the request of the form, so the form's answer came
only once the key had signed, and a key that never answers held the
page. With the code of this change,
`devenv shell -- sluice exec main -- moon run boom:test-files -- --lib --
tests::page_touch` passed its 3 tests, and `tests::page` passed its 148.

## The checks of the changed projects

`devenv shell -- sluice exec main -- moon run boom:format boom:lint
boom:typecheck boom:test` exited 0, with 1230 unit tests passed, 1
ignored (`tests::examples::write_examples`, run by hand), and 20
end-to-end tests passed. `devenv shell -- sluice exec main -- moon run
root:format root:terms root:specs root:changes` exited 0.

## The claims

One batch waits on a person:
`boom accept --cause the-page-asks-for-the-touch-where-the-act-was-made@0d12d8cecb98`.

- `the-page-asks-for-the-touch-where-the-act-was-made@0d12d8cecb98`, a
  new invariant, by entry 4965.
- `the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes@9190bd80fde5`,
  a new decision, by entry 4966.
- `a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs@e283c48cb8c4`,
  a new version that amends `8ed76ccd97e4`, by entry 4967.
