# Spec Delta

## MODIFIED Requirements

### Requirement: Answered in one JSON object, or in words an agent reads

With `--json`, `boom query` SHALL answer `boom-query/3` with `repository`, `head`, `stopped` and `claims`. `head` SHALL hold the `number` and `hash` of the last entry that the tables hold. `claims` SHALL hold the invariants, decisions, assumptions, terms and contexts, in that order, each kind by name. In words, it SHALL write a first line with the repository, the number of claims and the entry, then each claim, to standard output. It SHALL append nothing. The same log SHALL give the same answer.

#### Scenario: Answered as JSON

- **WHEN** `boom query --repository shop --json` runs where an invariant and a decision are accepted for `shop`
- **THEN** boom prints one object with `format` `boom-query/3`, `repository` `shop`, the last entry of the log as `head`, and `claims` with the invariant before the decision

#### Scenario: Answered in words

- **WHEN** `boom query --repository shop` runs where 2 claims are accepted for `shop`
- **THEN** boom exits 0. The first line is `Boom: 2 claims for shop, at entry <number>`, with the number of the last entry of the log. A line gives the kind, `<name>@<version>` and statement of each claim. Standard error is empty

#### Scenario: The same log, the same answer

- **WHEN** `boom query --repository shop --json` runs two times, and the views are dropped between the two runs
- **THEN** both runs print the same bytes, and the log does not change

#### Scenario: Terms after the other claims

- **WHEN** `boom query --repository shop` runs where an invariant and the term `refund` are accepted for `shop`
- **THEN** the line of the term comes after the line of the invariant, and gives `term`, `refund@<version>` and its meaning

#### Scenario: Contexts after the terms

- **WHEN** `boom query --repository shop` runs where the term `refund` and the context `shop-billing` are accepted for `shop`
- **THEN** the line of the context comes after the line of the term, and gives `context`, `shop-billing@<version>` and its statement

### Requirement: The rules answered as JSON

With `--json`, `boom rules` SHALL answer `boom-rules/1` with what the text holds: `repository`, `entry`, `system`, `rules`, `contexts`, `decisions` and `assumptions`, in the order of the text, and `stopped`, `null` or the `number` and `event` of the entry that stopped the tables. A rule SHALL have its `name`, its `kind` and its `statement`. A context SHALL have its `name` and its `rules`. `decisions` and `assumptions` SHALL hold names.

#### Scenario: Answered as JSON

- **WHEN** `boom rules --repository sluice --json` runs where the invariant `the-queue-lands-one-at-a-time` is accepted for `sluice`, and an invariant is accepted for its context `sluice-host`
- **THEN** boom prints one object with `format` `boom-rules/1` and `repository` `sluice`. `rules` holds the first with its statement, `contexts` holds `sluice-host` with the second, and `entry` is the number that the text names
