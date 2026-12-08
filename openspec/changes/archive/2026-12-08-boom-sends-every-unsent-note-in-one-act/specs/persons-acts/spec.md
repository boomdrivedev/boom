## MODIFIED Requirements

### Requirement: A person's act is signed with the person present

Except a withdrawal, a send, and a note of rule set 0 or 1, an entry whose actor is a person SHALL carry an SSH signature, namespace `boom`, over the entry's signed part. The key SHALL be the key the store registered to that person before the entry, with the security key's user-presence flag set. boom SHALL verify it before it writes the entry and whenever it reads it.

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
