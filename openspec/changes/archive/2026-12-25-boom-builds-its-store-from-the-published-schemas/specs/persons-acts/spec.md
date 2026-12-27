# Spec Delta

## MODIFIED Requirements

### Requirement: An owner adds a key to a person

`boom key add <person> <public-key-file> --key <key>` SHALL append a `key_added` entry that adds the key to the person, signed by a key that an owner holds. Boom SHALL append it, as `v2.KeyAdded`, only to a store that offers that event. Boom SHALL refuse an add not signed by an owner, to a person that the store does not register, or of a key that another person holds, and SHALL append nothing then. An add of a key that the person holds SHALL append nothing.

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

#### Scenario: A key added to a store that speaks version 1 alone

- **WHEN** the store offers the events of version 1 alone, and ada runs `boom key add bo <bo's passkey's public key> --key <ada's key>`
- **THEN** boom refuses, naming `v2.KeyAdded`, and nothing is appended

### Requirement: An owner removes a person's key

`boom key remove <person> <key> --key <key>`, the key named by its public key file or its fingerprint `SHA256:<base64>`, SHALL append a `key_removed` entry, signed by a key that an owner holds. Boom SHALL append it, as `v2.KeyRemoved`, only to a store that offers that event. Boom SHALL refuse a removal not signed by an owner, of a key that the person never held, or of the person's last key, and SHALL append nothing then. A removal of a key removed from that person before SHALL append nothing.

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

#### Scenario: A key removed from a store that speaks version 1 alone

- **WHEN** the store offers the events of version 1 alone, bo holds two keys, and ada runs `boom key remove bo <bo's security key> --key <ada's key>`
- **THEN** boom refuses, naming `v2.KeyRemoved`, and nothing is appended
