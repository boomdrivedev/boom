# Spec Delta

## ADDED Requirements

### Requirement: Boom refuses an intent's version that holds a name of the list

`boom intent propose` and `boom intent split` SHALL refuse an intent's version that holds a name of the drive's private list in its name, its subject, its body or its provenance, before any key signs, as they refuse a claim's version. Boom SHALL name each place, never the name, exit 2 and append nothing.

#### Scenario: An intent whose subject names a client

- **WHEN** the store speaks versions 1, 2, 5 and 6, the drive's private list holds `Example Client`, and an agent proposes an intent whose subject holds `Example Client`
- **THEN** boom exits 2, names the subject as the place, does not give `Example Client`, and appends nothing

#### Scenario: A split into an intent whose subject names a client

- **WHEN** the store speaks versions 1, 2, 5 and 6, the list holds `Example Client`, and ada splits a proposed intent with `--into card-checkout=<a subject that holds Example Client>`
- **THEN** boom exits 2, names the subject of `card-checkout` as the place, does not give `Example Client`, and no key signs
