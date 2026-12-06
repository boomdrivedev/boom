## MODIFIED Requirements

### Requirement: boom import ledger moves each entry in order

`boom import ledger <file>` SHALL commit each entry of the ledger file to the drive's boom store, in the file's order, as the event of its act, with its signed part and its signature as the file stores them. Each entry's number in the store SHALL be its number in the file. Each body that an entry names SHALL be carried by the event of the first entry that names it.

#### Scenario: A ledger moved

- **WHEN** a ledger file holds a registration, a proposal with a body and its signed accept, and `boom import ledger <file> --json` runs on a drive whose store holds no entry
- **THEN** boom exits 0 with a `boom-import-ledger/1` object that names 3 entries and the tree head, and `boom log --json` gives entries 1, 2 and 3 with the file's signed parts, signatures and act hashes

#### Scenario: Each signature verifies

- **WHEN** that ledger is moved, and `boom log --json` gives the accept
- **THEN** its signature verifies over its signed part with the key that the store registered to its person

## ADDED Requirements

### Requirement: A moved ledger's files lie beside the store

Each blob of the ledger file that an entry names and that is not a body SHALL be kept beside the store, and listed in the `files` of the event of the first entry that names it. No event SHALL carry it.

#### Scenario: A large file moved beside the store

- **WHEN** a ledger file holds a proposal whose origin names a file of 700 000 bytes, and it is moved
- **THEN** boom exits 0, the event of the proposal carries no blob of the file and lists it in `files`, and `boom show --artifact <fingerprint>` gives its bytes
