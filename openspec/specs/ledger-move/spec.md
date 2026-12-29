# ledger-move Specification

## Purpose
How a ledger that boom kept in one SQLite file moves whole into the boom
store of a drive, each entry with its signed part, its signature, its
number and its blobs, so that each entry counts as it did and each
signature still verifies.

## Requirements

### Requirement: boom import ledger moves each entry in order

`boom import ledger <file>` SHALL commit each entry of the ledger file to the drive's boom store, in the file's order, as the event of its act, with its signed part and its signature as the file stores them. Each entry's number in the store SHALL be its number in the file. Each blob that an entry names SHALL be carried by the event of the first entry that names it.

#### Scenario: A ledger moved

- **WHEN** a ledger file holds a registration, a proposal with a body and its signed accept, and `boom import ledger <file> --json` runs on a drive whose store holds no entry
- **THEN** boom exits 0 with a `boom-import-ledger/1` object that names 3 entries and the tree head, and `boom log --json` gives entries 1, 2 and 3 with the file's signed parts, signatures and act hashes

#### Scenario: Each signature verifies

- **WHEN** that ledger is moved, and `boom log --json` gives the accept
- **THEN** its signature verifies over its signed part with the key that the store registered to its person

### Requirement: A ledger moves only into a store that holds no other entry

`boom import ledger` SHALL commit the entries in batches, in order. Where the drive's store holds entries, each the entry of the same number of the file with the same act hash, the move SHALL go on after the last of them. Where the store holds any other entry, boom SHALL refuse, exit 2, and commit nothing.

#### Scenario: A store that holds an entry

- **WHEN** the drive's store holds the registration of its first owner, made by `boom init`, and `boom import ledger <file>` runs
- **THEN** boom exits 2, says that the store holds an entry that the file does not, and commits nothing

#### Scenario: A move that stopped goes on

- **WHEN** the drive's store holds the first 2 entries of a three-entry ledger file, and `boom import ledger <file>` runs
- **THEN** boom commits entry 3 alone, and exits 0

### Requirement: A ledger does not move over a log in the cloud

Where an account's `host.toml` names the drive and its store here holds no entry, or a part of its log, `boom import ledger` SHALL commit entries only once the cloud says that the drive's log is empty, or the whole log came and holds only the file's first entries, as a move that stopped leaves it. Where another computer's first entry comes first, it SHALL exit 2, say so and move nothing.

#### Scenario: The cloud cannot be asked

- **WHEN** an account's `host.toml` names the drive, the cloud refuses each connection, the drive has no store here, and `boom import ledger <file>` runs
- **THEN** boom exits 2, says that it can't reach the drive's store in the cloud, and commits nothing

#### Scenario: The cloud holds another log

- **WHEN** the cloud's log of the drive holds entries that the file does not, and `boom import ledger <file>` runs
- **THEN** boom exits 2 and commits nothing

### Requirement: A ledger moves into one drive's store

Where the store of another drive of the same folder holds the file's entries, its first entry with the act hash of the file's first entry, `boom import ledger` SHALL refuse, exit 2, name that store and its drive, and commit nothing. Where such a store does not read, boom SHALL exit 3 naming it, and commit nothing. Boom SHALL read only the first entry of each store to tell.

#### Scenario: A ledger that another drive's store holds

- **WHEN** a ledger file was moved into the store of the drive A, and `boom import ledger <file> --drive B` runs
- **THEN** boom exits 2, names the store of the drive A and `BOOM_DRIVE=A`, and makes no store for the drive B

#### Scenario: A store that does not read

- **WHEN** a ledger file was moved into the store of the drive A, another process holds that store and answers no read, and `boom import ledger <file> --drive B` runs
- **THEN** boom exits 3, names the store of the drive A, and makes no store for the drive B

### Requirement: Each moved entry counts as it did

Before it commits any event, boom SHALL judge the moved entries as the store will judge them. Where an entry would count in the store and not in the file, or count in the file and not in the store, boom SHALL name each such entry, exit 3 and commit nothing.

#### Scenario: Statuses kept

- **WHEN** a ledger file holds an accepted claim, a rejected claim and an entry that counts for nothing, and it is moved
- **THEN** `boom show` gives each claim the status it had, and `boom log --json` gives the same entry as not counted, with the same reason

### Requirement: A ledger file whose chain does not hold is refused

Boom SHALL check the whole chain of the ledger file before it moves it. Where the chain does not hold, boom SHALL name the first entry whose chain fails, exit 3 and commit nothing.

#### Scenario: An entry changed in the file

- **WHEN** the text of entry 2 of a three-entry ledger file is changed, and `boom import ledger <file>` runs
- **THEN** boom exits 3, names entry 2 as altered, and the store holds no event

### Requirement: The ledger file stays as it was

`boom import ledger` SHALL open the ledger file only to read it, and SHALL write nothing to it, whether it moves it or not. A blob of the file that no entry names SHALL not be moved, and the answer SHALL give how many there were.

#### Scenario: The file read only

- **WHEN** a ledger file is moved
- **THEN** its bytes are the same after the move as before it

#### Scenario: A blob that no entry names

- **WHEN** a ledger file holds a blob that no entry names, and it is moved
- **THEN** no event carries that blob, and the answer says that 1 blob that no entry names was left

### Requirement: Each entry is checked before the first batch

`boom import ledger` SHALL hold each entry of the ledger file to the checks that the store makes of an event at its commit before it commits any. Where one fails, boom SHALL name each such entry by its number, its act and the field that fails, give no part of a value, exit 2, and commit nothing. It SHALL NOT hold the text of an old body to the check of a new body.

#### Scenario: Two entries that hold a token

- **WHEN** a ledger file of four entries holds an issuer's token in the statement of entry 2 and in the reason of entry 4, and `boom import ledger <file>` runs
- **THEN** boom exits 2, names entry 2 with `proposed` and `statement` and entry 4 with `rejected` and `reason`, gives no part of a token, and makes no store

#### Scenario: An old ledger with each act on a key

- **WHEN** a ledger file holds a registration, a key's add and a key's removal, a proposal whose statement names a path, and a body that holds a run of 40 mixed characters, and it is moved
- **THEN** boom exits 0, and `boom log --json` gives each entry with the file's signed part and signature
