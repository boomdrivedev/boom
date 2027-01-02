# Spec Delta

## ADDED Requirements

### Requirement: The page names each claim that an accept takes out of force

`boom page` SHALL name each claim that leaves force by the accept of a proposed version, as a link to `<name>@<version>` with its statement and its reason, beside the version that supersedes it: under its batch in the view "Waiting on you", under "To accept" on the page of a narrative, and on the page of the claim's version. The page of a version that a person accepted SHALL still give each claim that it superseded.

#### Scenario: A ruling that retires three claims

- **WHEN** `refund-within-payment@<r1>` supersedes three claims and waits, and `<base>/waiting` is asked for
- **THEN** its batch says that the accept takes 3 claims out of force, and gives each as a link with its statement and its reason, above the batch's acts

#### Scenario: A narrative's accept that retires a claim

- **WHEN** a proposed narrative includes `refund-within-payment@<r1>`, and the page of the narrative is asked for
- **THEN** "To accept" gives each claim that leaves force, with its reason, beside `refund-within-payment@<r1>`

#### Scenario: The page of the version

- **WHEN** `<base>/claims/refund-within-payment@<r1>` is asked for while the version waits, and again after a person accepted it
- **THEN** each page gives the three claims that it supersedes, each with its reason

#### Scenario: A reason that holds markup

- **WHEN** a reason is `<b>It follows.</b>`, and `<base>/waiting` is asked for
- **THEN** the page gives those characters as text

#### Scenario: A batch that retires nothing

- **WHEN** a ruling that supersedes no claim waits, and `<base>/waiting` is asked for
- **THEN** its batch says nothing of a claim that leaves force

### Requirement: The page marks a link to a claim that left force

Wherever `boom page` marks a link to a claim out of date, it SHALL mark a link to a claim that left force so too, and SHALL name the version that superseded it. This SHALL hold for a claim that a narrative includes, for each edge of a claim's version, and for each claim that names the claim shown.

#### Scenario: An included claim that left force

- **WHEN** an accepted narrative includes `no-refund-over-the-total@<n1>`, `refund-within-payment@<r1>` supersedes it, and the narrative's page is asked for
- **THEN** the box of the included claim says that it is out of date and names `refund-within-payment@<r1>`

#### Scenario: The edges of a claim's page

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, the claim left force, and the page of the decision and the page of `no-refund-over-the-total@<n1>` are asked for
- **THEN** the first marks the source out of date, and the second marks the decision's link out of date, each naming `refund-within-payment@<r1>`
