# Spec Delta

## MODIFIED Requirements

### Requirement: A person's act signs with the key of the settings

`boom accept`, `boom reject`, `boom approve`, `boom register`, `boom key add`, `boom key remove`, `boom repo add`, `boom repo set`, `boom note`, `boom intent yes`, `boom intent drop`, `boom intent split`, `boom intent done`, `boom intent reopen` and `boom intent cancel` SHALL sign with the key of Boom's settings where no `--key` is given. `boom propose`, `boom intent propose` and `boom accept --waiting` SHALL take only `--key`.

#### Scenario: An accept with no --key

- **WHEN** the settings name ada's key, and ada runs `boom accept <narrative>@<version>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and one `accepted` entry names the narrative and each proposed version that it includes

#### Scenario: The batches listed with a key in the settings

- **WHEN** the settings name ada's key, and `boom accept --waiting` runs with no `--key`
- **THEN** it exits 0, gives each batch with its command and no `--key`, and the log does not change

#### Scenario: A key added with no --key

- **WHEN** the settings name ada's key, and ada runs `boom key add bo <bo's passkey's public key>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and the `key_added` entry names ada

#### Scenario: A yes to an intent with no --key

- **WHEN** the settings name ada's key, an agent's version of an intent waits, and ada runs `boom intent yes <name>@<version>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and the `intent_answered` entry names ada

#### Scenario: An intent proposed with no --key

- **WHEN** the settings name ada's key, and `boom intent propose <name> "<subject>"` runs with neither `--key` nor `--provenance`
- **THEN** it exits 2, says that an agent's proposal names its provenance, and no key signs
