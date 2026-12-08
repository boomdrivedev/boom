## RENAMED Requirements

- FROM: `### Requirement: Only a withdrawal counts with no signature`
- TO: `### Requirement: Only a withdrawal and a send count with no signature`

## MODIFIED Requirements

### Requirement: Only a withdrawal and a send count with no signature

The judge SHALL count an entry of a person with no signature only if its act is `withdrawn`, `sent` of rule set 6 or later, or `noted` of rule set 0 or 1. The store SHALL register the person before that entry. An entry of an agent with the act `noted` SHALL count for nothing.

#### Scenario: An unsigned accept

- **WHEN** another program commits to the store an `accepted` entry of chuck with no signature
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: A note from an agent

- **WHEN** another program commits to the store a `noted` entry whose actor is an agent
- **THEN** the entry counts for nothing, and `boom show` gives no note

#### Scenario: A signed withdrawal

- **WHEN** another program commits to the store a `withdrawn` entry of chuck, signed by chuck's key, that names a version chuck proposed
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: An unsigned note of rule set 2

- **WHEN** another program commits to the store a `noted` entry of chuck of rule set 2 with no signature
- **THEN** the entry counts for nothing, and `boom log --json` says that a note is signed

#### Scenario: An unsigned send of rule set 6

- **WHEN** another program commits to the store a `sent` entry of chuck of rule set 6 with no signature that names chuck's one note not yet sent
- **THEN** the entry counts, and `boom send` then says that no note waits to be sent
