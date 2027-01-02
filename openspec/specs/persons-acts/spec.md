# persons-acts Specification

## Purpose
Who may do what to a store's claims, and how boom tells a person's act
from an agent's: an agent proposes, and only a person, signing with a
security key an owner registered, accepts or rejects (interview:
`agents-propose`, `accept-by-role-never-agent-never-author`,
`reject-is-a-persons`, `persons-acts-signed-with-presence`,
`self-registered-first-owner`; record 0006).

## Requirements

### Requirement: The first owner registers their own key

`boom init --person <name> --key <key>` SHALL make the store with one entry registering `<name>` as an owner with the public key beside `<key>`, the entry signed by that key. No one else SHALL verify that first owner; boom proves a person's acts were signed by their registered key, never who the person is. Run again on that store with a key that the first owner holds, it SHALL answer as the first did and append nothing.

#### Scenario: A store made

- **WHEN** `boom init --person ada --key <ada's key>` runs
- **THEN** the store's log holds one entry, `registered`, naming `ada` as an owner with ada's public key, signed by it

#### Scenario: Made twice with the same key

- **WHEN** `boom init --person ada --key <ada's key>` runs again on that store
- **THEN** it exits 0 answering as the first did, and nothing is appended

#### Scenario: Made again with another key

- **WHEN** `boom init --person bo --key <bo's key>` runs on a store that exists
- **THEN** it exits 2 saying the store exists and naming its first owner, and nothing is appended

#### Scenario: Made again with a key added to the first owner

- **WHEN** ada added ada's second key to ada, and `boom init --person ada --key <ada's second key>` runs on that store
- **THEN** it exits 0 answering as the first did, and nothing is appended

### Requirement: A first entry only into a store that the cloud calls empty

Where an account's `host.toml` names the drive, `boom init` SHALL read the drive's store from the cloud before it asks for a key (`a-drives-boom-begins-once`). It SHALL write the first entry only where the cloud says that the store is empty. Where the cloud holds entries, `boom init` SHALL write nothing, open the drive's Boom, say so and exit 0.

#### Scenario: The cloud holds entries

- **WHEN** the cloud's log of the drive `d-1` begins with ada's registration, the computer has no store of `d-1`, and `boom init --person bo --key <bo's key> --drive d-1` runs
- **THEN** it exits 0, says that `d-1` already has its Boom in the cloud, open on this computer, with its first owner ada, and nothing is appended

#### Scenario: The first computer of a new drive

- **WHEN** the cloud says that the log of `d-1` is empty, and `boom init --person ada --key <ada's key> --drive d-1` runs
- **THEN** the log holds one entry, ada's registration, here and in the cloud

### Requirement: No first entry where the cloud does not answer

Where the cloud does not say whether the drive's store is empty, `boom init` and `boom import ledger` SHALL exit 2, ask for no signature, write nothing, and say: "Boom can't reach this drive's store in the cloud, so it can't tell whether the drive already has a Boom. Try again once this computer is online." Where the cloud refuses the drive to the computer, they SHALL exit 2 and name the way on. Where the log is still arriving, they SHALL exit 3 and say how far it is.

#### Scenario: The cloud away

- **WHEN** an account's `host.toml` names `d-1`, the cloud refuses each connection, and `boom init` runs for `d-1`
- **THEN** it exits 2 with those words, and writes no entry

### Requirement: The cloud takes one first entry

`boom host` SHALL offer the first entry of a drive of the cloud to the cloud before the computer's store holds it, and the store SHALL take it from there. Where another computer's first entry came first, boom SHALL drop its own, so that no log ever holds it, and `boom init` SHALL open the drive's Boom, say so and exit 0. A command that holds the store alone SHALL write no first entry of such a drive.

#### Scenario: Two computers at the same moment

- **WHEN** the cloud says to two computers that the log of `d-1` is empty, ada runs `boom init` on one and bo on the other, and the cloud takes ada's entry first
- **THEN** the log holds ada's registration alone, here and in the cloud, and bo's `boom init` exits 0 and says that `d-1` already has its Boom, with its first owner ada

#### Scenario: An entry while the key signs

- **WHEN** the cloud takes ada's first entry from another computer while bo's key signs bo's
- **THEN** bo's `boom init` answers the same, and bo's entry is in no log

### Requirement: A store begun alone offers its first entry before it syncs

Where a computer's store of a drive of the cloud holds entries and never synced, `boom host` SHALL offer its first entry to the cloud before the store's sync pulls or pushes anything, and the store SHALL sync only where the cloud's log begins with that entry. Where the cloud does not answer, the store SHALL read and write on, and its events wait.

#### Scenario: A store begun alone, and the drive's log is empty

- **WHEN** the cloud says that the log of `d-1` is empty, and `boom init` runs on that computer
- **THEN** the cloud's log holds bo's 2 entries, each once, and no store is set aside

### Requirement: A store with another first entry is set aside whole

Where the cloud's log begins with another first entry, `boom host` SHALL set the computer's store aside whole, in the folder `aside/<time>/` of the folder of boom's stores, delete nothing of it, and open the drive's Boom in its place. The next command SHALL say once, on its standard error, where that store lies and how to read it.

#### Scenario: A store begun alone, and the drive has a Boom

- **WHEN** bo ran `boom init` for `d-1` and made one proposal before an account's `host.toml` named the drive there, the cloud's log of `d-1` holds 3 entries that begin with ada's registration, and `boom init` runs
- **THEN** it exits 0, says that `d-1` already has its Boom with its first owner ada, and names the folder under `aside/` on its standard error; `boom log --drive d-1` gives the 3 entries, `boom log --drive d-1 --store <that folder>` gives bo's 2, and the cloud's log holds none of bo's

### Requirement: Only a security key is registered

boom SHALL register, or add to a person, only a key that signs with its person present, a security key of type `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, and SHALL refuse any other, naming its type.

#### Scenario: A plain key file

- **WHEN** `boom init`, `boom register` or `boom key add` is given an `ssh-ed25519` key
- **THEN** it exits 2 naming the type `ssh-ed25519` and the types boom registers, and nothing is appended

#### Scenario: A passkey's key

- **WHEN** ada, an owner, runs `boom register bo <bo's passkey's public key> --key <ada's key>`, the key of the type `sk-ecdsa-sha2-nistp256@openssh.com` whose application is the relying party's id
- **THEN** the log gains a `registered` entry naming `bo` with that key, signed by ada

### Requirement: Owners register persons

`boom register <person> <public-key-file> [--owner] --key <key>` SHALL append an entry registering the person, an owner where `--owner` is given, signed by a key that an owner holds. A register not signed by an owner, naming a person that the store registers, or naming a key that another person holds, SHALL be refused. A register of a person with the key that registered them, which they still hold, SHALL append nothing.

#### Scenario: A second person registered

- **WHEN** ada, an owner, runs `boom register bo <bo's public key> --key <ada's key>`
- **THEN** the log gains a `registered` entry naming `bo` with bo's key, signed by ada

#### Scenario: Registered by someone not an owner

- **WHEN** bo, registered and not an owner, runs `boom register cy <cy's public key> --key <bo's key>`
- **THEN** it exits 2 saying only an owner registers a person, and nothing is appended

#### Scenario: A key registered to another

- **WHEN** an owner registers `cy` with the key already registered to `bo`
- **THEN** it exits 2 naming `bo`, and nothing is appended

#### Scenario: A person registered again with another key

- **WHEN** ada registered bo, and runs `boom register bo <a key that bo does not hold> --key <ada's key>`
- **THEN** it exits 2 saying that bo is registered already and that `boom key add` adds a key, and nothing is appended

### Requirement: A person's act is signed with the person present

Except a withdrawal, a send, and a note of rule set 0, 1, or 11 or later, an entry whose actor is a person SHALL carry an SSH signature, namespace `boom`, over the entry's signed part. The key SHALL be a key that the person holds at the entry's place, with the security key's user-presence flag set. boom SHALL verify it before it writes the entry and whenever it reads it.

#### Scenario: Signed without presence

- **WHEN** an accept is signed by the person's registered key with the user-presence flag unset
- **THEN** it exits 2 saying the signature does not show its person present, and nothing is appended

#### Scenario: Signed by a key not registered

- **WHEN** `boom accept` is run with a key the store does not register
- **THEN** it exits 2 saying the key is not registered, and nothing is appended

#### Scenario: A note signed

- **WHEN** the log holds a `noted` entry of ada of rule set 10 that ada's key signed
- **THEN** boom verifies the signature, and the entry counts

#### Scenario: A note with no signature

- **WHEN** ada, registered, writes a note with `boom note`, and Boom's settings name no key
- **THEN** the `noted` entry names ada and carries no signature, and it counts

#### Scenario: A withdrawal with no signature

- **WHEN** ada, registered, withdraws a version that ada proposed, with `boom withdraw --person ada` and no `--key`
- **THEN** the `withdrawn` entry names ada and carries no signature, and it counts

#### Scenario: A send with no signature

- **WHEN** ada, registered, sends a note with `boom send`, and Boom's settings name no key
- **THEN** the `sent` entry names ada and carries no signature, and it counts

### Requirement: An act that cannot be written asks for no touch

Before a person's key signs an act, on the command line or on the page, boom SHALL look whether the rules allow its entry as the store stands, and whether the store, as the cloud speaks it, takes its event. Where either does not, boom SHALL refuse at once with the words of the commit's refusal, ask no key and append nothing. For an event, it SHALL also say what to do. What changes after the look SHALL be judged at the commit.

#### Scenario: An event that the store does not take

- **WHEN** the store does not offer the events of a key's add, a key's removal, a registration, an accept, a reject or an intent's accept, and ada runs that act with ada's key
- **THEN** boom exits 2, names the event and says what to do, ada's key is asked for no touch, and nothing is appended

#### Scenario: An event that the store takes

- **WHEN** the store offers the event of the act, and ada runs it with ada's key
- **THEN** ada's key is asked for one touch, and the act's entry counts

#### Scenario: An act that the rules refuse

- **WHEN** bo, who is no owner, adds a key to bo with bo's key
- **THEN** boom exits 2, bo's key is asked for no touch, and nothing is appended

#### Scenario: An act of the page

- **WHEN** the store does not offer `v1.Accepted`, and ada accepts a batch on `boom page`
- **THEN** the page answers 400, naming the event and what to do, ada's key is asked for no touch, and nothing is appended

#### Scenario: The first owner of a store

- **WHEN** the store would not take `v1.Registered`, and ada runs `boom init --person ada --key <ada's key>`
- **THEN** boom exits 2, ada's key is asked for no touch, and no store is made

### Requirement: A signature covers the act, not its place in the log

An entry's signed part SHALL be the entry without its number, its leaf and its signature, so the signature holds wherever the entry is ordered. `boom log --json` SHALL give each signed entry's signed part and signature, so a reader can verify it with `ssh-keygen -Y verify` and no boom.

#### Scenario: Verified with no boom

- **WHEN** `boom log --json` gives an `accepted` entry
- **THEN** its signature verifies, by an SSH signature verifier that is not boom's, over its signed part in the namespace `boom` with the public key the store registered to its person

#### Scenario: A passkey's signature verified by OpenSSH

- **WHEN** OpenSSH's `ssh-keygen -Y verify -n boom` is given a passkey's signature that boom takes, its signed part, and an allowed signers file that names the passkey's registered key for its person
- **THEN** it verifies the signature, and it refuses the same signature over other words

### Requirement: An agent proposes

Except a withdrawal, a send and a note of a person, an entry with no signature SHALL be an agent's. It SHALL name its session or run as provenance from `--provenance`, and SHALL only propose or withdraw. An unsigned proposal or withdrawal of an agent with no provenance SHALL be refused. A person MAY propose by signing the proposal with `--key`.

#### Scenario: An agent's proposal

- **WHEN** `boom propose ... --provenance flume:place-7` runs with no `--key`
- **THEN** the `proposed` entry names an agent with the provenance `flume:place-7` and carries no signature

#### Scenario: No provenance

- **WHEN** `boom propose` runs with neither `--key` nor `--provenance`
- **THEN** it exits 2 saying an agent's proposal names its provenance, and nothing is appended

#### Scenario: An agent's withdrawal

- **WHEN** `boom withdraw <name>@<version> --reason "a duplicate" --provenance flume:place-7` runs for a version that an agent proposed
- **THEN** the `withdrawn` entry names an agent with the provenance `flume:place-7` and carries no signature

#### Scenario: A withdrawal with no author

- **WHEN** `boom withdraw <name>@<version> --reason "a duplicate"` runs with neither `--provenance` nor `--person`
- **THEN** it exits 2 saying a withdrawal names its author, and nothing is appended

### Requirement: Only a person accepts or rejects

`boom accept <name>@<version> --key <key>` and `boom reject <name>@<version> --reason <text> --key <key>` SHALL each append a person's signed entry. With no `--key` and no key in Boom's settings, Boom SHALL refuse an accept or a reject, and say that only a person accepts or rejects. An unsigned one in the log SHALL count for nothing. A reject SHALL carry its reason, but a send back that names a note and a drop MAY carry none.

#### Scenario: An agent's accept

- **WHEN** `boom accept refund-within-payment@<version>` runs with no `--key`, and Boom's settings name no key
- **THEN** it exits 2 saying only a person accepts, and the version stays proposed

#### Scenario: A person accepts an agent's proposal

- **WHEN** ada accepts, with ada's key, a version an agent proposed
- **THEN** the version stands, and its `accepted` entry names ada

#### Scenario: A reject with no reason

- **WHEN** `boom reject <name>@<version> --key <ada's key>` runs with no `--reason`
- **THEN** it exits 2 saying a reject gives its reason, and nothing is appended

### Requirement: No one accepts their own proposal

Accepting a version SHALL be refused, recording nothing, where the person accepting is the person whose signed entry proposed it; that version waits on another registered person.

#### Scenario: Ada accepts what Ada proposed

- **WHEN** ada proposes a version with ada's key and then accepts it with the same key
- **THEN** the accept exits 2 saying the version waits on another person, and it stays proposed

#### Scenario: Bo accepts Ada's

- **WHEN** bo, registered, accepts with bo's key the version ada proposed
- **THEN** it stands, and its `accepted` entry names bo

### Requirement: Several versions accepted together

`boom accept` SHALL take several `<name>@<version>` targets with one `--key`. It SHALL write one `accepted` entry that names each version that waits, in the order given. Boom SHALL judge that entry whole before the key signs it, and the key SHALL sign it one time. A refusal of any version SHALL name it, and nothing is signed or appended. Boom SHALL refuse an accept that names one claim two times. Its answer SHALL list each version under `accepted`.

#### Scenario: Three accepted together

- **WHEN** ada runs `boom accept <a>@<version> <b>@<version> <c>@<version> --key <ada's key> --json` for three versions an agent proposed
- **THEN** it exits 0 and lists the three under `accepted`, and each is accepted. The key of ada signs one time, and the log gets one `accepted` entry that names the three

#### Scenario: One of them refused

- **WHEN** one of the three is a version ada proposed with ada's key
- **THEN** it exits 2 naming that version, ada's key signs nothing, and the log is as it was

#### Scenario: Accepted again

- **WHEN** ada runs that accept again
- **THEN** it exits 0 and lists the three under `accepted`, the key signs nothing, and the log does not change

#### Scenario: One claim two times

- **WHEN** ada runs `boom accept` with two versions of `money-has-currency`
- **THEN** it exits 2 and says that it names `money-has-currency` two times, and the log does not change

#### Scenario: An entry with one bad version

- **WHEN** another program appends an entry, signed by ada, that accepts three proposed versions and a version that the store does not hold
- **THEN** the entry counts for nothing, and each of the three stays proposed

#### Scenario: The views and a replay agree

- **WHEN** one entry accepts three versions, and `boom verify` runs
- **THEN** `boom show` gives each version as accepted by that entry, before and after `boom verify`

### Requirement: The accept of a narrative takes the claims that it includes

For each target of `boom accept` that is a version of a narrative, Boom SHALL put in the one entry that version, then each version that it includes whose status is proposed, in the narrative's order. Boom SHALL leave out an included version that is accepted. Boom SHALL refuse the accept while a narrative of it includes a version that is rejected, superseded or deprecated, SHALL name each such version, and SHALL append nothing. A version that two targets take SHALL be in the entry one time.

#### Scenario: A narrative and its proposed claim

- **WHEN** `boom-end-to-end@<v>` includes `status-read-from-events@<v>`, proposed, and `money-has-currency@<v>`, accepted, and ada runs `boom accept boom-end-to-end@<v> --key <ada's key> --json`
- **THEN** it exits 0, the log gets one `accepted` entry that names `boom-end-to-end@<v>` then `status-read-from-events@<v>`, the key of ada signs one time, and `accepted` lists the two

#### Scenario: A narrative that includes a rejected version

- **WHEN** `boom-end-to-end@<v>` includes `status-read-from-events@<v>`, which a person rejected, and ada accepts `boom-end-to-end@<v>`
- **THEN** it exits 2 and names `status-read-from-events@<v>` as rejected, the key signs nothing, and the log is as it was

#### Scenario: A narrative that includes a superseded draft

- **WHEN** `boom-end-to-end@<v>` includes a draft of `status-read-from-events`, a newer draft supersedes it, and ada accepts `boom-end-to-end@<v>`
- **THEN** it exits 2 and names the included draft as superseded, and the log is as it was

#### Scenario: Two narratives that include one claim

- **WHEN** `boom-end-to-end@<v>` and `change-records@<v>` each include `status-read-from-events@<v>`, proposed, and ada accepts the two narratives in one command
- **THEN** it exits 0, and the one `accepted` entry names `status-read-from-events@<v>` one time

#### Scenario: A narrative accepted again

- **WHEN** ada runs that accept of `boom-end-to-end@<v>` again
- **THEN** it exits 0 and lists the two versions under `accepted`, the key signs nothing, and the log does not change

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

### Requirement: An accept of a part of an elaboration names what it rests on

`boom accept` SHALL take any of the versions that wait in an elaboration's batch, and the others SHALL go on waiting. Where the entry takes only a part of that batch, and a version of that part has a source or a cause that still waits and that the entry lacks, Boom SHALL exit 2, SHALL name each version to accept with it, and SHALL ask no key. An accept of a whole batch SHALL be judged as before.

#### Scenario: Four of five accepted

- **WHEN** five versions of one id wait, a narrative that includes two of them among them, and ada accepts one rule and then the narrative
- **THEN** the four versions are `accepted`, and the fifth waits

#### Scenario: A rule that rests on one that waits

- **WHEN** ada accepts `prices-in-cents@<p>` alone, whose source `money-has-currency@<m>` waits in the same batch
- **THEN** boom exits 2 and says to accept `money-has-currency@<m>` with it, no key signs, and `boom accept` of the two exits 0

### Requirement: An accept says what it leaves waiting and what is closed

Where `boom accept --correlation` or `boom accept --waiting` leaves a version waiting, a narrative that includes a closed version or what only that narrative brought, Boom SHALL name it and why on standard error before the key signs, and in `remains` of its answer. Before the key signs, `boom accept` SHALL also write each closed version that a version of its entry rests on, by a source or a cause, as the judge gives it.

#### Scenario: The rest of an elaboration

- **WHEN** ada dropped a rule that the narrative of `run-a` includes, and runs `boom accept --correlation run-a`
- **THEN** the entry names each other waiting version of `run-a`, standard error and `remains` name the narrative and the dropped rule, and the narrative waits

#### Scenario: A source that was sent back

- **WHEN** ada accepts a version whose source was sent back, while the next version of the source waits
- **THEN** boom exits 0, and standard error names the source, that it is rejected, and the version that waits

### Requirement: An accept lists what it takes

Before the key signs, `boom accept` SHALL write on standard error each version that its entry takes, one on each line, with its kind, after a line that gives their number. Its answer SHALL list under `accepted` each version that the accept takes, with its status.

#### Scenario: The list before the key

- **WHEN** ada accepts `boom-end-to-end@<v>`, which includes `status-read-from-events@<v>`, proposed
- **THEN** standard error says that the accept takes 2 versions in one entry, then gives `narrative boom-end-to-end@<v>` and `invariant status-read-from-events@<v>`, each on its line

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

### Requirement: Several versions rejected together

`boom reject` SHALL take several `<name>@<version>` targets with one `--reason` and one `--key`. It SHALL write one `rejected` entry that names each version, in the order given, with the reason. Boom SHALL judge that entry whole before the key signs it, and the key SHALL sign it one time. A refusal of any version SHALL name it, and nothing is signed or appended. Its answer SHALL be `boom-reject/4` and list each version under `rejected`.

#### Scenario: Three rejected together

- **WHEN** ada runs `boom reject <a>@<version> <b>@<version> <c>@<version> --reason "stray drafts" --key <ada's key> --json` for three versions an agent proposed
- **THEN** it exits 0 and lists the three under `rejected`, and each is `rejected` with the reason. The key of ada signs one time, and the log gets one `rejected` entry that names the three

#### Scenario: One of them refused

- **WHEN** one of the three is accepted
- **THEN** it exits 2 naming that version, ada's key signs nothing, and the log is as it was

#### Scenario: Rejected again

- **WHEN** ada runs that reject again
- **THEN** it exits 0 and lists the three under `rejected`, the key signs nothing, and the log does not change

#### Scenario: Two versions of one claim

- **WHEN** two versions of one claim wait, neither amends the other, and ada rejects both together
- **THEN** it exits 0, and both are `rejected`

#### Scenario: One version keeps its form

- **WHEN** ada rejects one version
- **THEN** its `rejected` entry names it by `name` and `version`, as a reject did before this change

#### Scenario: A reject that says neither

- **WHEN** ada runs `boom reject <a>@<version> --reason "stray" --key <ada's key> --json`
- **THEN** its answer's `format` is `boom-reject/4`, with `round` null and `notes` empty, and its entry holds no `round`

### Requirement: A person's key in Boom's settings

Boom SHALL read its settings from `$XDG_CONFIG_HOME/boom/config.toml`, else `$HOME/.config/boom/config.toml`. The table `key` SHALL name the private key file, `path`, and as an option the program that gives its passphrase, `askpass`. Each path SHALL be absolute or start with `~/`, read as the home. No command SHALL write the file.

#### Scenario: A path under the home

- **WHEN** the settings hold `key = { path = "~/.ssh/id_ecdsa_sk", askpass = "~/bin/askpass" }`
- **THEN** Boom reads the key as `<home>/.ssh/id_ecdsa_sk` and the program as `<home>/bin/askpass`

#### Scenario: A path that is not absolute

- **WHEN** the settings hold `key = { path = "keys/ada" }`, and ada runs `boom accept <name>@<version>` with no `--key`
- **THEN** it exits 2 and says that `key.path` is a path that is absolute or starts with `~/`, and nothing is appended

### Requirement: Boom refuses settings that it does not read

Boom SHALL refuse a settings file that it cannot read. It SHALL refuse a file with a key that it does not read, or with a path of another form. The refusal SHALL name the setting, and nothing SHALL be appended.

#### Scenario: A key that Boom does not read

- **WHEN** the settings hold `key = { path = "/keys/ada", passphrase = "x" }`, and ada runs `boom accept <name>@<version>` with no `--key`
- **THEN** it exits 2 and says that the settings are not read, and nothing is appended

### Requirement: A person's act signs with the key of the settings

`boom accept`, `boom reject`, `boom approve`, `boom register`, `boom key add`, `boom key remove`, `boom repo add`, `boom repo set`, `boom intent accept`, `boom intent reject`, `boom intent split`, `boom intent done`, `boom intent reopen` and `boom intent cancel` SHALL sign with the key of Boom's settings where no `--key` is given. `boom propose`, `boom intent propose` and `boom accept --waiting` SHALL take only `--key`.

#### Scenario: An accept with no --key

- **WHEN** the settings name ada's key, and ada runs `boom accept <narrative>@<version>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and one `accepted` entry names the narrative and each proposed version that it includes

#### Scenario: The batches listed with a key in the settings

- **WHEN** the settings name ada's key, and `boom accept --waiting` runs with no `--key`
- **THEN** it exits 0, gives each batch with its command and no `--key`, and the log does not change

#### Scenario: A key added with no --key

- **WHEN** the settings name ada's key, and ada runs `boom key add bo <bo's passkey's public key>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and the `key_added` entry names ada

#### Scenario: An accept of an intent with no --key

- **WHEN** the settings name ada's key, an agent's version of an intent waits, and ada runs `boom intent accept <name>@<version>` with no `--key`
- **THEN** it exits 0, ada's key signs one time, and the `intent_answered` entry names ada

#### Scenario: An intent proposed with no --key

- **WHEN** the settings name ada's key, and `boom intent propose <name> "<subject>"` runs with neither `--key` nor `--provenance`
- **THEN** it exits 2, says that an agent's proposal names its provenance, and no key signs

#### Scenario: A note with the key of the settings

- **WHEN** the store registers ada only, the settings name ada's key, and ada runs `boom note <name>@<version> --paragraph 0 "<words>"`
- **THEN** it exits 0, the `noted` entry names ada, and ada's key signs nothing

### Requirement: The passphrase program of the settings

Where Boom's settings name a passphrase program, Boom SHALL run `ssh-keygen` with `SSH_ASKPASS` set to it and `SSH_ASKPASS_REQUIRE` set to `force`, for the key of the settings. A `--key` that names the key of the settings SHALL take that program, and a `--key` that names another key SHALL take none. Boom SHALL never read the passphrase.

#### Scenario: The passphrase program reaches ssh-keygen

- **WHEN** a key with a passphrase program signs
- **THEN** `ssh-keygen` runs with `SSH_ASKPASS` set to the program and `SSH_ASKPASS_REQUIRE` set to `force`, and gets the passphrase from the program

#### Scenario: Another key

- **WHEN** the settings name ada's key and a passphrase program, and bo runs `boom accept <name>@<version> --key <bo's key>`
- **THEN** bo's key signs with no passphrase program

### Requirement: One accept takes several batches

`boom accept` SHALL take `--cause` more than one time, with targets. One entry SHALL take each target, after a narrative each proposed version that it includes, then each cause with each version that names it. The key SHALL sign one time.

#### Scenario: Two causes in one sign

- **WHEN** two causes wait, each with one revision that names it, and ada runs `boom accept --cause <first> --cause <second> --key <ada's key>`
- **THEN** it exits 0, ada's key signs one time, and one `accepted` entry names the first cause, its revision, the second cause and its revision

### Requirement: A signed act names how far its signer had read

Under rule set 2, each signed entry's signed part SHALL name `read_up_to`: the number of the newest event that the store's orderer had fixed when the person signed, and the tree head at that event. The event SHALL come before the entry. An entry whose `read_up_to` names an event at or after it, or a head that the store's tree does not give at that event, SHALL count for nothing.

#### Scenario: An accept names what its person had read

- **WHEN** a store of the drive `local` holds 4 entries, and a person accepts a version
- **THEN** the accept's signed part names `read_up_to` with the number 4 and the tree head at entry 4, and the accept counts

#### Scenario: A head that the tree does not give

- **WHEN** another program commits a signed accept whose `read_up_to` names entry 2 with a head that is not the tree head at entry 2
- **THEN** the accept counts for nothing, and `boom log --json` names `read_up_to`

### Requirement: A person acts on what they had read

Boom SHALL write no signed accept, reject or act on an intent whose version was proposed after the entry that the act names as `read_up_to`. In a drive of the cloud, the command SHALL first wait for its own push, 5 seconds at most, and SHALL then exit 2 with `This proposal is not in the cloud yet.`, asking no key and appending nothing. An act on a version that stood in the log at that entry SHALL be written with the cloud out of reach.

#### Scenario: A proposal that the cloud does not hold

- **WHEN** the host cannot reach the cloud, a claim's version and an intent's version wait that it has not pushed, and ada runs `boom accept`, `boom reject`, `boom intent accept` and `boom intent reject` on them
- **THEN** each exits 2 and says `This proposal is not in the cloud yet.`, no key is asked to sign, and the log is as it was

### Requirement: A signed act names its signer's last signed act

Under rule set 2, each signed entry's signed part SHALL name `signers_last_act`: the act hash of the newest entry before it that the same person signed, counted or not, or null where the person signed none. An entry whose `signers_last_act` names another act hash SHALL count for nothing.

#### Scenario: The first owner's first act

- **WHEN** `boom init` makes a store
- **THEN** the registration's signed part names `signers_last_act` null

#### Scenario: An accept after the registration

- **WHEN** the first owner of that store accepts a version
- **THEN** the accept's `signers_last_act` is the act hash of the owner's registration

#### Scenario: A signed act dropped

- **WHEN** a person signs two accepts, and only the second is committed to the store
- **THEN** the second counts for nothing, and `boom log --json` says that its `signers_last_act` is not the person's last signed act in the log

### Requirement: A person sends versions back with their open notes

`boom reject <targets> --send-back` SHALL write one `rejected` entry that says `round` `send_back` and names each note of each claim that it rejects that no version answers once the reject counts, in the order written. Before the key signs, it SHALL write on standard error each note that it names. Boom SHALL refuse a send back that names no note and gives no reason. Its answer SHALL give `round` `send_back` and each note under `notes`.

#### Scenario: A narrative with two open notes

- **WHEN** ada wrote notes on paragraphs 2 and 3 of `boom-end-to-end@<v>`, and runs `boom reject boom-end-to-end@<v> --send-back --key <ada's key> --json`
- **THEN** it exits 0, ada's key signs one time, the one `rejected` entry says `send_back` and names the two notes, `boom-end-to-end@<v>` is `rejected`, and `notes` gives each note with its paragraph and its words

#### Scenario: A note whose answer is sent back

- **WHEN** a note on `boom-end-to-end@<v1>` is answered by `boom-end-to-end@<v2>`, and ada sends `<v2>` back
- **THEN** the send back names the note on `<v1>`, and `boom show boom-end-to-end` gives it as open

#### Scenario: The notes before the key

- **WHEN** ada sends back `boom-end-to-end@<v>`, which has two open notes
- **THEN** standard error says that the send back takes 1 version and 2 notes, then gives each note with its paragraph and its words, each on its line, before the key signs

#### Scenario: No note and no reason

- **WHEN** ada runs `boom reject money-has-currency@<v> --send-back`, and the claim has no open note
- **THEN** it exits 2 and says that a send back names an open note or gives its reason, the key signs nothing, and nothing is appended

#### Scenario: No note and a reason

- **WHEN** ada runs `boom reject money-has-currency@<v> --send-back --reason "Name the currency's code."`
- **THEN** it exits 0, and the entry says `send_back`, names no note and holds the reason

#### Scenario: Notes with no signature

- **WHEN** ada wrote a note on `boom-end-to-end@<v1>` that no version answers, and a note on `<v2>`, which waits, neither with a signature, and runs `boom reject boom-end-to-end@<v2> --send-back`
- **THEN** it exits 0, ada's key signs one time, over a signed part that names both notes, and the entry counts

### Requirement: A send back of a rule takes its waiting narrative

The one entry of `boom reject --send-back` SHALL also name each waiting narrative that includes a version named, whatever batch either waits in. Before the key signs, Boom SHALL write each such narrative on standard error, and its answer SHALL list it under `rejected`. A drop, and a reject that is neither, SHALL take the versions named and no other, and Boom SHALL write before the key signs that each such narrative goes on waiting, and why.

#### Scenario: A rule of a waiting narrative

- **WHEN** a narrative and a rule that it includes wait in one elaboration's batch, and ada sends the rule back
- **THEN** ada's key signs one time, standard error names the narrative, and the one `rejected` entry names the rule and then the narrative

#### Scenario: A rule of a narrative's own batch

- **WHEN** a rule waits in the batch of the narrative that includes it, neither with another version of one correlation id, and ada sends the rule back
- **THEN** the entry names the rule and then the narrative, as the judge's send back of the rule, alone or in a whole batch, does

#### Scenario: A rule dropped

- **WHEN** ada drops that rule
- **THEN** the entry names the rule alone, standard error says that the narrative goes on waiting, and the narrative waits

### Requirement: A person drops versions

`boom reject <targets> --drop` SHALL write one `rejected` entry that says `round` `drop` and names no note, with the reason where one is given. Boom SHALL refuse `--drop` with `--send-back`. Its answer SHALL give `round` `drop` and `notes` empty.

#### Scenario: A drop with no reason

- **WHEN** chuck runs `boom reject boom-end-to-end@<v> --drop --json`, and Boom's settings name chuck's key
- **THEN** it exits 0, the one `rejected` entry says `drop` and names no note, and `boom-end-to-end@<v>` is `rejected`

#### Scenario: A drop and a send back

- **WHEN** chuck runs `boom reject boom-end-to-end@<v> --drop --send-back`
- **THEN** it exits 2 and says that a reject drops or sends back, not both, and nothing is appended

### Requirement: The judge holds a send back to the open notes of what it rejects

From rule set 4, a `rejected` entry MAY say `round`, `send_back` or `drop`, and a send back MAY name `notes`. The entry SHALL count for nothing where it says `round` under an earlier rule set, names notes without `send_back`, names one note twice, says `send_back` with no note and an empty reason, or names a note that the log lacks, of a claim it does not reject, or that a version answers which it does not reject.

#### Scenario: A note of another narrative

- **WHEN** another program commits a send back of `boom-end-to-end@<v>`, signed by chuck, that names a note of `change-records`
- **THEN** the entry counts for nothing, and `boom-end-to-end@<v>` stays proposed

#### Scenario: A round under rule set 3

- **WHEN** another program commits a `rejected` entry of rule set 3, signed by chuck, that says `round` `drop`
- **THEN** the entry counts for nothing, and the version stays proposed

#### Scenario: A note answered by a version that stands

- **WHEN** a note on `boom-end-to-end@<v1>` is answered by `<v2>`, which chuck accepted, and another program commits a send back of a third version that names that note
- **THEN** the entry counts for nothing, and the third version stays proposed

### Requirement: A passkey signs a person's act

From rule set 7, boom SHALL take a person's signature in OpenSSH's form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, namespace `boom`, over the entry's signed part, wherever it takes a security key's signature. The key SHALL be an `sk-ecdsa-sha2-nistp256@openssh.com` key that the person holds at the entry's place, and the signature's user-presence flag SHALL be set.

#### Scenario: An accept signed by a passkey

- **WHEN** ada, an owner, registers bo with the public key of bo's passkey, an agent proposes a version, and bo accepts it with the passkey's signature
- **THEN** the `accepted` entry names bo and carries the passkey's signature, the version is `accepted`, and `boom verify` exits 0

#### Scenario: A passkey's signature without presence

- **WHEN** bo accepts with a passkey's signature whose user-presence flag is unset
- **THEN** it exits 2 saying the signature does not show its person present, and nothing is appended

#### Scenario: A passkey that the store does not register

- **WHEN** bo accepts with the signature of a passkey that the store does not register
- **THEN** it exits 2 saying the key is not registered, and nothing is appended

### Requirement: The judge reads a passkey's signature as OpenSSH does

Boom SHALL take a passkey's signature only where its client data begins with the type `webauthn.get`, a challenge that is the base64url of the data that SSH's signature format signs, and an origin with no quote; its flags hold no attested data, and say extensions exactly where it carries extensions; and its ECDSA signature verifies over the application's hash, the flags, the counter, the extensions and the client data's hash. Boom SHALL refuse it otherwise, saying why.

#### Scenario: A passkey's signature verifies

- **WHEN** a passkey's signature over a signed part, made as a browser's passkey makes it, is held to the key that made it
- **THEN** it verifies, and the same signature held to other words, or to another key, does not

#### Scenario: A signature whose s is the high one

- **WHEN** a passkey's signature whose ECDSA `s` is above half the order of the curve is held to the key that made it
- **THEN** it verifies, as OpenSSH verifies it

#### Scenario: Each refusal of a passkey's signature

- **WHEN** boom holds to the key that made it a passkey's signature whose client data names the type `webauthn.create`, one whose challenge is of other data, one whose origin holds a quote, one whose flags say attested data, one whose flags say extensions and that carries none, one that carries extensions and whose flags say none, and one with bytes after its last field
- **THEN** it refuses each, saying why, and each answer is the one that its case holds

### Requirement: A passkey's signature comes with rule set 7

Under rule set 6 and before, an entry of a person that a passkey's signature signs SHALL count for nothing, and `boom log --json` SHALL say that a passkey's signature comes with rule set 7.

#### Scenario: A passkey's accept of rule set 6

- **WHEN** another program commits to the store an `accepted` entry of bo of rule set 6, signed by bo's registered passkey with its person present
- **THEN** the entry counts for nothing, the version stays `proposed`, and `boom log --json` says that a passkey's signature comes with rule set 7

### Requirement: A person holds one key or more

A person SHALL hold the key that registered them and each key that an owner added to them, less each key that an owner removed from them. A person SHALL hold one key at least, and a key SHALL be held by one person at most.

#### Scenario: A person with two keys

- **WHEN** ada registers bo with bo's security key, and then adds bo's passkey's key to bo
- **THEN** `boom key show bo --json` gives bo's security key and bo's passkey's key, each held

### Requirement: An owner adds a key to a person

`boom key add <person> <public-key-file> --key <key>` SHALL append a `key_added` entry that adds the key to the person, signed by a key that an owner holds. Boom SHALL append it, as `v2.KeyAdded`, only to a store that offers that event. Boom SHALL refuse an add not signed by an owner, to a person that the store does not register, or of a key that another person holds, and SHALL append nothing then. An add of a key that the person holds SHALL append nothing.

#### Scenario: A passkey's key added

- **WHEN** ada, an owner, registered bo with bo's security key, and runs `boom key add bo <bo's passkey's public key> --key <ada's key>`
- **THEN** the log gains a `key_added` entry, signed by ada, that names `bo` and the passkey's key, and bo holds both keys

#### Scenario: Added by someone not an owner

- **WHEN** bo, registered and not an owner, runs `boom key add bo <bo's passkey's public key> --key <bo's key>`
- **THEN** it exits 2 saying only an owner adds a key to a person, and nothing is appended

#### Scenario: A person that the store does not register

- **WHEN** ada runs `boom key add cy <cy's public key> --key <ada's key>`, and the store registers no `cy`
- **THEN** it exits 2 saying that no person `cy` is registered, and nothing is appended

#### Scenario: A key that another person holds

- **WHEN** ada registered `cy`, and adds to `cy` the key that `bo` holds
- **THEN** it exits 2 naming `bo`, and nothing is appended

#### Scenario: A key added again

- **WHEN** ada adds bo's passkey's key to bo, and then runs the same add again
- **THEN** the second run exits 0 answering as the first did, and the log holds one `key_added` entry for that key

#### Scenario: A key added to a store that speaks version 1 alone

- **WHEN** the store offers the events of version 1 alone, and ada runs `boom key add bo <bo's passkey's public key> --key <ada's key>`
- **THEN** boom refuses, naming `v2.KeyAdded`, asks ada's key for no touch, and nothing is appended

### Requirement: An owner removes a person's key

`boom key remove <person> <key> --key <key>`, the key named by its public key file or its fingerprint `SHA256:<base64>`, SHALL append a `key_removed` entry, signed by a key that an owner holds. Boom SHALL append it, as `v2.KeyRemoved`, only to a store that offers that event. Boom SHALL refuse a removal not signed by an owner, of a key that the person never held, or of the person's last key, and SHALL append nothing then. A removal of a key removed from that person before SHALL append nothing.

#### Scenario: A security key removed by its fingerprint

- **WHEN** bo holds bo's security key and bo's passkey's key, and ada runs `boom key remove bo <the fingerprint of bo's security key> --key <ada's key>`
- **THEN** the log gains a `key_removed` entry, signed by ada, that names `bo` and the security key, and bo holds the passkey's key alone

#### Scenario: A key removed by its public key file

- **WHEN** bo holds two keys, and ada runs `boom key remove bo <bo's passkey's public key> --key <ada's key>`
- **THEN** the log gains a `key_removed` entry that names the passkey's key, and bo holds the security key alone

#### Scenario: The person's last key

- **WHEN** bo holds one key, and ada runs `boom key remove bo <bo's key> --key <ada's key>`
- **THEN** it exits 2 saying that bo holds no other key and that a person holds one key at least, and nothing is appended

#### Scenario: A key that the person never held

- **WHEN** ada runs `boom key remove bo <cy's key> --key <ada's key>`
- **THEN** it exits 2 saying that bo holds no such key, and nothing is appended

#### Scenario: A key removed again

- **WHEN** ada removes bo's security key, and then runs the same removal again
- **THEN** the second run exits 0 answering as the first did, and the log holds one `key_removed` entry for that key

#### Scenario: Removed by someone not an owner

- **WHEN** bo, not an owner, runs `boom key remove bo <bo's security key> --key <bo's passkey>`
- **THEN** it exits 2 saying only an owner removes a person's key, and nothing is appended

#### Scenario: A key removed from a store that speaks version 1 alone

- **WHEN** the store offers the events of version 1 alone, bo holds two keys, and ada runs `boom key remove bo <bo's security key> --key <ada's key>`
- **THEN** boom refuses, naming `v2.KeyRemoved`, asks ada's key for no touch, and nothing is appended

### Requirement: A person's act counts by a key held at its place

Boom SHALL take a person's act signed by a key that the person holds at the entry's place: registered or added to them by a counted entry before it, and removed by no counted entry before it, whatever the entry's rule set. A removal SHALL NOT change an entry before it.

#### Scenario: Signed at the machine and with a passkey

- **WHEN** bo holds bo's security key and bo's passkey's key, and bo accepts one version with the security key and another with the passkey
- **THEN** each `accepted` entry names bo and counts, each version is `accepted`, and `boom verify` exits 0

#### Scenario: Signed by a removed key

- **WHEN** ada removed bo's security key, and bo runs `boom accept <name>@<version> --key <bo's security key>`
- **THEN** it exits 2 saying that the key was removed from bo by the entry that removed it, and nothing is appended

#### Scenario: A removed key's act committed by another program

- **WHEN** ada removed bo's security key, and another program commits an accept of bo signed by that key with bo present
- **THEN** the entry counts for nothing, the version stays `proposed`, and `boom log --json` says that the key was removed from bo

#### Scenario: An act before the removal

- **WHEN** bo accepted a version with bo's security key, and then ada removes that key
- **THEN** the version stays `accepted`, the accept counts, and `boom verify` exits 0

### Requirement: A removed key is never registered again

Boom SHALL refuse to register a person with, or to add to a person, a key that it removed from any person, naming that person and the entry that removed it, and SHALL append nothing.

#### Scenario: A removed key added again

- **WHEN** ada removed bo's security key, and runs `boom key add bo <bo's security key> --key <ada's key>`
- **THEN** it exits 2 saying that the key was removed from bo by that entry, and nothing is appended

#### Scenario: A removed key registered to another person

- **WHEN** ada removed bo's security key, and runs `boom register cy <bo's security key> --key <ada's key>`
- **THEN** it exits 2 saying that the key was removed from bo by that entry, and nothing is appended

### Requirement: A key's add or removal comes with rule set 8

Under rule set 7 and before, a `key_added` or `key_removed` entry SHALL count for nothing, and `boom log --json` SHALL say that adding or removing a key comes with rule set 8.

#### Scenario: A key added under rule set 7

- **WHEN** another program commits a `key_added` entry of rule set 7, signed by ada, an owner, that adds bo's passkey's key to bo
- **THEN** the entry counts for nothing, bo holds bo's security key alone, and `boom log --json` says that adding a key comes with rule set 8

### Requirement: boom key show gives the persons' keys

`boom key show [<person>]` SHALL give each person that the store registers, or the one named, whether they are an owner, and each key that they hold or held: its type, its fingerprint, the entry that registered or added it, and the entry that removed it, or none. It SHALL append nothing, and SHALL refuse a person that the store does not register.

#### Scenario: The keys of a person

- **WHEN** ada registered bo with bo's security key, added bo's passkey's key, and removed the security key, and `boom key show bo --json` runs
- **THEN** it gives `bo` with two keys: the security key with the entry that registered bo and the entry that removed it, and the passkey's key with the entry that added it and no removal

#### Scenario: A person that the store does not register

- **WHEN** `boom key show cy` runs, and the store registers no `cy`
- **THEN** it exits 2 saying that no person `cy` is registered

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

### Requirement: The accept of a narrative refuses an include that it takes out of force

Boom SHALL refuse an accept that names a version of a narrative and takes out of force a version that the narrative includes: where a version in the accept supersedes the included claim, or where the accept names a newer version of it. Boom SHALL name the narrative, the included version and the version that takes it out of force, the key SHALL sign nothing, and boom SHALL append nothing.

#### Scenario: A narrative that includes a rule and the rule that retires it

- **WHEN** `refunds-end-to-end@<e1>` includes `no-refund-over-the-total@<n1>`, accepted, and `refund-within-payment@<r1>`, proposed, which supersedes it, and ada runs `boom accept refunds-end-to-end@<e1> --key <ada's key>`
- **THEN** it exits 2 and names `refunds-end-to-end@<e1>`, `no-refund-over-the-total@<n1>` and `refund-within-payment@<r1>`, the key signs nothing, and the log is as it was

#### Scenario: A narrative beside a newer version of its include

- **WHEN** `refunds-end-to-end@<e1>` includes `no-refund-over-the-total@<n1>`, accepted, `<n2>` amends `<n1>`, and ada accepts `refunds-end-to-end@<e1>` and `no-refund-over-the-total@<n2>` in one command
- **THEN** it exits 2 and names the narrative, `<n1>` and `<n2>`, and the log is as it was

#### Scenario: A narrative of the rule that remains

- **WHEN** `refunds-end-to-end@<e2>` includes `refund-within-payment@<r1>`, proposed, which supersedes three claims that the narrative does not include, and ada accepts `refunds-end-to-end@<e2>`
- **THEN** it exits 0, the one `accepted` entry names the narrative and `refund-within-payment@<r1>`, and each of the three claims is `superseded`

#### Scenario: Another program's accept

- **WHEN** another program commits an accept of rule set 16, signed by ada, that names `refunds-end-to-end@<e1>` and `refund-within-payment@<r1>`
- **THEN** the entry counts for nothing, and `boom log --json` names the include that it would take out of force

### Requirement: A person deprecates accepted claims

`boom deprecate <name>@<version>... --reason <text> --key <key>` SHALL take one or more accepted versions of claims of any kind out of force, with nothing in their place, in one `v8.Deprecated` entry of rule set 16 that a person's key signs one time. Each version SHALL have the status `deprecated` and keep its accept, and its claim SHALL have no accepted version and bind nothing. A name that left force this way SHALL come back as a first version alone.

#### Scenario: Three claims in one act

- **WHEN** ada deprecates two accepted invariants and an accepted decision in one command
- **THEN** her key signs one time, the log has one new entry, which counts, each version is `deprecated`, no claim of the three has an accepted version, and `boom verify` builds no view again

#### Scenario: The readers of accepted claims

- **WHEN** ada deprecated two of the three accepted rules of `shop`
- **THEN** `boom rules`, `boom query` and `boom search` for `shop` give the third alone, and the numbers at a session's start leave out the two

#### Scenario: A narrative deprecated

- **WHEN** ada deprecates an accepted narrative that no outline holds
- **THEN** the design book does not give it

### Requirement: A deprecation takes each version it names or none

Where one of the versions that a deprecation names is not the accepted version of its claim, Boom SHALL name it and its status, no key SHALL sign, and Boom SHALL append nothing.

#### Scenario: One of three moved on

- **WHEN** ada names three versions, and a newer version of one of the claims is accepted
- **THEN** boom exits 2 and names the old version, its status and the accepted one, no key signs, the log is as it was, and each claim stays in force

### Requirement: Only a person deprecates a claim

Boom SHALL refuse a deprecation with no person's key, and SHALL append nothing. An agent's deprecation, an unsigned one, and one of an earlier rule set than 16 SHALL count for nothing.

#### Scenario: No person

- **WHEN** `boom deprecate` runs with `--provenance`, or with no key where Boom's settings name none
- **THEN** it exits 2 and says that only a person deprecates a claim, and nothing is appended

#### Scenario: Another program's act

- **WHEN** another program commits a deprecation by an agent, one by ada with no signature, and one of rule set 15 that her key signed
- **THEN** each counts for nothing, and the claim stays accepted

### Requirement: The person reads what a deprecation leaves behind

Before the key signs, `boom deprecate` SHALL give each claim that leaves force with its kind and its statement, the reason, and under each claim each accepted or waiting version that names it: as a source, a cause or an include, in an outline or a relationship, as what it changes, supersedes, amends or binds. Boom SHALL refuse nothing for these, and SHALL leave each as it is, but a context.

#### Scenario: A rule that a narrative includes

- **WHEN** an accepted narrative includes `no-refund-over-the-total@<n1>`, a version that waits names it as its source, another that waits amends it, and ada deprecates it
- **THEN** boom gives the three with their status before her key signs, the act counts, and each of the three keeps its status

### Requirement: A context is deprecated with what names it

A deprecation that names a context SHALL name each accepted relationship that joins the context and each accepted term that binds it, or Boom SHALL refuse it and name each one that it lacks.

#### Scenario: A context with a relationship

- **WHEN** ada deprecates the context `catalog` alone, which an accepted relationship joins to `checkout`, and then both in one act
- **THEN** boom refuses the first and names the relationship, and the second takes both out of force

### Requirement: boom show says who deprecated a version

`boom show` SHALL give a version that a person deprecated with that person, the entry, the time and the reason, in its words and, with `--json`, as `deprecated`, beside its accept. The pages of `boom page` SHALL say the same. A version that no person deprecated SHALL have no such field.

#### Scenario: A deprecated version shown

- **WHEN** ada deprecated `no-refund-over-the-total@<n1>`, and `boom show` gives the claim, and then the version
- **THEN** each says that ada deprecated it, the day, the entry and the reason
