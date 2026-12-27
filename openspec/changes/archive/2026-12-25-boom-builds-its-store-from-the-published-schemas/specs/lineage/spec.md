# Spec Delta

## MODIFIED Requirements

### Requirement: The views of the links

Boom SHALL keep the view `acts`, each entry's act hash, and the view `links`, each link of each counted entry, of the log's entries before an event that stops the tables. An append SHALL change them in its own transaction. `boom verify` SHALL build them again from the same entries, and give what the views hold.

#### Scenario: The views built again

- **WHEN** the views `acts` and `links` are deleted from the store file, and `boom verify` runs
- **THEN** boom builds them again from the log, and `boom lineage` gives what it gave before

### Requirement: boom lineage walks the links

`boom lineage <target>` SHALL give the target's entry, `back`, each entry that the target reaches through its links, and `forward`, each entry whose links reach the target. Each SHALL be each entry once, the nearest first, then by number. Each entry SHALL give its number, act, act hash, actor and links. With `--json`, the object's `format` SHALL be `boom-lineage/1`, and it SHALL give `stopped`, `null` or the `number` and `event` of the entry that stopped the tables.

#### Scenario: Two entries that one step took in

- **WHEN** an `approved` entry links `<e1>` and `<e2>`, and `boom lineage <its act hash>` runs
- **THEN** `back` gives `<e1>` and `<e2>`, each once

#### Scenario: The claims of an approval out of date

- **WHEN** an approval covers `status-read-from-events@<v1>`, a person then accepts `<v2>`, and `boom lineage <the approval>` runs
- **THEN** the entry gives `status-read-from-events@<v1>`, marked out of date, naming `<v2>` as accepted
