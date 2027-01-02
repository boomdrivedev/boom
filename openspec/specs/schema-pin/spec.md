# schema-pin Specification

## Purpose
The one published schema set that boom's tree pins and builds its
store's events from, the one file that names the branch or the channel that
each pin of our other repositories comes from, and the check that fails a
schema file of boom's own.

## Requirements

### Requirement: Boom's tree pins one published schema set

Boom's devenv shell SHALL give one commit of `boomdrivedev/schemas`, which `devenv.yaml` names and `devenv.lock` locks by its hash. No build of boom SHALL read a branch of it. Boom's tests SHALL read boom's store schema from `stores/boom/` of that set and from nowhere else. Where the shell gives no set, a test that reads it SHALL fail, naming the variable `BOOM_PUBLISHED_SCHEMAS` and the devenv shell.

#### Scenario: The set that the shell gives

- **WHEN** boom's tests run in the devenv shell
- **THEN** weir's reader takes `stores/boom/` of the pinned set with no finding, and the versions that it reads are those of the generated Rust

#### Scenario: One commit

- **WHEN** boom's tests read the input `schemas` in `devenv.yaml` and `devenv.lock`
- **THEN** both name the same whole commit of `boomdrivedev/schemas`, and neither names a branch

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

### Requirement: One file names the branch that updates come from

`.config/headwater.toml` SHALL bind `boomdrivedev/schemas` to one branch, the one that updates of the pin come from. No other setting, spec, test or page of boom SHALL say which branch that is. `root:pins` SHALL run `headwater check`, which refuses a pinned set that the branch never held or that it cannot ask about.

#### Scenario: The branch named

- **WHEN** boom's tests read `.config/headwater.toml`
- **THEN** one entry binds `boomdrivedev/schemas`, and it names a branch

#### Scenario: The pin asked about

- **WHEN** `headwater check` reads boom's tree
- **THEN** it names the commit of `schemas` in `devenv.lock` and the branch that `.config/headwater.toml` names

### Requirement: Each producer that boom pins has one entry

`.config/headwater.toml` SHALL name each repository of ours that `devenv.yaml` or `Cargo.lock` pins, those of `boomdrivedev` and the fork that holds LiveStore's Rust crates, in one entry: a branch, or a channel of Timber. It SHALL name no other repository.

#### Scenario: The producers named

- **WHEN** boom's tests read `.config/headwater.toml`, `devenv.yaml` and `Cargo.lock`
- **THEN** the repositories that the entries name are those that the two files pin, each named one time, and each entry names a branch or a channel

### Requirement: A change of any pin runs the check of the pins

The inputs of `root:pins` SHALL hold `.config/headwater.toml` and each lock and manifest that `headwater check` reads a pin from: those of devenv, of the flake, of Cargo and of the site, and the workflows.

#### Scenario: The inputs of the task

- **WHEN** boom's tests read the inputs of `root:pins` in `moon.yml`
- **THEN** they hold each of those files

### Requirement: No gate holds a pin to its channel yet

The gate of `bolt/*` SHALL NOT require `root:pins`, by its name or by a tag that the task has. The gate of `main` SHALL NOT require it until an account outside our own holds data in Boomdrive and each Timber channel that `.config/headwater.toml` names has held a version.

#### Scenario: What each gate requires

- **WHEN** boom's tests read `.config/sluice.toml` and the tags of `root:pins`
- **THEN** neither `main` nor `bolt/*` requires `root:pins` or any tag that the task has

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
