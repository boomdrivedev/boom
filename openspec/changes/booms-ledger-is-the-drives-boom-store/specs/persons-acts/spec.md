## MODIFIED Requirements

### Requirement: A person's act is signed with the person present

Except a withdrawal, and a note of rule set 0 or 1, an entry whose actor is a person SHALL carry an SSH signature, namespace `boom`, over the entry's signed part. The key SHALL be the key the store registered to that person before the entry, with the security key's user-presence flag set. boom SHALL verify it before it writes the entry and whenever it reads it.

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

### Requirement: A signature covers the act, not its place in the log

An entry's signed part SHALL be the entry without its number, its leaf and its signature, so the signature holds wherever the entry is ordered. `boom log --json` SHALL give each signed entry's signed part and signature, so a reader can verify it with `ssh-keygen -Y verify` and no boom.

#### Scenario: Verified with no boom

- **WHEN** `boom log --json` gives an `accepted` entry
- **THEN** its signature verifies, by an SSH signature verifier that is not boom's, over its signed part in the namespace `boom` with the public key the store registered to its person

## ADDED Requirements

### Requirement: A signed act names how far its signer had read

Under rule set 2, each signed entry's signed part SHALL name `read_up_to`: the number of the newest event that the store's orderer had fixed when the person signed, and the tree head at that event. The event SHALL come before the entry. An entry whose `read_up_to` names an event at or after it, or a head that the store's tree does not give at that event, SHALL count for nothing.

#### Scenario: An accept names what its person had read

- **WHEN** a store of the drive `local` holds 4 entries, and a person accepts a version
- **THEN** the accept's signed part names `read_up_to` with the number 4 and the tree head at entry 4, and the accept counts

#### Scenario: A head that the tree does not give

- **WHEN** another program commits a signed accept whose `read_up_to` names entry 2 with a head that is not the tree head at entry 2
- **THEN** the accept counts for nothing, and `boom log --json` names `read_up_to`

### Requirement: A signed act names its signer's last signed act

Under rule set 2, each signed entry's signed part SHALL name `signers_last_act`: the act hash of the newest entry before it that the same person signed, counted or not, or null where the person signed none. An entry whose `signers_last_act` names another act hash SHALL count for nothing.

#### Scenario: The first owner's first act

- **WHEN** `boom init` makes a store
- **THEN** the registration's signed part names `signers_last_act` null

#### Scenario: An accept after the registration

- **WHEN** the first owner of that store accepts a version
- **THEN** the accept's `signers_last_act` is the act hash of the owner's registration

#### Scenario: A signed act dropped

- **WHEN** a person signs two accepts, and only the second is committed to the store
- **THEN** the second counts for nothing, and `boom log --json` says that its `signers_last_act` is not the person's last signed act in the log
