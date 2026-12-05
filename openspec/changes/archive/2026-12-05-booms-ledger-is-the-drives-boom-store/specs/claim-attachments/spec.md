## MODIFIED Requirements

### Requirement: An attachment is judged at the write and on every read

boom SHALL hold an entry's attachment to these rules wherever it reads the entry. Each of these SHALL make the entry count for nothing, and `boom log` SHALL say why:
- an `attach` with no repository and no context
- a name not in kebab case, or a context not as `<name>@<version>`
- names out of order or named twice
- a context that is not a context version of an earlier entry
- a context version whose `repositories` are not those of its globs
- a repeat of a version under another attachment

#### Scenario: A repository named twice by hand

- **WHEN** a proposal whose `attach` names `shop` twice is committed to the store by another program
- **THEN** `boom log --json` gives the entry as not counted, saying why, and `boom show` has no such version

#### Scenario: A context the log does not hold

- **WHEN** a proposal whose `attach` names `shop-billing@000000000000` is committed to the store by another program, and no earlier entry proposes that version
- **THEN** `boom log --json` gives the entry as not counted, saying why, and `boom show` has no such version
