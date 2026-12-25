# Spec Delta

## MODIFIED Requirements

### Requirement: Answered in one JSON object, or in words an agent reads

With `--json`, `boom query` SHALL answer `boom-query/3` with `repository`, `head` and `claims`. `head` SHALL hold the `number` and `hash` of the last entry of the log. `claims` SHALL hold the invariants, decisions, assumptions, terms, contexts and relationships, in that order, each kind by name. In words, it SHALL write to standard output only: a first line with the repository, the number of claims and the entry, then each claim. It SHALL append nothing. The same log SHALL give the same answer.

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

#### Scenario: Relationships after the contexts

- **WHEN** `boom query --repository shop` runs where the contexts `catalog` and `checkout` and a relationship between them are accepted
- **THEN** the line of the relationship comes after the lines of the contexts, and gives `relationship`, `<name>@<version>` and its statement
