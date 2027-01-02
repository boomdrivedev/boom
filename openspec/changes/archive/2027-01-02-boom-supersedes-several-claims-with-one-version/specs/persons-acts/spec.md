# Spec Delta

## ADDED Requirements

### Requirement: The accept of a narrative refuses an include that it takes out of force

Boom SHALL refuse an accept that names a version of a narrative and takes out of force a version that the narrative includes: where a version in the accept supersedes the included claim, or where the accept names a newer version of it. Boom SHALL name the narrative, the included version and the version that takes it out of force, the key SHALL sign nothing, and boom SHALL append nothing.

#### Scenario: A narrative that includes a rule and the rule that retires it

- **WHEN** `refunds-end-to-end@<e1>` includes `no-refund-over-the-total@<n1>`, accepted, and `refund-within-payment@<r1>`, proposed, which supersedes it, and ada runs `boom accept refunds-end-to-end@<e1> --key <ada's key>`
- **THEN** it exits 2 and names `refunds-end-to-end@<e1>`, `no-refund-over-the-total@<n1>` and `refund-within-payment@<r1>`, the key signs nothing, and the log is as it was

#### Scenario: A narrative beside a newer version of its include

- **WHEN** `refunds-end-to-end@<e1>` includes `no-refund-over-the-total@<n1>`, accepted, `<n2>` amends `<n1>`, and ada accepts `refunds-end-to-end@<e1>` and `no-refund-over-the-total@<n2>` in one command
- **THEN** it exits 2 and names the narrative, `<n1>` and `<n2>`, and the log is as it was

#### Scenario: A narrative of the rule that remains

- **WHEN** `refunds-end-to-end@<e2>` includes `refund-within-payment@<r1>`, proposed, which supersedes three claims that the narrative does not include, and ada accepts `refunds-end-to-end@<e2>`
- **THEN** it exits 0, the one `accepted` entry names the narrative and `refund-within-payment@<r1>`, and each of the three claims is `superseded`

#### Scenario: Another program's accept

- **WHEN** another program commits an accept of rule set 16, signed by ada, that names `refunds-end-to-end@<e1>` and `refund-within-payment@<r1>`
- **THEN** the entry counts for nothing, and `boom log --json` names the include that it would take out of force
