# Spec Delta

## ADDED Requirements

### Requirement: The accept of a correlation id takes the elaboration's versions

`boom accept --correlation <id> --key <key>` SHALL accept, in one entry that the key signs one time, each proposed version that carries the id, in the order proposed, and after a narrative each proposed version that it includes. It SHALL take one version as it takes several. `--correlation` SHALL be given more than one time and stand beside targets and `--cause`, and not beside `--waiting`. Where no proposed version carries an id, Boom SHALL exit 2, name the id and append nothing.

#### Scenario: Six versions in one sign

- **WHEN** four claims and two narratives of one id wait, and ada runs `boom accept --correlation <id> --key <ada's key> --json`
- **THEN** boom exits 0, ada's key signs one time, and one `accepted` entry names the six versions

#### Scenario: A version that its author withdrew

- **WHEN** two versions of an id wait and a third is withdrawn, and ada accepts the id
- **THEN** the entry names the two alone

#### Scenario: An elaboration beside a ruling

- **WHEN** ada runs `boom accept <ruling>@<v> --correlation run-a --key <ada's key>`
- **THEN** one entry names the ruling's version and then each waiting version of `run-a`

#### Scenario: An id with nothing that waits

- **WHEN** ada runs `boom accept --correlation run-z --key <ada's key>`, and no proposed version carries `run-z`
- **THEN** boom exits 2 and names `run-z`, the key signs nothing, and the log is as before

### Requirement: A command quotes a correlation id

Each command that Boom gives for an elaboration's batch SHALL be `boom accept --correlation=<id>` where the id holds a character that a shell reads or begins with `-`, with the id in single quotes, and `boom accept --correlation <id>` otherwise. A shell that runs it SHALL give Boom the id as it is stored.

#### Scenario: An id with a space and a quote

- **WHEN** two versions of the id `Ada's refunds; round 2` wait, and boom's test runs the `command` of `boom accept --waiting --json` through a shell
- **THEN** the command accepts the two versions, and the shell runs nothing else
