# Spec Delta

## ADDED Requirements

### Requirement: Each entry is checked before the first batch

`boom import ledger` SHALL hold each entry of the ledger file to the checks that the store makes of an event at its commit before it commits any. Where one fails, boom SHALL name each such entry by its number, its act and the field that fails, give no part of a value, exit 2, and commit nothing. It SHALL NOT hold the text of an old body to the check of a new body.

#### Scenario: Two entries that hold a token

- **WHEN** a ledger file of four entries holds an issuer's token in the statement of entry 2 and in the reason of entry 4, and `boom import ledger <file>` runs
- **THEN** boom exits 2, names entry 2 with `proposed` and `statement` and entry 4 with `rejected` and `reason`, gives no part of a token, and makes no store

#### Scenario: An old ledger with each act on a key

- **WHEN** a ledger file holds a registration, a key's add and a key's removal, a proposal whose statement names a path, and a body that holds a run of 40 mixed characters, and it is moved
- **THEN** boom exits 0, and `boom log --json` gives each entry with the file's signed part and signature
