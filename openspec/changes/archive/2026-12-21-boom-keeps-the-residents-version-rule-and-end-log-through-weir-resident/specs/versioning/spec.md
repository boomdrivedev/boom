## RENAMED Requirements

- FROM: `### Requirement: Versions are ordered by their release numbers, and no version is the oldest`
- TO: `### Requirement: Versions are ordered by SemVer precedence, and no version is the oldest`

## MODIFIED Requirements

### Requirement: A running boom reads its version beside its executable

A running boom SHALL read its version from the file `boom.version` in the folder of its executable, found through every link: one line of a SemVer version with no build metadata, a prerelease among them, a newline after it allowed, as weir-resident reads a tool's version. A boom SHALL have no version where the file is absent or holds anything else. No variable of the environment and no argument SHALL give it a version.

#### Scenario: A version beside the binary

- **WHEN** a copy of the built binary runs `boom mcp` with `boom.version` beside it holding `9.8.7` and a newline
- **THEN** the `serverInfo` of its answer to `initialize` gives the version `9.8.7`

#### Scenario: A prerelease beside the binary

- **WHEN** a copy of the built binary runs `boom mcp` with `boom.version` beside it holding `0.45.3-pre.2` and a newline
- **THEN** the `serverInfo` of its answer to `initialize` gives the version `0.45.3-pre.2`

#### Scenario: No version

- **WHEN** the file beside the binary is absent, holds `9.8`, `v9.8.7`, `9.8.7+build.1` or `09.8.7`, or holds `9.8.7` with two newlines after it
- **THEN** boom has no version, and `serverInfo` gives the version as the empty string

#### Scenario: Through a link

- **WHEN** a link in another folder names a copy of the built binary that has `boom.version` beside it holding `9.8.7`, and boom runs through the link
- **THEN** its version is `9.8.7`

### Requirement: The flake's withVersion writes the version beside the binary

The flake's `boom` package of each system SHALL give `withVersion`, which takes a version as a running boom reads it, a prerelease among them, and gives the package `boom` at that version. It SHALL hold each file of the package, `bin/boom` as the same bytes, and `bin/boom.version` holding the version, and carry the package's `revision`. It SHALL build nothing of boom's. A text that boom reads as no version SHALL fail its evaluation, naming it.

#### Scenario: A version's tag

- **WHEN** `packages.<system>.boom.withVersion "98.76.54"` is evaluated
- **THEN** its `version` is `98.76.54`, its `revision` is the package's, its build copies the package's files and writes `98.76.54` to `bin/boom.version`, and it compiles nothing ("withVersion writes the version beside the binary" in `nix/tests/packages.nix`)

#### Scenario: A prerelease

- **WHEN** `packages.<system>.boom.withVersion "0.45.3-pre.2"` is evaluated
- **THEN** its `version` is `0.45.3-pre.2`, its `revision` is the package's, its build copies the package's files and writes `0.45.3-pre.2` to `bin/boom.version`, and it compiles nothing ("withVersion writes a prerelease beside the binary" in `nix/tests/packages.nix`)

#### Scenario: Not a version

- **WHEN** `packages.<system>.boom.withVersion "0.88"`, `"v0.45.3"` or `"0.45.3+build.1"` is evaluated
- **THEN** the evaluation fails, naming the text

#### Scenario: The flake takes what boom reads

- **WHEN** each text of `nix/tests/versions.toml` is given to `withVersion`, and to the reading of `boom.version`
- **THEN** `withVersion` evaluates for each text that the table marks a version and fails for each other ("withVersion takes what boom reads" in `nix/tests/packages.nix`), and boom reads as a version exactly the texts that the table marks so

### Requirement: A package at a newer version ends an older package's boom host

An installer that takes boom at a version's tag SHALL give that tag's version, with no `v`, to `withVersion`. A command of that package SHALL then have a `boom host` of an older package take over, and use a `boom host` of a newer package as it is. A `boom host` of a package older than the newest that has run as `boom host` SHALL start none.

#### Scenario: A newer package's command ends an older package's boom host

- **WHEN** a `boom host` runs from a package whose `boom.version` holds `0.44.0`, and a command of a package whose `boom.version` holds `0.45.0` reads the same folder's store
- **THEN** that `boom host` ends at the command's ask to take over, with no kill, the last line of its log says `ends: 0.45.0 takes over`, and the command reads the store alone

#### Scenario: An older package's command uses a newer package's boom host

- **WHEN** a `boom host` runs from a package whose `boom.version` holds `0.45.0`, and a command of a package whose `boom.version` holds `0.44.0` reads the same folder's store
- **THEN** the command reads through that `boom host`, which runs on, and its log says no end

#### Scenario: An older package's boom host after a newer one

- **WHEN** a `boom host` from a package whose `boom.version` holds `0.45.0` has run and ended, and `boom host` of a package whose `boom.version` holds `0.44.0` starts for the same folder
- **THEN** it exits 3, naming `0.45.0`

### Requirement: Versions are ordered by SemVer precedence, and no version is the oldest

boom SHALL order two versions by SemVer precedence, as weir-resident orders a tool's versions: release numbers major first, and a prerelease below its release. A boom of no version SHALL be older than a boom of any version, and two booms of no version SHALL be of one age.

#### Scenario: The order

- **WHEN** `0.43.0` is compared with `0.44.0`, `0.43.0` with `0.43.0`, no version with `0.1.0`, and no version with no version
- **THEN** the first is older, the second are of one age, the third is older, and the fourth are of one age

#### Scenario: A prerelease

- **WHEN** `0.45.3-pre.2` is compared with `0.45.2`, with `0.45.3` and with `0.45.3-pre.10`, and `0.31.0-bolt.flume-reads-its-store.2` with `0.30.2` and with `0.31.0`
- **THEN** `0.45.3-pre.2` is newer than `0.45.2` and older than `0.45.3` and than `0.45.3-pre.10`, and the bolt's prerelease is newer than `0.30.2` and older than `0.31.0`
