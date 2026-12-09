## MODIFIED Requirements

### Requirement: The first owner registers their own key

`boom init --person <name> --key <key>` SHALL make the store with one entry registering `<name>` as an owner with the public key beside `<key>`, the entry signed by that key. No one else SHALL verify that first owner; boom proves a person's acts were signed by their registered key, never who the person is. Run again on that store with a key that the first owner holds, it SHALL answer as the first did and append nothing.

#### Scenario: A store made

- **WHEN** `boom init --person ada --key <ada's key>` runs
- **THEN** the store's log holds one entry, `registered`, naming `ada` as an owner with ada's public key, signed by it

#### Scenario: Made twice with the same key

- **WHEN** `boom init --person ada --key <ada's key>` runs again on that store
- **THEN** it exits 0 answering as the first did, and nothing is appended

#### Scenario: Made again with another key

- **WHEN** `boom init --person bo --key <bo's key>` runs on a store that exists
- **THEN** it exits 2 saying the store exists and naming its first owner, and nothing is appended

#### Scenario: Made again with a key added to the first owner

- **WHEN** ada added ada's second key to ada, and `boom init --person ada --key <ada's second key>` runs on that store
- **THEN** it exits 0 answering as the first did, and nothing is appended

### Requirement: Only a security key is registered

boom SHALL register, or add to a person, only a key that signs with its person present, a security key of type `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, and SHALL refuse any other, naming its type.

#### Scenario: A plain key file

- **WHEN** `boom init`, `boom register` or `boom key add` is given an `ssh-ed25519` key
- **THEN** it exits 2 naming the type `ssh-ed25519` and the types boom registers, and nothing is appended

#### Scenario: A passkey's key

- **WHEN** ada, an owner, runs `boom register bo <bo's passkey's public key> --key <ada's key>`, the key of the type `sk-ecdsa-sha2-nistp256@openssh.com` whose application is the relying party's id
- **THEN** the log gains a `registered` entry naming `bo` with that key, signed by ada

### Requirement: Owners register persons

`boom register <person> <public-key-file> [--owner] --key <key>` SHALL append an entry registering the person, an owner where `--owner` is given, signed by a key that an owner holds. A register not signed by an owner, naming a person that the store registers, or naming a key that another person holds, SHALL be refused. A register of a person with the key that registered them, which they still hold, SHALL append nothing.

#### Scenario: A second person registered

- **WHEN** ada, an owner, runs `boom register bo <bo's public key> --key <ada's key>`
- **THEN** the log gains a `registered` entry naming `bo` with bo's key, signed by ada

#### Scenario: Registered by someone not an owner

- **WHEN** bo, registered and not an owner, runs `boom register cy <cy's public key> --key <bo's key>`
- **THEN** it exits 2 saying only an owner registers a person, and nothing is appended

#### Scenario: A key registered to another

- **WHEN** an owner registers `cy` with the key already registered to `bo`
- **THEN** it exits 2 naming `bo`, and nothing is appended

#### Scenario: A person registered again with another key

- **WHEN** ada registered bo, and runs `boom register bo <a key that bo does not hold> --key <ada's key>`
- **THEN** it exits 2 saying that bo is registered already and that `boom key add` adds a key, and nothing is appended

### Requirement: A person's act is signed with the person present

Except a withdrawal, a send, and a note of rule set 0 or 1, an entry whose actor is a person SHALL carry an SSH signature, namespace `boom`, over the entry's signed part. The key SHALL be a key that the person holds at the entry's place, with the security key's user-presence flag set. boom SHALL verify it before it writes the entry and whenever it reads it.

#### Scenario: Signed without presence

- **WHEN** an accept is signed by the person's registered key with the user-presence flag unset
- **THEN** it exits 2 saying the signature does not show its person present, and nothing is appended

#### Scenario: Signed by a key not registered

- **WHEN** `boom accept` is run with a key the store does not register
- **THEN** it exits 2 saying the key is not registered, and nothing is appended

#### Scenario: A note signed

- **WHEN** chuck, registered, writes a note with `boom note` and the key of Boom's settings
- **THEN** the `noted` entry names chuck and carries chuck's signature, and it counts

#### Scenario: A note with no signature

- **WHEN** chuck, registered, writes a note with `boom note`, no `--key`, and Boom's settings name no key
- **THEN** boom exits 2, says that a note is signed by the person's key, and nothing is appended

#### Scenario: A withdrawal with no signature

- **WHEN** chuck, registered, withdraws a version that chuck proposed, with `boom withdraw --person chuck` and no `--key`
- **THEN** the `withdrawn` entry names chuck and carries no signature, and it counts

#### Scenario: A send with no signature

- **WHEN** chuck, registered, sends a note with `boom send`, and Boom's settings name no key
- **THEN** the `sent` entry names chuck and carries no signature, and it counts

### Requirement: A person's act signs with the key of the settings

`boom accept`, `boom reject`, `boom approve`, `boom register`, `boom key add`, `boom key remove`, `boom repo add`, `boom repo set` and `boom note` SHALL sign with the key of Boom's settings where no `--key` is given. `boom propose` and `boom accept --waiting` SHALL take only `--key`.

#### Scenario: An accept with no --key

- **WHEN** the settings name ada's key, and ada runs `boom accept <narrative>@<version>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and one `accepted` entry names the narrative and each proposed version that it includes

#### Scenario: The batches listed with a key in the settings

- **WHEN** the settings name ada's key, and `boom accept --waiting` runs with no `--key`
- **THEN** it exits 0, gives each batch with its command and no `--key`, and the log does not change

#### Scenario: A key added with no --key

- **WHEN** the settings name ada's key, and ada runs `boom key add bo <bo's passkey's public key>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and the `key_added` entry names ada

### Requirement: A passkey signs a person's act

From rule set 7, boom SHALL take a person's signature in OpenSSH's form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, namespace `boom`, over the entry's signed part, wherever it takes a security key's signature. The key SHALL be an `sk-ecdsa-sha2-nistp256@openssh.com` key that the person holds at the entry's place, and the signature's user-presence flag SHALL be set.

#### Scenario: An accept signed by a passkey

- **WHEN** ada, an owner, registers bo with the public key of bo's passkey, an agent proposes a version, and bo accepts it with the passkey's signature
- **THEN** the `accepted` entry names bo and carries the passkey's signature, the version is `accepted`, and `boom verify` exits 0

#### Scenario: A passkey's signature without presence

- **WHEN** bo accepts with a passkey's signature whose user-presence flag is unset
- **THEN** it exits 2 saying the signature does not show its person present, and nothing is appended

#### Scenario: A passkey that the store does not register

- **WHEN** bo accepts with the signature of a passkey that the store does not register
- **THEN** it exits 2 saying the key is not registered, and nothing is appended

## ADDED Requirements

### Requirement: A person holds one key or more

A person SHALL hold the key that registered them and each key that an owner added to them, less each key that an owner removed from them. A person SHALL hold one key at least, and a key SHALL be held by one person at most.

#### Scenario: A person with two keys

- **WHEN** ada registers bo with bo's security key, and then adds bo's passkey's key to bo
- **THEN** `boom key show bo --json` gives bo's security key and bo's passkey's key, each held

### Requirement: An owner adds a key to a person

`boom key add <person> <public-key-file> --key <key>` SHALL append a `key_added` entry that adds the key to the person, signed by a key that an owner holds. Boom SHALL refuse an add not signed by an owner, to a person that the store does not register, or of a key that another person holds, and SHALL append nothing then. An add of a key that the person holds SHALL append nothing.

#### Scenario: A passkey's key added

- **WHEN** ada, an owner, registered bo with bo's security key, and runs `boom key add bo <bo's passkey's public key> --key <ada's key>`
- **THEN** the log gains a `key_added` entry, signed by ada, that names `bo` and the passkey's key, and bo holds both keys

#### Scenario: Added by someone not an owner

- **WHEN** bo, registered and not an owner, runs `boom key add bo <bo's passkey's public key> --key <bo's key>`
- **THEN** it exits 2 saying only an owner adds a key to a person, and nothing is appended

#### Scenario: A person that the store does not register

- **WHEN** ada runs `boom key add cy <cy's public key> --key <ada's key>`, and the store registers no `cy`
- **THEN** it exits 2 saying that no person `cy` is registered, and nothing is appended

#### Scenario: A key that another person holds

- **WHEN** ada registered `cy`, and adds to `cy` the key that `bo` holds
- **THEN** it exits 2 naming `bo`, and nothing is appended

#### Scenario: A key added again

- **WHEN** ada adds bo's passkey's key to bo, and then runs the same add again
- **THEN** the second run exits 0 answering as the first did, and the log holds one `key_added` entry for that key

### Requirement: An owner removes a person's key

`boom key remove <person> <key> --key <key>`, the key named by its public key file or its fingerprint `SHA256:<base64>`, SHALL append a `key_removed` entry, signed by a key that an owner holds. Boom SHALL refuse a removal not signed by an owner, of a key that the person never held, or of the person's last key, and SHALL append nothing then. A removal of a key removed from that person before SHALL append nothing.

#### Scenario: A security key removed by its fingerprint

- **WHEN** bo holds bo's security key and bo's passkey's key, and ada runs `boom key remove bo <the fingerprint of bo's security key> --key <ada's key>`
- **THEN** the log gains a `key_removed` entry, signed by ada, that names `bo` and the security key, and bo holds the passkey's key alone

#### Scenario: A key removed by its public key file

- **WHEN** bo holds two keys, and ada runs `boom key remove bo <bo's passkey's public key> --key <ada's key>`
- **THEN** the log gains a `key_removed` entry that names the passkey's key, and bo holds the security key alone

#### Scenario: The person's last key

- **WHEN** bo holds one key, and ada runs `boom key remove bo <bo's key> --key <ada's key>`
- **THEN** it exits 2 saying that bo holds no other key and that a person holds one key at least, and nothing is appended

#### Scenario: A key that the person never held

- **WHEN** ada runs `boom key remove bo <cy's key> --key <ada's key>`
- **THEN** it exits 2 saying that bo holds no such key, and nothing is appended

#### Scenario: A key removed again

- **WHEN** ada removes bo's security key, and then runs the same removal again
- **THEN** the second run exits 0 answering as the first did, and the log holds one `key_removed` entry for that key

#### Scenario: Removed by someone not an owner

- **WHEN** bo, not an owner, runs `boom key remove bo <bo's security key> --key <bo's passkey>`
- **THEN** it exits 2 saying only an owner removes a person's key, and nothing is appended

### Requirement: A person's act counts by a key held at its place

Boom SHALL take a person's act signed by a key that the person holds at the entry's place: registered or added to them by a counted entry before it, and removed by no counted entry before it, whatever the entry's rule set. A removal SHALL NOT change an entry before it.

#### Scenario: Signed at the machine and with a passkey

- **WHEN** bo holds bo's security key and bo's passkey's key, and bo accepts one version with the security key and another with the passkey
- **THEN** each `accepted` entry names bo and counts, each version is `accepted`, and `boom verify` exits 0

#### Scenario: Signed by a removed key

- **WHEN** ada removed bo's security key, and bo runs `boom accept <name>@<version> --key <bo's security key>`
- **THEN** it exits 2 saying that the key was removed from bo by the entry that removed it, and nothing is appended

#### Scenario: A removed key's act committed by another program

- **WHEN** ada removed bo's security key, and another program commits an accept of bo signed by that key with bo present
- **THEN** the entry counts for nothing, the version stays `proposed`, and `boom log --json` says that the key was removed from bo

#### Scenario: An act before the removal

- **WHEN** bo accepted a version with bo's security key, and then ada removes that key
- **THEN** the version stays `accepted`, the accept counts, and `boom verify` exits 0

### Requirement: A removed key is never registered again

Boom SHALL refuse to register a person with, or to add to a person, a key that it removed from any person, naming that person and the entry that removed it, and SHALL append nothing.

#### Scenario: A removed key added again

- **WHEN** ada removed bo's security key, and runs `boom key add bo <bo's security key> --key <ada's key>`
- **THEN** it exits 2 saying that the key was removed from bo by that entry, and nothing is appended

#### Scenario: A removed key registered to another person

- **WHEN** ada removed bo's security key, and runs `boom register cy <bo's security key> --key <ada's key>`
- **THEN** it exits 2 saying that the key was removed from bo by that entry, and nothing is appended

### Requirement: A key's add or removal comes with rule set 8

Under rule set 7 and before, a `key_added` or `key_removed` entry SHALL count for nothing, and `boom log --json` SHALL say that adding or removing a key comes with rule set 8.

#### Scenario: A key added under rule set 7

- **WHEN** another program commits a `key_added` entry of rule set 7, signed by ada, an owner, that adds bo's passkey's key to bo
- **THEN** the entry counts for nothing, bo holds bo's security key alone, and `boom log --json` says that adding a key comes with rule set 8

### Requirement: boom key show gives the persons' keys

`boom key show [<person>]` SHALL give each person that the store registers, or the one named, whether they are an owner, and each key that they hold or held: its type, its fingerprint, the entry that registered or added it, and the entry that removed it, or none. It SHALL append nothing, and SHALL refuse a person that the store does not register.

#### Scenario: The keys of a person

- **WHEN** ada registered bo with bo's security key, added bo's passkey's key, and removed the security key, and `boom key show bo --json` runs
- **THEN** it gives `bo` with two keys: the security key with the entry that registered bo and the entry that removed it, and the passkey's key with the entry that added it and no removal

#### Scenario: A person that the store does not register

- **WHEN** `boom key show cy` runs, and the store registers no `cy`
- **THEN** it exits 2 saying that no person `cy` is registered
