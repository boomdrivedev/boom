# Spec Delta

## ADDED Requirements

### Requirement: boom query gives each context with its responsibility and its language

`boom query` SHALL give each context of its answer with its statement, the text of its body as `body_text`, and `language`, each accepted term that binds it, by name, with its `name`, `version` and `statement`. `body_text` SHALL be `null` for a context with no body. It SHALL give no old word. In words, under the context's line, it SHALL give the body, then the line `language:` and a line for each term, or `language: no accepted term`.

#### Scenario: A context and its language

- **WHEN** `checkout` is accepted with a body that says what it offers and leaves, the terms `cart` and `order-placed` are accepted for it, and `boom query --repository shop --json` runs
- **THEN** the context `checkout` has its statement, its body's text as `body_text`, and `language` with `cart` and then `order-placed`, each with its version and its meaning, and no other entry of `claims` is one of the two terms

#### Scenario: A context and its language in words

- **WHEN** `boom query --repository shop` runs in that store
- **THEN** under the line of `checkout` come its body, `language:` and a line for `cart` and for `order-placed`, each with its meaning

#### Scenario: A context with no body and no term

- **WHEN** a context is accepted with no body, no accepted term binds it, and `boom query --json` runs for its repository
- **THEN** its `body_text` is `null` and its `language` is empty

#### Scenario: A term's old words

- **WHEN** the term `cart` of `checkout` replaces `basket`, and `boom query --repository shop --json` runs
- **THEN** the answer gives `cart`, and `basket` is nowhere in it

#### Scenario: A term that waits for a context

- **WHEN** the term `cart` of `checkout` waits
- **THEN** `language` of `checkout` does not give it

#### Scenario: The contexts with a path

- **WHEN** `boom query --path shop:src/checkout/cart.rs --json` runs on a file of `checkout`
- **THEN** the context has the same `body_text` and `language`, and `claims` gives the terms of `checkout` too

## MODIFIED Requirements

### Requirement: Every claim that stands for the repository

`boom query` SHALL give each claim whose accepted version binds the repository or the whole system. It SHALL give each claim one time, with its kind, name, version, statement, scenarios, body fingerprint, `repositories`, `contexts`, accepter and accept entry. It SHALL NOT give `replaces`. It SHALL NOT give a version that is proposed, rejected, superseded or deprecated. Without `--path`, `claims` SHALL NOT hold a claim that binds only other repositories or only contexts.

#### Scenario: What stands for a repository

- **WHEN** a store holds an accepted invariant that binds `shop`, an accepted decision of the whole system, an accepted assumption that binds `ledger`, and a proposed invariant that binds `shop`
- **THEN** `boom query --repository shop --json` gives the invariant and the decision. It does not give the assumption or the proposed invariant

#### Scenario: An amendment waiting

- **WHEN** a version that binds `shop` is accepted, and an agent proposes an amendment of it that no person accepts
- **THEN** `boom query --repository shop` gives the words of the accepted version, not the words of the amendment

#### Scenario: An amendment accepted

- **WHEN** a person then accepts that amendment
- **THEN** `boom query --repository shop` gives the version and words of the amendment, and not the version that it superseded

#### Scenario: A rejected version

- **WHEN** a person rejects the only version of a claim that binds `shop`
- **THEN** `boom query --repository shop` does not give that claim

#### Scenario: A version that came in as history

- **WHEN** a person accepts together an import for `shop` of `0002-amounts-as-floats.md`, superseded by `0003-amounts-in-cents.md`, and of `0003-amounts-in-cents.md`
- **THEN** `boom query --repository shop --json` gives `amounts-in-cents`. It does not give `amounts-as-floats`, whose version is `superseded`

#### Scenario: Nothing stands

- **WHEN** `boom query --repository shop --json` runs on a store where no claim is accepted for `shop`
- **THEN** boom exits 0, and `claims` is empty

#### Scenario: A term of the repository

- **WHEN** a term `refund` that replaces `chargeback` is accepted for `shop`
- **THEN** `boom query --repository shop --json` gives the term `refund` with its meaning as its statement, and no field that holds `chargeback`

#### Scenario: A claim bound to a context only

- **WHEN** an invariant is accepted bound only to the context `shop-billing`, whose glob is `shop:src/billing/**`
- **THEN** `boom query --repository shop --json` does not give it, and `boom query --path shop:src/billing/refund.rs --json` gives it
