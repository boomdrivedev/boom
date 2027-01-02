# Spec Delta

## ADDED Requirements

### Requirement: The examples hold a deprecation

Together, Boom's examples SHALL hold a deprecation that counts and takes two claims out of force, one of which a narrative includes, and a deprecation that counts for nothing.

#### Scenario: Deprecations among the examples

- **WHEN** boom's tests read every example
- **THEN** they find a counted `v8.Deprecated` whose two versions are `deprecated` and keep their accept, and an uncounted one whose versions are not
