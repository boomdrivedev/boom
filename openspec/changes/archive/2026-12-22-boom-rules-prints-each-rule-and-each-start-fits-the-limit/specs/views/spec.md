# Spec Delta

## MODIFIED Requirements

### Requirement: An outline is judged by a person and never checked

A person SHALL accept or reject a version of an outline with `boom accept` or `boom reject` and a key, as each claim. No hook SHALL give an outline. Session start SHALL give no line for an outline.

#### Scenario: An outline accepted with its narratives

- **WHEN** an agent proposes a narrative and an outline that holds it, and ada runs `boom accept` with the two versions and ada's key
- **THEN** boom exits 0, the key signs one time, and the two versions are accepted

#### Scenario: Session start gives no outline

- **WHEN** an outline and an invariant of the whole system are accepted, and a session starts in a worktree of `shop`
- **THEN** the text says that 1 rule binds the repository, and no line names the outline
