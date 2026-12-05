## Context

See proposal.md for why. Today `crates/boom/src/store.rs` keeps one
SQLite file: the table `log` (each entry's signed part, its signature,
its number and its chain), the table `blobs`, and fifteen view tables
that `judge.rs` keeps in step with the log, in the transaction of each
append. A command reads the views, checks the chain from the views' head,
and appends under SQLite's write lock, so many commands read while one
writes. Boom has no process that outlives a command, except `boom page`
and `boom mcp`, which serve for as long as a person or an agent keeps
them.

The claims that shape the design:

- `booms-ledger-is-the-drives-boom-store`: the ledger is the drive's
  `boom` store, each entry an event, and the design book, search and what
  waits on a person its tables. The drive's object orders the entries and
  builds the tree; without the cloud, the host's copy does.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident`: a tool
  opens its store through `weir-resident`, which names it
  `<store>_<drive>`, keeps it in `stores/<store id>/` and lets one leader
  hold it. A second opening is refused at once.
- `each-tool-keeps-its-own-store-for-each-drive`: one process leads a
  store on a host, and the tool's other processes are its clients.
- `tables-are-livestores-wherever-they-are-read`: LiveStore's
  materializers make every table, and a change of a table's shape builds
  the tables again from the log.
- `each-stores-log-is-proved-by-a-hash-tree` and
  `a-signed-act-links-only-what-is-fixed-when-it-is-signed`: the tree of
  Certificate Transparency, and a signed act that names `accepts`,
  `read_up_to` and `signers_last_act`, never its own place.
- `each-stores-events-have-one-schema-and-one-generator`,
  `a-stores-schema-holds-one-file-for-each-event-with-its-permission` and
  `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`.
- `a-host-that-is-not-attached-serves-one-drive-named-local` and
  `a-store-syncs-with-its-object-while-host-toml-names-its-drive`.
- `the-service-manager-starts-each-resident`: a read starts no resident,
  and on a bare install the first command that changes something starts
  it.

LiveStore's Rust client gives a materializer its event, with its number,
the number before it and its client id, and a `query` on the state
database inside the materialization. A materializer returns the SQL
statements that change the tables. `weir-resident` at weir's main
(`d6e409427050c76268624ef53e15f395e9ca3345`) gives the store, its
commit, its backend from `host.toml`, its wait, its tasks and its test
kit. It does not yet give the resident's socket, its start lock or its
end when idle, which `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`
puts there later.

## Goals / Non-Goals

**Goals:**

- Every command reads and writes the drive's boom store, and answers as
  it answers today.
- Each signature of the ledger that boom keeps today still verifies in
  the store, each entry keeps its number, and each counts as it did.
- One drive's boom store syncs with the drive's object while
  `host.toml` names the drive, and stays on the host otherwise.

**Non-Goals:**

- The cloud's `BoomStore` object: its order, its signed tree head, its
  proofs and its TypeScript materializers are boomdrive-cloud's work. The
  host's copy builds the same tree, so it can compare a head that the
  object signs once the object gives one.
- Compaction (`compaction-moves-old-events-to-the-archive`), which comes
  after the rest of the stores' design is built.
- A check of the host's head against a head that the object signs.
- flume's launch setting `BOOM_DRIVE` for a place, which is a change of
  flume's.

## Decisions

### 1. A store for each drive, in the folder that `--store` names

`--store <folder>` names boom's folder of stores, by default `boom/`
under `$XDG_DATA_HOME`. `weir-resident` keeps the drive's store in
`stores/boom_<drive>/` of it. The drive is `--drive <id>`, else
`BOOM_DRIVE`, else `local`, as a launcher names `BOOM_REPOSITORY` today.
The default folder is the folder that holds today's `boom.sqlite`, so a
command on an empty store names `boom import ledger` for the file beside
it.

- Not taken: the drive of flume's configuration for the command's
  repository. boom would read another tool's configuration, and a place's
  drive is the one its launch names (`a-places-drive-is-the-one-its-launch-names`).
- Not taken: `--store` naming the store's own folder. `weir-resident`
  takes the tool's folder and names the store's folder itself.

Proposed: `boom-takes-its-drive-from-drive-boom-drive-or-local`.

### 2. One event for each act, holding the signed part as written

Each act is one event, `v1.Registered`, `v1.Proposed`, `v1.Accepted`,
`v1.RepositorySet`, `v1.Rejected`, `v1.Withdrawn`, `v1.Noted`,
`v1.Approved`, `v1.Recorded` or `v1.Appended`. Its arguments are
`signed`, the signed part as one string, exactly as boom wrote it,
`signature`, and `blobs`. A signature covers bytes, and LiveStore, the
cloud and the page each write JSON in their own form, so a typed
argument for each field would break each signature the first time a
copy wrote it again. Each reader parses `signed` with a JSON parser.

An event carries each blob that its entry names first: its fingerprint
and its bytes in base64. Thus an entry's number is its event's number,
and each entry keeps the number that boom gives it today, which claims'
provenance cites (`entry 3068`).

Each event names the permission `boomdrive.host.report`: boom writes
each event on a host, and a person's authority over an act is the
person's signature, which each copy checks. A console that writes boom's
events takes a new version of an event, with the permission of that
writer. The cloud leads each version and pins the schema
(`the-cloud-leads-the-runners-protocol`).

The schema is `schema/v1/` at the repository's root, as sluice keeps
its own. `crates/boom/src/events/` holds the Rust that `weir schema gen`
writes from it, and a test that calls `weir_schema::check` fails where
the two differ, as flume's and sluice's tests do. boom checks each event
against its schema with weir's check before it commits it, and its
materializer counts an event that fails for nothing.

- Not taken: one event, `v1.EntryAppended`, for every act. The cloud
  could not tell an accept from a proposal by its name.
- Not taken: a blob as an event of its own. Each later entry would take
  a new number, and the numbers that the claims cite would no longer
  name their entries.
- Not taken: blobs in the drive's storage beside the log. A host would
  call the cloud for each body, and a host with no cloud has none.

Proposed: `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`.

### 3. The views are the store's tables, made by boom's judge

Each materializer is one function of boom's judge: it decodes the entry
from `signed`, reads the rows that it needs through the materializer's
`query`, judges the entry by the rules of its rule set
(`an-entry-is-judged-by-the-rules-it-was-written-under`), and returns
the statements that change the tables. An entry that fails counts for
nothing, as on a replay today. The tables are today's views, `persons`,
`claims`, `versions`, `repositories`, `judgments`, `edges`, `paths`,
`bindings`, `notes`, `acts`, `links`, `approvals`, `changes` and
`change_files`, with `blobs`, and four new ones:

- `book`: each narrative of the design book, in its order, with its part,
  its chapter and its mark. A counted entry that changes an outline, a
  narrative, a context or what a claim binds computes the book again
  from the tables and replaces its rows.
- `search`: the words of each claim that stands, its name, legacy id,
  statement, section, scenarios and body, one row for each. `boom search`
  puts the rows in its scope into its FTS5 table in memory, as it does
  today, so no index is kept
  (`an-agent-finds-claims-by-their-words-searched-in-memory-from-the-log`).
- `waiting`: each version that waits on a person, its author and the
  entry that proposed it. `boom search --proposed`, `boom accept
  --waiting` and the page's "Waiting on you" read it, and make the
  batches from it.
- `tree`: decision 4.

`acts` keeps each entry's signed part, its signature and the person
whose key signed it, so `boom log`, `boom lineage` and `boom show
<number>` answer from the tables, and the judge finds a signer's last
signed act there.

`views_head` and the views' form go: LiveStore keeps its own head, and
builds the tables again when a table's shape changes
(`views-computed-from-the-ledger`, `status-read-from-events`).

`boom verify` replays the log in memory with the same judge, compares
each table with the replay, and where one differs builds the tables
again from the log, as LiveStore does at a change of shape.

- Not taken: boom's views in a SQLite file of its own beside the store.
  The same facts would be kept twice, and the page and the cloud would
  not get them.
- Not taken: materializers in SQL alone. A second judge in SQL would have
  to agree with the judge in Rust, rule set by rule set.

### 4. The tree, built by the host's copy

A materializer adds each event's leaf to the table `tree`, with the head
at that event, in the transaction that stores the event. The table
`tree_edge` keeps the right edge of the tree, a hash for each level, so
each head takes one hash for each level. The tree is the one of RFC 9162:
a node is the SHA-256 of the byte 1, its left and its right. A leaf is
the SHA-256 of the byte 0 and the JSON object, in the form of RFC 8785,
of `args`, `name`, `number`, `parent` and `writer` (record-log, "A leaf
is the hash of its event's place, name, writer and arguments"). The
form names each part that `each-stores-log-is-proved-by-a-hash-tree`
names, in one encoding that Rust and TypeScript both write.

Where the store has no backend, the host's copy orders the events, and
its tree is the store's. Where the store syncs, the object orders the
events, and the host's tree over the events it holds is a copy: LiveStore
rolls back and applies again an event that the object orders after
another, and the materializer builds its leaf again.

- Not taken: no tree on the host. A host with no cloud would have no
  proof, and a signed act no head to name.
- Not taken: a leaf over the event's JSON as stored. Rust and TypeScript
  write it in other forms, so two copies would not agree.

Proposed for the whole system:
`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`.

The tree is a table, so LiveStore builds it again from the log where the
tables are lost. A changed event and lost tables then leave the log and
the tree in step. Each signed act keeps the head that its signer read in
`read_up_to`. `boom verify` checks each head of an act whose signature
holds against the tree that the log gives there. Where the log does not
give the head, `boom verify` reports the store as altered, and names the
act and the entry it read up to.

- Not taken: the tree head kept in a file of boom's own beside the
  store. The file would be lost with the tables, and the same fact kept
  twice.
- Not taken: a head that does not hold counts the act for nothing and
  nothing more. A changed log then passes `boom verify`.

Proposed for boom:
`boom-verify-checks-the-head-that-each-signed-act-names`.

### 5. Rule set 2: what a signed act links, and a signed note

Rule set 2 adds `read_up_to` and `signers_last_act` to each signed
entry's signed part. `read_up_to` is the number of the newest event that
the orderer had fixed, and the head that `tree` gives there: with no
backend, the store's last event; with a backend, the newest event that
the copy holds from the object, never an event that waits to sync, whose
number can still move. `signers_last_act` is the act hash of the newest
entry before it that the same person signed, from `acts`, counted or
not, or null. The judge counts for nothing an entry whose links do not
hold (persons-acts). A command that commits at a moved base judges the
signed entry again; only where the person signed another act meanwhile
does it ask for the person's key again.

A note is a signed act under rule set 2
(`booms-ledger-is-the-drives-boom-store`): `boom note` signs with `--key`
or the key of Boom's settings, and `boom page` signs the note of its
form with the key of the settings, the person present. This departs from
`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`, whose
version of 2026-11-23 keeps a note unsigned because a note binds no
work. The decision that the person accepted on 2026-12-05 makes each
note a signed act. Proposed: a new version of
`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`, with
Before and Now (`a-decision-that-changes-a-rule-says-before-and-now`).

An entry of rule set 0 or 1 is judged as before, so each entry that
moves in from an old ledger counts as it did.

### 6. `boom host`, and a command that opens the store alone

`weir-resident` lets one process hold a store, and refuses a second at
once. boom runs as many short commands at once, hooks and agents among
them, and as `boom page` and `boom mcp`, which serve for hours. So:

- `boom host` is boom's resident. It opens the store of each drive that
  an ask names, with its backend where a `host.toml` names the drive,
  found as sluice finds its attachment in
  `$XDG_CONFIG_HOME/flume/accounts/*/host.toml`
  (`a-hosts-attachment-lies-in-flumes-configuration-folder`). It reaches
  the cloud only through `weir-resident`'s sync and `weir-attach`'s
  tokens.
- It listens on `host.sock` in the folder that `--store` names, and
  speaks JSON lines, a `hello` with boom's version first
  (`residents-speak-json-lines-over-a-unix-socket`). Its asks are
  `read`, SQL that reads the tables, which it refuses where the statement
  writes; `commit`, events at the base that the command read, which it
  commits only where the store's last event is still that base
  (`a-write-commits-its-places-events-through-flume-host-at-the-base-it-read`);
  and `end`.
- A command asks `boom host` first. Where none answers, it opens the
  store alone, with no backend, for its own length, and waits up to 30
  seconds while another command holds it. A write to a drive that a
  `host.toml` names starts `boom host` instead, so that its events sync.
  A read starts none (`the-service-manager-starts-each-resident`).
- `boom page` and `boom mcp` open the store for each request, and hold
  it between none.
- A `read` answer names `fixed`, the newest event that the store's
  orderer had fixed, which a signed act names in its `read_up_to`.
- `boom verify` and `boom import ledger` read the log's events, and
  verify builds the tables again, which only the store's leader does.
  Each asks a `boom host` that answers to end, and opens the store
  alone.
- A command opens its store once for its length: each opening of the
  same store in one thread shares the one it holds.
- `boom host` ends once no ask has come for 10 minutes and no event
  waits to sync. A client of another version asks it to end.

boom writes the socket, its start and its end in `host.rs`, and moves
onto `weir-resident`'s socket once weir gives one, as flume and sluice
will. `the-service-manager-starts-each-resident` binds boomdrive, flume
and sluice. boom keeps its rule, and narrows it: a write to a drive with
no backend starts no `boom host`, since its command opens the store
alone, and no process outlives it. The host module still runs nothing
on the host (host-module).

- Not taken: each command opens the store alone, with its backend. Each
  hook would fetch a sync token and open a socket to the cloud, and a
  short command can exit before its events reach the object.
- Not taken: a command reads LiveStore's state file with SQLite. boom
  would depend on LiveStore's files, and a command of another shape would
  read tables that its boom does not hold.
- Not taken: each command starts `boom host`. A read would start a
  process (`the-service-manager-starts-each-resident`).

Proposed:
`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`.

### 7. `boom import ledger` moves an old ledger whole into one drive's store

The whole ledger goes into one drive's store, since one signed accept
names the claims of several repositories, and a link names an entry of
any repository. The move checks the file's chain, judges the entries in
memory as the store will judge them, and refuses where one would count
differently. It then commits the entries in order, in batches of 256,
each entry with the blobs that it names first, and goes on after the
entries of the file that the store already holds. It opens the file only
to read it, and keeps nothing of the chain.

Proposed:
`boom-import-ledger-moves-an-old-ledger-whole-into-one-drives-store`.

### 8. The claims that this design changes

- `boom-keeps-its-records-in-a-database-on-each-machine-and-the-drive-orders-them-when-attached`:
  a new version. The database on each machine is the drive's boom store,
  a LiveStore store; point 6, "the log is a chain", becomes the hash tree;
  and a note is signed. Its other points stand.
- `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`: a new
  version (decision 5).

### 9. Dependencies

boom takes `weir-resident` and `weir-schema` from weir at
`d6e409427050c76268624ef53e15f395e9ca3345`, and `livestore`,
`livestore-schema`, `livestore-sync` and `livestore-sync-cf` at the
source and revision of weir's workspace,
`https://github.com/afterthought/livestore-contrib` at
`fc59ceea48433714d97ba23bd27273d40aac11a2`. It takes `tokio`, for the
store's calls, and a crate that writes the JSON form of RFC 8785. Rust
moves to 1.99.1, the least release that builds LiveStore's Rust client,
in `.prototools` and `rust-toolchain.toml`. The flake gives cargo's hash
of each git crate. `rusqlite` stays, for the search's table in memory and
for the move's read of an old file.

## Risks / Trade-offs

- [A short command opens LiveStore's client each time it runs, so a hook
  pays the opening where no `boom host` runs] → The opening reads the
  tables on disk and builds none, and the store's tests on a log of
  20 000 entries hold a command to the rows it needs.
- [Commands that open the store alone take turns, where today many read
  at once] → Each holds the store for its own length only. A host that
  keeps `boom host` running answers each read through it.
- [A blob rides in its event. The largest blob of the ledger on this host
  is 683 532 bytes, 911 376 in base64, near the 1 MiB that a socket of
  the cloud takes in one message] → The host's store has no limit. A
  limit for the object's sync is the cloud's to set, by a new rule of
  boom's if it needs one.
- [The leaf's form binds the cloud's object, which has not built its
  tree] → The form is proposed as a claim for the whole system, so the
  cloud builds the same leaf, or a later version of the claim changes
  both.
- [Each note now asks for the person's touch] → The person accepted the
  design that makes a note a signed act. The new version of
  `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key` puts the
  change before the person.
- [A write to an attached drive leaves `boom host` running for 10
  minutes] → It ends when idle, and holds nothing that a command needs:
  a command asks it, or asks it to end where its version differs.

## Migration Plan

1. The release with this change reads no `boom.sqlite`. A command on an
   empty store names `boom import ledger <folder>/boom.sqlite`.
2. A person runs `boom import ledger ~/.local/share/boom/boom.sqlite`
   once on each host, for the drive whose store keeps the ledger: `local`
   with no `--drive`. The file stays as it was, so the release before this
   one still reads it.
3. A host that later keeps the ledger in a drive of the cloud moves it
   with `--drive <id>`, on a store that holds no entry yet.
