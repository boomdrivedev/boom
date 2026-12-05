## Why

Boom's ledger is the `boom` store of its drive: each entry is an event,
and the design book, search and the list of what waits on a person are
its tables (`booms-ledger-is-the-drives-boom-store`). Today boom keeps
its ledger in one SQLite file of its own, chained entry to entry, which
no other tool and no object of the cloud can sync, order or prove. Every
other work store of the family is a LiveStore store that a tool opens
through `weir-resident` (`a-tool-opens-its-store-for-a-drive-through-weir-resident`),
and a hash tree proves each store's log
(`each-stores-log-is-proved-by-a-hash-tree`). A signed act now names how
far its signer had read the log and its signer's last signed act
(`a-signed-act-links-only-what-is-fixed-when-it-is-signed`). Boom does
neither.

## What Changes

- **BREAKING: a store for each drive.** Boom keeps its ledger as the
  LiveStore store `boom_<drive>`, opened through `weir-resident`, in
  `stores/boom_<drive>/` of the folder that `--store` names, by default
  `boom/` under `$XDG_DATA_HOME`. The drive is `--drive <id>`, else
  `BOOM_DRIVE`, else `local`. The SQLite file `boom.sqlite` is no longer
  boom's store.
- **Each entry is an event.** Each act is one event of boom's schema,
  `v1.<Act>`, which holds the entry's signed part exactly as written and
  its signature. An event holds the bytes of each blob that its entry
  names first. The schema is JSON Schema in `schema/v1/`, one file for
  each event with its permission, and `weir schema gen` writes boom's
  Rust from it.
- **The views are the store's tables.** LiveStore's materializers make
  every table, each by boom's judge, so an entry that fails boom's
  checks counts for nothing as before. The design book, search and the
  list of what waits on a person are tables of their own. A change of a
  table's shape builds the tables again from the log.
- **BREAKING: a hash tree in place of the chain.** The log is proved by a
  Certificate Transparency hash tree over the store's events. Without the
  cloud, the host's copy orders the entries and builds the tree. With the
  cloud, the drive's object orders them, and the host's copy builds the
  same tree from the events it holds. An entry no longer carries the hash
  of the entry before it. `boom verify` checks the tree, and `boom log
  --json` gives each entry's leaf.
- **Signed acts link what is fixed.** Under the new rule set 2, each
  signed entry names `read_up_to`, the tree head at the newest event that
  its signer had read, and `signers_last_act`, the act hash of its
  signer's last signed entry. A note is a signed act.
- **`boom host`, boom's resident.** One process on a host leads boom's
  store for each drive that a command asks of it, and syncs each store
  whose drive `host.toml` names. A command asks `boom host` where it
  answers. Where none answers, a command opens the drive's store alone,
  with no backend, for its own length. A write to a drive that `host.toml`
  names starts `boom host`.
- **`boom import ledger <file>` moves an old ledger.** It takes each
  entry of a ledger file, in order and at its number, into the drive's
  store, which holds no other entry, with its signed part, its signature
  and its blobs, and leaves the file as it was.

## Capabilities

### New Capabilities

- `ledger-events`: boom's store schema: one event for each act, the
  signed part and the blobs that an event holds, each event's permission,
  and the Rust that `weir schema gen` writes from the schema.
- `boom-host`: boom's resident: when it starts, its socket and its asks,
  the stores that it leads and syncs, and its end when idle.
- `ledger-move`: `boom import ledger`, which moves an old ledger file into
  a drive's store whole.

### Modified Capabilities

- `record-store`: a store for each drive through `weir-resident`; the
  views as the store's tables made by materializers, with the design
  book, search and what waits on a person among them; one leader in
  place of many readers beside one writer; long text in the event of the
  entry that names it; what `boom verify` checks and builds again.
- `record-log`: an entry as an event of the drive's store; the orderer of
  the entries; the hash tree in place of the chain; a changed entry found
  by `boom verify`; the act hash with no number and no tree; rule set 2.
- `persons-acts`: the links of a signed act, `read_up_to` and
  `signers_last_act`; a note signed by its person.
- `narrative-notes`: a note is signed by its person's key under rule set
  2; only a withdrawal counts with no signature.
- `narrative-page`: the page signs a person's note with the key of
  Boom's settings.
- `command-line`: `--store <folder>`, `--drive <id>`, and the commands
  `host` and `import ledger`.
- `agent-tools`: `boom mcp` names `host` and `import ledger` absent, and
  refuses a call that names a drive.
- `claim-edges`, `claim-attachments`, `claim-versions`, `plan-approvals`,
  `lineage` and `repository-rules`: a scenario's entry written by another
  program is committed to the store, where it was appended to a chained
  log.

## Impact

- `crates/boom/src/store.rs`: the store opened through `weir-resident`, its
  tables and materializers, the asks of `boom host` and the opening
  alone; `rusqlite` stays only for the search's memory table and the
  move's read of an old file.
- `crates/boom/src/entry.rs`, `judge.rs`, `sign.rs`: the events, rule set
  2, `read_up_to` and `signers_last_act`, and the signed note.
- `crates/boom/src/tree.rs`: the hash tree.
- `crates/boom/src/host.rs`: `boom host`.
- `crates/boom/src/cli.rs`, `page.rs`, `mcp.rs`, `search.rs`, `view.rs`:
  the options, the new commands, the page's signed note, and the reads of
  the new tables.
- `schema/v1/`: boom's store schema, new and public. The cloud pins it
  (`each-stores-events-have-one-schema-and-one-generator`).
- Dependencies: `weir-resident` and `weir-schema` from weir at one
  revision, LiveStore's Rust crates at the source and revision of weir's
  workspace (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`),
  and `tokio`. Rust moves to 1.99.1, the least release that builds
  LiveStore's Rust client. The flake gives cargo's hashes of the git
  crates.
- The claims proposed in Boom: the decisions
  `boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`,
  `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`,
  `boom-import-ledger-moves-an-old-ledger-whole-into-one-drives-store`
  and `boom-takes-its-drive-from-drive-boom-drive-or-local`, the invariant
  `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`
  for the whole system, and new versions of
  `boom-keeps-its-records-in-a-database-on-each-machine-and-the-drive-orders-them-when-attached`
  and `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`.
- The cloud's `BoomStore` object, which orders a drive's boom events,
  builds and signs the tree and makes the same tables in TypeScript, is
  boomdrive-cloud's work. flume's launch sets `BOOM_DRIVE` for a place in
  a change of flume's.
