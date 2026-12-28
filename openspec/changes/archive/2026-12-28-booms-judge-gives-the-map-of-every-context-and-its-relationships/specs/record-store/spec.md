# Spec Delta

## ADDED Requirements

### Requirement: The map's tables are for a reader that runs no judge

The store SHALL hold the tables of the context map, `map_repositories`, `map_contexts`, `map_relationships`, `map_claims`, `map_terms` and `map_narratives`, as it holds its other tables: made from its events alone, and built again from the whole log. No command of boom and no page of `boom page` SHALL read them, but `boom verify`, which checks them against a replay.

#### Scenario: A row of the map edited by hand

- **WHEN** another program changes the `statement` of a row of `map_contexts`, and `boom show <context> --json` runs
- **THEN** the answer gives the statement that the context's author proposed

#### Scenario: boom verify builds the map again

- **WHEN** `boom verify --json` then runs
- **THEN** it exits 0, names `map_contexts` as built again, and the row gives the statement that the context's author proposed

#### Scenario: Tables of a boom that wrote no map

- **WHEN** a store's tables were made by a boom that had no table of the map, and a command of this boom reads the store
- **THEN** the tables are built again from the whole log, and the map's rows are those that a full replay gives
