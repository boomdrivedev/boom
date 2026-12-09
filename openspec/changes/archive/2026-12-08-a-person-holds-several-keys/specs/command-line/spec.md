## ADDED Requirements

### Requirement: The commands of a person's keys

Besides the commands that the command line lists, Boom SHALL offer `key add`, which adds a key to a person, `key remove`, which removes a person's key, and `key show`, which gives the persons' keys. Each SHALL take `--json`, and each SHALL be a thin command line over the library's engine.

#### Scenario: A key added answered as JSON

- **WHEN** an owner runs `boom key add bo <bo's passkey's public key> --store <path> --json`
- **THEN** standard output is one JSON object whose `format` is `boom-key/1`, with `person`, `act` `added`, the key, its fingerprint and the entry's number, and boom exits 0

#### Scenario: A key removed answered as JSON

- **WHEN** an owner runs `boom key remove bo <the fingerprint of bo's security key> --store <path> --json`, and bo holds another key
- **THEN** standard output is one JSON object whose `format` is `boom-key/1`, with `person`, `act` `removed`, the key, its fingerprint and the entry's number, and boom exits 0

#### Scenario: The keys answered as JSON

- **WHEN** `boom key show --store <path> --json` runs on a store that registers one person
- **THEN** standard output is one JSON object whose `format` is `boom-keys/1`, with the person and their key under `persons`, and boom exits 0
