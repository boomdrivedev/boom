## MODIFIED Requirements

### Requirement: Only what stands, as the person accepted it

`boom search` SHALL search the accepted versions that the store's tables hold. It SHALL NOT search a version that is proposed, rejected, superseded or deprecated, or that only an entry that fails the checks of boom makes accepted. It SHALL read no other version. It SHALL keep no index but the store's `search` table, and append nothing. When the bytes of a body do not match its fingerprint, boom SHALL exit 3 and name the body.

#### Scenario: A proposal not given

- **WHEN** an agent proposes an invariant that holds `refund` for `shop`, and no person accepts it
- **THEN** `boom search refund --repository shop --json` does not give it

#### Scenario: An amendment waiting

- **WHEN** a decision with "Amounts are kept in integer cents." is accepted for `shop`, and an agent proposes an amendment of it, "Amounts are kept in integer mills.", that no person accepts
- **THEN** `boom search mills --repository shop --json` gives no claim, and `boom search cents --repository shop --json` gives the accepted version

#### Scenario: A version that came in as history

- **WHEN** a person accepts together an import for `shop` of `0002-amounts-as-floats.md`, superseded by `0003-amounts-in-cents.md`, and of `0003-amounts-in-cents.md`, whose words do not hold `floats`
- **THEN** `boom search floats --repository shop --json` gives no claim

#### Scenario: A statement edited in the views

- **WHEN** another program changes the statement of an accepted version in the `versions` table of the store to hold the word `forged`, and then `boom verify` runs
- **THEN** `boom search forged --repository shop --json` gives no claim, and a search for a word of the accepted statement gives the version

#### Scenario: An altered body

- **WHEN** another program changes the bytes of the body of an accepted version in the `blobs` table
- **THEN** `boom search` for a word of the statement of that version exits 3 and names the fingerprint of the body, and the log does not change

#### Scenario: Nothing kept

- **WHEN** `boom search refund --repository shop` runs
- **THEN** the store holds the same tables and the same log as before the run

#### Scenario: A large log

- **WHEN** the log of a store holds 20 000 entries, and `boom search refund --repository shop --json` runs
- **THEN** boom reads no event of the log, and answers
