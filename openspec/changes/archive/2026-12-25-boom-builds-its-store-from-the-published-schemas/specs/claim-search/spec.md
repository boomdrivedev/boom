# Spec Delta

## MODIFIED Requirements

### Requirement: Answered in one JSON object, or in words an agent reads

With `--json`, `boom search` SHALL answer `boom-search/2` with `words`, `repository` (`null` for all), `head`, `stopped`, `total` and `claims`. Each claim SHALL hold its kind, name, version, statement, scenarios, body fingerprint, `excerpt`, `legacy`, `repositories` and the person who accepted it. In words, it SHALL write to standard output a line with the number of matches, the words, the scope and the entry, then each claim. The same log SHALL give the same answer.

#### Scenario: Answered as JSON

- **WHEN** `boom search amount --repository shop --json` runs where the invariant `money-has-currency` is accepted for `shop`
- **THEN** boom prints one object with `format` `boom-search/2`, `words` `["amount"]`, `repository` `shop`, the last entry that the tables hold as `head`, `stopped` `null`, `total` 1, and `claims` with the invariant. The invariant has its version and statement, `scenarios` `[]`, `body` `null`, `excerpt` `null`, `legacy` `null`, `repositories` `["shop"]`, and the person who accepted it and the number of that entry

#### Scenario: Answered in words

- **WHEN** `boom search rounding --repository shop` runs where a decision whose body holds `rounding` is accepted for `shop`
- **THEN** boom exits 0. The first line gives the one match, `rounding`, `shop` and the number of the last entry of the log. A line gives the kind of the decision, `<name>@<version>`, what it binds and its statement. A line below gives its excerpt, and another gives `boom show <name>@<version>`. Standard error is empty

#### Scenario: Nothing matches

- **WHEN** `boom search parsnip --repository shop --json` runs where no claim accepted for `shop` holds `parsnip`
- **THEN** boom exits 0 with `total` 0 and `claims` empty

#### Scenario: The same log, the same answer

- **WHEN** `boom search amount --repository shop --json` runs two times, and the views of the store are dropped between the two runs
- **THEN** both runs print the same bytes, and the log does not change
