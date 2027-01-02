# Spec Delta

## ADDED Requirements

### Requirement: A person deprecates accepted claims

`boom deprecate <name>@<version>... --reason <text> --key <key>` SHALL take one or more accepted versions of claims of any kind out of force, with nothing in their place, in one `v8.Deprecated` entry of rule set 16 that a person's key signs one time. Each version SHALL have the status `deprecated` and keep its accept, and its claim SHALL have no accepted version and bind nothing. A name that left force this way SHALL come back as a first version alone.

#### Scenario: Three claims in one act

- **WHEN** ada deprecates two accepted invariants and an accepted decision in one command
- **THEN** her key signs one time, the log has one new entry, which counts, each version is `deprecated`, no claim of the three has an accepted version, and `boom verify` builds no view again

#### Scenario: The readers of accepted claims

- **WHEN** ada deprecated two of the three accepted rules of `shop`
- **THEN** `boom rules`, `boom query` and `boom search` for `shop` give the third alone, and the numbers at a session's start leave out the two

#### Scenario: A narrative deprecated

- **WHEN** ada deprecates an accepted narrative that no outline holds
- **THEN** the design book does not give it

### Requirement: A deprecation takes each version it names or none

Where one of the versions that a deprecation names is not the accepted version of its claim, Boom SHALL name it and its status, no key SHALL sign, and Boom SHALL append nothing.

#### Scenario: One of three moved on

- **WHEN** ada names three versions, and a newer version of one of the claims is accepted
- **THEN** boom exits 2 and names the old version, its status and the accepted one, no key signs, the log is as it was, and each claim stays in force

### Requirement: Only a person deprecates a claim

Boom SHALL refuse a deprecation with no person's key, and SHALL append nothing. An agent's deprecation, an unsigned one, and one of an earlier rule set than 16 SHALL count for nothing.

#### Scenario: No person

- **WHEN** `boom deprecate` runs with `--provenance`, or with no key where Boom's settings name none
- **THEN** it exits 2 and says that only a person deprecates a claim, and nothing is appended

#### Scenario: Another program's act

- **WHEN** another program commits a deprecation by an agent, one by ada with no signature, and one of rule set 15 that her key signed
- **THEN** each counts for nothing, and the claim stays accepted

### Requirement: The person reads what a deprecation leaves behind

Before the key signs, `boom deprecate` SHALL give each claim that leaves force with its kind and its statement, the reason, and under each claim each accepted or waiting version that names it: as a source, a cause or an include, in an outline or a relationship, as what it changes, supersedes, amends or binds. Boom SHALL refuse nothing for these, and SHALL leave each as it is, but a context.

#### Scenario: A rule that a narrative includes

- **WHEN** an accepted narrative includes `no-refund-over-the-total@<n1>`, a version that waits names it as its source, another that waits amends it, and ada deprecates it
- **THEN** boom gives the three with their status before her key signs, the act counts, and each of the three keeps its status

### Requirement: A context is deprecated with what names it

A deprecation that names a context SHALL name each accepted relationship that joins the context and each accepted term that binds it, or Boom SHALL refuse it and name each one that it lacks.

#### Scenario: A context with a relationship

- **WHEN** ada deprecates the context `catalog` alone, which an accepted relationship joins to `checkout`, and then both in one act
- **THEN** boom refuses the first and names the relationship, and the second takes both out of force

### Requirement: boom show says who deprecated a version

`boom show` SHALL give a version that a person deprecated with that person, the entry, the time and the reason, in its words and, with `--json`, as `deprecated`, beside its accept. The pages of `boom page` SHALL say the same. A version that no person deprecated SHALL have no such field.

#### Scenario: A deprecated version shown

- **WHEN** ada deprecated `no-refund-over-the-total@<n1>`, and `boom show` gives the claim, and then the version
- **THEN** each says that ada deprecated it, the day, the entry and the reason
