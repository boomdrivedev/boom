# command-line Specification

## Purpose
How every boom command is called and answers: its arguments, its one
JSON object, its exit codes, no prompt, and a repeated write that adds
nothing, so an agent or another tool can call boom and read its answer
(interview: `one-engine-every-command-json`, `exit-codes`,
`json-versioned-additive`, `no-prompts-repeats-add-nothing`).

## Requirements

### Requirement: The commands

Boom SHALL offer `init`, `register`, `propose`, `accept`, `reject`, `approve`, `record change`, `append`, `show`, `log`, `lineage`, `verify`, `import adr`, `import rules`, `import ledger`, `repo add`, `repo set`, `repo show`, `rules`, `terms check`, `note`, `withdraw`, `wait`, `page`, `host`, `status`, `hook session-start` and `hook pre-tool-use`. Each but `hook`, `page` and `host` SHALL take `--json`. Boom SHALL keep `boom --version`. Each SHALL be a thin command line over the library's engine.

#### Scenario: The version

- **WHEN** `boom --version` runs with no `boom.version` beside the binary
- **THEN** boom prints `boom tree <tree>, built by <compiler> for <target>`, names no version, and exits 0

#### Scenario: The log of a new store

- **WHEN** `boom init --person ada --key <ada's key> --store <path>` runs, and then `boom log --store <path>` runs
- **THEN** the second command prints one line for the registration of the first owner, and exits 0

#### Scenario: An import answered as JSON

- **WHEN** `boom import adr <dir> --repository shop --dry-run --json` runs
- **THEN** standard output is one JSON object whose `format` is `boom-import/2`, and boom exits 0

#### Scenario: Verify answered as JSON

- **WHEN** `boom verify --store <path> --json` runs on a new store
- **THEN** standard output is one JSON object whose `format` is `boom-verify/2`. It names the last entry of the log and the tree head there, and no table built again. Boom exits 0

#### Scenario: The repositories answered as JSON

- **WHEN** `boom repo show --store <path> --json` runs on a store that registers one repository
- **THEN** standard output is one JSON object whose `format` is `boom-repo/1`, and boom exits 0

#### Scenario: A check answered as JSON

- **WHEN** `boom terms check <file> --store <path> --repository shop --json` runs on a file that holds no old word
- **THEN** standard output is one JSON object whose `format` is `boom-terms-check/1`, and boom exits 0

#### Scenario: A hook answered in the JSON of Claude Code

- **WHEN** `boom hook session-start --store <path>` runs with a `SessionStart` event on standard input, in a worktree of a registered repository with an accepted claim
- **THEN** standard output is one JSON object with `systemMessage` and `hookSpecificOutput`, and boom exits 0

#### Scenario: A note answered as JSON

- **WHEN** `boom note <name>@<version> --paragraph 1 "<words>" --store <path> --json` runs on a store that registers one person
- **THEN** standard output is one JSON object whose `format` is `boom-note/2`, with the name of the note, and boom exits 0

#### Scenario: A walk answered as JSON

- **WHEN** `boom lineage <act hash> --store <path> --json` runs on a store whose log holds that act hash
- **THEN** standard output is one JSON object whose `format` is `boom-lineage/1`, and boom exits 0

#### Scenario: A change record answered as JSON

- **WHEN** `boom show boom:contexts-own-paths --store <path> --json` runs on a store that holds that change record
- **THEN** standard output is one JSON object whose `format` is `boom-change/1`, and boom exits 0

#### Scenario: A withdrawal answered as JSON

- **WHEN** `boom withdraw <name>@<version> --reason "a duplicate" --provenance run-2 --store <path> --json` runs for a version that an agent proposed
- **THEN** standard output is one JSON object whose `format` is `boom-withdraw/1`, with the version under `withdrawn`, and boom exits 0

#### Scenario: A move answered as JSON

- **WHEN** `boom import ledger <file> --store <folder> --json` runs on a drive whose store holds no event
- **THEN** standard output is one JSON object whose `format` is `boom-import-ledger/1`, and boom exits 0

#### Scenario: A wait answered as JSON

- **WHEN** `boom wait <name>@<version> --store <path> --json` runs for a version that a person accepted
- **THEN** standard output is one JSON object whose `format` is `boom-wait/1`, with `ended` `accepted`, and boom exits 0

#### Scenario: The acts answered as JSON

- **WHEN** `boom acts --origin <origin> --store <path> --json` runs for an origin that no version names
- **THEN** standard output is one JSON object whose `format` is `boom-acts/1`, with `acts` empty, `waits` empty and `head`, and boom exits 0

#### Scenario: A note on an invariant answered as JSON

- **WHEN** `boom note <invariant>@<version> --paragraph 0 --selected "status" "<words>" --store <path> --json` runs on a store that registers one person
- **THEN** standard output is one JSON object whose `format` is `boom-note/2`, with the name of the note, `claim` the invariant's name, `paragraph` 0 and `selected`, and boom exits 0

#### Scenario: The rules answered as JSON

- **WHEN** `boom rules --repository shop --store <path> --json` runs on a store with an accepted invariant of `shop`
- **THEN** standard output is one JSON object whose `format` is `boom-rules/1`, and boom exits 0

### Requirement: Exit codes

Each command but `boom wait` SHALL exit 0 when it did what the caller asked. It SHALL exit 2 when it refuses. Examples are the accept of an agent, a name that a claim has, an amendment whose base is no longer accepted, an unknown name, and arguments that boom cannot read. It SHALL exit 3 when it cannot run. Examples are no store, an altered store, a blob that boom cannot read, and a signature that the program of the key did not make. On exit 2 and exit 3, boom SHALL write nothing.

#### Scenario: A refusal writes nothing

- **WHEN** boom refuses the accept of an agent
- **THEN** boom exits 2, and the log of the store does not change

#### Scenario: Could not run

- **WHEN** `boom accept` runs with a key whose signing program cannot run or exits with a code other than 0
- **THEN** boom exits 3 and says that the program of the key did not sign, and the log of the store does not change

#### Scenario: Arguments it cannot read

- **WHEN** `boom propose` runs with a kind that is not `invariant`, `decision`, `assumption`, `term` or `context`
- **THEN** boom exits 2 and names the kinds that it takes

#### Scenario: boom wait on a send back

- **WHEN** `boom wait <name>@<version>` runs for a version that a person sent back
- **THEN** boom exits 3, and its answer is the send back, not a run that could not run

### Requirement: One JSON object with its format

With `--json`, a command SHALL print one JSON object on standard output, and each word for a person on standard error. Its `format` SHALL be `boom-<command>/<major>`. The major SHALL be 4 for `reject`; 3 for `show` and `query`; 2 for `propose`, `accept`, `note`, `search`, `log`, `verify`, `import adr` and `import rules`; and 1 for the other commands. A refusal SHALL be `boom-refused/1` with `refused.reason`. A command that cannot run SHALL give `boom-not-run/1` with `not_run.reason`.

#### Scenario: A proposal answered as JSON

- **WHEN** `boom propose ... --json` runs
- **THEN** standard output is one JSON object whose `format` is `boom-propose/2`, and it names the claim, its version and its status

#### Scenario: A refusal answered as JSON

- **WHEN** `boom accept <name>@<version> --json` runs with no `--key`
- **THEN** standard output is one JSON object whose `format` is `boom-refused/1`, with `refused.reason`, and boom exits 2

#### Scenario: Not run, answered as JSON

- **WHEN** `boom show <name> --json` runs where the drive's store holds no event
- **THEN** standard output is one JSON object whose `format` is `boom-not-run/1`, with `not_run.reason` that names the store, and boom exits 3

#### Scenario: A reject answered as JSON

- **WHEN** `boom reject <name>@<version> --drop --key <key> --json` runs for a proposed version
- **THEN** standard output is one JSON object whose `format` is `boom-reject/4`, with `round` `drop`

#### Scenario: A show answered as JSON

- **WHEN** `boom show <name>@<version> --json` runs
- **THEN** standard output is one JSON object whose `format` is `boom-show/3`

### Requirement: No prompts

Every command SHALL run from its arguments, its environment and the store, and SHALL never read an answer from its terminal. A security key's touch is the key's prompt, not boom's.

#### Scenario: No terminal

- **WHEN** `boom propose` runs with its standard input closed
- **THEN** it completes and exits 0

### Requirement: A repeated write adds nothing

When a write runs again with the same arguments, boom SHALL add nothing to the log. Boom SHALL give the same answer as the first time. This applies to the same version proposed, the same version accepted or rejected again by the same person, and the same person registered with the same key.

#### Scenario: An accept repeated

- **WHEN** ada accepts a version, and then runs the same accept again
- **THEN** the second run exits 0 and gives the version as `accepted`, and the log holds one `accepted` entry for it

#### Scenario: A registration repeated

- **WHEN** an owner registers `bo` with the key of bo two times
- **THEN** the second run exits 0, and the log holds one `registered` entry for `bo`

### Requirement: Each command names the store's folder and its drive

Each command SHALL take `--store <folder>`, the folder of boom's stores. Each command but `host` SHALL take `--drive <id>`, the drive whose store it uses.

#### Scenario: A drive named on the command line

- **WHEN** `boom init --store <folder> --drive <id>` runs, and then `boom log --store <folder> --drive <id> --json`
- **THEN** the second command answers from the store in `<folder>/stores/boom_<id>/`, and exits 0

### Requirement: boom status says whether a drive takes an entry here

`boom status` SHALL open no store and exit 0. With `--json` it SHALL give `boom-status/1`: `drive`; `store_made`, whether this computer holds a store of the drive; and `signed_elsewhere`, with `state`, `file`, `place` and `reason`. `state` SHALL be `stands` where the file `signed-elsewhere/<drive>` names a place, `absent` where there is none, and `unreadable`, with why in `reason`, where it does not read.

#### Scenario: A drive whose rules are signed elsewhere

- **WHEN** the file of the drive names `the shop's own drive`, and `boom status --json` runs
- **THEN** `signed_elsewhere` has `state` `stands` and `place` `the shop's own drive`, and boom exits 0

#### Scenario: A wiped folder

- **WHEN** the folder of boom's stores is gone, and `boom status --json` runs
- **THEN** `state` is `absent`, `store_made` is `false`, boom exits 0, and it makes no folder

#### Scenario: A file that names no place

- **WHEN** the file of the drive is empty, and `boom status --json` runs
- **THEN** `state` is `unreadable`, `place` is null and `reason` says that it names no place

### Requirement: The commands of a send

Besides the commands that the command line lists, Boom SHALL offer `send`, which sends the person's notes not yet sent, and `sends`, which reads the sends after a position. Each SHALL take `--json`, and each SHALL be a thin command line over the library's engine.

#### Scenario: A send answered as JSON

- **WHEN** `boom send --store <path> --json` runs on a store that registers one person, who has a note on an accepted version not yet sent
- **THEN** standard output is one JSON object whose `format` is `boom-send/1`, with the entry's number under `sent` and the note under `notes`, and boom exits 0

#### Scenario: The sends answered as JSON

- **WHEN** `boom sends --after 0 --store <path> --json` runs
- **THEN** standard output is one JSON object whose `format` is `boom-sends/1`, with `sends` and `head`, and boom exits 0

### Requirement: The commands of a person's keys

Besides the commands that the command line lists, Boom SHALL offer `key add`, which adds a key to a person, `key remove`, which removes a person's key, and `key show`, which gives the persons' keys. Each SHALL take `--json`, and each SHALL be a thin command line over the library's engine.

#### Scenario: A key added answered as JSON

- **WHEN** an owner runs `boom key add bo <bo's passkey's public key> --store <path> --json`
- **THEN** standard output is one JSON object whose `format` is `boom-key/1`, with `person`, `act` `added`, the key, its fingerprint and the entry's number, and boom exits 0

#### Scenario: A key removed answered as JSON

- **WHEN** an owner runs `boom key remove bo <the fingerprint of bo's security key> --store <path> --json`, and bo holds another key
- **THEN** standard output is one JSON object whose `format` is `boom-key/1`, with `person`, `act` `removed`, the key, its fingerprint and the entry's number, and boom exits 0

#### Scenario: The keys answered as JSON

- **WHEN** `boom key show --store <path> --json` runs on a store that registers one person
- **THEN** standard output is one JSON object whose `format` is `boom-keys/1`, with the person and their key under `persons`, and boom exits 0

### Requirement: The commands of an intent

Besides the commands that the command line lists, Boom SHALL offer `intent propose`, `intent accept`, `intent reject`, `intent split`, `intent done`, `intent reopen` and `intent cancel`, which write an intent's version or an act on one, `intent show`, which gives one intent, `intent acts`, which reads the intent acts after a position, and `intents`, which lists the intents. Each SHALL take `--json`, and each SHALL be a thin command line over the library's engine.

#### Scenario: An intent's version answered as JSON

- **WHEN** `boom intent propose checkout-in-under-a-minute "<subject>" --provenance run-1 --store <path> --json` runs
- **THEN** standard output is one JSON object whose format is `boom-intent-act/1`, with the version under `version`, and boom exits 0

#### Scenario: The intents answered as JSON

- **WHEN** `boom intents --store <path> --json` runs
- **THEN** standard output is one JSON object whose format is `boom-intents/1`, with `intents`, and boom exits 0

#### Scenario: One intent answered as JSON

- **WHEN** `boom intent show checkout-in-under-a-minute --store <path> --json` runs on a store that holds that intent
- **THEN** standard output is one JSON object whose format is `boom-intent/1`, with `state`, `versions`, `acts` and `claims`, and boom exits 0

#### Scenario: The intent acts answered as JSON

- **WHEN** `boom intent acts --after 0 --store <path> --json` runs
- **THEN** standard output is one JSON object whose format is `boom-intent-acts/1`, with `acts` and `head`, and boom exits 0

### Requirement: The command of a policy file

Besides the commands that the command line lists, Boom SHALL offer `policy check`, which checks policy files. It SHALL take `--json`, and SHALL be a thin command line over the library's engine. With `--json`, a refusal SHALL hold `refused.faults` beside `refused.reason`, one object for each fault, with `file`, `line` and `place`, each null where the fault has none, and `words`. A fault of two tiers SHALL also hold `tier`, `below`, `gate` and `missing`.

#### Scenario: Policies that hold, answered as JSON

- **WHEN** `boom policy check preset.toml --json` runs on a policy that holds
- **THEN** standard output is one JSON object whose `format` is `boom-policy-check/1`, with `policies` naming `preset.toml` and its format 4, and boom exits 0

#### Scenario: A tier that asks less, answered as JSON

- **WHEN** `boom policy check plugin.toml --json` runs on a policy in which `critical` lacks `#check-accessibility` at `main`, which `standard` requires there
- **THEN** standard output is one JSON object whose `format` is `boom-refused/1`, its one fault has `file` `plugin.toml`, `tier` `critical`, `below` `standard`, `gate` `main` and `missing` `#check-accessibility`, and boom exits 2

#### Scenario: No file named

- **WHEN** `boom policy check` runs with no file
- **THEN** boom exits 2 and says that it takes a file
