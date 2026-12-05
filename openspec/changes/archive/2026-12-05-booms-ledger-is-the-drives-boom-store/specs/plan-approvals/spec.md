## MODIFIED Requirements

### Requirement: An approval rests on what the log holds and the person accepted

Boom SHALL refuse an approval that covers no claim and links no entry, a covered version that is not accepted, and a second approval of a plan's SHA-256 that the log approves. Boom SHALL name each covered version that is not accepted. An agent SHALL NOT approve.

#### Scenario: A covered version that is not accepted

- **WHEN** `money-has-currency@<v1>` is proposed and not accepted, and ada runs `boom approve plan.md --link <e> --covers money-has-currency@<v1> --key <ada's key>`
- **THEN** boom exits 2 and names `money-has-currency@<v1>` as not accepted, and boom appends nothing

#### Scenario: An approval with no link

- **WHEN** ada runs `boom approve plan.md --key <ada's key>`
- **THEN** boom exits 2 and says that an approval covers a claim or links an entry, and boom appends nothing

#### Scenario: One plan approved two times

- **WHEN** the log approves the SHA-256 of `plan.md`, and ada runs `boom approve plan.md --link <e> --key <ada's key>` again
- **THEN** boom exits 2 and names the entry that approves it, and boom appends nothing

#### Scenario: An approval appended by hand with no signature

- **WHEN** an agent commits to the store, with another program, an `approved` entry with no signature
- **THEN** boom counts it for nothing, and `boom log --json` says that a person's act needs their signature
