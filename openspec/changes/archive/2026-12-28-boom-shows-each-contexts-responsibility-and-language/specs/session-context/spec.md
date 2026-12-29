# Spec Delta

## ADDED Requirements

### Requirement: The first edit in a context gives its terms

Among the rules of a context, the reason of the first edit in it SHALL give each accepted term that binds the context, with its meaning and its body, after the invariants. It SHALL give no old word that a term replaces, other than one that the edit writes.

#### Scenario: A context with an invariant and a term

- **WHEN** a session edits a file of `checkout` for the first time, and one invariant and the term `cart` are accepted for `checkout`
- **THEN** the reason gives the invariant and then `cart` with its meaning, and tells the agent to make the edit again

#### Scenario: A context with a term alone

- **WHEN** a session edits a file of `checkout` for the first time, and the term `cart`, which replaces `basket`, is the only accepted claim that binds it
- **THEN** the hook stops the edit, the reason gives `cart` with its meaning and not `basket`, and the record of the session holds `checkout`

#### Scenario: An old word of the context's term

- **WHEN** the edit is a `Write` of a file of `checkout` whose `content` holds `basket`
- **THEN** the hook stops the edit one time, and the reason names `basket` and `cart` and then gives the rules of `checkout`
