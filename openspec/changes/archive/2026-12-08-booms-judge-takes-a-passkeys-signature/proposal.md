# Proposal

## Why

A person's act in boom is an SSH signature by a security key, the
person present, and a person also signs with a passkey in a browser, by
a fingerprint or a face: the passkey's signature has OpenSSH's form
`webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, holds the user-presence
flag, and `ssh-keygen -Y verify` verifies it with no boom
(`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`, points
2 and 4). Boom's judge verifies only the two security key forms today,
`sk-ssh-ed25519@openssh.com` and `sk-ecdsa-sha2-nistp256@openssh.com`,
so an act that a passkey signs counts for nothing. The page of the
drive, where a person signs with a passkey, needs a judge that takes
that signature first.

## What Changes

- Boom's judge takes a person's act signed by a passkey in OpenSSH's
  form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, by the key that
  the store registered to that person, as `ssh-keygen -Y verify` takes
  it: the client data that the signature covers names the type
  `webauthn.get` and, as its challenge, the data that SSH's signature
  format signs, and the user-presence flag is set. The judge reads and
  verifies the form in its own code, for the machine and as
  WebAssembly.
- A passkey's key registers as it does today: a security key of the
  type `sk-ecdsa-sha2-nistp256@openssh.com`, its application the
  relying party's id. `boom register` and `boom init` take it with no
  change.
- Boom's rule set becomes 7. The judge counts a passkey's signature
  only on an entry of rule set 7 or later; under an earlier rule set it
  counts the entry for nothing, saying that a passkey's signature comes
  with rule set 7. An older boom says that a newer boom judges an entry
  of rule set 7.
- A test holds a passkey's signature that boom takes to OpenSSH's own
  `ssh-keygen -Y verify`, the release that devenv pins.
- The examples gain `passkeys`, a person who registers a passkey's key
  and accepts with its signature, which both builds of the judge
  replay. Every example is written again under rule set 7.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `persons-acts`: a person's act is signed by a security key or, from
  rule set 7, by a passkey in OpenSSH's webauthn form; the judge's
  reading of that form; a passkey's key registers as a security key.
- `record-log`: each new entry names rule set 7, and an entry of rule
  set 8 is one that a newer boom judges.
- `ledger-examples`: the examples hold an entry of each rule set from 0
  to 7 and a person's act signed by a passkey.

## Impact

- Code: `crates/judge/src/sign.rs` (the reading and the check of a
  passkey's signature, and the key a signature names in either form),
  `crates/judge/src/judge.rs` (rule set 7, and the rule set passed to
  the check of a signature).
- Dependencies: `p256` 0.13.2, which `Cargo.lock` already holds through
  `ssh-key`, becomes a direct dependency of `boom-judge` and a
  dev-dependency of `boom`. It takes no SQLite, runtime or network
  (`booms-judge-crate-takes-no-sqlite-runtime-or-network`).
- Shell: `devenv.nix` gives OpenSSH's `ssh-keygen` to the tests by its
  path, `BOOM_SSH_KEYGEN`, and puts no OpenSSH on the shell's `PATH`.
- Tests: `crates/boom/src/tests/support.rs` (a passkey made in
  software), `crates/boom/src/tests/signatures.rs`,
  `crates/boom/src/tests/persons.rs`,
  `crates/boom/tests/end_to_end/signatures.rs` and
  `crates/boom/src/tests/examples.rs`.
- Examples: every file of `examples/`, written again under rule set 7,
  and a new `examples/passkeys.json`.
- Pages: `README.md` and `CLAUDE.md`.
- An older boom judges no entry of rule set 7: it says that a newer
  boom judges it.
- The page of the drive, where a person signs with a passkey and
  registers its key, is the drive's, and not this change.
