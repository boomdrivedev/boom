## MODIFIED Requirements

### Requirement: boom accept --waiting

`boom accept --waiting` SHALL give the batches that wait on a person, as the view "Waiting on you" of `boom page` gives them, each with its shape, its versions, its counts, its open notes and the command that accepts it, and SHALL take no target and no `--cause`. With no `--key` it SHALL exit 0 and append nothing. With `--key` it SHALL accept, in one entry that the key signs one time, each version of each batch that Boom does not refuse, and SHALL name each batch that it leaves out.

#### Scenario: The batches listed

- **WHEN** a narrative with one proposed claim, a cause with one version that names it, and one other proposed claim wait, and `boom accept --waiting --json` runs with no `--key`
- **THEN** it exits 0 and gives three batches, a narrative, a revision and a ruling, each with its command, and the log does not change

#### Scenario: The open notes of a batch listed

- **WHEN** chuck writes a note on paragraph 2 of a waiting narrative's version, and `boom accept --waiting --json` runs with no `--key`
- **THEN** the narrative's batch gives `notes` with the note in the judge's form of a note, and the answer's `format` is `boom-waiting/1`

#### Scenario: Nothing waits

- **WHEN** no version is proposed, and `boom accept --waiting` runs
- **THEN** it exits 0 and says that nothing waits on a person

#### Scenario: Each batch in one sign

- **WHEN** ada runs `boom accept --waiting --key <ada's key> --json` on those three batches
- **THEN** it exits 0, the key of ada signs one time, one `accepted` entry names each of the five versions, and `boom accept --waiting` then gives no batch

#### Scenario: A refused batch is left out

- **WHEN** a narrative that includes a rejected version waits beside a ruling, and ada runs `boom accept --waiting --key <ada's key>`
- **THEN** it exits 0, the entry names the ruling's version, the narrative stays proposed, and the answer names the narrative as left out with the rejected version
