# Verify: a-persons-act-commits-where-boom-host-ends-while-the-key-signs

Verified on `fix/main--boom-accept-survives-the-key-touch` at
`c64e6397`, on 2026-12-12.

## The forced orders

Before the code of this change, at `1cff1b1d` with the tests of task 1
alone, `devenv shell -- sluice exec main -- moon run boom:test-files --
--lib -- tests::host::an_accept_commits tests::host::a_reject_and_a_note`
failed its three tests, each with exit 3 and the words of the signal:

```text
Outcome { code: 3, stdout: "", stderr: "boom: not run: boom host did not answer: Broken pipe (os error 32)\n", bytes: None }
```

With the code of this change, `devenv shell -- sluice exec main -- moon
run boom:test-files -- --lib -- tests::host::` passed its 22 tests.

## The checks of the changed projects

`devenv shell -- sluice exec main -- moon run boom:format boom:lint
boom:typecheck boom:test root:format root:terms root:specs
root:changes` exited 0: 8 tasks, with 1161 unit tests passed, 1 ignored
(`tests::examples::write_examples`, run by hand), and 19 end-to-end
tests passed.

## The claim

`a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs@8ed76ccd97e4`
is proposed, by entry 4419, and waits on a person.
