## ADDED Requirements

### Requirement: A passkey signs a person's act

From rule set 7, boom SHALL take a person's signature in OpenSSH's form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, namespace `boom`, over the entry's signed part, wherever it takes a security key's signature. The key SHALL be the `sk-ecdsa-sha2-nistp256@openssh.com` key that the store registered to that person before the entry, and the signature's user-presence flag SHALL be set.

#### Scenario: An accept signed by a passkey

- **WHEN** ada, an owner, registers bo with the public key of bo's passkey, an agent proposes a version, and bo accepts it with the passkey's signature
- **THEN** the `accepted` entry names bo and carries the passkey's signature, the version is `accepted`, and `boom verify` exits 0

#### Scenario: A passkey's signature without presence

- **WHEN** bo accepts with a passkey's signature whose user-presence flag is unset
- **THEN** it exits 2 saying the signature does not show its person present, and nothing is appended

#### Scenario: A passkey that the store does not register

- **WHEN** bo accepts with the signature of a passkey that the store does not register
- **THEN** it exits 2 saying the key is not registered, and nothing is appended

### Requirement: The judge reads a passkey's signature as OpenSSH does

Boom SHALL take a passkey's signature only where its client data begins with the type `webauthn.get`, a challenge that is the base64url of the data that SSH's signature format signs, and an origin with no quote; its flags hold no attested data, and say extensions exactly where it carries extensions; and its ECDSA signature verifies over the application's hash, the flags, the counter, the extensions and the client data's hash. Boom SHALL refuse it otherwise, saying why.

#### Scenario: A passkey's signature verifies

- **WHEN** a passkey's signature over a signed part, made as a browser's passkey makes it, is held to the key that made it
- **THEN** it verifies, and the same signature held to other words, or to another key, does not

#### Scenario: A signature whose s is the high one

- **WHEN** a passkey's signature whose ECDSA `s` is above half the order of the curve is held to the key that made it
- **THEN** it verifies, as OpenSSH verifies it

#### Scenario: Each refusal of a passkey's signature

- **WHEN** boom holds to the key that made it a passkey's signature whose client data names the type `webauthn.create`, one whose challenge is of other data, one whose origin holds a quote, one whose flags say attested data, one whose flags say extensions and that carries none, one that carries extensions and whose flags say none, and one with bytes after its last field
- **THEN** it refuses each, saying why, and each answer is the one that its case holds

### Requirement: A passkey's signature comes with rule set 7

Under rule set 6 and before, an entry of a person that a passkey's signature signs SHALL count for nothing, and `boom log --json` SHALL say that a passkey's signature comes with rule set 7.

#### Scenario: A passkey's accept of rule set 6

- **WHEN** another program commits to the store an `accepted` entry of bo of rule set 6, signed by bo's registered passkey with its person present
- **THEN** the entry counts for nothing, the version stays `proposed`, and `boom log --json` says that a passkey's signature comes with rule set 7

## MODIFIED Requirements

### Requirement: Only a security key is registered

boom SHALL register only a key that signs with its person present, a security key of type `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, and SHALL refuse any other, naming its type.

#### Scenario: A plain key file

- **WHEN** `boom init` or `boom register` is given an `ssh-ed25519` key
- **THEN** it exits 2 naming the type `ssh-ed25519` and the types boom registers, and nothing is appended

#### Scenario: A passkey's key

- **WHEN** ada, an owner, runs `boom register bo <bo's passkey's public key> --key <ada's key>`, the key of the type `sk-ecdsa-sha2-nistp256@openssh.com` whose application is the relying party's id
- **THEN** the log gains a `registered` entry naming `bo` with that key, signed by ada

### Requirement: A signature covers the act, not its place in the log

An entry's signed part SHALL be the entry without its number, its leaf and its signature, so the signature holds wherever the entry is ordered. `boom log --json` SHALL give each signed entry's signed part and signature, so a reader can verify it with `ssh-keygen -Y verify` and no boom.

#### Scenario: Verified with no boom

- **WHEN** `boom log --json` gives an `accepted` entry
- **THEN** its signature verifies, by an SSH signature verifier that is not boom's, over its signed part in the namespace `boom` with the public key the store registered to its person

#### Scenario: A passkey's signature verified by OpenSSH

- **WHEN** OpenSSH's `ssh-keygen -Y verify -n boom` is given a passkey's signature that boom takes, its signed part, and an allowed signers file that names the passkey's registered key for its person
- **THEN** it verifies the signature, and it refuses the same signature over other words
