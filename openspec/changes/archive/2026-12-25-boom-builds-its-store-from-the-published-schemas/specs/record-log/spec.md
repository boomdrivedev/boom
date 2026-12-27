# Spec Delta

## MODIFIED Requirements

### Requirement: The log is proved by a hash tree

The store's log SHALL be proved by the hash tree of Certificate Transparency: each event before the tables' stop a leaf, in the log's order, and each node the SHA-256 of the byte 1, its left and its right. The host's copy SHALL keep the tree in the transaction that stores each. No entry SHALL carry the hash of the entry before it (ledger-events, "An event names no place in the log"). `boom log --json` SHALL give each entry's `leaf`, with the format `boom-log/2`.

#### Scenario: The tree head given

- **WHEN** `boom verify --json` runs on a store of three entries
- **THEN** it gives the head at entry 3, the root of the tree over the three leaves that `boom log --json` gives

#### Scenario: The same events, the same head

- **WHEN** two stores hold the same events in the same order
- **THEN** `boom verify --json` gives the same head for both
