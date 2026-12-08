# Design

## Context

See proposal.md, Why. The judge's check of a person's signature is
`crates/judge/src/sign.rs`: `verify` reads the armored SSH signature
with `ssh-key` 0.6.7's `SshSig`, holds it to the namespace `boom`,
SHA-512 and the registered key, verifies it, and reads the
user-presence bit from the security key's flags. `judge.rs` calls it in
the check of a person's act and in `signed_by`, and `boom::sign`
re-exports it for boom's commands and tests.

`ssh-key` 0.6.7 cannot read a passkey's signature. Its `Signature`
decoder reads the flags and counter after the ECDSA signature only for
the two security key algorithms; it reads the algorithm
`webauthn-sk-ecdsa-sha2-nistp256@openssh.com` as `Algorithm::Other`,
leaves the origin, the client data and the extensions unread, and
`SshSig::decode` then refuses the signature for its trailing bytes.

OpenSSH's form of a passkey's signature (`ssh-ecdsa-sk.c`,
`PROTOCOL.u2f`) is the SSH signature envelope (`PROTOCOL.sshsig`) of a
`sk-ecdsa-sha2-nistp256@openssh.com` key, whose inner signature is:

```text
string  "webauthn-sk-ecdsa-sha2-nistp256@openssh.com"
string  ecdsa_signature        mpint r, mpint s
byte    flags
uint32  counter
string  origin
string  client_data            the clientDataJSON the browser signed
string  extensions
```

OpenSSH verifies it so (`webauthn_check_prepare_hash`): `data` is what
SSH's signature format signs, `"SSHSIG"`, the namespace, the reserved
string, the hash algorithm and the message's hash, which `ssh-key`
gives as `SshSig::signed_data`. The client data must begin with
`{"type":"webauthn.get","challenge":"<base64url of data, no padding>","origin":"<origin>"`;
the origin holds no `"`; the flags' attested data bit, `0x40`, is unset;
the extension data bit, `0x80`, is set exactly where `extensions` is
not empty. The ECDSA signature is over SHA-256 of
`SHA-256(application) ‖ flags ‖ counter ‖ extensions ‖ SHA-256(client_data)`.
`ssh-keygen -Y verify` takes that and requires the user-presence bit,
`0x01`, by default.

Claims that bind this design:

- `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`: the
  passkey's form, its registration as an
  `sk-ecdsa-sha2-nistp256@openssh.com` key, the user-presence flag,
  `ssh-keygen -Y verify` verifying it with no boom, and boom verifying
  it in its own code.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: a release
  that adds a rule for a field that entries already have gives it a
  new rule set.
- `booms-judge-crate-takes-no-sqlite-runtime-or-network`: the judge's
  dependencies.
- `wrong-input-is-one-table-of-cases-for-each-input`: the refusals of a
  passkey's signature are one table of cases.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: the check
  is proved by tests in the crate; one end-to-end test runs OpenSSH.
- `no-credential-in-the-repository`: the tests' passkey is made from a
  seed when its test runs.
- `events-are-appended-never-changed`: the examples are written again
  from their scenarios, as each rule set before 7 wrote them.

## Goals / Non-Goals

**Goals:**

- The judge takes a passkey's signature that `ssh-keygen -Y verify -n
  boom` takes, by the person's registered key with the user-presence
  flag, from rule set 7, in both builds.
- A test holds the judge's reading to OpenSSH's own.

**Non-Goals:**

- The page of the drive that makes a passkey's signature in a browser,
  and the registration of a passkey's key there.
- A check of the client data's origin against the key's application.
  OpenSSH makes none: the authenticator binds the relying party's id by
  the application's hash, which the signature covers.
- The signature counter. OpenSSH's `-Y verify` ignores it, and so does
  boom.
- A passkey's attestation. boom proves that a registered key signed,
  as it does for a security key.

## Decisions

### 1. The judge reads a passkey's signature in its own code

`sign.rs` gains a reader of SSH's wire strings, enough to read the
envelope and the passkey's inner signature, and checks the form as
OpenSSH does, in this order, each refusal with its words:

| check | words of the refusal |
|---|---|
| envelope and inner signature read whole, no bytes after the last field | `its signature is not an SSH signature: <why>` |
| namespace `boom` | `its signature is in the namespace <ns>, not boom` |
| hash `sha512` | `its signature hashes with <alg>, not sha512` |
| the envelope's key is the registered key | `its signature is by another key` |
| attested data bit unset | `its passkey's flags say attested data, which a passkey's signature never holds` |
| extension data bit set exactly where `extensions` is not empty | `its passkey's flags and its extensions disagree` |
| origin holds no `"` | `its passkey's origin holds a quote` |
| client data begins with the type, the challenge of the signed data and the origin | `its passkey's client data does not name webauthn.get, the challenge of its signed part and its origin` |
| ECDSA verifies | `its signature does not verify: <why>` |
| user-presence bit set | `the signature does not show its person present: its user-presence flag is unset` |

The first four and the last two are the words that the security key
forms give today, so a person reads one set of words for both. The
ECDSA check uses `p256`'s `VerifyingKey` from the key's point, over the
data above; `p256` verifies an `s` above half the curve's order, as
OpenSSL does under OpenSSH, so a browser's signature, whose `s` is
either, verifies.

`sign.rs` gives `Form`, `SecurityKey` or `Passkey`, and
`form(signature)`, which reads the inner signature's algorithm from the
envelope with the same reader. `verify` reads a `Passkey` signature with
the new reader and every other with `ssh-key`, as today.
`signing_key(signature)` gives the envelope's key in either form, so
the words "it is signed by bo's key, not ada's" hold for a passkey.

Alternatives considered:

- Upgrading `ssh-key`: no release of it reads the webauthn form.
- Patching or forking `ssh-key`: a fork that boom keeps for one
  decoder, and a second source of a crate that `Cargo.lock` already
  holds.
- Calling `ssh-key`'s `SkEcdsaSha2NistP256` verifier with the client
  data as the message: its signed data has no place for the extensions,
  so it verifies only a signature with none, and it still needs the
  reader for the envelope.

`p256` 0.13.2, which `ssh-key`'s `p256` feature already brings, becomes
a direct dependency of `boom-judge` with its `ecdsa` feature, for the
machine and for `wasm32-unknown-unknown`, and a dev-dependency of
`boom`, whose tests make a passkey's signatures. It takes no SQLite,
runtime or network, and `crates/judge/check-dependencies.sh` holds it.

### 2. A passkey's signature comes with rule set 7

`RULES` becomes 7, with `pub const PASSKEYS: u32 = 7`, its comment
naming `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`.
Where the judge checks a person's signature, in the check of a person's
act and in `signed_by`, it reads `sign::form` first, and refuses a
`Passkey` signature on an entry of a rule set before 7 with the words
`a passkey's signature comes with rule set 7`, before it verifies the
signature. `signed_by` gives no signer for it.

A signature of either form is the field `signature` that every entry
already has, so the rule is a new rule for a field of the entries, and
`an-entry-is-judged-by-the-rules-it-was-written-under` gives it a new
rule set. Without one, a boom of rule set 6 that reads a synced store
would count an entry of rule set 6 signed by a passkey for nothing,
while this boom counts it: two booms would judge one entry of one rule
set two ways. With rule set 7, the older boom says that a newer boom
judges it.

Alternative considered: taking a passkey's signature under every rule
set. It voids nothing, but it breaks the rule set's promise that one
rule set is judged one way by every boom that holds it.

### 3. The tests' passkey is made in software

`crates/boom/src/tests/support.rs` gains a passkey beside its security
keys: `SoftKeys::passkey(name, seed)` makes a P-256 key from the seed,
written as an `sk-ecdsa-sha2-nistp256@openssh.com` public key whose
application is `boom.example`, the relying party's id, and signs as a
browser's passkey signs: the client data
`{"type":"webauthn.get","challenge":"<base64url of the signed data>","origin":"https://boom.example","crossOrigin":false}`,
the flags `0x01` (or the flags `set_flags` gives), the counter 1, no
extensions, and the ECDSA signature with its `s` low. A
`PasskeyAssertion` holds each field the signature carries, with that
default, and `SoftKeys::sign_as_passkey(key, assertion, message)` makes
the signature of any assertion, so a test makes each refusal and the
signature whose `s` is high. `Keys::signer` signs with a passkey as it
signs with a security key, so `boom accept --key <passkey>` runs in the
crate's tests.

### 4. OpenSSH holds the judge's reading

One end-to-end test in `crates/boom/tests/end_to_end/signatures.rs`
writes an allowed signers file, `bo namespaces="boom" <bo's passkey's
key>`, and runs `ssh-keygen -Y verify -f <file> -I bo -n boom -s <sig>`
with the signed part on its input: exit 0 for the signature that boom
takes, and not 0 for the same signature over other words. The
`ssh-keygen` is OpenSSH's from devenv's nixpkgs, which reads the
security key forms, given by its path: `devenv.nix` sets
`env.BOOM_SSH_KEYGEN = "${pkgs.openssh}/bin/ssh-keygen"`, as it gives
the flake's nix as `BOOM_FLAKE_NIX`, and adds no OpenSSH to `packages`,
so the shell's `ssh` and `ssh-keygen` stay the host's. The test fails,
naming `BOOM_SSH_KEYGEN` and devenv's shell, where it is unset.

Alternative considered: OpenSSH's own test vectors of a webauthn
signature. They are signed in another namespace, which boom refuses,
and they prove nothing of the signatures that the tests' passkey makes.

### 5. The examples

Every example is written again from its scenario, so each entry names
rule set 7, as each rule set before it was written. `older-forms`
gains a person's signed act of rule set 6, made by hand as its signed
act of rule set 2 is. `refused` gains bo's accept of rule set 6, signed
by bo's registered passkey with bo present, which counts for nothing,
and its entry of a rule set newer than boom's names `RULES + 1`, 8. A
new example, `passkeys`: ada makes the store, registers bo with a
passkey's key, an agent proposes an invariant, and bo accepts it with
the passkey's signature. Its description: "A person registered with a
passkey's key, who accepts a ruling with the passkey's signature."

`not_held` names "a person's act signed by a passkey" where no event of
rule set 7 or later carries a signature whose `sign::form` is
`Passkey`, and the WebAssembly module's replay of `examples/` in bun
holds the module to the passkey's accept, so both builds verify the
form.

## Risks / Trade-offs

- [The judge's reader and the tests' passkey share one reading of the
  form, and agree on a wrong one] → OpenSSH's `ssh-keygen -Y verify`
  verifies the tests' passkey signature (decision 4).
- [A browser's client data whose fields come in another order] →
  boom refuses it, as OpenSSH does; the WebAuthn standard serializes
  `type`, `challenge` and `origin` first.
- [Every entry that this boom writes names rule set 7, so a boom of
  rule set 6 that reads a synced store judges none of them] → it says
  that a newer boom judges them, as for each rule set before.
- [Every example's events change] → the writer writes each from its
  scenario, and the examples' readers replay them, as at rule set 6.
