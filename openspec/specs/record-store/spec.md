# record-store Specification

## Purpose
Where boom keeps its records: the drive's boom store, the LiveStore
store `boom_<drive>` in `stores/boom_<drive>/` of boom's folder, holding
the log, the long text by fingerprint and the views of the current
records as its tables, the views always computed from the log
(record 0005; core.1, core.2).

## Requirements

### Requirement: A store for each drive on the machine

boom SHALL keep a drive's ledger in the LiveStore store `boom_<drive>`, opened through `weir-resident`, in `stores/boom_<drive>/` of the folder that `--store` names, or else of `boom/` under `$XDG_DATA_HOME`, or under `~/.local/share/` where `XDG_DATA_HOME` is unset or empty. The drive SHALL be `--drive <id>`, else `BOOM_DRIVE`, else `local`. Only `boom init`, `boom import ledger` and `boom host` SHALL make a store, and `boom host` SHALL write a first entry only as a command asks it to.

#### Scenario: The default store

- **WHEN** `boom init` runs with `XDG_DATA_HOME` set to a folder, no `--store`, no `--drive` and no `BOOM_DRIVE`
- **THEN** the store is the folder `boom/stores/boom_local/` under that folder, made with the folders above it

#### Scenario: A store named outright

- **WHEN** `boom init --store <folder>` runs, then `boom log --store <folder>`
- **THEN** both use the store in `<folder>/stores/boom_local/`, and nothing is made under `XDG_DATA_HOME`

#### Scenario: A drive named

- **WHEN** `boom init --store <folder> --drive <id>` runs, then `boom log --store <folder>` runs with `BOOM_DRIVE` set to `<id>`
- **THEN** both use the store in `<folder>/stores/boom_<id>/`

#### Scenario: No store yet

- **WHEN** `boom propose` runs where the drive's store holds no event, and no account's `host.toml` names the drive
- **THEN** it exits 3 naming the store and saying `boom init` makes one, and no folder is made

### Requirement: A drive's id has one form

A drive's id SHALL be one ASCII letter, digit, `-` or `_`, or more of them, the form that `weir-drive-id` holds for each tool. Boom SHALL refuse any other id from `--drive` or `BOOM_DRIVE`, exit 2, before it opens or makes a store. In the store's id `boom_<drive>`, all after the first `_` SHALL be the drive's id (`a-store-of-a-drive-is-named-by-its-store-and-its-drive`).

#### Scenario: An id of another form

- **WHEN** `boom init --drive "d 1"` runs
- **THEN** boom exits 2, names the id and the form, and makes no folder

#### Scenario: An id that holds an underscore

- **WHEN** a command names the drive `shop_two-b`
- **THEN** its store is `boom_shop_two-b`, in `stores/boom_shop_two-b/`

### Requirement: A drive with no store is told the stores of its folder

Where the drive has no entry, here or in the cloud, boom SHALL name the drive and, by drive, the stores of the other drives of the folder, which `BOOM_DRIVE=<drive>` reads. It SHALL offer `boom import ledger` for the ledger file `boom.sqlite` beside them only where no store of the folder holds its entries, and otherwise `boom init`. Boom SHALL tell a store that holds them by its first entry alone, which has the act hash of the file's first entry.

#### Scenario: An old ledger file beside it

- **WHEN** `boom show <name>` runs where the drive's store holds no event, the folder holds a ledger file `boom.sqlite`, and no store of the folder holds its entries
- **THEN** it exits 3, names the drive, and says that `boom import ledger <folder>/boom.sqlite` moves that file into the store

#### Scenario: An old ledger file that another drive's store holds

- **WHEN** the ledger file `boom.sqlite` beside the stores was moved into the store of the drive A, and `boom show <name> --drive B` runs where the drive B has no store
- **THEN** it exits 3, names the drive B, names the drive A among the stores of the folder with `BOOM_DRIVE=<drive>`, says that the store of the drive A holds the entries of `boom.sqlite`, says that `boom init` makes one, offers no `boom import ledger`, and makes no folder

### Requirement: An account's host.toml that does not read

Where the drive's store holds no event, no account's `host.toml` that reads names the drive, and one does not read, boom SHALL exit 3 and name each that does not read. It SHALL make no store and offer no `boom init`.

#### Scenario: One that does not read

- **WHEN** the `host.toml` of the one account does not read, and `boom query --drive d-1 --repository shop` runs with no store of `d-1`
- **THEN** boom exits 3, names that file, and makes no store

### Requirement: The views are the store's tables

The store's views SHALL be its tables, each made by LiveStore's materializers from the store's events before one that stops them, each event that boom reads judged by boom's checks. A commit's events SHALL change the tables in the transaction that stores them. Where a table's shape changes, the tables SHALL be built again from the log, up to the same stop. No answer SHALL change when the tables are built again.

#### Scenario: Views deleted

- **WHEN** a store holds a proposed and an accepted version, its tables are deleted, and `boom show <name> --json` runs
- **THEN** the answer is the one given before the tables were deleted, and the tables are there again

#### Scenario: Views behind the log

- **WHEN** another program commits an entry to the store
- **THEN** the next command's answer counts that entry as the log's checks judge it

#### Scenario: One transaction

- **WHEN** writing a proposal's version to the tables fails
- **THEN** the command exits 3, and the proposal's event is not in the log either

#### Scenario: Views of an older form

- **WHEN** a store's tables were made by a boom whose tables had another shape, and `boom query --repository shop --json` runs
- **THEN** the tables are built again from the whole log, and the answer is the one a full replay gives

### Requirement: Two writes begun at once both land

boom SHALL make a second write wait for the first, through `boom host` or the store's one leader, rather than fail, so two writes begun at once both land, one after the other.

#### Scenario: Two proposals at once

- **WHEN** no `boom host` runs, and two processes each propose a different claim to one store at the same moment
- **THEN** both exit 0, and the log holds both entries one after the other, each counted

#### Scenario: A read during a write

- **WHEN** a command holds the store alone while it proposes a claim, and `boom show <name>` starts
- **THEN** it waits for the store, and answers once the first command has shut it, with the proposal

### Requirement: Long text stored once by its fingerprint

boom SHALL store the body of a version as a blob named by the SHA-256 of its bytes, carried once in the store, by the event of the first entry that names it; the version SHALL name the blob's fingerprint, and a blob whose bytes do not hash to its name SHALL be reported as unreadable, never shown.

#### Scenario: One body, two versions

- **WHEN** two versions of a claim are proposed with the same body file
- **THEN** the store holds one blob for that body, and both versions name its fingerprint

#### Scenario: A body read back

- **WHEN** `boom show <name>@<version>` runs for a version proposed with a body
- **THEN** the body's text is given, exactly the bytes proposed

#### Scenario: A blob altered

- **WHEN** a blob's bytes are changed in the store's table of blobs and `boom show <name>@<version>` asks for the version that names it
- **THEN** it exits 3 naming the fingerprint whose bytes no longer match, and shows no body

### Requirement: A command answers from the views

A command SHALL answer from the store's tables, and SHALL read no event of the log to answer. It SHALL read only the rows that it needs:

- `boom query` and `boom search`: the accepted version of each claim.
- A write: each person, the claims that its entries name, the head of the store's tree, and for an import the claims with an imported version.

A write SHALL judge its entries against those rows.

#### Scenario: A large log

- **WHEN** the log of a store holds 2 000 entries, and `boom query --repository shop --json` runs
- **THEN** boom reads no event of the log, and answers

#### Scenario: A large log, three entries behind

- **WHEN** another program commits three entries to that store, and `boom query --repository shop --json` runs
- **THEN** boom reads no event of the log, and its answer counts the three entries as the log's checks judge them

#### Scenario: A write on a large log

- **WHEN** `boom propose` runs on that log
- **THEN** boom reads no event of the log before it commits. It reads as many rows as it does on a log of ten entries

#### Scenario: A query reads the accepted versions only

- **WHEN** a claim for `shop` has 20 versions, one of them accepted, and `boom query --repository shop --json` runs
- **THEN** boom reads one version of that claim from the views

#### Scenario: A write reads the claims it names

- **WHEN** a store holds two claims of 20 versions each, and an agent proposes an amendment of one of them
- **THEN** boom reads the versions of that claim from the views, and no version of the other claim

### Requirement: boom verify checks the log and rebuilds the views

`boom verify` SHALL compute each event's leaf and the tree from the log, up to an event that stops the tables, compare them with the store's tree, and replay the same events. It SHALL compare each table with the replay, build the tables again where one differs, and name each that differed. Where the tree does not hold, it SHALL report the store as altered, naming the first entry whose leaf differs, exit 3 and write nothing.

#### Scenario: Nothing differs

- **WHEN** `boom verify --json` runs on a store whose log, tree and tables agree
- **THEN** it exits 0 with a `boom-verify/2` object that says the tree holds, gives the tree head, and names no table built again

#### Scenario: A view edited by hand

- **WHEN** a standing version's statement in the `versions` table is changed by another program, and `boom verify --json` runs
- **THEN** it exits 0, names `versions` as built again, and `boom query` then gives the statement the person accepted

#### Scenario: An older entry changed

- **WHEN** the signed part of entry 2 of a three-entry store is changed in the store's log, and `boom verify` runs
- **THEN** it exits 3 naming entry 2 as altered, and the store is as it was

### Requirement: The design book, search and what waits are tables

The store SHALL keep three tables of its own: `book`, each narrative of the design book by its name, with its part, its chapter, its place and its heading, which give the book's order; `search`, the words of each claim that stands; and `waiting`, each version that waits on a person, with its author and its entry. `boom show <outline>`, `boom page`, `boom search` and `boom accept --waiting` SHALL read them.

#### Scenario: The book read from its table

- **WHEN** a person accepts an outline of two narratives, and `boom show <outline> --json` runs
- **THEN** the `book` table holds the two narratives, each with its place in the outline, and the answer gives the book that a full replay gives

#### Scenario: Search reads its table

- **WHEN** a claim is accepted, and `boom search <a word of its statement> --all --json` runs
- **THEN** the `search` table holds the claim's words, and the search finds the claim

#### Scenario: What waits

- **WHEN** an agent proposes a version, and a person then accepts it
- **THEN** the `waiting` table holds the version after the proposal, and does not hold it after the accept

### Requirement: The persons and their keys are tables

The store SHALL keep `persons`, a row for each person that it registers, with their name, whether they are an owner, and the entry that registered them; and `keys`, a row for each key that it registered or added to a person, with the key as an OpenSSH line, its person, the entry that registered or added it, and the entry that removed it or null. A person's keys SHALL be read from `keys` alone.

#### Scenario: A key added and a key removed

- **WHEN** ada registers bo with bo's security key, adds bo's passkey's key, and removes the security key
- **THEN** `persons` holds one row for bo with no key, and `keys` holds two rows for bo: the security key, with the entry that registered bo and the entry that removed it, and the passkey's key, with the entry that added it and null

#### Scenario: Tables of the older shape

- **WHEN** a store's tables were made by a boom whose `persons` held each person's key, and `boom key show --json` runs
- **THEN** the tables are built again from the whole log, and `keys` holds the key of each person's registration

### Requirement: The intents are tables

The store SHALL keep `intents`, a row for each intent with its state, its words and the entries of its first version and of its last change of state; `intent_versions`, a row for each counted version of an intent with its base, subject, body's fingerprint, the version it was split from, proposer, entry, status and answer; and `claim_intents`, a row for each intent version that a claim's version names, in its order. Boom SHALL read each intent from these tables alone.

#### Scenario: An intent answered

- **WHEN** an agent proposes `checkout-in-under-a-minute`, and ada accepts it
- **THEN** `intents` holds one row for it with the state `in_progress` and its words, and `intent_versions` holds its version with the status `accepted`, the answer `accept`, ada and the entry of the accept

#### Scenario: A claim that names two intents

- **WHEN** an agent proposes an invariant with `--intent orders-ship-in-a-day@<v1> --intent checkout-in-under-a-minute@<v2>`
- **THEN** `claim_intents` holds two rows for the invariant's version, `orders-ship-in-a-day@<v1>` at position 0 and `checkout-in-under-a-minute@<v2>` at position 1

#### Scenario: The tables built again

- **WHEN** a store's tables were made by a boom whose tables had no `intents`, and an agent's proposal of an intent reaches the store from another machine
- **THEN** the tables are built again from the whole log, and `intents` holds the intent as `proposed`

### Requirement: The tables stop before an event that boom does not read

Where the log holds an event whose reading is stop, boom SHALL make no row from that event or from any event after it, in any table, the tree among them. The tables SHALL stay as the events before it made them. The log SHALL keep each event, and the store SHALL go on taking the events of its sync. Boom SHALL give no judgment of such an event.

#### Scenario: An answer in the words of version 6

- **WHEN** an agent's version of `checkout-in-under-a-minute` waits as entry 2, and the sync brings a `v6.IntentAnswered` event and then an agent's `v1.Proposed` event
- **THEN** every table is as it was at entry 2, `boom log --json` gives two entries, and the store's log holds four events

#### Scenario: An event that the pinned set lacks

- **WHEN** the sync brings a `v99.Example` event as entry 3, and then an agent's `v1.Proposed` event
- **THEN** every table is as it was at entry 2, and the store's log holds four events

#### Scenario: A boom that reads the event

- **WHEN** a build of boom that reads the event at which another build stopped opens the store
- **THEN** it fills the tables from the whole log, and the store is stopped no more

### Requirement: The tables stop before an entry of a rule set that boom does not know

The tables SHALL stop before an entry whose rule set is later than the newest that boom knows, whatever other fields it holds, as before an event that boom does not read. Boom SHALL give no judgment of it or of any entry after it. Each requirement of a stopped store SHALL hold, and where boom names the event that stopped the tables, it SHALL name the entry's rule set too and say that a newer boom judges it.

#### Scenario: An entry of a later rule set between good entries

- **WHEN** a store holds two entries, and the sync brings an agent's `v1.Proposed` of rule set 17 and then an agent's `v1.Proposed` of rule set 10
- **THEN** every table is as it was at entry 2, `boom log --json` gives two entries and gives `stopped` as `{"number": 3, "event": "v1.Proposed", "rules": 17}`, and the store's log holds four events

#### Scenario: A relationship and a term of a context of a later rule set

- **WHEN** the sync brings an agent's `v8.Proposed` of a relationship of rule set 17 to one store, and an agent's `v1.Proposed` of a term that binds a context of rule set 17 to another
- **THEN** `boom log --json` gives each store's entries before it alone, and `stopped` gives its number, its event and `"rules": 17`

#### Scenario: One log under two judges

- **WHEN** a judge that knows rule set 10 at most and a judge that knows rule set 11 each materialize one log of three entries, of rule sets 10, 11 and 10
- **THEN** the tables of the first stand as at entry 1, the second counts all three entries, and the first store's tables, filled on by the second judge, are the second's

#### Scenario: A ledger file with an entry of a later rule set

- **WHEN** `boom import ledger` reads a file whose entry 4 is of rule set 17
- **THEN** it exits 3, naming entry 4 and rule set 17, and commits nothing

### Requirement: A skipped event leaves its leaf alone

From an event whose reading is skip, boom SHALL write its leaf in the tree and no other row, and SHALL go on to the next event. The process that materializes it SHALL say once on its standard error that it passed over the event, with its number and its name.

#### Scenario: A skippable event between two entries

- **WHEN** the tables are made of a log whose entry 3 is an event that the judge does not read and that its set marks skippable
- **THEN** the tree holds a leaf for entry 3, no other table holds a row of it, entry 4 is judged as it would be, and one line names entry 3 and its event

### Requirement: A read of a stopped store says that its tables are stale

A command that reads a store whose tables stopped SHALL answer from them with its usual exit code, and SHALL say on its standard error that they are stale, the number and name of the event that stopped them, and that a newer boom reads it. With `--json`, each answer that gives the log's `head`, and each of `boom show`, `boom rules`, `boom intents`, `boom intent show` and `boom lineage`, SHALL give `stopped`: `null`, or that event's `number`, `event` and, where its rule set stopped them, `rules`.

#### Scenario: A query of a stopped store

- **WHEN** a store stopped at entry 3, a `v6.IntentAnswered`, and `boom query --repository shop --json` runs
- **THEN** it exits 0 with the claims as they stood at entry 2, `head` gives the number 2, `stopped` gives `{"number": 3, "event": "v6.IntentAnswered"}`, and its standard error names entry 3 and `v6.IntentAnswered`

#### Scenario: A query of a store that is not stopped

- **WHEN** `boom query --repository shop --json` runs on a store whose every event boom reads
- **THEN** `stopped` is `null`, and its standard error says nothing of stale tables

#### Scenario: A read through a command that holds the store

- **WHEN** a command holds a stopped store alone, and another command of its version runs `boom query --json`
- **THEN** the second gives the same `stopped` and the same words as a command that opens the store itself

### Requirement: Each write to a stopped store is refused

Boom SHALL refuse each write to a store whose tables stopped, exit 3 and name the event that stopped them, before it asks for a person's key. The store SHALL NOT change.

#### Scenario: A proposal to a stopped store

- **WHEN** a store stopped at entry 3, and an agent runs `boom propose` on it
- **THEN** boom exits 3, naming entry 3, its event and that a newer boom reads it, and the log holds the same events as before

#### Scenario: An accept of a version in a stopped store

- **WHEN** a store stopped at entry 3, and ada runs `boom accept` of the version that waits
- **THEN** boom exits 3 with the same words, and starts no signing of ada's key

### Requirement: A drive whose rules are signed elsewhere takes no write

A person SHALL say by hand that a drive's rules are signed in another place, in the file `signed-elsewhere/<drive>` of the folder of boom's stores: one line, the place's name. While it stands, boom SHALL refuse each write to the drive, before it opens a store to write or asks for a key, exit 2, with these words alone: `This drive's rules are signed on <place>. Propose it there.` The store SHALL NOT change.

#### Scenario: A proposal of an agent

- **WHEN** the file of the drive names `the shop's own drive`, and an agent runs `boom propose` or calls the tool `propose` of `boom mcp`
- **THEN** boom refuses with `This drive's rules are signed on the shop's own drive. Propose it there.`, the command exits 2, and each file of the store holds the same bytes as before

#### Scenario: An accept of a person

- **WHEN** the file stands, and ada runs `boom accept` of a version that waits, or accepts it on `boom page`
- **THEN** boom refuses with the same words, asks no key, and the log does not change

#### Scenario: A first entry

- **WHEN** the file stands for a drive with no store, and `boom init` or `boom import ledger` runs
- **THEN** boom refuses with the same words, and makes no store

#### Scenario: A drive beside it

- **WHEN** the file of the drive `d-2` stands, and an agent runs `boom propose` for the drive `local`
- **THEN** boom exits 0, and the log of `local` holds the proposal

### Requirement: A drive whose rules are signed elsewhere is read as any other

While the file `signed-elsewhere/<drive>` stands, each read SHALL answer as it does with no file, `boom verify` and `boom accept --waiting` with no `--key` among them, and the store SHALL take each event that its sync brings.

#### Scenario: The rules of a copy

- **WHEN** the file of the drive stands, and `boom rules --repository shop` runs
- **THEN** it exits 0 with the same text as before the file was laid down

### Requirement: A file that does not read is said as such

Where the file `signed-elsewhere/<drive>` does not read, or does not hold one line of plain words, boom SHALL refuse no write in the name of a place. It SHALL exit 3 at each write, say that it cannot tell where the drive's rules are signed, and write nothing.

#### Scenario: An empty file

- **WHEN** the file of the drive is empty, and an agent runs `boom propose`
- **THEN** boom exits 3, says that the file names no place, and the log does not change

### Requirement: A reader's position never passes the stop

Each answer that gives a reader its next position, `boom sends --after`, `boom acts --after` and `boom intent acts --after` among them, SHALL give an entry that the tables hold, never a later entry of the log.

#### Scenario: The sends of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom sends --after 0 --json` runs
- **THEN** the position that it gives is 2

#### Scenario: The intent acts of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom intent acts --after 0 --json` runs
- **THEN** the position that it gives is 2

### Requirement: A reader's position is a settled entry

Each answer that gives a reader its next position SHALL give the last settled entry, and nothing after it. An entry is settled once the store's upstream holds it. In a store with no upstream, each entry is settled. A command that opens the store alone SHALL take as settled what the store's last sync settled. Where the `host.toml` of an account does not read, a store that ever synced SHALL count as one with an upstream (`a-reader-keeps-its-own-position`).

#### Scenario: An entry comes in before one that waits

- **WHEN** entry 8 of this computer waits for the cloud, a reader gets position 7, and then the cloud orders a person's send back and send before it
- **THEN** the reader at 7 gets the send back from `boom acts` and the send from `boom sends`, and the entry of this computer once the cloud holds it

#### Scenario: No boom host runs

- **WHEN** the store synced up to entry 7, entry 8 waits for the cloud, no `boom host` runs, and `boom sends --json` runs
- **THEN** `head` is 7, and `sends` gives no send after it

#### Scenario: A drive that never synced

- **WHEN** an account's `host.toml` names the drive, its store never synced, and `boom sends --json` runs
- **THEN** `head` is 0

### Requirement: boom verify checks a stopped store up to its stop

On a store whose tables stopped, `boom verify` SHALL check the leaves and the tables of the entries before the stop as it checks a whole store, SHALL say that the entries from the stop on are not checked, naming the event, and SHALL exit 3.

#### Scenario: A stopped store that holds

- **WHEN** a log of four events stopped at entry 3, and `boom verify --json` runs
- **THEN** it exits 3, says that the tree holds up to entry 2, names no table built again, and gives `stopped` with entry 3 and its event

#### Scenario: An entry changed before the stop

- **WHEN** the signed part of entry 2 of that store is changed in the store's log, and `boom verify` runs
- **THEN** it exits 3 naming entry 2 as altered

### Requirement: The batches' tables are for a reader that runs no judge

The store SHALL hold the tables of the batches, `waiting_batches`, `waiting_batch_versions`, `waiting_batch_notes` and `closed_batches`, as it holds its other tables: made from its events alone, and built again from the whole log. No command of boom and no page of `boom page` SHALL read them. Each SHALL compute the batches as it did.

#### Scenario: A row edited by hand

- **WHEN** another program changes the `title` of a row of `waiting_batches`, and `boom accept --waiting --json` runs
- **THEN** the answer gives the batch with the statement that its author proposed

#### Scenario: boom verify builds them again

- **WHEN** `boom verify --json` then runs
- **THEN** it exits 0, names `waiting_batches` as built again, and the row gives the statement that its author proposed

#### Scenario: Tables of a boom that wrote no batch

- **WHEN** a store's tables were made by a boom that had no table of the batches, and a command of this boom reads the store
- **THEN** the tables are built again from the whole log, and the batches' rows are those that a full replay gives

### Requirement: boom verify takes the tables away only once the log holds

`boom verify` SHALL build tables again only where one differs from the replay, only after the tree and the head of each signed act hold, and while it holds the store alone. It SHALL write nothing to the log. Where `boom verify` stops after it took the tables away, the next command that opens the store SHALL build them from the log.

#### Scenario: A stop in the middle

- **WHEN** `boom verify` ends after it took the tables away and before it built them, and `boom query --json` runs
- **THEN** it exits 0 with the claims as they stood, and the log holds the same events, byte for byte

#### Scenario: Tables lost and an entry changed

- **WHEN** a table differs, the signed part of an older entry is changed in the store's log, and `boom verify` runs
- **THEN** it exits 3 naming the entry, and the tables are as they were

#### Scenario: The log after the tables are built again

- **WHEN** a table was edited by another program, and `boom verify` builds the tables again
- **THEN** the log holds the same events, byte for byte, and each table equals the replay

### Requirement: The map's tables are for a reader that runs no judge

The store SHALL hold the tables of the context map, `map_repositories`, `map_contexts`, `map_relationships`, `map_claims`, `map_terms` and `map_narratives`, as it holds its other tables: made from its events alone, and built again from the whole log. No command of boom and no page of `boom page` SHALL read them, but `boom verify`, which checks them against a replay.

#### Scenario: A row of the map edited by hand

- **WHEN** another program changes the `statement` of a row of `map_contexts`, and `boom show <context> --json` runs
- **THEN** the answer gives the statement that the context's author proposed

#### Scenario: boom verify builds the map again

- **WHEN** `boom verify --json` then runs
- **THEN** it exits 0, names `map_contexts` as built again, and the row gives the statement that the context's author proposed

#### Scenario: Tables of a boom that wrote no map

- **WHEN** a store's tables were made by a boom that had no table of the map, and a command of this boom reads the store
- **THEN** the tables are built again from the whole log, and the map's rows are those that a full replay gives

### Requirement: The tables of the book's pages are for a reader that runs no judge

The store SHALL hold the tables of the book's pages, `levels`, `level_claims`, `page_paragraphs`, `page_claims`, `page_notes`, `page_relationships` and `page_tiers`, as it holds its other tables: made from its events alone, and built again from the whole log. No command of boom and no page of `boom page` SHALL read them. Each SHALL compute the levels and a version's page as it did.

#### Scenario: A paragraph's row edited by hand

- **WHEN** another program changes the `html` of a row of `page_paragraphs`, and `boom page` serves that version
- **THEN** the page gives the paragraph as its author wrote it

#### Scenario: boom verify builds the pages again

- **WHEN** `boom verify --json` then runs
- **THEN** it exits 0, names `page_paragraphs` as built again, and the row gives the paragraph as its author wrote it

#### Scenario: Tables of a boom that wrote no page

- **WHEN** a store's tables were made by a boom that had none of the seven tables, and a command of this boom reads the store
- **THEN** the tables are built again from the whole log, and the rows of the seven are those that a full replay gives
