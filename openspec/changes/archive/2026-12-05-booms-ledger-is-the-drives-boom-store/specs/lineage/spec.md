## MODIFIED Requirements

### Requirement: Boom judges another tool's entry by its form, its actor and its links

Boom SHALL judge an entry of another tool's type by its form, its actor and its links, and by nothing else. Its actor SHALL be an agent with its provenance, or a person that the store registers, named with `--person <name>`. Boom SHALL refuse such an entry with a signature, and one of a person whom the store does not register.

#### Scenario: A person's hold

- **WHEN** the store registers ada, the log holds the `approved` entry `<a>`, and `boom append planning.held --link <a> --person ada` runs
- **THEN** boom exits 0, and the entry names ada and holds no signature

#### Scenario: A person the store does not register

- **WHEN** `boom append planning.held --person bo` runs, and the store does not register bo
- **THEN** boom exits 2 and names bo, and boom appends nothing

#### Scenario: A signed entry of another tool, appended by hand

- **WHEN** another program commits to the store an entry of the act `sluice.landed` with a signature
- **THEN** boom counts it for nothing, and `boom log --json` says that the key signs no entry of another tool

#### Scenario: Both an agent and a person

- **WHEN** `boom append planning.held --person ada --provenance run-1` runs
- **THEN** boom exits 2 and says that an entry has one actor, and boom appends nothing
