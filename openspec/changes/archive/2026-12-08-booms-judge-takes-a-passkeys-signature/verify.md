# Verify

The verify stage of `booms-judge-takes-a-passkeys-signature`, on
`change/booms-judge-takes-a-passkeys-signature` at `9c552b19`, cut from
`bolt/booms-judge-takes-a-passkeys-signature`.

Outcome: the whole checks pass, every task is done, the change is valid
under `--strict`, and the work meets every requirement and scenario of
its three delta specs. The change is ready to archive.

## The whole checks

`sluice exec main -- moon run :#check-fast`, run one time. `check-fast`
holds every task of `check-static`, the tag the gate requires, and the
tests of each project besides.

- Exit 0. `Tasks: 31 completed (1 cached)` in 3m 43s.
- `judge:test` replayed a pass at the same inputs from moon's cache. Its
  output shows the WebAssembly judge replaying each of the ten examples
  in bun, `passkeys` and `refused` among them, and 83 unit tests of the
  machine's judge, each passing.
- `boom:test`: 1075 passed and 1 ignored in the crate, `write_examples`,
  which writes `examples/` and runs by hand. 19 passed end to end.
- `root:changes`: 4 open changes, each valid under
  `openspec validate --strict` and archiving to specs that validate.
- `root:specs`: 33 passed.
- `root:terms` ran in the sandbox with no store, so it said that no term
  of boom is accepted and checked nothing.
- moon warned that it could not write an archive of each task's outputs
  to `.moon/cache/outputs`, since the cache is read-only for an agent.
  No task failed because of it.

## OpenSpec

- `openspec instructions apply --change booms-judge-takes-a-passkeys-signature --json`:
  `state` `all_done`. Each of the 10 tasks is done.
- `openspec validate booms-judge-takes-a-passkeys-signature --strict`:
  `Change 'booms-judge-takes-a-passkeys-signature' is valid`.

## Each requirement and scenario

Each test below passed in the run above.

### persons-acts

**A passkey signs a person's act.** `crates/judge/src/judge.rs` checks a
passkey's signature in the check of a person's act and in `signed_by`,
and `crates/judge/src/sign.rs` verifies it by the registered
`sk-ecdsa-sha2-nistp256@openssh.com` key, in the namespace `boom`, with
the user-presence flag.

| scenario | test |
|---|---|
| An accept signed by a passkey | `tests::persons::an_accept_signed_by_a_passkey`: the accept names bo, carries a passkey's signature, counts, the version is `accepted`, and `boom verify` exits 0 |
| A passkey's signature without presence | `tests::persons::a_passkeys_signature_without_presence`: exit 2, "the signature does not show its person present", the log unchanged |
| A passkey that the store does not register | `tests::persons::a_passkey_that_the_store_does_not_register`: exit 2, "is not registered", the log unchanged |

**The judge reads a passkey's signature as OpenSSH does.** `verify_passkey`
reads the envelope and the inner signature whole, then checks the
namespace, the hash, the key, the attested data bit, the extension data
bit against the extensions, the origin's quote, the client data's type,
challenge and origin, the ECDSA signature over the application's hash,
the flags, the counter, the extensions and the client data's hash, and
the user-presence bit last, with the words of design decision 1.

| scenario | test |
|---|---|
| A passkey's signature verifies | `tests::signatures::a_passkeys_signature_verifies`: verifies, and refuses other words and another key |
| A signature whose s is the high one | `tests::signatures::a_passkeys_signature_whose_s_is_high_verifies` |
| Each refusal of a passkey's signature | `tests::signatures::each_refusal_of_a_passkeys_signature`: one table of twelve cases, holding `webauthn.create`, a challenge of other data, an origin with a quote, attested data, an extensions flag with none, extensions with no flag and bytes after the last field, each answer compared with its words |

**A passkey's signature comes with rule set 7.** `PASSKEYS` is 7, and
`passkey_in_its_rule_set` refuses a passkey's signature on an entry of a
rule set before it, before the signature is verified.

| scenario | test |
|---|---|
| A passkey's accept of rule set 6 | `tests::persons::a_passkeys_accept_of_rule_set_6`: `counted` false, the version stays `proposed`, and `boom log --json` says "a passkey's signature comes with rule set 7" |

**Only a security key is registered.** `check_key_type` is unchanged: a
passkey's key is an `sk-ecdsa-sha2-nistp256@openssh.com` key.

| scenario | test |
|---|---|
| A plain key file | `tests::persons::a_plain_key_file_is_refused`, unchanged |
| A passkey's key | `tests::persons::a_passkeys_key_registers`: a counted `registered` entry signed by ada, naming bo with the passkey's key, whose application is the relying party's id |

**A signature covers the act, not its place in the log.**

| scenario | test |
|---|---|
| Verified with no boom | `tests::persons::a_signature_verifies_with_no_boom`, unchanged |
| A passkey's signature verified by OpenSSH | `signatures::a_passkeys_signature_verifies_by_ssh_keygen` (end to end): `$BOOM_SSH_KEYGEN -Y verify -n boom` exits 0 over the signed part and not 0 over other words; `devenv.nix` gives `BOOM_SSH_KEYGEN` by its path and adds no OpenSSH to `packages` |

### record-log

**An entry names its rule set.** `RULES` is 7.

| scenario | test |
|---|---|
| A new entry names its rule set | `tests::signatures::a_new_entry_names_its_rule_set`: `rules` 7 on each entry, `"rules":7` before `actor` |
| A rule set that this boom does not hold | `tests::signatures::a_rule_set_that_this_boom_does_not_hold`: an entry of rule set 8 counts for nothing, and the log says that a newer boom judges it |

### ledger-examples

**The examples hold a person's act signed by a passkey.** The new
example `examples/passkeys.json` holds bo's counted accept of rule set 7
signed by a passkey. `not_held` names "a person's act signed by a
passkey" where no counted event of rule set 7 or later carries a
passkey's signature.

| scenario | test |
|---|---|
| A passkey's act among the examples | `tests::examples::what_the_examples_hold` |
| A passkey's signature that no example holds | `tests::examples::a_passkeys_signature_that_no_example_holds` |

**The examples hold each event, rule set, table and shape of batch.**
Every example names rule set 7 for each entry it writes now.
`older-forms` holds entries of rule sets 0 to 7, with a signed accept of
rule set 6, and `refused` holds bo's passkey's accept of rule set 6 and
an entry of rule set 8. The machine's judge and the WebAssembly module
replay each example to its rows.

| scenario | test |
|---|---|
| What the examples hold | `tests::examples::what_the_examples_hold`, with `RULES` held to 7 |
| A table that no example fills | `tests::examples::a_table_that_no_example_fills`, unchanged |
| A shape that no example closes | `tests::examples::a_shape_that_no_example_closes`, unchanged |
| A round that no example sends back | `tests::examples::a_round_that_no_example_sends_back`, unchanged |
| A note not yet sent that no example holds | `tests::examples::a_note_not_yet_sent_that_no_example_holds`, unchanged |
