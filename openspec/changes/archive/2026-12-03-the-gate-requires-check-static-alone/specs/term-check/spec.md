## RENAMED Requirements

- FROM: `### Requirement: The gate checks the files that a change touches`
- TO: `### Requirement: The terms task checks the files that a change touches`

## MODIFIED Requirements

### Requirement: The terms task checks the files that a change touches

The terms task, `root:terms`, SHALL run `boom terms check` on each file that a change adds or modifies. The task SHALL find those files from the difference between the change and the branch that it lands on. The task SHALL skip the files under `openspec/changes/archive/`, and the files that the change deletes. The task SHALL fail when the check exits 2, and name each old word.

#### Scenario: A change that adds an old word

- **WHEN** a change adds `The keeper signs.` to `README.md` of `boom`, and the terms task runs <!-- boom: allow keeper -->
- **THEN** the terms task fails, and names `README.md`, the line, `keeper` and `owner` <!-- boom: allow keeper -->

#### Scenario: An old word that the change does not touch

- **WHEN** `docs/old.md` of `boom` holds `keeper`, and a change does not touch `docs/old.md` <!-- boom: allow keeper -->
- **THEN** the terms task does not read `docs/old.md`, and passes

#### Scenario: An archived change

- **WHEN** a change archives an OpenSpec change whose words hold `keeper` <!-- boom: allow keeper -->
- **THEN** the terms task skips the files under `openspec/changes/archive/`, and passes
