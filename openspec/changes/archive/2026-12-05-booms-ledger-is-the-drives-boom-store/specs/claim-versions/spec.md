## MODIFIED Requirements

### Requirement: A claim and its name

A claim SHALL have one kind: `invariant`, `decision`, `assumption`, `term`, `context`, `narrative` or `outline`. The first proposal SHALL fix the kind and the name. A name SHALL be kebab case: lowercase letters and digits, in words that single hyphens join. Each version SHALL have a statement of one line. A decision and a narrative SHALL also have a body. Another kind MAY have one. A new version SHALL have no scenarios. An old version SHALL keep the scenarios that its entry holds.

#### Scenario: A claim proposed

- **WHEN** `boom propose invariant refund-within-payment "A refund never exceeds what the order was paid." --provenance run-1` runs
- **THEN** boom exits 0, and `boom show refund-within-payment --json` gives an invariant with one proposed version

#### Scenario: A name not in kebab case

- **WHEN** an agent proposes a claim with the name `Refund_Within`
- **THEN** boom exits 2 and says that a name is kebab case, and boom appends nothing

#### Scenario: No scenario

- **WHEN** an agent proposes an invariant with a statement and no other field
- **THEN** boom exits 0, and the proposal's entry holds no scenarios

#### Scenario: A statement of two lines

- **WHEN** an agent proposes a claim whose statement holds a line break
- **THEN** boom exits 2 and says that a statement is one line, and boom appends nothing

#### Scenario: History with no scenario

- **WHEN** an import proposes a superseded decision
- **THEN** boom proposes its version as history, with no scenarios

#### Scenario: A decision with no body

- **WHEN** an agent proposes a decision with no `--body`
- **THEN** boom exits 2 and says that a decision needs a body, and boom appends nothing

#### Scenario: An old version with scenarios

- **WHEN** another program commits to the store an old proposal entry that holds a scenario
- **THEN** the entry counts, and `boom show` gives the version with its scenario

#### Scenario: A term with no body

- **WHEN** an agent proposes a term with a meaning and no `--body`, for one repository
- **THEN** boom exits 0

#### Scenario: A context with no body

- **WHEN** an agent proposes a context with a statement, one glob and no `--body`
- **THEN** boom exits 0

#### Scenario: A narrative with its title and body

- **WHEN** an agent proposes a narrative with a title of one line and `--body`
- **THEN** boom exits 0, and `boom show <name> --json` gives the kind `narrative`

#### Scenario: An outline with its title

- **WHEN** an agent proposes an outline with a title of one line, `--view book`, one `--narrative` and no `--body`
- **THEN** boom exits 0, and `boom show <name> --json` gives the kind `outline`

### Requirement: A version names the accepted version that it supersedes

A version that supersedes SHALL store the edge `supersedes`, `<name>@<version>` of another claim, and MAY store a reason of one line. Both SHALL be part of its content. Boom SHALL count the version only where it and the claim that it names are each an invariant, a decision or an assumption, it holds no history, and the version that it names is the accepted version of its claim.

#### Scenario: The reason is part of the content

- **WHEN** an agent runs one supersession two times with one reason, and a third time with another reason
- **THEN** the first two runs give one version, and the log holds one `proposed` entry for it, and the third run gives a second version, with a different fingerprint

#### Scenario: A term superseded

- **WHEN** `owner` is an accepted term, and an agent runs `boom supersede owner registrar "A person who grants roles." --provenance run-2`
- **THEN** boom exits 2 and says that only an invariant, a decision or an assumption is superseded, and boom appends nothing

#### Scenario: A reason of two lines

- **WHEN** an agent runs `boom supersede` with a `--reason` that holds a line break
- **THEN** boom exits 2 and says that a reason is one line, and boom appends nothing

#### Scenario: A version no longer accepted, from another program

- **WHEN** `billing-owns-invoices@<b2>` amends `<b1>` and is accepted, and another program commits to the store a proposal of an invariant that supersedes `billing-owns-invoices@<b1>`
- **THEN** the entry counts for nothing, and its judgment names `billing-owns-invoices@<b2>` as the accepted version

### Requirement: The author withdraws a proposed version

`boom withdraw <name>@<version>... --reason <text>` SHALL append one `withdrawn` entry with no signature: an agent's with `--provenance`, or a person's with `--person`. Boom SHALL count it only when each version is proposed and its author withdraws it: an agent, a version that an agent proposed; a person, a version that this person proposed. Boom SHALL judge the entry whole. Boom SHALL refuse a withdrawal with no reason or with `--key`.

#### Scenario: An agent withdraws its proposal

- **WHEN** an agent proposed a version, and `boom withdraw <name>@<version> --reason "a duplicate" --provenance run-2 --json` runs
- **THEN** boom exits 0 and lists the version under `withdrawn`, the log gets one `withdrawn` entry of an agent with no signature, the version is `withdrawn`, and `boom accept --waiting` does not list it

#### Scenario: Several withdrawn together

- **WHEN** an agent proposed three versions, and `boom withdraw` names the three with one reason
- **THEN** boom exits 0, the log gets one `withdrawn` entry that names the three, and each is `withdrawn`

#### Scenario: A person withdraws their proposal

- **WHEN** ada proposed a version with ada's key, and `boom withdraw <name>@<version> --reason "no longer needed" --person ada` runs
- **THEN** boom exits 0, the entry names ada and carries no signature, and the version is `withdrawn`

#### Scenario: Another author's proposal

- **WHEN** ada proposed a version, and an agent, or bo with `--person bo`, withdraws it
- **THEN** boom exits 2 and says that only its author withdraws it, and boom appends nothing

#### Scenario: A version that is not proposed

- **WHEN** a version is accepted, and an agent withdraws it
- **THEN** boom exits 2 and says that only a proposed version is withdrawn, and boom appends nothing

#### Scenario: An old draft withdrawn

- **WHEN** `<v3>` amends the draft `<v2>`, and an agent withdraws `<v2>`
- **THEN** boom exits 2 and names `<v3>` as the draft that superseded it, and boom appends nothing

#### Scenario: One of several refused

- **WHEN** an agent withdraws two versions that an agent proposed and one version that is accepted
- **THEN** boom exits 2 and names the accepted version, and each of the two stays `proposed`

#### Scenario: No reason

- **WHEN** `boom withdraw <name>@<version> --provenance run-2` runs with no `--reason`
- **THEN** boom exits 2 and says that a withdrawal gives its reason, and boom appends nothing

#### Scenario: A key given

- **WHEN** `boom withdraw <name>@<version> --reason "a duplicate" --key <ada's key>` runs
- **THEN** boom exits 2 and says that a withdrawal carries no signature, and boom appends nothing

#### Scenario: Withdrawn again

- **WHEN** an agent withdraws a version, then runs the same withdrawal again
- **THEN** the second run exits 0, and the log does not change

#### Scenario: A withdrawal from another program

- **WHEN** another program commits to the store a `withdrawn` entry of an agent that names a version that a person proposed
- **THEN** the entry counts for nothing, and the version stays `proposed`
