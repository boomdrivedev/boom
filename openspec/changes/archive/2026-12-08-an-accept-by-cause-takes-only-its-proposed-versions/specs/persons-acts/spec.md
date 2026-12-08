## MODIFIED Requirements

### Requirement: The accept of a cause takes its revision

`boom accept --cause <name>@<version> --key <key>` SHALL put in one entry the cause, where it is proposed, then each version whose edge `cause` names it and whose status is proposed, in the order of the entries that proposed them, as the cause's batch takes them. A version that names the cause and is accepted SHALL stay as it is, unsigned and unnamed. Boom SHALL refuse a cause that is rejected, superseded or deprecated, and a cause that no version names, and SHALL append nothing.

#### Scenario: A cause and its two versions

- **WHEN** `names-no-plan@<v>` is proposed, `money-has-currency@<v2>` and `status-read-from-events@<v2>` each amend an accepted version with `--cause names-no-plan@<v>`, and ada runs `boom accept --cause names-no-plan@<v> --key <ada's key> --json`
- **THEN** it exits 0, the one `accepted` entry names `names-no-plan@<v>`, `money-has-currency@<v2>` and `status-read-from-events@<v2>`, and each of the two amended claims has its new version accepted

#### Scenario: A superseded draft is left out

- **WHEN** a newer draft of `money-has-currency` with the same cause supersedes `money-has-currency@<v2>`, and ada accepts `--cause names-no-plan@<v>`
- **THEN** the entry names the newer draft, and not `money-has-currency@<v2>`

#### Scenario: A cause that no version names

- **WHEN** ada runs `boom accept --cause money-has-currency@<v> --key <ada's key>`, and no version names it as its cause
- **THEN** it exits 2 and says that no version names `money-has-currency@<v>` as its cause, and the log is as it was

#### Scenario: An accepted version that names the cause

- **WHEN** `money-has-currency@<v1>` names `names-no-plan@<v>` as its cause and is accepted, `money-has-currency@<v2>` amends it with the same cause, and ada runs `boom accept --cause names-no-plan@<v> --key <ada's key> --json`
- **THEN** it exits 0, `boom accept --waiting` gave the cause's batch as `money-has-currency@<v2>` alone, the one `accepted` entry names `money-has-currency@<v2>` alone, and the answer lists `money-has-currency@<v2>` and `names-no-plan@<v>`
