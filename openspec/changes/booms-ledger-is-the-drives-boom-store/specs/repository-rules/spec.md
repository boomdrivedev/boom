## MODIFIED Requirements

### Requirement: As the person accepted it

`boom query` SHALL answer from the views after the views are at the last entry of the log. It SHALL read the accepted version of each claim, and no other version. An entry that fails the checks of boom SHALL NOT change the answer. When a program edits a view, `boom verify` SHALL find the change and build the view again. After that, `boom query` SHALL give what the person accepted.

#### Scenario: A statement edited in the views

- **WHEN** another program changes the statement of an accepted version in the `versions` table, and does not change `views_head`, and then `boom verify` runs
- **THEN** `boom query` gives the statement that the person accepted

#### Scenario: A status edited in the views

- **WHEN** another program marks a proposed version that binds `shop` as accepted in the `versions` and `claims` tables, and does not change `views_head`, and then `boom verify` runs
- **THEN** `boom query --repository shop` does not give that version

#### Scenario: An accept written by hand

- **WHEN** another program commits to the store an `accepted` entry with no signature, for a proposed version that binds `shop`
- **THEN** `boom query --repository shop` does not give that version

#### Scenario: The views and a full replay agree

- **WHEN** the views of a store stay in step through 200 proposals, accepts and rejects, and `boom query --repository shop --json` runs, then runs again after the views are dropped
- **THEN** both runs print the same bytes
