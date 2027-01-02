# Spec Delta

## ADDED Requirements

### Requirement: A link to a claim that left force is out of date

Boom SHALL mark a link to a claim out of date where the claim has no accepted version and a version of it stood, and SHALL name the version that superseded the claim. This SHALL hold wherever boom marks a link to a claim: each edge and each included claim of `boom show`, a covered claim of a change record, and a claim of `boom lineage`. With `--json`, the link SHALL give `out_of_date` true, `accepted` null and `superseded_by`.

#### Scenario: A source that left force

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, a person accepts `refund-within-payment@<r1>`, which supersedes it, and `boom show <decision>@<version>` runs, and then with `--json`
- **THEN** boom marks the edge out of date and says that `refund-within-payment@<r1>` superseded the claim, and the edge of the JSON gives `out_of_date` true, `accepted` null and `superseded_by` `refund-within-payment@<r1>`

#### Scenario: An include and a cause that left force

- **WHEN** an accepted narrative includes `no-refund-over-the-total@<n1>`, a version of another claim names it as its cause, and it then leaves force
- **THEN** `boom show` marks the include of the narrative and the cause of the version out of date, each naming `refund-within-payment@<r1>`

#### Scenario: A covered claim that left force

- **WHEN** an approval and a change record cover `no-refund-over-the-total@<n1>`, and it then leaves force
- **THEN** `boom lineage <the approval>` and `boom show <repository>:<change>` each mark the claim out of date, naming `refund-within-payment@<r1>`

#### Scenario: A link behind a claim that moved on and then left force

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, a person accepts `<n2>` that amends `<n1>`, and `refund-within-payment@<r1>` then supersedes `<n2>`
- **THEN** `boom show` marks the source out of date, naming `refund-within-payment@<r1>`

#### Scenario: A link to a claim that came back

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, the claim leaves force, and a person accepts a first version `<m1>` of it
- **THEN** `boom show` marks the source out of date, with `<m1>` as the accepted version

#### Scenario: A link to a draft

- **WHEN** a decision names `<d1>`, a draft of a claim with no accepted version, as a source, and `<d2>` amends `<d1>`
- **THEN** `boom show` does not mark the source out of date

## MODIFIED Requirements

### Requirement: A version names the intent versions it came from

`boom propose` and `boom supersede` SHALL take `--intent`, `<name>` or `<name>@<version>` of an intent of the store, any number of times. A name SHALL store the intent's words, or its newest version where no version of it is `accepted`. The version's entry SHALL hold them as `intents`, each intent one time, in the order given. Boom SHALL refuse an intent version that the log does not hold, and append nothing.

#### Scenario: A claim from an intent

- **WHEN** the store holds the intent `orders-ship-in-a-day` with its words `<v1>`, and an agent runs `boom propose invariant each-order-ships-in-a-day "<statement>" --intent orders-ship-in-a-day --provenance run-1`
- **THEN** boom exits 0, and the entry of the proposal holds `intents` `["orders-ship-in-a-day@<v1>"]`

#### Scenario: One intent given two times

- **WHEN** an agent proposes a claim with `--intent orders-ship-in-a-day@<v1>` two times
- **THEN** the entry of the proposal holds `orders-ship-in-a-day@<v1>` one time

#### Scenario: Two versions of one intent

- **WHEN** an agent proposes a claim with `--intent orders-ship-in-a-day@<v1> --intent orders-ship-in-a-day@<v2>`
- **THEN** boom exits 2, says that a version names each intent one time, and appends nothing

#### Scenario: An intent that the log does not hold

- **WHEN** an agent proposes a claim with `--intent no-such-intent`
- **THEN** boom exits 2, says that no intent holds the name, and appends nothing

#### Scenario: A supersession from an intent

- **WHEN** an agent runs `boom supersede` of an accepted decision with `--reason` and `--intent orders-ship-in-a-day`
- **THEN** boom exits 0, and the entry of the new version holds `intents` with the intent's words
