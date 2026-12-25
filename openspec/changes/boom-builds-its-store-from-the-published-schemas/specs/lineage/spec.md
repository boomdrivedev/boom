# Spec Delta

## MODIFIED Requirements

### Requirement: The views of the links

Boom SHALL keep the view `acts`, each entry's act hash, and the view `links`, each link of each counted entry, of the log's entries before an event that stops the tables. An append SHALL change them in its own transaction. `boom verify` SHALL build them again from the same entries, and give what the views hold.

#### Scenario: The views built again

- **WHEN** the views `acts` and `links` are deleted from the store file, and `boom verify` runs
- **THEN** boom builds them again from the log, and `boom lineage` gives what it gave before
