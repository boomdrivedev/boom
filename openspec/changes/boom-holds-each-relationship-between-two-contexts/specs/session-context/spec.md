# Spec Delta

## MODIFIED Requirements

### Requirement: The rules of a context come before the first edit in it

A context of the file is new when the record of the session does not hold it, and an accepted claim binds it or an accepted relationship names it. For each new context, the hook SHALL stop the edit with `permissionDecision` `deny`. The reason SHALL give the context, the line of each accepted relationship that names it, each of its rules with its body, and its decisions and assumptions by name. It SHALL tell the agent to make the edit again. The hook SHALL put each such context into the record.

#### Scenario: The first edit in a context

- **WHEN** a session edits `crates/sluice/src/host_process/forge.rs` of `sluice` for the first time, and the accepted context `sluice-host` has the glob `sluice:crates/sluice/src/host_process/**` and 4 rules
- **THEN** the hook stops the edit. The reason gives the 4 rules, each with its statement and its body, and tells the agent to make the edit again

#### Scenario: The edit made again

- **WHEN** the agent then makes the same edit again
- **THEN** the hook exits 0 with nothing on standard output

#### Scenario: Another file of the same context

- **WHEN** the session then edits `crates/sluice/src/host_process/runs.rs`
- **THEN** the hook exits 0 with nothing on standard output

#### Scenario: A file in no context

- **WHEN** a session edits `README.md` of `sluice`, and no accepted context has a glob that matches it
- **THEN** the hook exits 0 with nothing on standard output

#### Scenario: A context with no claim

- **WHEN** a session edits a file in the accepted context `sluice-site`, no accepted claim binds `sluice-site`, and no accepted relationship names it
- **THEN** the hook exits 0 with nothing on standard output, and the record of the session does not hold `sluice-site`

#### Scenario: A file in two contexts

- **WHEN** a file falls in `sluice-host` and `sluice-reader`, and the record of the session holds `sluice-host`
- **THEN** the reason gives the rules of `sluice-reader` only

#### Scenario: A context with a relationship and a rule

- **WHEN** a session edits a file of `checkout` for the first time, one rule binds `checkout`, and an accepted relationship puts `catalog` upstream of it
- **THEN** the reason gives the relationship's name, version and line, and then the rule with its body

#### Scenario: A context with a relationship alone

- **WHEN** a session edits a file of `checkout` for the first time, no accepted claim binds `checkout`, and an accepted relationship names it
- **THEN** the hook stops the edit, the reason gives the relationship's line, and the record of the session holds `checkout`

#### Scenario: Two relationships of the same two contexts

- **WHEN** a session edits a file of `checkout` for the first time, and two accepted relationships join `catalog` and `checkout`, each with a term
- **THEN** the reason gives one line for each, by name

#### Scenario: A relationship that waits

- **WHEN** a session edits a file of `checkout`, no accepted claim binds it, and the only relationship that names it waits
- **THEN** the hook exits 0 with nothing on standard output
