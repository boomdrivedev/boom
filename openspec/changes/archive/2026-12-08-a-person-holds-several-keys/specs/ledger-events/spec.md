## MODIFIED Requirements

### Requirement: One event for each act

Each entry SHALL be one event of the drive's boom store. The event's name SHALL be `v1.<Name>` for the entry's act: `Registered`, `KeyAdded`, `KeyRemoved`, `Proposed`, `Accepted`, `RepositorySet`, `Rejected`, `Withdrawn`, `Noted`, `Sent`, `Approved`, `Recorded`, and `Appended` for an entry of a type that another tool owns. An event whose name is not the one of the act that its signed part names SHALL count for nothing.

#### Scenario: A proposal's event

- **WHEN** an agent proposes `money-has-currency`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Proposed`, and `boom log --json` gives it as a `proposed` entry that counts

#### Scenario: An event that names another act

- **WHEN** the store's log holds an event named `v1.Accepted` whose signed part names the act `proposed`
- **THEN** the entry counts for nothing, and `boom log --json` says that its event's name is not its act's

#### Scenario: A send's event

- **WHEN** chuck sends a note with `boom send`, and boom commits the entry
- **THEN** the store holds one new event, named `v1.Sent`, and `boom log --json` gives it as a `sent` entry that counts

#### Scenario: A key's events

- **WHEN** ada adds bo's passkey's key to bo with `boom key add`, and then removes bo's security key with `boom key remove`
- **THEN** the store holds two new events, named `v1.KeyAdded` and `v1.KeyRemoved`, and `boom log --json` gives them as a `key_added` and a `key_removed` entry that count

### Requirement: The schema describes each entry's signed part

Boom's store schema SHALL define in `schema/v1/shared.schema.json` the signed part of each event's entry, named for its event: `registered_entry`, `key_added_entry`, `key_removed_entry`, `proposed_entry`, `accepted_entry`, `repository_set_entry`, `rejected_entry`, `withdrawn_entry`, `noted_entry`, `sent_entry`, `approved_entry`, `recorded_entry` and `appended_entry`. Each event's file SHALL name its entry's definition in its description, and its `signed` SHALL stay one string.

#### Scenario: The definition of a proposal's entry

- **WHEN** weir's reader of a store's schema reads `schema/`
- **THEN** it takes the schema with no finding, `shared.schema.json` defines `proposed_entry`, and the description of `v1/Proposed.schema.json` names `proposed_entry`

#### Scenario: A definition for each event

- **WHEN** boom's tests read `schema/v1/`
- **THEN** each of the thirteen events' files names in its description the definition named for its event, and `shared.schema.json` defines each of the thirteen

## ADDED Requirements

### Requirement: A key's entry names the person and the key

The signed part of a `key_added` or a `key_removed` entry SHALL hold, beside the fields of each signed act, `person`, the name of the person whose key it adds or removes, and `key`, the key as an OpenSSH public key line with no comment. Its actor SHALL be a person, and it SHALL carry that person's signature.

#### Scenario: A key's add read back

- **WHEN** ada adds bo's passkey's key to bo, and `boom log --json` runs
- **THEN** the `key_added` entry's signed part names `"actor":{"person":"ada"}`, `"person":"bo"` and the passkey's key as an OpenSSH line with no comment, and its signature verifies by ada's key

#### Scenario: A key's removal with a field that it does not hold

- **WHEN** another program commits a `v1.KeyRemoved` event whose signed part holds a field `reason`
- **THEN** the entry counts for nothing, and `boom log --json` says that the signed part does not hold to `key_removed_entry`
