# boom

**Built in part.** The binary keeps a store's claims in a log on the
machine, answers from it, and gives an agent the claims that stand for
the repository it works in. The views and `boom check` are designed,
and the site shows what boom will do.

A ledger of what a project has claimed about itself: its invariants,
its decisions, its assumptions, its terms and the narratives that
explain them, each recorded with who proposed it,
who accepted it and what it replaced. Its rules for a scope, its
decision records, its design book and its context map are views
computed from the ledger, and `boom check` reads the work against the
claims that hold.

<p align="center"><img src="docs/diagrams/boom.svg" alt="An agent runs boom propose and a person runs boom accept; each appends an event to the ledger, where each record's status is read from its events. The views, the rules for a scope, the decision records, the design book, the context map and boom check, are computed again from the ledger after each accept, and a superseded claim leaves them." width="900"></p>

- **The site:** https://boom.boomdrive.dev

## What it does

- **A store for each drive.** boom keeps a drive's ledger as the
  drive's boom store, `boom_<drive>`, a LiveStore store in
  `stores/boom_<drive>/` of the folder of boom's stores. That folder is
  `boom/` under `$XDG_DATA_HOME`, unless `--store` names another. The
  drive is the one `--drive <id>` names, else the one `BOOM_DRIVE` names,
  which a launcher such as flume sets, else `local`. Each entry is an
  event of the store. The event holds the entry's signed part exactly as
  boom wrote it, its signature, the body of each version that it names
  first, of 256 KiB or less, and the list of the files that it names
  first, each by its fingerprint and size. boom never changes or removes
  an event.
- **A schema that each reader reads.** The store's schema is
  `stores/boom/` of the set that `boomdrivedev/schemas` publishes, one
  folder for each version. This repository keeps no copy of it:
  `devenv.yaml` pins one commit of the set, the devenv shell gives its
  folder as `BOOM_PUBLISHED_SCHEMAS`, and weir writes the Rust of boom's
  events from it. The schema gives each event, and describes the signed
  part of each event's entry in a definition named for its event:
  `proposed_entry` for `v1.Proposed`. Version 2
  holds a key's add and its removal, and a member's accept and reject,
  `v2.Accepted` and `v2.Rejected` under the permission
  `boomdrive.record.accept`, which the cloud writes; version 1 keeps
  the tree that the cloud speaks. Version 5 holds `v5.Proposed`, the
  version of a claim that names the intents it came from, version 6
  the five events of an intent, and version 7 `v7.IntentAnswered`, a
  person's accept, reject or split of an intent's version, which boom
  writes in place of version 6's answer, `v7.Proposed`, the version of a
  claim that carries a correlation id, and `v7.RepositorySet`, which boom
  does not read yet. Version 8 holds `v8.Proposed`, as which
  boom writes a relationship, a version of a context that gives a
  tier and a version that supersedes, each with its correlation id where it has one, `v8.Deprecated`, a person's act that
  takes accepted claims out of force, and `v8.RepositorySet`, which boom does not read
  yet. Four events of the set stop boom's tables: `v3.Recorded`,
  `v6.IntentAnswered`, `v7.RepositorySet` and
  `v8.RepositorySet`. An accept
  is a `v1.Accepted` or a
  `v2.Accepted` event, and a reject a `v1.Rejected` or a `v2.Rejected`,
  each with the same signed part, judged by the same rules: boom writes
  a person's act on a machine as version 1, which their host reports,
  and reads both. boom opens each store offering each event of the
  pinned set, so a key's add and its removal commit. Where a log holds
  an event that this boom does not read, such as a `v6.IntentAnswered`
  or a `v7.RepositorySet`, its tables are stale from there: they stop
  before that event and stay as the entries before it made them, while
  the log and the sync go on. They stop the same way before an entry of
  a rule set later than this boom knows, which it never records as not
  counted, and boom then names the rule set too, as `rules` in
  `stopped`. Each read answers from them and says so on standard error,
  naming the entry and its event, with `stopped` in its JSON. Each
  result of `boom mcp` gives those words after
  its command's JSON, and `boom page` gives them on each page, one that
  it lacks among them. Each write is refused, exit 3, before a key is
  asked. `boom wait` exits 3 where the round has not ended before that
  event, and `boom verify` checks the entries before it and exits 3. A
  newer boom, which reads the event, fills the tables whole and goes on.
  The cloud and the page read an entry with the schema alone. The signed
  part stays one string, since a signature covers its bytes. Each whole
  number gives the maximum 9007199254740991, the largest integer that
  JavaScript holds exactly, so the cloud and the page read each number
  as boom does.
- **The book's pages as rows.** The materializer writes each level of the
  store and the page of each version of every claim as rows, for a reader
  that runs no judge, such as the cloud's page. `levels` gives each level
  and `level_claims` the versions that bind it. `page_paragraphs` gives
  each paragraph of a version with its HTML, and not its words.
  `page_claims` gives the claims that a narrative includes, and
  `page_notes` each note, with whether it is open.
  `page_relationships` gives how the contexts of each version of a
  relationship relate, with its one line. `page_tiers` gives the tiers of
  each version of a context, and the globs whose paths can get a lighter
  one by the accept of a version that waits. An event writes only
  the rows of these tables, and of `book`, that it changes. `book` has a
  row for each narrative by its name, and an `ORDER BY`, the judge's
  `view::BOOK_ORDER`, gives the book's order. No command
  and no page of `boom page` reads the seven tables: each computes its
  answer from the others.
- **Example ledgers for each reader.** `examples/` holds the example
  ledgers that boom publishes for each reader of its store. Each one is
  a ledger's events in the order of its log, the rows of each table
  after them, the batches that wait on a person, `closed`, the
  batches that each accept or reject of its events closed, `pages`,
  `unsent`, `sends`, `book`, `levels` and `acts`. `pages` gives the page of each
  version of a narrative that its tables hold, and the page of each
  version of another claim that a note is on. `unsent` gives the notes
  of its person not yet sent, `sends` its sends, and `book` the design
  book of its tables. `levels` gives each level of its tables, the
  whole system, each repository and each context, with the claims that
  bind it. `acts` gives the acts that end the round on each
  batch that waits: the accept of its person where Boom takes it, the
  send back and the drop. It gives too the acts on each intent that the
  intent's state allows. Each act gives what was asked, the signed
  part that boom's judge writes, the bytes that a signature signs
  over it, and, for an act on a batch, the authors of the versions that
  it names. The example
  `cloud-acts` holds a member's accept, send back and drop as the cloud
  writes them, in `v2.Accepted` and `v2.Rejected`, and the example
  `intents` holds each act on an intent and each of its states, and
  `starts` one yes that accepts two intents and names what it starts, and
  `several-batches` one act that answers several batches at once, and
  `relationships` a relationship of each form, and `context-map` each part
  of the context map. Each image of a page keeps the address that its body
  names, `blob:sha256-<hex>`. boom's tests replay each example and
  compare its rows, its batches, its pages, its notes, its sends, its
  book, its levels and its acts, so a reader that makes boom's tables holds itself
  to the same examples. They replay each example through both builds of
  boom's judge, the machine's and the WebAssembly module, and compare
  the rows of each table, the batches that wait, the closed batches, the
  pages, the notes not yet sent, the sends, the book, the levels and the
  acts with the example's `waiting`, `closed`, `pages`, `unsent`,
  `sends`, `book`, `levels` and `acts`: boom's own tests hold the machine's build, and bun holds
  the WebAssembly module.
- **Boom's answers for each tool that reads them.** `answers/` holds one
  bare file for each answer of a command, or of the judge's module, that
  another tool or the cloud's page reads, refusals too, as Boom printed it.
  Boom makes them from the example ledgers, and a test fails where a file is
  not what Boom answers. `answers/README.md` says who reads each.
- **Files lie beside the store.** A file that an entry names, a file of
  an origin, a narrative's image or a file of a change record, is never
  in an event. boom keeps it by its fingerprint in the drive's own
  database of files, `stores/boom_<drive>/files.sqlite`, before it
  commits the event that lists it, so each event stays small enough for
  the store's sync. Each drive has its own, a drive that no account
  holds among them, and boom reads a drive's files from it alone. For a
  drive that an account's `host.toml` names, `boom host` sends each file
  that a new entry names to the cloud before it commits the entry's
  event, since the drive's store in the cloud takes an event only once
  it holds the event's files. It also fetches each file that its store
  lists and the machine lacks, such as the image of an entry made on
  another machine, and keeps the file only once its bytes match its size
  and fingerprint. The files of a drive that no account holds, whatever
  its id, stay on the machine: nothing sends or fetches them, and
  `files.sqlite` is their only home. The host's own `host.toml`, which
  lists those drives, attaches none. An event that an older boom wrote
  carries its files with it, and boom reads them from there.
- **A hash tree proves the log.** Each event is a leaf of the hash tree
  of Certificate Transparency, in the log's order, and the store keeps
  the tree with each event. No entry carries the hash of another, so a
  signature holds wherever the entry is ordered. `boom log --json` gives
  each entry's leaf, and `boom verify` finds an event that was changed
  or removed.
- **Claims by name, versions by fingerprint.** A claim, an invariant, a
  decision or an assumption, keeps its name for life and gains a
  version for each change, named by the fingerprint of its words. An
  amendment names the version it amends. A new draft supersedes the
  draft that it amends, so a person accepts only the newest draft of a
  claim, and boom accepts it when the nearest version in its line of
  bases that a person accepted is the accepted version. boom keeps a
  long body once, under the fingerprint of its bytes.
- **A version links to its source and its origin.** `--source <name>`
  names a claim that a version rests on, the same word as the "Source:"
  line of a rule. A decision names each claim that it changes with
  `--changes <name>`. Each edge stores the version that it meant: the
  accepted version of that claim, or its newest version where none is
  accepted, or the version that `<name>@<version>` names. boom refuses
  an edge to a claim that the store does not hold, and an edge in any
  other form, such as a URL or the number of an old record. `--origin
  <file>` names the file that a version came from, such as a mockup,
  and boom keeps its bytes under their fingerprint. `--origin
  git:<repository>@<commit>:<path>` names a file in a commit, and an
  agent opens it with `git show <commit>:<path>`. `--origin
  elaboration:<repository>/<name>` names the elaboration that made a
  version, as sounding names it, one at most. The edges are part of
  the version's fingerprint, so a person signs them. `boom show
  <name>@<version>` gives each edge, marks an edge out of date where
  another version of its claim is accepted now, and gives `Before:` and
  `Now:` for a change. `boom show <name>` gives the versions as a tree by
  base and the claims that rest on the claim. `boom show --artifact
  <fingerprint>` writes the bytes of a file that boom keeps. boom builds
  the graph from the edges when asked, and keeps no graph.
- **A version carries the correlation id of the run that made it.** One
  value says which elaboration proposed a version, or which place that no
  elaboration started. Its launcher sets `BOOM_CORRELATION`, and `boom
  propose`, `boom supersede`, both imports and the tools of `boom mcp`
  write the value in each version that they propose; no argument gives it.
  An id has 1 to 128 characters, and boom reads nothing from it but
  whether two are the same. It is no part of a version's fingerprint, and
  a new draft carries the id of its own run. Beside the variable boom
  refuses `--origin elaboration:<repository>/<name>`, since the id names
  the elaboration, and takes an origin that is a file or a commit. `boom
  show` gives the id of each version and under each note. `boom query
  --correlation <id>` gives each version of the id that is not withdrawn,
  with its open notes, and `--after <entry>` gives those that a later
  entry proposed. `boom wait`, `boom acts`, `boom accept` and `boom page`
  take `--correlation <id>` too. Rule set 14 brings the id, and an id in
  an entry of an earlier rule set makes it count for nothing.
- **A term is a word and its meaning in one context, one repository or
  the whole system.** A term binds the one context that defines it:
  `boom propose term <word> <meaning> --context <name>` proposes it.
  `--repository <name>` proposes a term of a repository, and `--system`
  one of the whole system. Each `--replaces <old word>` names an old word
  that the term replaces. One word can have a term in each of two
  contexts, with a meaning for each, and boom refuses a term for two
  contexts: words that contexts share bind a context drawn for them.
  Where a file is named, the narrowest term of a word stands: the term
  of the file's context, then the term of its repository, then the term
  of the whole system. An amendment of a term binds what its base binds,
  with one exception: `--amends <version> --context <name>` moves an
  accepted term of a repository or of the whole system to one context,
  and the accept of the move takes the wider term out of force. A person
  signs the old words with the term. boom keeps them in the log alone:
  `boom show` gives them to the person who accepts, and `boom query` and
  `boom search` never give them. No list of old words goes into a
  repository.
- **A context owns paths.** `boom propose context <name> <statement>
  --path <repository>:<pattern>` proposes a context, and `--path` can
  come more than one time. Each glob names its repository, such as
  `sluice:crates/sluice/src/overview*.rs`. The pattern has the form of
  the `paths:` line of a Claude Code rules file: `*` stays in one part
  of a path, `**` crosses any number of parts. The globs are part of the
  version's fingerprint, so a person signs them. A context binds the
  repositories that its globs name. Until someone draws a context, each
  repository is one context, and drawing a context moves no claim.
- **A context says its responsibility and has a language.** Its statement
  says what it is responsible for, and its body says what it offers its
  neighbours and what it leaves to them. Its language is the accepted
  terms that bind it. `boom query` gives each context with its body and
  its language, and in JSON as `body_text` and `language`. The page of a
  context gives the three under "What it is responsible for", "What it
  offers and leaves" and "Its language".
- **A context can give its tiers.** A version of a context can give the
  testing tier of its paths, `--testing-tier` with `low`, `standard` or
  `critical`, and their planning tier, `--planning-tier` with `none`,
  `auto` or `manual`, each from the lightest to the strictest. It gives
  either, both or neither, and neither gives the other. A tier that it
  does not give is the policy file's. The tiers are part of the
  version's fingerprint, and only a person's accept changes them, so an
  amendment names each tier that it keeps. Before a person accepts a
  version of a context, its page and "Waiting on you" name each glob
  whose paths can get a lighter tier by the accept, with the tier from
  and to, or say that no path gets one. A path keeps a stricter tier
  that another context or a pattern of the policy file gives it. `boom
  show` and `boom query` give both tiers of a context. From rule set 16
  a version can give a tier, and it is a `v8.Proposed`.
- **A relationship says how two contexts relate.** `boom propose
  relationship <name> <statement> --pattern <pattern>` proposes one, and
  its statement says why they relate so. A partnership and a shared
  kernel join two equals, each named with `--between`. Each other pattern
  names `--upstream` and `--downstream`, and each side has its roles. The
  pattern is one of `partnership`, `shared_kernel`, `customer_supplier`,
  `conformist`, `anticorruption_layer`, `open_host_service` and
  `published_language`. `--term <term>=<context>` names a term that
  crosses, and the context that defines it. Between two contexts, a term
  crosses in one relationship alone, and where a person accepts more than
  one relationship of the two, each names its terms. A relationship binds
  the repositories of its two contexts, at the versions that it names. A
  person accepts it only between accepted contexts, accepted before it or
  in the same accept. `boom show`, `boom query` and `boom search` give it
  in one line, such as `catalog -> checkout: conformist; price crosses,
  catalog defines it`. It is no rule, so `boom rules` gives none. An agent
  gets the relationships of a context at its first edit there.
- **Each kind needs its own fields.** Every claim needs a statement of
  one line. A decision also needs a body: its context, options, outcome
  and consequences. `boom propose` refuses a decision that lacks one of
  them, as the text below says. An invariant's body is optional and holds
  examples alone: what breaks it, then what does not. An assumption's body is optional and says what would
  challenge it. A new version has no scenarios. An old version keeps
  the scenarios it was written with.
- **An agent proposes; a person accepts.** An agent's proposal names
  its provenance. Only a person accepts or rejects, and signs the entry
  with a security key the store registers to them, the person present
  (record 0006). `ssh-keygen -Y verify` checks that signature with no
  boom. From rule set 7 a person also signs with a passkey. The store
  registers its key as a security key, and its signature has OpenSSH's
  form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, which boom's judge
  verifies as `ssh-keygen -Y verify` does. A person rejects several
  versions with one reason and one touch of the key.
- **A person holds one key or more.** A person's registration gives
  them their first key. From rule set 8 an owner adds a key to a person
  with `boom key add <person> <public-key-file>`, such as the key of the
  person's passkey beside their security key, and removes one with
  `boom key remove <person> <key>`, the key named by its public key file
  or its fingerprint. Each is an act that the owner's key signs. Boom
  takes a person's act signed by any key that the person held at the
  act's place in the log, and a removal never changes an act before it.
  Boom never registers or adds a removed key again, and refuses to
  remove a person's last key. `boom key show [<person>]` gives the
  persons' keys, held and removed, each with its fingerprint and the
  entries that added and removed it.
- **Boom keeps each intent of a drive.** An intent is a record of
  boom's own, apart from the claims: a name for life, kebab case, and
  versions, each a subject of one line and a body. From rule set 10 an
  agent proposes a version with `boom intent propose <name> "<subject>"`
  and its `--provenance`, and it waits on a person's answer; a person's
  own version, signed with `--key`, is their accept. A person answers a
  version that waits with `boom intent accept`, `boom intent reject` or
  `boom intent split <name>@<version> --into <name>=<subject> --into
  <name>=<subject>`, the words that answer a version of a claim, and
  moves an intent with `boom intent done`, `boom intent reopen` and
  `boom intent cancel`, each signed with their key. Each answer is one
  `v7.IntentAnswered` event, and each other act one event of version 6.
  An accept that a page asks for may hold `starts`, the SHA-256 of what
  the yes starts, which the person signs with the rest: boom holds the
  form of a new one, and reads nothing from it.
  An intent is `proposed`, `in_progress`, `done` or `canceled`, or
  `rejected` or `split` where an answer ends it, and only a person's act moves it. `boom propose` and
  `boom supersede` take `--intent`, an intent version that the claim came
  from, any number of times, and a version that names one is a
  `v5.Proposed`. A next version that names none serves those of the
  version that it amends, each at its newest version, but one that a
  person ended; `--no-intent` says that it serves none, and the answer
  says which intents it serves and where they came from. `boom intents` lists the intents with their state and
  their claims, `boom intent show <name>` gives one with its versions and
  acts, and `boom intent acts --after <entry>` gives each act on an
  intent after a reader's position, with the log's last settled entry,
  and writes nothing.
- **The author withdraws a proposal.** `boom withdraw
  <name>@<version>... --reason <text>` closes proposed versions with no
  key: an agent's with `--provenance`, for the versions that an agent
  proposed, and a person's with `--person`, since no key signs it, for
  the versions that the person proposed. A withdrawn version leaves
  each list of what waits.
  `boom search --proposed` lists the versions that wait, each with its
  author and its age.
- **A claim leaves force when another supersedes it.** `boom supersede
  <name> <new-name> [<statement>] --reason <text>` proposes one version
  that supersedes the accepted version of `<name>`. With a new name, the
  version is a first version of a new claim, of the same kind unless
  `--kind` says otherwise, and it binds what `<name>` binds. With an
  accepted claim of the same kind, such as the claim to keep of two
  that say the same thing, the version amends it and copies its
  statement, its body and its sources. `boom propose --supersedes
  <name>@<version>=<reason>` names the claims that a version supersedes,
  any number of them, each with its reason. Only an invariant, a
  decision or an assumption supersedes or is superseded. Each claim
  stays accepted until a person accepts the version, and the person
  reads each claim with its reason before the key signs. That one accept
  takes them all out of force or none: each is superseded and has no
  accepted version, so the query, the search and the hooks no longer
  give it, and the log keeps each entry. boom refuses an accept that
  takes a claim out of force that a narrative of the same accept
  includes.
- **A person takes a claim out of force with nothing in its place.**
  `boom deprecate <name>@<version>... --reason <text>` takes accepted
  claims of any kind out of force with one act that the person's key signs,
  all of them or none. The person reads first each claim, its statement,
  the reason and each version that still names it. Each is `deprecated`
  and binds nothing, and `boom show` gives who took it out, when and why.
  A context goes only with each relationship and each term that names it.
  No agent deprecates a claim: it tells the person which one, and why.
- **A link to a claim that left force is out of date.** boom marks each
  edge, each included claim and each covered claim that names it, and
  names the version that superseded it, or says that it is deprecated. The name comes back as a first
  version, with no `--amends` and with other content, which a person
  accepts as any other.
- **The acts of the lineage that boom owns.** Each entry has an act
  hash, the SHA-256 of its signed part, and a link names an entry that
  the log holds by its act hash. `boom approve <plan>` records a
  person's signed approval of a plan: the plan by the SHA-256 of its
  document, the accepted claims that it covers, and each end of an
  elaboration that the log holds. An agent records each version of a
  change record with `boom record change <repository>:<name>`, and no
  person accepts it. `boom show <repository>:<name>` gives it as
  written, or as landed once sluice's landing links it.
- **Another tool's entries, and the walk.** `boom append
  <tool>.<type>` appends an entry of a type that another tool owns,
  and boom judges its form, its actor and its links. `boom lineage
  <target>` walks the links back to what an entry took in and forward
  to what took it in.
- **Every answer computed from the log.** boom reads whether a version
  is proposed, accepted, superseded, rejected, withdrawn or deprecated
  from the log.
  A record that came in as history keeps its file's own status. It judges
  each entry it reads as it judges a write, so an entry written by hand
  that breaks a rule counts for nothing.
- **An entry stands under its own rules.** Each entry names, in its
  signed part, the rule set that boom wrote it under, and boom judges it
  by those rules alone. A rule that a later release adds holds only for
  the entries after it, so it never voids an entry or a signature that
  came before it. An entry that names no rule set is of rule set 0.
- **The views are the store's tables.** LiveStore's materializers make
  each table from the store's events, in the transaction that stores
  each event, and boom's judge judges each event as it is made. The
  design book, the words that a search reads, and the versions that
  wait on a person are tables too. A command answers from the tables and
  reads no event of the log, so it does not slow down as the log grows.
  `boom verify` checks each leaf against the store's tree, replays the
  whole log, and builds the tables again, naming each table that
  differed.
- **One judge, on the machine and in a page.** boom's judge, its reading
  of entries, its signature check, the store's tables and the
  materializer are one crate, `boom-judge`, in `crates/judge`. The crate
  also computes the batches that wait on a person from the store's
  tables, and each batch that a person's accept or reject closed, the
  oldest first, with its act, the number of the act's entry, the
  person, the act's time and the reason of a reject. It groups the
  versions that one act decided as it groups the versions that wait, so
  a batch closes in the shape in which it waited. An author's
  withdrawal and a newer draft close no batch. It gives a version of
  any claim as its page: the statement as paragraph 0, then each
  paragraph of the body, each with its number, its kind, its
  fingerprint, its words and its HTML. On a narrative's page, the claims
  that the version includes come after the paragraph that names them
  first, each with the version that the narrative includes, its kind,
  its statement and its status. The claims that no paragraph names come
  after the last paragraph. The HTML of a paragraph gives the body's
  raw HTML as text, and each image that the version names at the
  address that the host gives. Each paragraph of a page gives each note
  on that version at that paragraph. The page also gives each note on
  another version of the claim, with the words of its paragraph in that
  version. Each batch that waits gives the notes on its claims
  that its send back names. A note has one form wherever boom shows it: on a page, in a
  batch, in `boom show` and in `boom query --elaboration`. The crate
  gives the design book: the book that the table `book` keeps, or the
  book of another outline, computed from the tables. `boom show
  <outline>` and `boom page` show this book. The crate gives each level
  of the store: the whole system, then each repository, each followed by
  its contexts. Each level gives the invariants, the decisions, the
  assumptions and the terms that bind it, the accepted versions apart
  from the proposed ones. Each claim of a level gives the narratives of
  the book that include it and the count of its open notes. A context's
  level gives the context with its statement and its paths. The crate
  writes the
  signed part of a person's accept, send back or drop of a batch that
  waits, of their accept, reject, split, mark done, reopen or cancel
  of an intent, and of a new intent of their own, from the tables alone, and the bytes that a signature
  signs over it, which a passkey signs as its challenge. `boom page` and
  `boom intent` write their acts through it, so the machine and a page sign one signed part for
  one act. It prepares a person's note too, with its name and no bytes to
  sign, since no key signs a note, and `boom note` and `boom page` append
  what it prepares. It gives the authors of a person's accept or reject: the
  person, each version that it names with the actor of the entry that
  proposed it, and whether the person proposed one of them, so the
  cloud refuses a member's act on their own proposal with no copy of
  the judge. It takes no SQLite, no runtime and no network. It builds for
  the machine, where boom runs it, and as a WebAssembly module for a
  JavaScript host, from the same source. The module gives the store's tables, the statements that
  change them for each event, the rows of a table, the batches that
  wait, and the closed batches, the page of a claim's version, the
  design book, each level with its claims, as `levels`, the signed part of a person's act with the bytes that
  its signature signs beside them, as `authors`, the authors of a
  person's act, and, as `note`, the signed part of a person's note, as
  JSON text. For a member's new intent, `act` takes `propose` with its
  subject and, where given, its name and its body: it gives the same signed
  part as `boom intent propose --key`, with the name, the version and the
  body's fingerprint, and it makes a name from the subject's first words where
  none is given. Where an intent that is proposed or in progress has the
  same subject, spaces and case apart, it gives that intent alone, as
  `stands`, and nothing to sign. Where the words of an act or a note look
  like a key or a password, by the same look as at the terminal, the module
  gives nothing to sign, and its `Error` has `secret`: the `field`, the
  `line`, `from` and `to`, the letters that hold it, and the name of its
  `form`, with no part of the value. A page can mark those letters:

  ```js
  try {
    return JSON.parse(judge.act(JSON.stringify(asked), read));
  } catch (error) {
    if (!error.secret) throw error;
    const { field, from, to } = error.secret; // "/body", 14, 54
    mark(field, from, to);
    say("This looks like a key or a password, so it isn't kept. Take it out and send again.");
  }
  ```

  The module reads the tables
  through a function that its host gives, so a page or a cloud object
  makes boom's tables and shows what waits, what a person closed, a
  narrative with its notes and the book, and writes a person's act and
  their note, with boom's own judge.
  The materializer also writes the context map as rows, for a reader that
  runs no judge: each repository in `map_repositories`, each accepted
  context in `map_contexts` and each accepted relationship in
  `map_relationships`, the claims behind a relationship in `map_claims`,
  the terms that cross it in `map_terms`, and the narratives that cross a
  context or a relationship in `map_narratives`. Such a reader draws the
  map with SQL alone. No command and no page of `boom page` draws it.
  boom's flake gives the module as the package `boom-judge-wasm`, built
  by `crates/judge/build-wasm.sh`, the script that the module's test
  builds it with, so the module that a page loads is the one that the
  test replays. The script builds it for size: cargo's profile `wasm`,
  optimised for size and stripped of its debug data, then wasm-opt, so
  the module holds no names and no other custom section.
- **A signed act names what it read.** Each act that a person signs
  names `read_up_to`: the number of the newest event that the store had
  fixed when the person signed, and the tree's head there. It names
  `signers_last_act` too: the act hash of the person's last signed act,
  or null for the first. An act whose links do not hold counts for
  nothing, so a signed act that was dropped is found.
- **boom host, boom's resident.** One `boom host` on a host leads boom's
  store of each drive that a command asks of it. It syncs each store
  whose drive a `host.toml` of flume's accounts names with the drive's
  object in the cloud. A command asks it first, on `host.sock` in the
  folder of boom's stores, and reads and commits through it. Where none
  answers, a command opens the store alone, with no backend, for its own
  length. While it holds the store alone, it answers the reads of each
  other command of its version on `reads.sock` in the store's folder,
  and refuses each other ask. A read that finds the store held reads
  through it, and a write waits up to 30 seconds for the store. A
  command closes its connection to `boom host`, or to the command that
  holds the store, and lets go of a store that it holds alone, before a
  person's key signs, and opens the store again once the key has
  signed, so `boom host` may end and other commands write while the
  person touches the key, and the act still commits. A
  write to a drive that a `host.toml` names starts `boom host`, so its
  events sync. The computer's service manager, launchd or systemd, starts
  it for the command, so it goes on when the agent or the shell that ran
  the command ends, and it holds nothing of theirs. Where the service
  manager refuses, or the command may not open the socket of `boom host`,
  as in a sandbox, boom starts none: it says why in one line and commits
  with the store opened alone, and the next `boom host` sends the events.
  The command gives `boom host` the accounts folder that it reads, as
  `--accounts`. A read starts none, but in place of an older one that it
  had end, or where it waits for the Boom of a
  drive that the computer joined. A command of a newer version than the
  `boom host` that answers it has it take over, one time, and starts the
  new one where the drive syncs. An older command, and one of no
  version, uses it as it is and never ends it, and `boom host` refuses
  an ask to end from them, naming why. A write from a boom older than
  the newest version that has run as `boom host` starts none, says why
  on its standard error, and commits with the store opened alone; the
  next `boom host` of that version or newer sends its events. A computer's
  service manager can keep `boom host` running, by `boom host --managed`,
  as [Keep boom host running](https://boom.boomdrive.dev/guides/keep-boom-host-running/)
  says: it takes the place of one that a command started, does not end
  for being idle, and leads each store that syncs from its start. For a drive of the cloud, `boom host`
  sends each file that a commit's events list before it commits them,
  for at most 15 seconds, and commits where it cannot send them. It
  sends the files of each event that waits to push, each minute until
  the cloud holds them. It fetches each file that the store lists and
  the machine lacks, with no command, and keeps the file only once its
  bytes match its size and fingerprint. A fetch never holds a command,
  and after a fetch that leaves a file lacking, it fetches nothing for
  that drive for a minute. Where the cloud refuses its token, it sends
  and fetches nothing for that drive for an hour. A `boom host` that a
  command started ends once
  no command has asked for ten minutes and no event waits to sync.
  `boom host` keeps the newest version that has run as it in
  `resident/newest` of the folder of boom's stores, raised at each start
  and never lowered. A `boom host` older than that version, or of no
  version where it is recorded, starts none: it says why, naming the
  newer version and the file, and exits 3. A person removes the file to
  run an older one on purpose.
- **A copy of a drive's log that is only read.** Where a drive's rules are
  signed in another place, a person at the computer says so by hand in the
  file `signed-elsewhere/<drive>` of the folder of boom's stores: one line,
  the place's name. While it stands, boom refuses each write to the drive,
  exit 2, before it writes anything or asks for a key: "This drive's rules
  are signed on <place>. Propose it there." That holds for each command,
  each tool of `boom mcp`, `boom page` and `boom host`, which reads the file
  at each write. Each read answers as before, and the sync goes on. The
  person takes the file away once the rules are signed here. `boom status
  --json` says in `signed_elsewhere.state` whether the file `stands`, is
  `absent` or is `unreadable`, so a program can ask before it starts an
  agent. With an unreadable one, boom writes nothing and exits 3. A
  session's start tells the agent where to propose, in place of how to.
  A drive with no such file takes writes: whoever lays the file down first
  proves that one `boom propose` for that drive is refused.
- **A computer that joins a drive gets its Boom by itself.** Where an
  account's `host.toml` names the drive and the computer has no store of
  it, or one with no entry, the first command starts `boom host`, which
  makes the store and pulls the drive's log from the cloud. The command
  waits up to 10 seconds for it. Where more is to come, it exits 3 and
  says in one line how many entries came, and it never answers from a
  part of the log. The file `arriving` in the store's folder marks a
  store that is not whole yet. A session's hook waits for nothing and
  gives nothing until the Boom is whole. A cloud that cannot be reached,
  a refused key and a drive that the account does not hold any more are
  one line each, with the way on. `boom init` reads the drive's store from
  the cloud first. Where the cloud holds entries, it writes nothing, opens
  the drive's Boom and says so. Where the cloud says that the store is
  empty, it writes the first entry, which the cloud takes before this
  computer's store does: of two computers at the same moment, the cloud
  takes one entry, and the other computer drops its own and opens the
  drive's Boom. Where the cloud does not answer, it writes nothing and
  says so. `boom import ledger` begins a log by the same reading. Where
  this computer began a Boom of its own before an account named the drive,
  and the cloud's log begins with another first entry, `boom host` sets
  that store aside whole in `aside/<time>/` of the folder of boom's stores
  and opens the drive's Boom. The next command says once where it lies and
  how to read it.
- **boom host's log.** `boom host` says its work on its standard error,
  one line at a time, each starting with its time in UTC and
  `boom host:`: its start, each store it opens with its backend, each
  change of a store's sync with the cloud, with each failure in its own
  words, each failed send or fetch of a drive's files, and its end. A
  failure in the same words is said once an hour. Its last line names
  why it ends, in weir-resident's words: `ends: idle for 600s`,
  `ends: <version> takes over`, `ends: asked to end by <version>, pid
  <pid>`, `ends: signal SIGTERM`, or an error with its words. A
  `boom host` that starts where the last run left no such line, as one
  killed with no warning leaves, says that the last run, with its
  version, its process id and its start, ended with no line. A command
  that starts `boom host` gives it `host.log` in the folder of boom's
  stores, and keeps the log of the one before it as `host.log.1`.
- **An old ledger moves once.** boom kept its ledger in one SQLite file
  before, `boom/boom.sqlite`. `boom import ledger <file>` moves it whole
  into the drive's store: each entry in order, at its number, with its
  signed part, its signature and the blobs it names. It checks the
  file's chain first, and judges each entry as the store will, and
  refuses where one would count differently. The file stays as it was.
  A command on a store that holds no entry names this command where the
  file lies beside it.
- **A version binds repositories, contexts, or the whole system.** A
  proposal names the repositories its version binds with
  `--repository`, the contexts with `--context`, or the whole system
  with `--system`, and the version binds them once a person accepts it.
  A binding to a context stores the version of the context that it
  meant: its accepted version, or its newest where none is accepted.
  Naming none of these, an amendment binds what its base binds, each
  context at its accepted version now, and a first version binds the
  repository of the session, else the whole system. The attachment is
  no part of the version's fingerprint, and `boom show` gives it before
  anyone accepts. `boom show` marks a binding out of date where another
  version of its context is accepted now, and `boom show <context>`
  gives the claims bound to it.
- **The repository of a session.** boom takes the one `--repository`
  names. Else it takes the one `BOOM_REPOSITORY` names, which a launcher
  such as flume sets. Else it takes the registered repository whose
  remote matches a remote of the git repository that holds the working
  folder. boom asks git for that repository, so a bare clone and a
  worktree of one answer as any other clone, and so does the folder
  `<name>` that holds a host's one bare clone, `<name>.git`. No file in a repository
  names it: boom reads no `.config/boom.toml`.
- **An owner registers each repository.** `boom repo add <name> --remote
  <url> --key <key>` registers a repository and its remote, as an act
  that the owner signs in the log. `boom repo set` changes its remote or
  its delivery at session start, on or off. `boom repo show` gives each
  one, with the entry that set it.
- **An agent asks boom for its rules.** `boom query` gives every claim
  that stands for a repository, as the person accepted it: its kind,
  name, version and statement, and who accepted it. boom
  answers from views it keeps in step with the log, and writes nothing
  into the repository for anyone to edit (record 0008). `boom query
  --path <repository>:<path>` gives the claims for a file: those of the
  whole system, of its repository, and of each context whose accepted
  globs match the path, with the contexts that the path falls in. It
  matches the text of the path, so a file that does not exist yet
  matches. A query with no `--path` gives no claim that binds only
  contexts. `boom search --repository` also searches the claims of the
  contexts of that repository.
- **An agent starts with the rules.** `boom rules` prints each accepted
  rule that binds a repository, each invariant and each term, one line
  each with its name and what it says. Three fixed lines come first.
  The rules of the whole system follow, then those of the repository,
  then the invariants of each of its contexts, then the decisions and
  the assumptions by name. The line of the repository gives how many
  rules the whole system, the repository and its contexts have, each
  rule one time. It cuts nothing, and gives no body: `boom show <name>`
  gives a rule whole. Its bytes stay the same until a claim that it
  gives changes, comes or leaves, and it names the entry that last did
  so. With `--json` it answers `boom-rules/1`. One JSON object on
  standard input asks for some kinds of that text alone, or for each
  rule that a piece of work names, whole.
- **An agent finds claims by their words.** `boom search` gives the
  claims that stand whose words hold every word searched. A word may
  fall in a claim's name, statement, scenarios, body, legacy id or
  section, and its other forms are found with it: `currencies` finds
  `currency`. It searches the repository of the session, or every
  repository with `--all`. It
  ranks the claims, a word in a name above one in a body, and gives the
  first ten, or the number `--limit` names. Each comes with the passage
  of its body where the words fall and a pointer to the whole text.
  boom searches the views and keeps no index (record 0009).
- **An old word is stopped where it is written.** `boom terms check
  <file>...` names each old word of an accepted term in each file, with
  its line and the term that replaces it, and exits 2 where it finds
  one. It finds the repository of each file as `boom query` finds the
  repository of a session, and checks the file against the terms that
  stand for that file: those of its contexts, then those of the
  repository, then those of the whole system. A word that is itself a
  term of the file's context is no old word there.
  It matches an old word in another form, case
  or accent, an old word of two words in their order, and the words of
  a name in code, such as `RefundTotal`, but never an old word inside a
  longer word. An old word with a hyphen, such as `refund-total`,
  matches only a name: `refund-total`, `refund_total` or `RefundTotal`,
  and never the plain words "refund total". A line that holds `boom: allow <old word>` may name that
  old word on purpose. The check reads the store and writes nothing,
  not even the views, so it runs where nothing may write beside the
  store.
- **A repository's records, imported once.** `boom import adr` reads a
  folder of MADR records and `boom import rules` a rules page, and
  proposes each record in its file's own words, with the names the
  agent that runs the import drafts, each attached to the
  repository `--repository` names, so it stands for that repository
  alone. A person accepts them together, one signed entry each. From
  then on boom keeps them, and never takes a file again as the record
  (records 0007 and 0008).
- **An agent's program calls boom's commands as tools.** `boom mcp` is
  an MCP server on standard input and output, one JSON-RPC message a
  line. Its tools are `propose`, `show`, `log`, `query`, `rules`,
  `outline`, `search`, `import_adr` and `import_rules`: each takes its command's arguments under their
  names and answers its command's `--json` object, a refusal or a
  command that cannot run marked an error. The server refuses a call
  naming an argument its command does not take. No tool accepts,
  rejects, registers a person or makes a store, no tool takes a `key`,
  and the server holds no key, so no call sets off a person's security
  key (record 0011). Its instructions, and `boom propose`'s answer,
  give the `boom accept` a person runs in their own terminal. No tool
  writes a note or serves a page: only a person writes a note.
- **A design lives in boom as a narrative.** `boom propose narrative
  <name> "<title>" --body <file>` proposes a narrative: a title of one
  line and a body of Markdown text, which boom keeps by its
  fingerprint. `--includes <name>` names a claim that the narrative
  includes, and stores the version that it meant. A person accepts a
  narrative with the key, as each claim, and one `boom accept` can take
  a narrative with the claims that it includes. A narrative binds one
  level: the whole system, one repository or one context. It names no
  book and no chapter, so many views can hold it. No one checks a
  narrative, and no hook gives one.
- **A narrative's images are kept with it.** `boom propose narrative`
  reads each image that the body names by a relative path in the folder
  of the body: SVG, PNG, JPEG or WebP by its bytes, of 1 MiB or less.
  boom keeps each image beside the store, named by the SHA-256 of its
  bytes, writes its address as `blob:sha256-<hex>` in the body that it
  keeps, and names the image in the version's `images`, so the person's
  signature covers it. The file on the disk does not change. A body that
  names `blob:sha256-<hex>` names an image that this machine keeps. Rule
  set 3 lets only a narrative's version name images.
- **Each version has numbered paragraphs.** The statement of a version
  is its paragraph 0. boom numbers the paragraphs of the body from 1.
  `boom show <name>@<version> --paragraphs` gives one line for each
  paragraph: its number, its kind and its words. With `--json`, `boom
  show <name>@<version>` gives each paragraph with its fingerprint too.
- **A person writes a note on any claim.** A note is on one paragraph of
  a version of any claim: its statement, paragraph 0, or a paragraph of
  its body. A person writes it with `boom note <name>@<version>
  --paragraph <n> "<words>"`, or in the form of a page. A note is an
  entry with the person's name and no key, so a review of ten notes
  takes no touch, and the one touch that ends the round covers each note
  that it names. `--person <name>` names the person, else the one person
  that the store registers. From rule set 11 a note with a signature
  counts for nothing. A note may be on a version of any status, and one
  on a draft that a newer draft supersedes stays open. `--selected
  "<words>"` gives the words of the paragraph that the note is about.
  boom keeps them with a few words before and after them, so a reader
  finds them again. boom refuses words that the paragraph does not hold,
  or holds more than one time.
- **A person reads a narrative on a page and writes notes on it.** `boom
  page <name>` serves the page of the narrative on `127.0.0.1` and opens
  it in the browser. The page gives the title and each paragraph with
  its number, each included claim after the first paragraph that names
  it, and each note at its paragraph, with its selected words marked. It
  draws the paragraphs, the place of each included claim and each note
  from the page that boom's judge gives. The title and each paragraph
  have a form for a note, with one box, "Your note on ¶<n>". A note from
  the page is on its whole paragraph, and the page selects no words: a
  person who means a few words quotes them in the note. The page of a
  claim gives its statement and each paragraph of its body with the same
  form. The page writes the note of its form at once and asks for no
  key, also while the key of an act waits. The note is of the person who
  holds the key of Boom's settings, else of the one person registered;
  where the page knows neither, it gives no form and says why. boom
  computes the page from the log for each request, and no file holds it.
  The page loads nothing from another host. A `mermaid` code block in a
  body shows as a picture, drawn by Mermaid's script, which boom holds
  in its binary and serves itself. A narrative's page, a claim's page
  and "Waiting on you" run boom's own script, which boom serves the same
  way. The page shows each image that the version names, and boom serves
  the image that this machine keeps under the token at
  `images/sha256-<hex>`, with the type that its bytes give and a policy
  under which a script inside an SVG never runs. A click on a figure, an
  image or a diagram, shows it over the whole window, and Escape closes
  it. The Left and Right arrow keys, a swipe or the Figures control step
  through the figures of the page. While no figure shows, the arrow keys
  open the narratives before and after the page in the book, and `/` or
  `s` puts the cursor in the search, as mdBook's keys do. A reader with
  no script reads each block's source and follows each link. Each path
  of the page starts with a token that only the line that boom prints
  holds.
- **A new version answers each open note.** A note stays open until a
  later version of its claim answers it, with `--answers
  <note>=<words>`. This holds for a version of any claim, from `boom
  propose` or `boom supersede`. boom refuses a new version that leaves a
  note open, and names each one. `boom show <name>` gives each note with
  its claim, its paragraph, its selected words, its words, its
  elaboration, and `open` or its answer.
- **A note reaches the elaboration that made its version.** A note's
  elaboration is the one that the version it is on names as its origin.
  `boom query --elaboration <repository>/<name>` gives the open notes of
  that elaboration's versions, each with its claim, for the round that
  answers them. A note on a version of no elaboration gives none. Each
  note also gives the correlation id of its version, and `boom query
  --correlation <id>` gives the open notes on the versions of that id.
- **boom computes the design book.** An outline is a claim that holds
  the order of a view: `boom propose outline <name> "<title>" --view
  book --narrative <name> ...` names the narratives of the book in
  order, each at the version that it meant. An outline binds the whole
  system, and a person accepts it with the key. A store has one book.
  boom computes the book from the log: Part I gives the narratives of
  the whole system, then a section for each context of two repositories
  or more; Part II gives a chapter for each repository, with a section
  for each of its contexts. Inside each, the outline sets the order, and
  a narrative that the outline does not hold comes last, marked.
  `boom show <outline>` gives the book in words, and `boom page` with no
  name gives it as a page, each narrative a link to its own page, which
  links to the narratives before it and after it. `boom page --view
  <outline>` gives the view of that outline.
- **Each page of the book has a bar, contents and a search.** A bar at
  the top of each page names the views of `boom page`, the book and the
  claims, and marks the view that you read. Beside the page, the
  contents give each part, chapter and section of the book, with each
  narrative as a link, and mark the narrative that you read. On a narrow
  window, the contents fold behind a "Contents" control. The search in
  the bar finds words as `boom search` does: it gives the narratives of
  the book, each linked to the first paragraph that holds the words,
  then the claims that stand. Each claim that a narrative includes links
  to its own page in the claims view.
- **The page gives the rules, the decisions, the terms and every
  claim.** Beside the book, the bar of `boom page` gives The rules, The
  decisions, The terms and The claims. Each view gives its claims by
  level: the whole system, each repository, and each context under its
  repository, with its globs. The rules are the accepted invariants and
  assumptions, and `?repository=<name>` gives those that `boom query`
  gives an agent of that repository. The decisions come in the order
  that a person accepted them. Each view gives its proposed versions
  first, under "Proposed, binding nothing", with the `boom accept` of
  each and one `boom accept` of them all, and a form with no script
  keeps a kind, a status, a repository, a level or words. A claim's page
  gives its versions, its history, the claims that it rests on and that
  name it, its origin, and the narratives that include it with their
  notes. A view of the claims accepts and rejects nothing: it gives the
  command, and a person runs it with the key.
- **A person accepts a batch with one sign.** Boom computes from the
  log's links what waits on a person, and no agent makes it: an
  elaboration, the proposed versions of one correlation id, two or more,
  with what a narrative among them includes; a narrative
  with the proposed claims that it includes; a revision with its cause;
  and each other proposed claim alone, a ruling. `boom accept
  --correlation <id>` accepts each proposed version of the id. `boom accept
  <narrative>@<version>` accepts the narrative and each proposed version
  that it includes, and boom refuses it while it includes a rejected,
  withdrawn or superseded version. `boom propose --cause <claim>` names the claim
  whose change forced a new version, and `boom accept --cause
  <claim>@<version>` accepts the cause with each version that names it.
  The person answers the versions of an elaboration together or one at a
  time, and the others go on waiting. Where an accept takes only some of
  them and one rests, by its source or its cause, on a version that still
  waits, boom refuses it and names the version to accept with it, or what
  the accept waits for where boom refuses that version too. A send back
  takes each waiting narrative that includes a version sent back, whatever
  batch it waits in, and `boom page` names it above the buttons. Once a
  rule was sent back or dropped, the accept of the rest leaves its
  narrative waiting and names it.
  Before the key signs, boom lists each version that the entry takes.
  `boom accept --waiting` lists each batch with its one command, and
  with the key accepts them all. `boom page` gives them first, under
  "Waiting on you", with the number in the bar. It gives one command
  for every batch, and the person picks batches with a box on each to
  get one command for those. `boom accept` takes `--cause` more than
  one time. The page of a version with a correlation id says what it was
  made in, and links to a page that lists every version of the id, with
  the acts on those that wait together; `boom page --correlation <id>`
  opens it. Where a version joined an elaboration's batch after the page
  was drawn, its accept, send back or drop asks for no key and writes
  nothing, and the batch says that its versions changed.
- **A person ends a round on a batch in one of three acts.** The person
  accepts the batch, sends it back with its open notes, or drops it, in
  one entry that their key signs one time. `boom reject
  <name>@<version>... --send-back` names each note of the claims that it
  rejects that no version answers once the reject counts, and lists each
  note before the key signs. A note whose answer it rejects is open
  again. `boom reject ... --drop` names no note. A send back that names
  a note, and a drop, need no `--reason`. Under each batch of "Waiting
  on you", `boom page` gives Accept, where boom takes the batch, Send
  back with the number of its open notes, and Drop, with a field for the
  reason, and signs the act with the key of Boom's settings. With no key
  there, it gives the command of each. Above the form's buttons it gives
  each note that the send back carries, with its version, its paragraph, its
  person and its words. Where another note was written after the page
  was drawn, a send back asks for no key and writes nothing, and the
  batch says that its open notes changed and gives them. The page of a
  proposed narrative that heads a batch gives the same acts. Rule set 4
  lets a reject say `send_back` or `drop`.
- **The page asks for the touch.** `boom page` signs each accept, send
  back and drop on a thread of its own, one at a time, and the form's
  answer waits for it while the page answers each other request; no page
  reloads itself. The batch where the act was made says "Touch your
  security key to sign the accept." and "Touch your security key when it
  blinks", with the key's kind, its fingerprint and its path. On a
  narrative's page, a claim's page and "Waiting on you", the other forms
  wait meanwhile, each note form that the person had open comes back
  open with its words, and each reason written on another batch comes
  back in its form. Once the key has waited 120 seconds, the page lets
  the signature go, ends the `ssh-keygen` that it started, so the key is
  free, writes no act, and says that the signature timed out, with the
  form and its words and Try again. Where the key's program fails, the
  place says what to do, as "Boom couldn't reach your security key.
  Check that it's plugged in, then try again.", with the program's own
  words under it.
- **boom wait returns when the round ends.** `boom wait
  <name>@<version>` reads the log until the person's round on that
  version, or on the newest draft of its line, ends. `boom wait --origin
  <origin>` waits until no version of that origin waits, and gives the
  last round that ended, and `boom wait --correlation <id>` does the same
  for the versions of an id. It prints each act with each note that a send
  back names, and exits 0 on an accept, 3 on a send back, 4 on a drop, a
  reject or a withdrawal, and 5 when `--timeout` ends first. `--json`
  gives `boom-wait/1`. It writes nothing, and holds the store only while
  it reads. The tool that runs the work waits with it, not the agent.
- **boom acts gives each act after a reader's position.** `boom acts
  --origin <origin> --after <entry>` gives each act after that entry that
  closed a version of the origin, the oldest first, in the form that
  `boom wait` gives it. It names the origin's versions alone, and gives
  the notes on their claims alone. It then gives each version of the
  origin that waits, and the log's last settled entry, which the reader
  saves as its next position. `--correlation <id>` in place of `--origin`
  gives the same for the versions of an id. An entry is settled once the cloud holds
  it, and at once on a drive that no account holds. A later act comes
  once it is settled. So a send back reaches its reader while other
  versions wait, and a reader that was away misses no act. `--json` gives
  `boom-acts/1`. It writes nothing and waits for nothing.
- **A person sends the notes written outside a round in one act.** A
  note on an accepted version waits on no round, so no round's end
  sends it. The person sends every note of theirs not yet sent, on
  versions that no round waits on, in one act: Send in the bar of each
  page of `boom page`, which counts those notes, or `boom send`. The
  act is an entry with the person's name and no key, which names each
  note and changes no claim. The judge counts a send only where each
  note that it names is the person's own, open, sent by no send or send
  back before it, and on a version that is not proposed. With no note
  to send, boom appends nothing. `boom sends --after <entry>` gives each
  send after a reader's position, with its notes, and the log's last
  settled entry, which the reader saves as its next position, and writes
  nothing. Rule set 6 lets a person send.
- **Boom's settings name the person's key.** One line in
  `~/.config/boom/config.toml` names the private key file and the
  program that gives its passphrase:
  `key = { path = "~/.ssh/id_ed25519_sk", askpass = "~/bin/boom-askpass" }`.
  `boom accept`, `reject`, `approve`, `register`, `key`, `repo` and a
  person's act on an intent then sign with that key when no `--key` is
  given, and `ssh-keygen` gets the passphrase from the program as
  `SSH_ASKPASS`.
  The page gives each command with no `--key`, and signs the acts of a
  round with that key, whose holder is the person of its notes. Boom
  never reads the passphrase, and the log holds none of the file.
- **A proposal warns of a plan word.** A claim says what the system is
  and does, and never the plan. `boom propose` warns of each plan word
  in the statement or the body: `wave`, `phase`, `milestone`, `sprint`,
  `epic`, `user story`, `roadmap`, `MVP`, `stretch goal`, `nice to
  have`, `stopgap`, `interim`, `for now`, `until then`, `not built yet`,
  `happy path`, `sad path`, `unhappy path`, `TODO`, `TBD`, `WIP` and
  `FIXME`. A plan word matches as an old word of a term matches, and a
  line with `boom: allow <word>` gives none. Each warning names the word
  and its line on standard error, and `--json` and the MCP tool
  `propose` give each one in `plan_words`. Boom never refuses for a
  plan word, and appends the version as before.
- **A decision is refused without its parts.** A rule says what must
  always be true, and a decision what was chosen, over what, and why.
  `boom propose` refuses a decision that has no context, fewer than two
  options, no outcome or no consequences, each found by its heading and by
  something under it, and one whose outcome names its option and says
  nothing else. It refuses one that lists what breaks it, since that
  list belongs to a rule. The refusal names every fault at once with an
  example of each, and writes nothing. A decision that a log holds already stays as it is, and
  only its next words are read. Where an outcome does not say `because`,
  Boom says so in one line, which `--json` gives in `advice`, and takes the
  version.
- **A rule is refused where it says more than a rule.** `boom propose`
  refuses an invariant of more than two sentences, and one whose body holds
  anything but what breaks it, what does not and the claims that it comes
  from. The refusal says to move how it works into the spec of its part, and
  that the reasons belong in a decision. A rule that a log holds already
  stays as it is. Nothing but `boom propose`, the MCP tool `propose` and new
  words of `boom supersede` asks this of a rule or a decision.

```sh
boom init --person ada --key ~/.ssh/id_ed25519_sk
boom propose invariant money-has-currency "Every amount names its currency." \
  --repository shop --provenance run-1
boom accept money-has-currency@<version> --key ~/.ssh/id_ed25519_sk
boom propose decision amounts-in-cents "Amounts are kept in cents." --body cents.md \
  --source money-has-currency --origin mockup.svg --repository shop --provenance run-2
boom import adr docs/adr --repository shop --drafts drafts.json --provenance run-1
boom show money-has-currency --json
boom propose context shop-billing "The billing of the shop." \
  --path 'shop:src/billing/**' --testing-tier critical \
  --planning-tier manual --provenance run-3
boom propose relationship shop-orders-serve-billing "Billing takes each order as it is." \
  --pattern conformist --upstream shop-orders --downstream shop-billing \
  --term order=shop-orders --provenance run-3
boom rules --repository shop
boom query --repository shop
boom query --path shop:src/billing/refund.rs
boom search amounts cents --repository shop
boom propose narrative shop-end-to-end "The shop, end to end" --body design.md \
  --includes money-has-currency --origin elaboration:shop/the-refunds \
  --repository shop --provenance run-4
boom page shop-end-to-end
boom note shop-end-to-end@<version> --paragraph 3 "Say what a refund is."
boom show money-has-currency@<version> --paragraphs
boom note money-has-currency@<version> --paragraph 0 --selected "its currency" \
  "Say which currencies."
boom reject shop-end-to-end@<version> --send-back
boom wait --origin elaboration:shop/the-refunds --timeout 9m
boom acts --origin elaboration:shop/the-refunds --after 12
BOOM_CORRELATION=refunds-1 boom propose invariant refund-within-payment \
  "A refund never exceeds the payment." --repository shop --provenance run-8
boom query --correlation refunds-1 --after 12
boom accept --correlation refunds-1
boom wait --correlation refunds-1 --timeout 9m
boom page --correlation refunds-1
boom send
boom sends --after 12
boom query --elaboration shop/the-refunds
boom propose narrative shop-end-to-end "The shop, end to end" --body design.md \
  --amends <version> --answers "<note>=Paragraph 4 says it now." --provenance run-5
boom propose outline shop-design-book "The design book of the shop" --view book \
  --narrative shop-end-to-end --provenance run-6
boom page
boom intent propose refunds-within-a-day "Each refund reaches its buyer within a day." \
  --provenance run-7
boom intent accept refunds-within-a-day
boom propose invariant refund-within-payment "A refund never exceeds its payment." \
  --intent refunds-within-a-day --repository shop --provenance run-8
boom intents --state in_progress
boom intent acts --after 30
boom log
```

An agent in a session runs `boom page <name> --no-open` in the
background and gives the person the URL that boom prints. boom stops
the page after 60 minutes with no request, or after the minutes that
`--idle` names. A note from the page is of the person who holds the key
of Boom's settings, else of the one person registered, and no option of
`boom page` names the person.

`boom query` writes its words to standard output alone, so a harness
can put them in an agent's context as they are. A person or a script
that runs `boom query` gets every claim in full.

boom's Claude Code plugin gives an agent's session its claims in
layers, with `boom hook`. Each hook reads one event of Claude Code on
standard input and answers with the JSON of Claude Code, or nothing.

- At session start, `boom hook session-start` says how to read the rules
  of the repository, and gives no rule. The text says by which words the
  agent knows that it holds the rules, how many bind the repository, at
  which entry, and how many of them are of the whole system, of the
  repository and of its contexts, the numbers that `boom rules` gives.
  Before the agent plans, designs or judges work, it reads the text of
  `boom rules` whole. Before it builds, it reads each rule that its plan
  or its brief names, with `boom show`. The text also
  names `boom search`, `boom propose` and the contexts of the
  repository. It has under 5,000 characters in every repository, because
  Claude Code shows an agent 10,000 at most: where the names of the
  contexts do not fit, it gives their number. After a compaction, one
  line more tells the agent to read again each rule that its plan, its
  brief or its draft names. Where the hook cannot read the store, it
  exits 0 with one line, `Boom: no claims given: <cause>`, and tells the
  agent the cause and that `boom rules` gives the rules.
- Before an edit, `boom hook pre-tool-use` reads the `Write`, `Edit` or
  `MultiEdit`. It stops a write that holds an old word of an accepted
  term, and the agent reads the term to write in its place. At the
  first edit of a file in a context in a session, it stops the edit and
  gives the accepted relationships of that context, one line each, and
  its rules, each with its body: what breaks the rule, what does not,
  and its source. The agent then makes the edit
  again, and the hook is silent for that context in that session.
- Four skills teach an agent to use Boom, in any repository that boom
  serves and with no other tool. `using-boom` reads and cites claims,
  and names the acts that are a person's. `proposing-claims` proposes
  each kind: one sentence in the place of many rules, its fields,
  Plain, no plan word, the level where the sentence holds, the links,
  drafts and batches. It holds a guide to contexts and context maps,
  `context-maps.md`, which an agent reads before it proposes a context or
  a relationship. `writing-decisions` says when something is a rule, a
  decision or a part of a spec, what stands in a rule, and how to write each
  part of a decision, with a whole example of both. `writing-narratives` explains a design in a
  narrative with its claims, answers a note and orders the book. A
  stage of a flume kind names the skills that its agent loads, as
  `boom:<skill>`.
- Each hook that gives claims shows the person one line, such as
  `Boom: 39 claims for sluice, at entry 217` or
  `Boom: 4 rules and 1 decision for sluice-host`.

boom keeps the contexts that a session got in
`$XDG_STATE_HOME/boom/sessions/<session_id>/`, or in
`~/.local/state/boom/sessions/<session_id>/`, outside each repository
and outside the store. A session that Claude Code clears or compacts
gets the rules of a context again at its next edit there. A session
start deletes each record that no hook changed in 30 days. The hooks
read the store and commit nothing to it.

A session anywhere else, or in a repository whose delivery at session
start is off, hears nothing, and the terms are still checked. A
repository writes no hook into its own `.claude/settings.json`. A name
from `BOOM_REPOSITORY` that boom cannot read, the session hook refuses.
The text that a `Bash` command writes is not checked.
`boom query --if-declared` and `boom terms check --hook` stay for a
harness that reads standard output or an exit code.

A repository's `.mcp.json` names `boom mcp`, and the harness starts it
in the repository, so `query` answers for the repository of the
session and `propose` attaches a first version to it:

```json
{ "mcpServers": { "boom": { "command": "boom", "args": ["mcp"] } } }
```

Each tool runs on the store and the drive that `boom mcp` starts with,
and no call names another. Where the harness's environment differs from
the person's terminal, its `$XDG_DATA_HOME` or `HOME` naming another
folder, the `.mcp.json` names the folder of boom's stores: `"args":
["mcp", "--store", "<folder>"]`.

Each command answers in words, or with `--json` as one JSON object
that names its format. It exits 0 when it answers, 2 when it refuses
and 3 when it cannot run, and on 2 and 3 it writes nothing.

## Install

A version of boom is the name that git-cliff gives a landing of main in
timber's publish, which tags the commit that main landed as `v<x.y.z>`.
The workflow `timber`, `.github/workflows/timber.yml`, runs that
publish at each push to main, by the one step of timber's action,
`boomdrivedev/timber-action`, and then releases each version that beta
takes on GitHub. A landing makes a version where it changes
what boom's flake builds, or the plugin or the marketplace that a host
takes at the tag, as `.config/timber.toml` declares. No file of the
tree carries a version: `boom --version` names the version that
`boom.version` beside boom holds, where it holds one, then the tree of the
files that boom was built from and the build that made it.

Each release on GitHub after `v0.49.0` holds the program for each system,
which needs no Nix and no other library: `boom-x86_64-linux.tar.gz`,
`boom-aarch64-linux.tar.gz` and, for a Mac with Apple silicon,
`boom-aarch64-darwin.tar.gz`. Unpack the one for your computer into a
folder on your `PATH`, and write its version beside it:

```sh
tag=$(curl -fsSLI -o /dev/null -w '%{url_effective}' https://github.com/boomdrivedev/boom/releases/latest | sed 's|.*/tag/||')
curl -fsSL "https://github.com/boomdrivedev/boom/releases/download/$tag/boom-aarch64-darwin.tar.gz" \
  | tar -xz -C ~/.local/bin boom
echo "${tag#v}" > ~/.local/bin/boom.version
```

A boom reads its version from `boom.version` beside it. Without that file
it has no version: after an update it goes on using the older `boom host`
that runs, and flume refuses it.

With Nix, install a release from its tag. boom's flake gives the plugin
from the same tag as `boom-claude-plugin`, the plugin's folder at boom's
revision, for a host's configuration to hand to Claude Code:

```sh
nix profile install github:boomdrivedev/boom/v<x.y.z>
nix build github:boomdrivedev/boom/v<x.y.z>#boom-claude-plugin
```

A host's configuration can turn Boom on instead. Take boom's flake as
an input at a release's tag. Import `darwinModules.boom` on nix-darwin
or `nixosModules.boom` on NixOS, and set `services.boom.enable = true`:

```nix
inputs.boom.url = "github:boomdrivedev/boom/v<x.y.z>";

# In the host's modules:
imports = [ inputs.boom.darwinModules.boom ];
services.boom.enable = true;
```

The package names no version: its program names the tree of the flake's files. To
install it at the version of the tag you took, give the module the
package's `withVersion` with that version, which gives the same binary
with `boom.version` beside it and builds nothing again. `withVersion`
takes a SemVer version with no build metadata, as a running boom reads
`boom.version`: a release, such as `0.45.3`, or a bolt's prerelease,
such as `0.45.3-pre.2`. It refuses any other text, naming it. A running
boom reads that file, so a command of a newer version has an older
`boom host` take over, and a command of an older version, or of no
version, uses a newer one as it is and never ends it:

```nix
services.boom.package =
  inputs.boom.packages.${pkgs.stdenv.hostPlatform.system}.boom.withVersion "<x.y.z>";
```

The module puts boom in the system profile. It links the plugin at
`/run/current-system/sw/share/boom/claude-code`, and each login's shell
puts that folder on `CLAUDE_CODE_PLUGIN_DIRS`. So each Claude Code
session loads the plugin. The folder stays the same at a switch, so a
process that started before the switch gets the new plugin beside the
new boom. Set `services.boom.package = null` where the host installs
boom another way, and `services.boom.plugin = null` where its Claude
Code installs the plugin another way. The module refuses a boom and a
plugin of two revisions, so a host's own boom or plugin comes from the
same revision of boom as the other. Where the module is on, remove the
host's own line that puts the plugin on `CLAUDE_CODE_PLUGIN_DIRS`, or
Claude Code loads the plugin two times.

Without Nix, take `boom-<system>.tar.gz` for `aarch64-darwin`,
`aarch64-linux` or `x86_64-linux` from a release's GitHub page: the
releases up to `v0.43.0` carry those archives. Put `boom` on your
`PATH`, and add the marketplace at the same tag with Claude Code's own
command:

```sh
claude plugin marketplace add https://github.com/boomdrivedev/boom.git#v<x.y.z>
claude plugin install boom@boom
```

The plugin's hook runs the `boom` on `PATH`, so install both from one
tag.

## What it will do

- **Views computed.** boom computes the rules for a scope and the decision
  records in MADR from the ledger, as it computes the design book. The
  context map is there as rows of the store's tables, and boom itself
  draws none. It writes none of these views into a
  repository: a repository's agents get its rules from `boom query`
  (records 0005 and 0008).
- **Checked at the merge.** `boom check` reads a change against the
  accepted claims it touches: scope first, then each claim's rule, then
  a reviewer model for the claims in prose.

## This repository

| path | what |
|---|---|
| `crates/boom` | the engine, a library, with the commands of `boom`: `init`, `register`, `key`, `propose`, `supersede`, `accept`, `reject`, `withdraw`, `approve`, `record change`, `append`, `show`, `log`, `lineage`, `verify`, `import`, `query`, `rules`, `search`, `repo`, `status`, `terms check` and `mcp` |
| `crates/boom-program` | the program `boom`, a thin command line over the engine, which alone names the files it was built from, and the end-to-end tests that run it |
| `crates/judge` | `boom-judge`, boom's judge: the reading of entries, the signature check, the store's tables, the materializer, the batches that wait with their notes, the batches that each accept or reject closed, the page of a claim's version with its notes, the design book, each level of the store with the claims that bind it, the signed part of a person's act on a batch that waits or on an intent with the bytes that its signature signs, the signed part of a person's note, and the authors of a person's act, with no SQLite, runtime or network, built for the machine and as a WebAssembly module for a JavaScript host by `build-wasm.sh` |
| `examples/` | the example ledgers, each a ledger's events, the rows of each table after them, the batches that wait, the batches that each accept or reject closed, the page of each version of a narrative and of each version that a note is on, the notes not yet sent, the sends, the design book, the levels, the acts that end the round on each batch that waits and the acts on each intent that its state allows, which boom's tests replay |
| `answers/` | each answer of Boom that another tool or the cloud's page reads, a bare file as Boom printed it, which `moon run boom:answers` makes from the examples and boom's tests hold to what Boom answers (`answers/README.md`) |
| `plugins/claude-code` | boom's Claude Code plugin, its session hook running `boom hook session-start`, its `PreToolUse` hook running `boom hook pre-tool-use` and its skills `using-boom`, `proposing-claims`, `writing-decisions` and `writing-narratives`, listed by the marketplace in `.claude-plugin/` |
| `check-terms.sh` | the terms task, `root:terms`: `boom terms check` on the files that a change adds or modifies |
| `check-schemas.sh` | the schemas task, `root:schemas`: no JSON file of the tree is a schema file of a store |
| `devenv.yaml` | the inputs of the devenv shell, the pinned set of `boomdrivedev/schemas` among them: to move its pin, change the commit there, run `devenv update schemas`, then `weir schema gen "$BOOM_PUBLISHED_SCHEMAS/stores/boom" --rust crates/judge/src/events`, at the revision of weir that `Cargo.toml` names |
| `flake.nix`, `nix/` | boom's flake, giving `boom`, `boom-claude-plugin` and `boom-judge-wasm` at one revision and the host module `services.boom` as `darwinModules.boom` and `nixosModules.boom`, and its offline checks |
| `cliff.toml` | the template of boom's notes, which timber's publish renders for each version |
| `.config/timber.toml` | timber's policy for boom: boom, a component of one archive for each system, with its paths, its prefix `v` and its bump, the site and its archive, the signers `main` and `forge`, boom's GitHub release and the site's Worker, which `nix:test` holds |
| `.config/sluice.toml` | sluice's policy for boom: each branch's gate, `#check-static`, `#check-fast`, `#check-openspec`, the site's archive and the program's three, and the pool `forge` on GitHub's runners that builds the archives |
| `.github/workflows/timber.yml` | the workflow `timber`, which `timber init actions` writes: at each push to main, timber's publish of the landing and its follow, and each apply the cloud dispatches, by the one step of timber's action, which `nix:test` holds |
| `.github/workflows/sluice.yml`, `sluice-pr.yml` | sluice's pool: a gate's run of the site's archive and of each archive of the program on GitHub's runners, by sluice's action, then its signature, and a pull request's head run |
| `site/` | the site, Astro with Starlight; its diagrams are drawn at build time (`site/README.md`) |
| `docs/diagrams/` | the README's diagram, generated from the site's |
| `LICENSE-MIT`, `LICENSE-APACHE` | boom's two licenses, of which each user takes one |
| `deny.toml` | the licenses that a crate of boom's build may carry, which `boom:lint` and `judge:lint` read each crate's license against with cargo-deny |
| `CONTRIBUTING.md` | how a contribution comes in: its license and its sign-off |

```sh
devenv shell -- cargo run -p boom-program -- --version
sluice exec main                        # what every branch's gate requires, check-static, check-fast and check-openspec, under sluice's bound
devenv shell -- moon run :#check-static # the gate's first layer: format, lint, typecheck, which Clippy is for the Rust crates
devenv shell -- moon run :#check-fast   # the gate's second layer: every check in the fast layer, the tests among them
devenv shell -- check-openspec          # the gate's check of the specs and the open changes
devenv shell -- site-build              # the site, through moon
devenv shell -- prose                   # the prose, through Vale, for its writers
```

Two tasks measure the tables, and no check runs them. `boom:made-up-log`
writes a made-up log of a whole drive, one event on each line in the form
of an example's `events`, to a file in the worktree. `boom:measure-book`
prints, before and after the tables of the book's pages, the megabytes of
a store's database, the time of its rebuild from the events, and the rows
and the megabytes of a reader's first copy. It takes a number of entries
of a made-up log, or the path of a store's `eventlog.db`, which it only
reads:

```sh
sluice exec main -- moon run boom:made-up-log -- 10000 target/made-up.log
sluice exec main -- moon run boom:measure-book -- 10000
sluice exec main -- moon run boom:measure-book -- <path of eventlog.db>
```

What the judge costs for an entry does not grow with the log.
`boom:count-reads` prints how often the judge reads the tables, how many
rows it reads, how many it writes and how many steps SQLite takes for one
entry of each kind, on a made-up log of 1,000 entries and on one of
10,000. It fails where a kind costs more on the longer one and names the
statement, and `boom:test` holds the same on shorter logs:

```sh
sluice exec main -- moon run boom:count-reads
```

## License

boom is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).
