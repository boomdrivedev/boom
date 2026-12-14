# Verify: the-page-waits-for-a-touch-without-reloading-and-frees-the-key

Verified on `fix/main--the-page-waits-for-a-touch-without-reloading-and-frees-the-key`
at `099d03a8`, on 2026-12-14.

## The forced order

With `boom sign`'s group run under a halt that is never set, as weir-sign
ran `ssh-keygen` before this change,
`devenv shell -- sluice exec main -- moon run boom:test-files -- --test
end_to_end page::the_note_form_in_a_browser` failed "The key free after
the timeout": the stand-in `ssh-keygen` of the first note still held the
key, so Try again failed with "device not found" and no note showed.
"A key that is not plugged in" then failed for the same held key. With
the code of this change, all 7 cases of `notes.spec.cjs` passed.

"An open form survives a waiting key" holds that the page loads nothing
and asks for nothing but the form's request for 3 seconds while the key
waits; the page before this change answered the form at once and asked
itself again every 2 seconds.

## The page in a browser

`target/debug/boom page boom-end-to-end --store <scratch> --drive local
--no-open` served a scratch store whose person's key is a security key
in software, signed by a stand-in `ssh-keygen` first on `PATH`. A
Playwright script drove Chromium at 390 by 844 and at 1280 by 900: it
selected "never holds its status" in paragraph 3, opened its form, which
showed the words as a quote with Clear above one box, typed a note in
the open form of paragraph 2 and one in paragraph 3, and sent paragraph
3. While the key waited, paragraph 3 said "Touch your security key to
sign the note." with the key's kind, fingerprint and path, and the form
of paragraph 2 was disabled with its words. After the touch, the note
showed at paragraph 3 with its selected words marked, and the form of
paragraph 2 was open with its words. At 390 the key's fingerprint ran
out of the box, which `099d03a8` wraps.

## The checks of the changed projects

`devenv shell -- sluice exec main -- moon run boom:format boom:lint
boom:typecheck boom:test` exited 0, with 1244 unit tests passed, 1
ignored (`tests::examples::write_examples`, run by hand), and 21
end-to-end tests passed. `devenv shell -- sluice exec main --
moon run root:format root:terms root:specs root:changes` exited 0.

## The claims

One batch waits on a person:
`boom accept --cause the-page-asks-for-the-touch-where-the-act-was-made@c0494ce8d736`.

- `the-page-asks-for-the-touch-where-the-act-was-made@c0494ce8d736`, a
  new version that amends `0d12d8cecb98`, by entry 5195.
- `boom-page-signs-through-a-process-of-its-own-that-it-ends-at-the-bound@94acda2faf38`,
  a new decision, by entry 5196.
- `the-page-script-keeps-the-forms-that-the-person-opened@6eed15233e15`,
  a new decision, by entry 5197.
- `the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes@99d4886bb1ce`,
  a new version that amends `9190bd80fde5`, by entry 5198.
- `a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs@7ca5f036c57c`,
  the words of `e283c48cb8c4`, which amends it, under the cause above,
  since the cause of `e283c48cb8c4` was superseded.
