## ADDED Requirements

### Requirement: boom and its plugin are of one revision

Where Boom is on and both the package and the plugin give a `revision`, the module SHALL refuse a system in which the two revisions differ, with a failed assertion that names both revisions and both options. A package or a plugin that gives no revision SHALL not be refused for it. The module SHALL compare no versions.

#### Scenario: A boom and a plugin of two revisions

- **WHEN** Boom is on, and the host gives a package whose revision is `aaaaaaa` and a plugin whose revision is `bbbbbbb`
- **THEN** the system fails an assertion that names `services.boom.package`, `aaaaaaa`, `services.boom.plugin` and `bbbbbbb`

#### Scenario: A host's boom with no revision

- **WHEN** Boom is on, and the host gives a package that has no revision
- **THEN** the system fails no assertion

#### Scenario: Two versions of one revision

- **WHEN** Boom is on, and the host gives a package of version `9.9.9` and a plugin of version `9.9.8`, both of revision `aaaaaaa`
- **THEN** the system fails no assertion

## REMOVED Requirements

### Requirement: boom and its plugin are of one release

**Reason**: boom's flake gives boom and its plugin at one revision, and neither package gives a version (`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`), so the module compares revisions.
**Migration**: "boom and its plugin are of one revision". A host that gives its own package or plugin gives it a `revision` to have the module hold it to the other.
