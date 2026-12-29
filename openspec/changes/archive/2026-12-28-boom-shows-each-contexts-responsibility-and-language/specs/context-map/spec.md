# Spec Delta

## MODIFIED Requirements

### Requirement: A context's row counts the claims that bind it

A context's row SHALL give, in `invariants`, `decisions`, `assumptions` and `terms`, the number of claims of each kind whose accepted version binds the context, at any version of the context, each claim one time. A version that waits, and a claim that binds a repository of the context and not the context, SHALL NOT count. A term SHALL count for the one level that it binds, the context's row or the repository's.

#### Scenario: The counts of a context

- **WHEN** the accepted versions of two invariants and one decision bind `catalog`, a context of two repositories, a proposed invariant binds it too, and an accepted term binds one of its repositories
- **THEN** its row gives 2 invariants, 1 decision, 0 assumptions and 0 terms

#### Scenario: A claim that moves to another context

- **WHEN** an accepted invariant binds `catalog`, and a person accepts its next version, which binds `checkout`
- **THEN** the row of `catalog` counts one invariant fewer, and the row of `checkout` one more

#### Scenario: A claim that is superseded

- **WHEN** a person accepts a version that supersedes an accepted decision that binds `catalog`, and that version binds no context
- **THEN** the row of `catalog` counts one decision fewer

#### Scenario: A claim of the repository

- **WHEN** a person accepts an invariant that binds the repository `shop` alone
- **THEN** no row of `map_contexts` changes

#### Scenario: An accepted term of a context

- **WHEN** an agent proposes the term `price` that binds the context `catalog`, and a person then accepts it
- **THEN** the row of `catalog` gives 0 terms before the accept and 1 after it, and the accept changes no row of `map_repositories` and no other row of `map_contexts`

#### Scenario: A term that moves from a repository to a context

- **WHEN** an accepted term binds `shop`, an agent proposes its move to the context `catalog` of `shop`, and a person then accepts the move
- **THEN** the proposal changes no count, and after the accept the row of `shop` in `map_repositories` counts one term fewer, and the row of `catalog` one more
