# Spec Delta

## ADDED Requirements

### Requirement: The plugin has a guide to contexts and context maps

The skill `proposing-claims` SHALL hold `context-maps.md`, a guide that says what a context is, what a context map says, and how to draw and change one in a design, with a part of the map of the family's own tools as its example. The skill SHALL say that a context is a part of the system with one responsibility and its own words, and SHALL send an agent that proposes a context or a relationship to the guide first. No task SHALL read the words of the guide.

#### Scenario: The guide at its path

- **WHEN** the plugin's test lists the files of `skills/`
- **THEN** it finds `proposing-claims/context-maps.md`, and it does not read it

#### Scenario: A plugin without the guide

- **WHEN** the plugin's test runs over a copy of the plugin that lacks `skills/proposing-claims/context-maps.md`
- **THEN** it exits 1, and its standard error names `skills/proposing-claims/context-maps.md`

#### Scenario: The plugin with its guide validated

- **WHEN** the pinned Claude Code validates strictly the plugin's folder, with the guide in it
- **THEN** it passes
