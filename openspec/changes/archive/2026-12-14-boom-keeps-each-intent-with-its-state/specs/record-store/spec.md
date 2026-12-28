# Spec Delta

## ADDED Requirements

### Requirement: The intents are tables

The store SHALL keep `intents`, a row for each intent with its state, its words and the entries of its first version and of its last change of state; `intent_versions`, a row for each counted version of an intent with its base, subject, body's fingerprint, the version it was split from, proposer, entry, status and answer; and `claim_intents`, a row for each intent version that a claim's version names, in its order. Boom SHALL read each intent from these tables alone.

#### Scenario: An intent answered

- **WHEN** an agent proposes `checkout-in-under-a-minute`, and ada says yes to it
- **THEN** `intents` holds one row for it with the state `in_progress` and its words, and `intent_versions` holds its version with the status `accepted`, the answer `yes`, ada and the entry of the yes

#### Scenario: A claim that names two intents

- **WHEN** an agent proposes an invariant with `--intent orders-ship-in-a-day@<v1> --intent checkout-in-under-a-minute@<v2>`
- **THEN** `claim_intents` holds two rows for the invariant's version, `orders-ship-in-a-day@<v1>` at position 0 and `checkout-in-under-a-minute@<v2>` at position 1

#### Scenario: The tables built again

- **WHEN** a store's tables were made by a boom whose tables had no `intents`, and an agent's proposal of an intent reaches the store from another machine
- **THEN** the tables are built again from the whole log, and `intents` holds the intent as `proposed`
