# Spec Delta

## ADDED Requirements

### Requirement: The batches' tables are for a reader that runs no judge

The store SHALL hold the tables of the batches, `waiting_batches`, `waiting_batch_versions`, `waiting_batch_notes` and `closed_batches`, as it holds its other tables: made from its events alone, and built again from the whole log. No command of boom and no page of `boom page` SHALL read them. Each SHALL compute the batches as it did.

#### Scenario: A row edited by hand

- **WHEN** another program changes the `title` of a row of `waiting_batches`, and `boom accept --waiting --json` runs
- **THEN** the answer gives the batch with the statement that its author proposed

#### Scenario: boom verify builds them again

- **WHEN** `boom verify --json` then runs
- **THEN** it exits 0, names `waiting_batches` as built again, and the row gives the statement that its author proposed

#### Scenario: Tables of a boom that wrote no batch

- **WHEN** a store's tables were made by a boom that had no table of the batches, and a command of this boom reads the store
- **THEN** the tables are built again from the whole log, and the batches' rows are those that a full replay gives
