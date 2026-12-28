## MODIFIED Requirements

### Requirement: The plugin and its marketplace

boom SHALL ship a Claude Code plugin named `boom`, whose manifest names no version, listed in a marketplace named `boom` at the tree's root by its folder and with no version. The plugin and the marketplace SHALL each pass the pinned Claude Code's strict validation of a copy whose manifest names a version, as the manifest of a package does.

#### Scenario: The plugin validated

- **WHEN** the pinned Claude Code validates strictly a copy of the plugin's folder whose manifest names a version
- **THEN** it passes

#### Scenario: The marketplace validated

- **WHEN** the pinned Claude Code validates strictly a copy of the marketplace and the plugin's folder whose manifest names a version
- **THEN** it passes, the marketplace listing the plugin `boom`

#### Scenario: The manifest names no version

- **WHEN** the plugin's manifest in the tree is read
- **THEN** it holds no `version`, and the marketplace's entry for `boom` holds none
