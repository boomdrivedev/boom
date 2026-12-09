# Proposal

## Why

A person ends a round on a batch that waits with an accept, a send back
or a drop, each an act that their key signs one time
(`a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`). The
drive's page signs that act with a passkey, in the browser of the
person (`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`,
points 2 and 4), and runs Boom's judge as WebAssembly
(`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`). Boom's
judge counts the passkey's signature since rule set 7, but the module
gives the page no signed part to sign: the entry of each act is written
in boom's own commands, out of the judge crate. Without it the page
would write the act in TypeScript, a second copy of what boom signs,
whose every difference voids the person's signature.

## What Changes

- Boom's judge crate writes the signed part of a person's accept, send
  back or drop of a batch that waits, from the tables alone: from the
  batch's head, the act, the person, the time of the act, the reason of
  a send back or a drop, and the number of the newest event that the
  host's store had fixed. The entry names `read_up_to`, that event with
  the tree's head there, and `signers_last_act`, the person's last
  signed act (`a-signed-act-links-only-what-is-fixed-when-it-is-signed`).
  The judge judges the entry as the act of the key that the store
  registers to the person, and refuses it, saying why, where it would
  count for nothing.
- The judge gives, beside the signed part, the bytes that OpenSSH's
  signature format signs over it in the namespace `boom`: the challenge
  of a passkey's signature.
- The WebAssembly module exports `act(asked, read)`: the act asked as
  JSON text, read through the host's function, gives JSON text of
  `signed`, the signed part, and `signed_data`, the base64url of the
  signed bytes with no padding. It throws an `Error` that says why for
  an act that it does not read or that the judge refuses.
- `boom page` writes its Accept, Send back and Drop through the same
  function of the judge crate, so the page of the drive and boom's own
  page sign one signed part for one act.
- Each example gains `acts`: the signed part and the signed bytes of
  the accept, the send back and the drop of each batch that waits, by
  the example's accepter. Both builds of the judge are held to them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `judge`: the judge writes the signed part of a person's act on a
  batch that waits and the bytes that a signature signs over it; the
  WebAssembly module exports it as JSON text, with its refusals; each
  build gives each example's `acts`.
- `ledger-examples`: each example holds `acts`, the acts that end the
  round on each batch that waits, as the judge writes them.
- `narrative-page`: an act sent from `boom page` is the entry that the
  judge writes for that act on that batch.

## Impact

- Code: `crates/judge/src/act.rs`, new (the act asked and the signed
  part written); `crates/judge/src/sign.rs` (the signed bytes, which the
  check of a passkey's signature reads too);
  `crates/judge/src/tables.rs` (what a signed act is held to, moved from
  `crates/boom/src/store.rs`); `crates/judge/src/host.rs` and
  `crates/judge/src/wasm.rs` (the export `act`);
  `crates/boom/src/page.rs` and `crates/boom/src/cli.rs` (the page's
  acts written through the judge).
- Tests: `crates/boom/src/tests/acts.rs`, new;
  `crates/boom/src/tests/page_acts.rs`;
  `crates/boom/src/tests/examples.rs`;
  `crates/judge/tests/wasm/examples.test.mjs`.
- Examples: every file of `examples/` gains `acts`.
- Pages: `README.md` and `CLAUDE.md`, where they list what the module
  gives.
- No new rule set: the entries are of the forms that rule set 7 judges
  today.
- No new dependency: `ssh-key` and `base64` already serve the judge.
- The drive's page, which asks the module for the act, has the passkey
  sign `signed_data`, and appends the event, is the drive's, and not
  this change.
