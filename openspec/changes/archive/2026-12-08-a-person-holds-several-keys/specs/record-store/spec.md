## ADDED Requirements

### Requirement: The persons and their keys are tables

The store SHALL keep `persons`, a row for each person that it registers, with their name, whether they are an owner, and the entry that registered them; and `keys`, a row for each key that it registered or added to a person, with the key as an OpenSSH line, its person, the entry that registered or added it, and the entry that removed it or null. A person's keys SHALL be read from `keys` alone.

#### Scenario: A key added and a key removed

- **WHEN** ada registers bo with bo's security key, adds bo's passkey's key, and removes the security key
- **THEN** `persons` holds one row for bo with no key, and `keys` holds two rows for bo: the security key, with the entry that registered bo and the entry that removed it, and the passkey's key, with the entry that added it and null

#### Scenario: Tables of the older shape

- **WHEN** a store's tables were made by a boom whose `persons` held each person's key, and `boom key show --json` runs
- **THEN** the tables are built again from the whole log, and `keys` holds the key of each person's registration
