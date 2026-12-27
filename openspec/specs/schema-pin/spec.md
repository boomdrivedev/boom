# schema-pin Specification

## Purpose
The one published schema set that boom's tree pins and builds its
store's events from, the check that holds the pin on main to the stable
branch, and the check that fails a schema file of boom's own.

## Requirements

### Requirement: Boom's tree pins one published schema set

Boom's devenv shell SHALL give one commit of `boomdrivedev/schemas`, which `devenv.yaml` names and `devenv.lock` locks by its hash. Boom's tests SHALL read boom's store schema from `stores/boom/` of that set and from nowhere else. Where the shell gives no set, a test that reads it SHALL fail, naming the variable `BOOM_PUBLISHED_SCHEMAS` and the devenv shell.

#### Scenario: The set that the shell gives

- **WHEN** boom's tests run in the devenv shell
- **THEN** weir's reader takes `stores/boom/` of the pinned set with no finding, and the versions that it reads are those of the generated Rust

#### Scenario: No set given

- **WHEN** the helper that finds the set reads an unset value, and then an empty one
- **THEN** each fails, naming `BOOM_PUBLISHED_SCHEMAS` and the devenv shell

### Requirement: The gate fails a schema file of boom's own

The gate of `main` and of each bolt SHALL fail each JSON file in boom's tree that names an event's permission, `x-permission`, at its root, whatever its folder, and SHALL name the file. It SHALL fail a JSON file that does not parse, naming it.

#### Scenario: Boom's tree

- **WHEN** `root:schemas` runs on boom's tree
- **THEN** it passes

#### Scenario: A schema folder of boom's own

- **WHEN** a tree tracks `schema/v1/Proposed.schema.json`, an event's file of the published set, and the check runs
- **THEN** it fails, naming `schema/v1/Proposed.schema.json`

#### Scenario: A schema file in a folder of another name

- **WHEN** a tree tracks the same file as `docs/events/Proposed.json`, and the check runs
- **THEN** it fails, naming `docs/events/Proposed.json`

#### Scenario: A JSON file that does not parse

- **WHEN** a tree tracks `examples/broken.json`, which is no JSON, and the check runs
- **THEN** it fails, naming `examples/broken.json`

### Requirement: Main pins a set of the stable branch alone

`.config/headwater.toml` SHALL name `stable` as the branch of `boomdrivedev/schemas`. Once `boomdrivedev/schemas` has a branch `stable`, the gate of `main` SHALL require `root:pins`, and until then it SHALL NOT. `root:pins` SHALL run `headwater check` and refuse a pinned set that the branch never held or that it cannot ask about. It SHALL run for each change of the pin or of the branch named.

#### Scenario: What main's gate requires

- **WHEN** `boomdrivedev/schemas` has a branch `stable`, and boom's tests read `.config/sluice.toml` and `.config/headwater.toml`
- **THEN** `main` requires `root:pins` on a host, the gate's runs reach the network, and `boomdrivedev/schemas` is bound to the branch `stable`

#### Scenario: The pin asked about

- **WHEN** `headwater check` reads boom's tree
- **THEN** it names the commit of `schemas` in `devenv.lock` and the branch `stable`

### Requirement: A bolt may pin a beta set

The gate of `bolt/*` SHALL NOT require `root:pins`, by its name or by a tag that a bolt requires, so a bolt may pin a set of the `beta` branch.

#### Scenario: What a bolt's gate requires

- **WHEN** boom's tests read `.config/sluice.toml` and the tags of `root:pins`
- **THEN** `bolt/*` requires neither `root:pins` nor any tag that the task has
