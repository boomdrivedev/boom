# Spec Delta

## MODIFIED Requirements

### Requirement: A relationship names the terms that cross it

`--term <term>=<context>` SHALL name a term that crosses the relationship and the one of its two contexts that defines it, any number of times. `<term>` SHALL be `<name>`, the term of that context, else of a repository of it, else of the whole system, or `<name>@<version>`. The version SHALL hold each term one time, in the order given, at its accepted version, or its newest where none is accepted. Boom SHALL refuse a name that is no term, and a context that is neither of the two.

#### Scenario: A term that crosses

- **WHEN** the term `price@<p>` of `shop` is accepted, and an agent proposes a relationship of `catalog@<a>` and `checkout` with `--term price=catalog`
- **THEN** boom exits 0, and the version holds the term `price@<p>` with the context `catalog@<a>`

#### Scenario: A term defined by a third context

- **WHEN** an agent proposes a relationship of `catalog` and `checkout` with `--term price=shipping`
- **THEN** boom exits 2, says that `shipping` is neither of the relationship's contexts, and appends nothing

#### Scenario: A word that is no term

- **WHEN** an agent proposes a relationship with `--term money-has-currency=catalog`, and `money-has-currency` is an invariant
- **THEN** boom exits 2 and says that `money-has-currency` is not a term, and boom appends nothing

#### Scenario: One term two times

- **WHEN** an agent proposes a relationship with `--term price=catalog --term price=checkout`
- **THEN** boom exits 2 and says that the relationship names `price` two times, and boom appends nothing

#### Scenario: A word of two repositories

- **WHEN** `shop` and `books` each have a term `price`, `catalog` is of `shop` alone, and an agent proposes a relationship with `--term price=catalog`
- **THEN** the version holds the term `price` of `shop`

#### Scenario: A term of the context that defines it

- **WHEN** the term `price` is accepted for `shop` and for `catalog`, and an agent proposes a relationship with `--term price=catalog`
- **THEN** the version holds the term `price` of `catalog`
