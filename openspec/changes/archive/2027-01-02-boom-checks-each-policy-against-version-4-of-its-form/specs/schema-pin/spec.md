# Spec Delta

## ADDED Requirements

### Requirement: Boom reads the policy format of the pinned set

Boom SHALL hold policies to the schema of the newest version under `formats/policy/` of the pinned set, `policy.schema.json`, byte for byte, which one command, `moon run boom:policy-format`, writes into Boom's source. No build of boom SHALL read the set for it, and Boom's tree SHALL hold no schema file of it. A test SHALL fail where Boom's source is not what the command writes from the set that the shell gives, and name the command.

#### Scenario: The format that Boom holds

- **WHEN** boom's tests run in the devenv shell
- **THEN** the format and the schema in Boom's source are the newest version and its file in the pinned set

#### Scenario: Another schema

- **WHEN** the test compares a copy of Boom's source with one letter of the schema changed
- **THEN** it finds the difference, and names `moon run boom:policy-format`

#### Scenario: A set with a newer format

- **WHEN** a set holds a version 5 of the format beside version 4, and the command runs on it
- **THEN** it writes version 5
