# Spec Delta

## ADDED Requirements

### Requirement: A waiting batch gives the claims that its accept takes out of force

Each batch that waits SHALL give `leaves_force`: each claim that a version of the batch supersedes, in the order of the versions and then of each version's list, with its `claim`, `version`, `kind`, `statement`, its `reason`, null where the version gives none, and `by`, the version that supersedes it. It SHALL be empty where the batch supersedes nothing. The WebAssembly module SHALL give it with each batch, in the form of an example's `waiting`.

#### Scenario: A ruling that supersedes three claims

- **WHEN** `refund-within-payment@<r1>` supersedes three claims and waits, and boom's test reads the batches that wait
- **THEN** its batch gives the three in the order that the version names them, each with its reason, and `by` `refund-within-payment@<r1>`

#### Scenario: A batch of an amendment

- **WHEN** a version that amends an accepted claim and supersedes nothing waits, and boom's test reads the batches that wait
- **THEN** its batch gives `leaves_force` empty

#### Scenario: The claims by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `supersessions` and asks the module for the batches that wait
- **THEN** each batch's `leaves_force` is the one of the example's `waiting`
