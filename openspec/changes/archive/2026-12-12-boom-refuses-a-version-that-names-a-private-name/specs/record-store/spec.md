# Spec Delta

## ADDED Requirements

### Requirement: The drive's private list is a table

The store SHALL keep `private_names`, a row for each name that a counted entry added to the drive's private list, in the form in which boom compares names, with the entry that added it and the entry that removed it, or null. Boom SHALL read the list from `private_names` alone.

#### Scenario: A name added and a name removed

- **WHEN** the store speaks versions 1 and 2, and ada, an owner, adds `Example Client` and `Pat Example` and then removes `Pat Example`
- **THEN** `private_names` holds two rows: `example client` with the entry that added it and null, and `pat example` with the entry that added it and the entry that removed it

#### Scenario: The table built again

- **WHEN** a store's tables were made by a boom whose tables had no `private_names`, and ada's add of `Example Client` reaches the store from another machine
- **THEN** the tables are built again from the whole log, and `private_names` holds `example client`
