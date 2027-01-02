# boom

A ledger of what a project has claimed about itself, invariants,
decisions, assumptions and terms, with every view of it (rules for a scope,
decision records, a design book, a context map) computed from the
ledger, and `boom check` reading the work against the claims that hold.
The program `boom` (`crates/boom-program`) names the tree id of the files
that it was built from and no commit, so the same files give the same
build (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
The crate keeps a drive's ledger as the drive's boom store, the
LiveStore store `boom_<drive>` in `stores/boom_<drive>/` of the folder
that `--store` names, by default `boom/` under `$XDG_DATA_HOME`, opened
through `weir-resident`. The drive is `--drive <id>`, else
`BOOM_DRIVE`, else `local`. Each entry is an event that holds its
signed part as written, its signature and the blobs it names first, and
a hash tree of Certificate Transparency over the events proves the log.
The store's schema is `stores/boom/` of the set that
`boomdrivedev/schemas` publishes, one folder for each version, at the
commit that `devenv.yaml` pins as the input `schemas`; this repository
keeps no schema file of a store
(`a-tool-builds-each-schema-only-from-its-pinned-set`). The devenv shell
gives the set's folder as `BOOM_PUBLISHED_SCHEMAS`, which boom's tests
read, and no build of boom does: `weir schema gen
"$BOOM_PUBLISHED_SCHEMAS/stores/boom" --rust crates/judge/src/events`
writes the Rust of the events from it, which a test holds to what weir
writes. To move the pin, change the commit in `devenv.yaml`, run `devenv
update schemas` and write the Rust again. The schema describes
the signed part of each event's entry in a definition named for its
event, `proposed_entry` for `v1.Proposed`.
Version 2 holds a key's add and its removal, `v2.KeyAdded` and
`v2.KeyRemoved`, and a member's accept and reject, `v2.Accepted` and
`v2.Rejected` under `boomdrive.record.accept`, which the cloud writes,
and version 1 keeps the tree that the cloud speaks. An accept is a
`v1.Accepted` or a `v2.Accepted` event, a reject a `v1.Rejected` or a
`v2.Rejected`, one act judged by the same rules: boom writes a person's
act on a machine as version 1, which its host reports, and reads both.
Version 5 holds `v5.Proposed`, the version of a claim that names the
intents it came from, version 6 the five events of an intent, and
version 7 `v7.IntentAnswered`, a person's accept, reject or split of an
intent's version, which boom writes in place of version 6's answer,
`v7.Proposed`, as which boom writes a version that carries a correlation
id and is no relationship, and `v7.RepositorySet`, which boom does not read
yet.
Version 8, which the set marks `beta`, holds `v8.Proposed`, as which boom
writes a relationship between two contexts, a version of a context that
gives a tier and a version that supersedes, and nothing else, with its
correlation id where it has one, `v8.Deprecated`, a person's act that takes
accepted claims out of force, and `v8.RepositorySet`, which boom does not
read yet. The
judge reads a `v8.Proposed` of each kind but `example`. Boom opens each
store offering each event of the pinned set, by the list that weir
generates, so `boom key add` and `boom key remove` commit. boom host and a command
that holds the store alone commit only an event that the judge reads and
whose permission is `boomdrive.host.report`. The judge gives each event's
name a reading: `read`, `skip`, where the set marks an event that it does
not read skippable, or `stop`, for any other. Four events of the set
stop: `v3.Recorded`, `v6.IntentAnswered`, `v7.RepositorySet` and `v8.RepositorySet`. No tool may
write one of the four before each host of its drive runs a boom that
reads it. From an event that stops on, the
tables are stale: they stay as the entries before it made them, while the
log and the sync go on. An entry of a rule set later than `judge::RULES`,
in an event that the judge reads, stops them the same way and is never
recorded as not counted; `stopped` then names its `rules` too, and the
WebAssembly module's `stopped` gives a host the stop of an event
(`each-event-is-critical-unless-its-schema-marks-it-skippable`).
Each read answers from them, says so on standard error with the entry and
its event, and gives `stopped` in its JSON, beside `head` where it gives
that; each hook and
each page says it too, a page's 404 for a claim that the tables lack
among them, and each result of `boom mcp` that a stopped store answers
gives the words as a second text item. Each write is refused, exit 3, before a key is
asked. `boom wait` exits 3 where the round has not ended before the stop,
and `boom verify` checks the entries before it and exits 3. A newer boom,
which reads the event, fills the tables from the whole log and goes on
(`no-event-stops-a-stores-tables`,
`a-person-accepts-rejects-or-splits-an-intents-version`).
Boom reads an event, and its signed part, past a field that it does not
know, at any depth, and counts the entry for the rest, with the signature
over the signed part as written. A field excuses no other fault, and a
version whose fingerprint covers one counts for nothing. Boom refuses to
commit an event with such a field, alone and in boom host, and names the
field's place. A field that changes what the judge decides comes with a
new rule set or a new event, and either stops an older boom
(`a-reader-ignores-properties-its-pinned-set-lacks`,
`an-entry-is-judged-by-the-rules-it-was-written-under`). `examples/` holds the example ledgers, each a
ledger's events, the rows of each table after them, the batches that
wait on a person, `closed`, the batches that each accept or reject
of its events closed, `pages`, the page of each version of a
narrative that its tables hold and of each version of another claim
that a note is on, `unsent`, the notes of its person not yet sent,
`sends`, its sends, `book`, the design book of its tables, `levels`,
each level of its tables with the claims that bind it, and `acts`,
the accept, the send back and the drop of each batch that waits by its
person, each with the signed part that the judge writes, the bytes
that a signature signs over it and the authors of the versions that it
names, then its person's acts on each intent that the intent's state
allows, which boom's tests replay; `cloud-acts` holds a member's acts as
the cloud writes them, in `v2.Accepted` and `v2.Rejected`, and
`several-batches` acts on several batches in one entry, `starts` one yes
that accepts two intents and names what it starts,
`relationships` a relationship of each form, `context-map` each part
of the context map, and `correlation-ids` versions of two correlation ids
and the batch of an elaboration.
`answers/` holds one bare file for each answer of a command, or of the
WebAssembly module, that another tool or the cloud's page reads, refusals
too, as Boom printed it. `sluice exec <branch> -- moon run boom:answers`
makes them from the examples, `boom:test` and `judge:test` fail where a
file is not what Boom answers, and `answers/README.md` says who reads each:
a commit that changes one names its readers.
Boom's judge, its reading of entries, its signature check, the store's
tables and the materializer are the crate `boom-judge` in
`crates/judge`, with no SQLite, runtime or network, which also computes
from the store's tables the batches that wait on a person, and each
batch that a person's accept or reject closed, the oldest first, with
its act, the act's number, the person, the act's time and the reason of
a reject, a person's notes not yet sent, in the order written, and each
send after a position, with the log's last entry. The materializer also
writes the batches that wait, judged for no person, and the batches that
an act closed as rows of `waiting_batches`, `waiting_batch_versions`,
`waiting_batch_notes` and `closed_batches`, for a reader that runs no
judge, such as the cloud's page; boom's commands and `boom page` compute
each batch and read none of these rows. For the same reader it writes the
context map: each repository, and each accepted context and relationship,
as rows of `map_repositories`, `map_contexts` and `map_relationships`,
with the claims behind each relationship in `map_claims`, the terms that
cross it in `map_terms`, and the narratives that cross a context or a
relationship in `map_narratives`. No command and no page of `boom page`
draws the map or reads these rows
(`a-stores-materializers-write-what-a-view-reads`). For the same reader it
writes each level of the store as rows of `levels` and `level_claims`, and
the page of each version of every claim as rows of `page_paragraphs`,
`page_claims`, `page_notes`, for how the contexts of a relationship
relate, `page_relationships`, and, for the tiers of a context's version and
the globs whose paths its accept can give a lighter one, `page_tiers`: a
paragraph's row has its HTML and not its
words, and no command and no page of `boom page` reads the seven. An event
writes only the rows of `book` that it changes: `book` has a row for each
narrative by its name, and `view::BOOK_ORDER` gives the book's order by
SQL. What the judge reads and writes for an entry does not grow with the
log: `boom:test` holds one entry of each kind to it on two made-up logs,
and `moon run boom:count-reads` at 1,000 and 10,000 entries. It gives a version of
any claim as its page: its statement
as paragraph 0, then each paragraph of its body, each with its number,
its kind, its fingerprint, its words and its HTML, and, for a
narrative, after each paragraph the included claims that it names
first, each with its version, its kind, its statement and its status.
Each paragraph gives each note on that version at it, and the page
gives each note on another version of the claim with the words of its
paragraph there. Each batch that waits gives the notes on its claims
that its send back names, and each note has one form wherever boom shows it. The
judge gives the design book: the book that the table `book` keeps, or
the book of another outline, computed from the tables, which `boom
show <outline>` and `boom page` show. It gives each level of the store,
the whole system, each repository and each context, with the
invariants, decisions, assumptions and terms that bind it, each with
the narratives of the book that include it and its open notes. The
judge writes the signed part
of a person's accept, send back or drop of a batch that waits, from the
tables alone, and the bytes that a signature signs over it, which a
passkey signs as its challenge, and `boom page` writes its acts through
it. One act answers one batch or several, all of them in one signed part,
or none, with a refusal that names the batch. An act may name a version of a
batch alone, `Head::Alone`, `alone` in the module's JSON, and the others go on
waiting: an accept of a narrative takes its rules that wait, and an accept that lacks a waiting source or
cause of the version is refused, naming it. A send back, of a version alone or
of a whole batch, takes each waiting narrative that includes a version sent
back, with its open notes, as `boom reject --send-back` does. The accept of an elaboration's
batch leaves waiting a narrative that includes a closed version, which the
batch gives in `remains`, and each version of another origin that only such
a narrative includes, and takes the others. Beside an act's signed part the
judge gives what its person reads before they sign: each version that it takes
with why and the notes that a send back names on it, `takes`, what goes on waiting, `remains`, and each closed source or
cause, `rests_on_closed`
(`the-book-and-the-drawer-take-notes-and-send-them`). It writes the signed
part of a person's accept, reject, split, mark done, reopen or cancel of an intent the same way, and `boom intent`
writes its acts through it. It writes a person's own new intent too, for the
page: the bytes that `boom intent propose --key` gives their key, a name made
from the subject where none is given, and the intent that stands in place of
them where one that is proposed or in progress has the same subject. It prepares a person's note, its signed part
and its name, with no bytes to sign, and `boom note` and `boom page`
append what it prepares, with no signature. It gives the authors of a
person's accept or reject: the person,
each version that it names with the actor of the entry that proposed
it, and `by_author`, whether the person proposed one, so the cloud's
typed method refuses an act by the version's author with no copy of the
judge. It builds for the
machine and as a WebAssembly module for a JavaScript host from the same
source; the module gives the tables, the statements of each event, a
table's rows, the batches that wait, the closed batches, the notes not
yet sent, the sends, the page of a claim's version, the design book,
the levels, as `levels`, the signed part of a person's act with the bytes that its signature
signs beside them, as `authors`, the authors of a person's act and, as
`note`, the signed part of a person's note, as
JSON text, and reads the tables through
a function that its host gives. boom's tests replay the example ledgers
through both builds and hold each to the example's rows, its
`waiting`, its `closed`, its `pages`, its `unsent`, its `sends`, its
`book`, its `levels` and its `acts`:
boom's own suite the
machine's, and `judge:test` the module, in bun's SQLite in memory. boom's flake gives the module as the
package `boom-judge-wasm`, built for size by `crates/judge/build-wasm.sh`,
the script that the module's test builds it with: cargo's profile
`wasm`, stripped of its debug data, then wasm-opt.
An entry keeps the words that a person or an agent wrote as they are,
paths included, and holds no secret's form: a known token, a private key
or a long run of mixed characters. `crates/boom/src/fit.rs` is the one
check of a new entry, before a person's key signs and again at its
commit, alone and in boom host. It holds the entry's signed part, its
schema, each field of its signed part to the definition of its entry, the
text of each body that its event is the first to carry, and weir's own
check of a commit, and a refusal names the field, or the claim and the
line, and no part of the value. The signed part of an act on a
key, `v1.Registered`, `v2.KeyAdded` and `v2.KeyRemoved`, may hold a
key's long run, and no path. A body that a store holds already is held
to nothing. The forms are weir's, in its crate `weir-words`, and boom has
no pattern of its own. The look for a form is `crates/judge/src/secret.rs`,
which `fit.rs` calls, and the module's `act` and `note` too, before any
other look at what a page asks: the `Error` that they throw then has
`secret`, the field, the line, the letters and the form's name.
`crates/boom/src/ledger.rs` says what each field
of each event holds, words that somebody wrote or an identifier, and a
test fails an event of the set with no reading
(`boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs`).
An agent proposes, a person accepts or rejects with a security key, and
from rule set 7 with a passkey too, whose key the store registers as a
security key and whose signature, in OpenSSH's form
`webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, boom's judge verifies as
`ssh-keygen -Y verify` does. weir's crate `weir-sign` signs a person's
act at the machine through their `ssh-keygen` and checks a security
key's signature, each in the namespace `boom`, and boom keeps no copy of
that code; the judge reads a passkey's form in its own code, which
weir-sign refuses as no SSH signature. A person holds one key or more: from rule
set 8 an owner adds a key to a person with `boom key add` and removes
one with `boom key remove`, each an act that the owner's key signs, and
`boom key show` gives the persons' keys. Boom takes a person's act
signed by any key that the person held at the act's place, and never
registers or adds a removed key again. Every answer is computed from the log:
the views are the store's tables, which LiveStore's materializers make with boom's judge, the design book,
the words of a search and what waits on a person among them. Each act
that a person signs names `read_up_to`, the newest event that the store
had fixed and the tree's head there, and `signers_last_act`, the act
hash of the person's last signed act (rule set 2). `boom host`, boom's
resident, leads the store of each drive that a command asks of it and
syncs each store whose drive an account's `host.toml` names; a command
asks it first on `host.sock`, else opens the store alone, and only a
write to a drive that an account's `host.toml` names starts it, a read of
such a drive that had an older one end, or a command that waits for its Boom. Where the store of such a
drive is not made or holds no entry, boom host makes it and pulls the
log, marks it with the file `arriving` until it is whole, and runs no
read, commit or look on it meanwhile. A command waits up to 10 seconds,
then exits 3 with one line that says how far it is or what stops it. A
hook waits for nothing and gives nothing. `boom init` for such a drive
reads its store from the cloud first: it opens the Boom that the cloud
holds and writes nothing, writes the first entry only where the cloud says
that the store is empty, and refuses where the cloud does not answer.
`boom import ledger` begins a log by the same reading. boom host offers
the first entry to the cloud before its own store holds it, so of two
computers the cloud takes one, and the other's is in no log
(`crates/boom/src/arrival.rs`). It offers the first entry of a store
that holds entries and never synced the same way, before the store's sync
connects: where another entry begins the cloud's log, it sets that store
aside whole in `aside/<time>/` of the folder of boom's stores, opens the
drive's Boom, and the next command says once where the other lies
(`a-drives-boom-begins-once`, `crates/boom/src/beginning.rs`). Its run
is weir-resident's, with the folder of boom's stores as its state
folder: boom host keeps the newest version that has run as it in
`resident/newest` there, and a `boom host` older than it, or of no
version where it is there, starts none, says why and exits 3
(`an-older-client-never-ends-a-newer-resident`). A command of a newer
version than the `boom host` that answers has it take over, and an older
command, and one of no version, uses it as it is and never ends it;
boom host refuses an ask to end from them. A read that had an older one end
starts the new one where the drive syncs. `boom host --managed`
(`crates/boom/src/managed.rs`), which the computer's service manager starts
and starts again, asks the `boom host` that a command started to end, waits for
it, named by its process id after 30 seconds, and takes its place. It never
ends for being idle, leads each store that syncs from its start, and exits 0
only where a newer version has run, 75 after each run that ended. A command
whose `boom host` ends goes on through the next one and writes no commit twice
(`the-service-manager-starts-each-resident`). A command wakes boom host by
weir-resident's wake alone (`host::wake`): the user's service manager starts
it, it is given the accounts folder that the command reads as `--accounts`, the
variables that weir gives each resident and `XDG_CONFIG_HOME`
(`host::NEEDS`), and it goes on when what ran the command ends. Only one
whose folder lies in the command's temporary folder, a test's, belongs to
the run. Where the service manager refuses or fails, or the command may not
open `host.sock`, as in a sandbox, boom starts none, says why in one line and
commits with the store opened alone. boom host names itself in
`resident/ending` before it takes no more asks, and a wake then waits for its
end (`a-resident-that-the-service-manager-runs-belongs-to-the-host`). A write from a boom older
than the newest starts no boom host, says why and commits with the store
opened alone. A command that holds the store
alone answers the reads of each other command of its version on
`reads.sock` in the store's folder, so a read never waits for it, and a
write waits for the store. A command closes its connection to boom host
and lets go of a store that it holds alone before a person's key signs,
and opens the store again once it has signed, so boom host may end and
other commands write while the person touches the key
(`a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`).
Before that, `Store::sign` looks whether the rules allow the act as the
store stands and whether the store, as the cloud speaks it, takes its
event, which it asks `boom host` with `look`. Where either does not, boom
refuses the act and asks for no touch.
`boom page` signs each accept, send back and drop on a thread of its
own, and the form's answer
waits for it while the page answers on and reloads nothing: the batch
of the act says "Touch your security key" and names the key by its kind
and fingerprint, and after 120 seconds the page lets the signature go,
ends the `boom sign` process group that signs, `ssh-keygen` with it,
writes no act and gives the form again with its words
(`the-page-asks-for-the-touch-where-the-act-was-made`,
`the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes`,
`no-page-loses-what-a-person-has-typed`,
`an-act-a-page-lets-go-leaves-nothing-running`). The page writes a note
while it answers the form and asks for no key, also while the key of an
act waits, and where a note is not written it gives the form again with
its words. A note form has one
box, and a note from the page is on its whole paragraph: the page
selects no words
(`a-note-on-the-page-is-on-a-whole-paragraph`).
boom host says its work, its
stores and each change of their sync with the cloud, in lines on its
standard error that start with their time in UTC, a failure in the same
words once an hour, and its last line names why it ends, in
weir-resident's words; a start after a run that left no such line says
so (`a-resident-writes-why-it-ends`). A command that starts it gives it
`host.log` in the folder of boom's stores, the one before kept as
`host.log.1`. For a
drive that an account's `host.toml` names, boom host sends each file
that a new entry names to the cloud before it commits the entry's
event, and sends the files of each event that waits to push. It holds no
lock during a commit's send, so it answers each other read and commit
meanwhile, of the same drive too: once the send ends it looks again at
the stop and at the base right before it writes, and answers that the
store moved where another commit came first. A commit in hand keeps it
from ending as idle (`a-call-that-can-wait-never-holds-a-queue`). It fetches
each file that its store lists and the machine lacks, and keeps the
file only once its bytes match its size and fingerprint. The files of a
drive that no account holds, whatever its id, stay on the machine, sent
and fetched by nothing; the host's own `host.toml`, which lists those
drives, attaches none.
Where a drive's rules are signed in another place, a person says so by
hand in the file `signed-elsewhere/<drive>` of the folder of boom's stores,
which holds the place's name in one line: `crates/boom/src/elsewhere.rs`
reads it, `Store::goes_on` and `Host::at_base` refuse each write by it, exit
2, before a key is asked, and each read and the sync go on. `boom status`
gives whether it stands, is absent or is unreadable, and `boom hook
session-start` says where to propose in place of how to. A new way to write
goes through one of the two.
`boom import ledger <file>`
moves a ledger that boom kept in one SQLite file whole into a drive's
store, each entry at its number, and leaves the file as it was. It holds
each entry of the file to the check of a new entry before it makes the
store, but for the text of an old body, and names each entry that fails
by its number, its act and its field. It
refuses a file whose first entry is the first entry of another drive's
store in the same folder, naming that store, and where a drive has no
store, boom's words name the folder's stores by drive, with
`BOOM_DRIVE`, and offer the move only of a file that no store holds.
It imports a repository's MADR records and rules page once, proposing each in its
file's own words for a person to accept together, attached to that
repository. A version binds the repositories its proposal names, or the
whole system, once a person accepts it, and `boom query` gives an agent
every claim that stands for its repository, named, set by its launcher
in `BOOM_REPOSITORY`, or matched by its git remote against the
repositories an owner registers with `boom repo add`, from the store's
tables, which `boom verify` checks against the tree and a full replay, and
`boom search` finds the claims that stand by their words, in a
repository or every repository. Where a table differs from the replay,
and only once the tree and the head of each signed act hold, `boom
verify` shuts the store, takes the file of the tables away and opens the
store again, which builds the tables from the log. It writes nothing to
the log, and where it stops in the middle the next command that opens
the store builds them.
`boom rules` prints each accepted rule that binds a repository, one line
each with its name and its statement, for an agent to start with: the
whole system's first, then the repository's, then those of each of its
contexts, then the decisions and the assumptions by name. The line of
the repository gives the number of each of the three, each rule one
time. It cuts nothing, and its bytes change only where a claim that it
gives changes, comes or leaves
(`boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with`).
One JSON object on its standard input, `{"entry": {"of", "kinds"},
"rules"}`, asks for less: `of` `repository` gives the same text of those
kinds alone, and `work` gives each rule that `rules` names, whole, a
superseded or withdrawn one marked on its first line
(`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).
A version that amends a draft supersedes that draft, so a person
accepts the newest draft of a claim, on the nearest version in its line
of bases that a person accepted.
Boom's settings, `$XDG_CONFIG_HOME/boom/config.toml` on the machine,
name a person's key and the program that gives its passphrase, and a
person's act with no `--key` signs with that key; `boom page` then gives
each command with no `--key`, one command for every batch that waits,
and one for the batches that the person picks.
The author of a proposed version withdraws it with `boom withdraw`,
with a reason and no key, and it takes the status `withdrawn`; a person
rejects several versions in one signed entry, and `boom search
--proposed` lists the versions that wait, with their author and age.
`boom supersede <name> <new-name>` proposes a version that supersedes
the accepted version of an invariant, a decision or an assumption, with
a reason: a first version of a new claim, or a version of an accepted
claim of the same kind that copies its words. `boom propose` takes
`--supersedes <name>@<version>=<reason>`, any number of times, so one
version supersedes several claims, each with its reason. Each claim
stays accepted until a person accepts the version; that one accept takes
them all out of force or none, each superseded and with no accepted
version, and `boom accept`, `boom accept --waiting`, `boom show` and the
page name each with its reason before the key signs, from the batch's
`leaves_force`. From rule set 16 a version names the claims that it
supersedes in a list, and is a `v8.Proposed`, which names no elaboration as
its origin; an accept takes no claim out of force that a narrative of it
includes; and no version amends a claim that left force, whose name comes
back as a first version with no `--amends`. Boom marks each link to a claim
that left force out of date, and names the version that superseded it
(`boom-supersede-retires-an-accepted-claim`).
`boom deprecate <name>@<version>... --reason <text>` takes one accepted
claim or more, of any kind, out of force with nothing in their place, in one
act that a person's key signs, all of them or none, from rule set 16. Each
version is `deprecated` and keeps its accept, and `boom show` and the page
say who took it out, when and why, from the act. The person reads first each
claim, the reason and each version that still names it, for which Boom
refuses nothing. A context goes only with each accepted relationship and
each accepted term that names it. No agent deprecates, and none proposes it
in the log: no event holds such a proposal
(`boom-supersede-retires-an-accepted-claim`).
Each entry names the rule set that boom wrote it under, and boom judges
it by those rules alone, so a rule that a later release adds never
voids an entry or a signature that came before it.
A version links to the claims that it rests on with `--source`, to
the claims that a decision changes with `--changes`, and to the file or
commit that it came from with `--origin`, a file that boom keeps by its
fingerprint or `git:<repository>@<commit>:<path>`, and to the
elaboration that made it with `--origin elaboration:<repository>/<name>`.
From rule set 14 a version carries a correlation id, one opaque value of 1
to 128 characters that says which elaboration, or which place that no
elaboration started, proposed it. Its launcher sets `BOOM_CORRELATION`, and
`boom propose`, `boom supersede`, both imports and the tools of `boom mcp`
write it beside `claim` in the entry; no argument gives it, and it is no
part of the version's fingerprint. Beside the variable boom refuses an
elaboration as the origin. `boom show` gives the id, each note gives its
version's as `correlation`, the column `correlation` of `versions` holds
it, and `boom query --correlation <id> [--after <entry>]` gives each
version of the id that is not withdrawn, with the open notes on them
(`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).
Each edge to a claim stores the version that it meant, and `boom show`
marks it out of date, gives the versions by base and the claims that
rest on a claim, and writes a kept file with `--artifact`.
A context owns path globs, each `<repository>:<pattern>`, and a version
binds a context with `--context`, which stores the version of the
context that it meant; `boom query --path <repository>:<path>` gives
the claims for a file, those of the whole system, of its repository and
of each context whose accepted globs match it, and `boom show` marks a
binding out of date. Until someone draws a context, each repository is
one context.
From rule set 16 a version of a context can give the testing tier of its
paths, `--testing-tier` with `low`, `standard` or `critical`, and their
planning tier, `--planning-tier` with `none`, `auto` or `manual`, each
from the lightest to the strictest: either, both or neither, and neither
gives the other. A tier that it does not give is the policy file's, which
boom does not read. Both are in the version's fingerprint, and only a
person's accept changes them. `boom show` and `boom query` give both tiers
of a context, and the judge's page of a version that waits gives, as
`lighter`, each glob whose paths can get a lighter tier by its accept,
which `boom page` names before the acts
(`a-context-can-hold-its-own-planning-level`,
`a-paths-risk-tier-is-the-higher-of-its-files-and-its-contexts`).
The Claude Code plugin gives an agent's session its claims in layers.
`boom hook session-start` gives no rule: it says how an agent knows
whether it holds the rules, how many bind the repository of the session,
in the three numbers that `boom rules` gives, and how to read them, with
`boom rules` before it plans and `boom show` before it builds, and names
the contexts, in under 5,000 characters in every repository
(`session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit`);
after a compaction, it also tells the agent to read again each rule that
its plan, its brief or its draft names
(`a-session-that-compacts-gets-the-repositorys-rules-again`); where it
cannot read the store, it names `boom rules` and exits 0 with one
line, `Boom: no claims given: <cause>`. `boom hook pre-tool-use` stops the first edit of a
file in a context in a session, gives the relationships of that context
and its rules with their bodies, and the agent makes the edit again. Each hook shows the
person one line. Its skills `using-boom`, `proposing-claims`,
`writing-decisions` and `writing-narratives` teach an agent to read,
propose and explain claims. `proposing-claims` holds a guide to contexts and context maps,
`context-maps.md`, which an agent reads before it proposes a context or a
relationship. `boom propose` warns of each plan word, such as `wave` or
`happy path`, in a statement or a body, and never refuses for one.
`boom propose` refuses a decision that lacks its context, two options, its
outcome or its consequences, each found by its heading and by something
under it, whose outcome names its option and says nothing else, or that
lists what breaks it, with every fault at once:
`crates/boom/src/decision.rs` reads the new words alone, before a key
signs, and the judge holds no entry to it, so a decision that a log holds
stays. An outcome with no `because` gets a line of `advice`, and boom takes
the version. `boom propose` refuses an invariant of more than two sentences,
and one whose body holds anything but what breaks it, what does not and the
claims that it comes from: `crates/boom/src/rule.rs` reads the new words
alone in the same way, and words that `boom supersede` copies are not read
(`a-rule-is-one-or-two-sentences-with-examples-alone`).
Boom keeps the contexts that a session got in
`$XDG_STATE_HOME/boom/sessions/<session_id>/`, outside each repository
and the store.
A relationship is a claim of the kind `relationship`, from rule set 12,
that says how two contexts relate: `--pattern`, one of the seven patterns
of domain-driven design, with two equals, `--between`, or an `--upstream`
and a `--downstream` side with their roles, and each term that crosses
with the context that defines it, `--term <term>=<context>`. It binds the
repositories of its two contexts, at the versions that it names. Between
two contexts a term crosses in one relationship alone, which the judge
holds each proposal to; at an accept, it holds the relationship to two
accepted contexts, and each of several accepted relationships of a pair to
its terms (`a-relationship-between-two-contexts-is-a-claim-of-its-own-kind`).
A relationship is no rule and is at no level. The judge writes its
one line, which `boom show`, `boom query`, `boom search`, `boom page` and
the first edit in one of its contexts give.
A term is a word and its meaning, with the old words that it replaces,
which only the log keeps: `boom query` gives the term and never its old
words. From rule set 13 a term binds one context, one repository or the
whole system, and the judge refuses one that binds two contexts. The
column `term` of a claim's rows names what it binds, `context:<name>` for
a context. A version of a term with `--amends` and `--context` moves an
accepted term of a repository or of the whole system to a context, and
its accept takes the wider term out of force. Where a file is named, the
narrowest term of a word stands, in `boom query --path`, `boom terms
check` and the first edit in a context
(`a-term-binds-one-repository`). A context's statement says what it is
responsible for, its body what it offers its neighbours and leaves to
them, and its language is the accepted terms that bind it, by name:
`boom query` and the page of a context give the three
(`a-context-states-what-it-is-responsible-for`,
`a-contexts-language-is-the-terms-that-bind-it`).
`boom terms check` names each old word of an
accepted term in a file, reading the store and writing nothing;
`boom hook pre-tool-use` runs the same check on what an agent writes,
and the task `root:terms` on the files that a change adds or modifies. A line
that names an old word on purpose holds `boom: allow <old word>`.
`boom mcp` serves an agent's program the commands it may run,
`propose`, `show`, `log`, `query`, `rules`, `outline`, `search` and the imports, as MCP
tools, and none a person must sign: no tool accepts, rejects or
registers, and the server holds no key
(`boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`).
Each landing that changes boom is a version that git-cliff names in
timber's publish, which tags the commit that main landed; no file of the
tree carries a version, `cliff.toml` is the template of the notes,
`.config/timber.toml` declares boom to timber as a component of three
archives of the program, `boom-<system>.tar.gz` for x86_64-linux,
aarch64-linux and aarch64-darwin, with the paths that version it, the prefix `v` and its bump,
beside the site, the workflow `timber`, `.github/workflows/timber.yml`,
which `timber init actions` writes, publishes each landing on main by
the one step of timber's action, signed as the policy's signer `main`,
and applies each installation that follows beta: boom's GitHub release
and the site's Worker at `boom.boomdrive.dev`. `.github/workflows/`
holds sluice's pool, `sluice.yml` and `sluice-pr.yml`, beside it and
no other workflow; for each gate the pool builds the site's archive and
the three archives of the program, each by `crates/boom-program/dist.sh`
on a machine of GitHub's of its system, and none on a computer of ours.
boom's GitHub release carries the three, each static on Linux and linked
with the system's libraries alone on macOS
(`every-family-tool-has-a-command-line-for-each-system-and-a-site`,
`the-linux-archives-build-with-zig-from-the-trees-pins`,
`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`,
`every-merge-and-each-deploy-runs-one-timber-workflow`,
`sluice-runs-in-a-workflow-by-its-own-action`,
`a-site-is-a-component-that-timber-publishes-and-applies`). boom's
flake gives boom and its plugin at one revision
(`mains-ci-job-runs-timber-follow-after-its-publish`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`,
`no-file-of-a-tree-carries-a-version`,
`a-version-belongs-to-a-declared-component`,
`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision`).
boom is licensed MIT OR Apache-2.0, of which each user takes one,
`LICENSE-MIT` and `LICENSE-APACHE`, and its copyright line names MadSwan
LLC; a contribution comes in under the same licenses with a Developer
Certificate of Origin sign-off on each commit, as `CONTRIBUTING.md`
says (`each-tool-is-licensed-mit-or-apache-2-0`,
`each-tools-copyright-line-names-madswan-llc`,
`a-contribution-comes-in-with-a-dco-sign-off`). `boom:lint` and
`judge:lint` read the license of each crate of the build with cargo-deny
against `deny.toml`, and fail a crate with none or with one off its list
(`a-tools-dependencies-leave-its-license-free`).
A narrative is a claim of the kind `narrative`: a title and a body of
Markdown, kept by its fingerprint, that includes claims with
`--includes`, each at the version it meant. `boom propose` reads each
image beside a narrative's body, SVG, PNG, JPEG or WebP of 1 MiB or
less, named by its fingerprint in the body, `blob:sha256-<hex>`, and in
the version's `images`. Rule set 3 lets only a narrative name images.
No event carries a file: an event carries the body of each version
that it names first, of 256 KiB or less, and lists each file that it
names first, an image, a file of an origin or of a change record, by
its fingerprint and size, and boom keeps the file in the drive's own
`files.sqlite`, `stores/boom_<drive>/files.sqlite`, before it commits
the event: each drive has its own, a drive that no account holds among
them, the only home of that drive's files
(`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`). A person accepts a narrative with
the key, and no one checks it; no hook gives one. `boom page <name>`
serves its page on `127.0.0.1` under a token, computed from the log for
each request, where a person reads it and writes a note on its title or
a paragraph, and shows each image of the version that the machine
keeps, which it serves under its token. It draws the paragraphs and the
place of each included claim and each note from the judge's page, and
the page of a claim gives its statement and each paragraph with the
same form.
A person's note is on one paragraph of a version of any claim: its
statement, paragraph 0, or a paragraph of its body, as `boom show
<name>@<version> --paragraphs` numbers them
(`a-note-is-on-a-paragraph-of-any-claims-version`). `boom note` writes
it: an entry with the person's name and no key, `--person` or the one
person registered. From rule set 11 a signed note counts for nothing;
rule sets 2 to 10 hold a note to its person's signature. A note on the
page is of the holder of the key of Boom's settings, else of the one
person registered, and a page that knows neither gives no note form
(`a-note-takes-no-touch-and-the-end-of-a-round-takes-one`).
`boom note --selected "<words>"` keeps the words of the paragraph that
the note is about, with a few words before and after them, and boom
refuses words that the paragraph does not hold one time. A note stays
open until a later version of its claim answers it with `--answers
<note>=<words>`, from `boom propose` or `boom supersede`, and boom
refuses a new version of any claim that leaves one open. Rule set 5
lets a note be on a claim that is not a narrative, on paragraph 0 and
on selected words. A note's elaboration is the one its version names as
its origin, and `boom query --elaboration <repository>/<name>` gives the
open notes of that elaboration. No tool of `boom mcp` writes a note or
serves a page.
Boom keeps each intent of a drive apart from the claims, as events of
version 6, and its answers of version 7, from rule set 10
(`boom-keeps-each-intent`, `an-intent-is-a-record-of-booms-own`):
`boom intent propose <name> "<subject>"`, an agent's version with its
provenance, which waits, or a person's signed with `--key`, which is
their accept; a person's `boom intent accept`, `reject` and `split`,
which answer a version that waits
(`a-person-accepts-rejects-or-splits-an-intents-version`), and `done`,
`reopen` and `cancel`, each signed with their key, as the judge's
`intent.rs` holds each to the intent's state
(`an-intent-is-proposed-in-progress-done-or-canceled`). `boom propose`
and `boom supersede` take `--intent`, and a version that names its
intents is a `v5.Proposed`. A next version that names none serves those
of the version that it amends, each at its newest version, but an intent
that a person ended; `--no-intent` says that it serves none, and the
answer says which it serves and where they came from. `boom intents`
lists the intents with their state and claims, `boom intent show` gives
one, and `boom intent acts --after <entry>` gives the acts on intents after a reader's position,
with the log's last settled entry, and writes nothing. The tables `intents`,
`intent_versions` and `claim_intents` hold them. `boom mcp` serves
`intent_propose`, `intents` and `intent_show`, and no person's act on
an intent.
A batch that waits has one of four shapes, which `batch.rs` of the judge
gives: an elaboration, two proposed versions or more of one correlation id
with each proposed version that a narrative among them includes; a
narrative with its proposed claims; a revision with its cause; and a
ruling, each other version alone, one version alone of an id among them.
An act names an elaboration's batch by its id, since its head can change,
and `boom accept --correlation <id>` accepts each proposed version of the
id. The form of an elaboration's batch gives each version that its act
takes, and `boom page` signs no act on one that it did not give. The page
of a version with an id says "Made in" and links to `/made-in/<id>`, which
lists every version of the id and gives the acts on its batch, and `boom
page --correlation <id>` opens it
(`proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`).
A person ends a round on a waiting batch in one of three acts, each in
one entry that their key signs one time: accept, send back with the open
notes, or drop
(`a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`).
`boom reject --send-back` names each note of the claims that it rejects
that no version answers once the reject counts, and `--drop` names none;
a send back that names a note, and a drop, need no `--reason`. Rule set
4 lets a reject say `send_back` or `drop`. `boom page` gives Accept,
Send back and Drop under each batch of "Waiting on you", and on the page
of a proposed narrative that heads one, signed with the key of Boom's
settings, or the command of each where the settings name no key. Each
batch's form gives each note that its send back names, and each narrative of
another batch that it takes too, and a send back that would name a note or
take a narrative that the form did not give asks for no key,
writes nothing and gives the form again with both as they stand.
A person sends every note not yet sent on versions that no round waits
on in one act, with Send in the bar of `boom page`, which counts those
notes, or with `boom send`: an entry with the person's name and no key,
which changes no claim
(`the-person-sends-the-notes-written-outside-a-round-in-one-act`). The
judge counts a send only of the person's own notes that are open, not
yet sent by a send or a send back, and on a version that is not
proposed; rule set 6 lets a person send. `boom sends --after <entry>`
gives each send after a reader's position with the log's last settled
entry, which the reader saves as its own position, and writes nothing
(`a-reader-keeps-its-own-position`). An entry is settled once the store's
upstream holds it, and each entry is in a store with no upstream; `boom
sends`, `boom acts` and `boom intent acts` give nothing after the last
settled one, whose number a store opened alone reads as its last sync left
it. No tool of `boom mcp` sends.
`boom wait <name>@<version>`, `boom wait --origin <origin>` and `boom wait
--correlation <id>` read the log until the round on that version, or on
each version of that origin or of that correlation id, ends, which the judge crate computes from the store's tables, and give
each act with each note that a send back names: exit 0 on an accept, 3
on a send back, 4 on a drop, a reject or a withdrawal, and 5 when
`--timeout` ends first
(`boom-wait-returns-when-the-persons-round-ends`). It writes nothing,
the tool that runs the work waits with it, and no tool of `boom mcp`
waits. `boom acts --origin <origin> --after <entry>`, or `--correlation
<id>` in place of the origin, gives each act after a
reader's position that closed a version of an origin, as soon as it is
made and in the form that `boom wait` gives it, the versions of the origin
that wait, and the log's last settled entry, which the reader saves as its
own position. It writes nothing and waits for nothing. An act of either
command names the origin's versions alone and gives the notes on their
claims alone, and the judge's `round.rs` reads the versions and the acts
of both
(`boom-acts-gives-each-act-on-an-origins-versions-after-a-readers-position`).
A narrative binds one level: the whole system, one repository or one
context. An outline is a claim of the kind `outline` that holds the
order of a view, `--view book`, with `--narrative`, each at the version
it meant; it binds the whole system, a person accepts it with the key,
and a store has one book. From rule set 15 its body, `--body`, is its
layout, one TOML text that the judge's `layout.rs` alone reads: named
templates of headings, the template of the drive and of a repository,
instructions for an agent, and `[pages]`, the narratives under each
heading's title, which `boom propose` adds to `narratives` after those of
`--narrative`. A chapter takes its repository's template, else the
drive's, else Boom's own, `boom`, and Boom refuses a fault with its line.
The table `book` keeps each narrative's heading, and `book_headings` the
headings. `boom outline [--repository <name>]` gives a writer the level's
headings, their accepted pages, the sections that no page covers and the
instructions, Boom's own first
(`a-views-outline-is-a-claim-and-its-levels-come-from-the-view`). Boom computes the design book from the log:
Part I the narratives of the whole system and the contexts of two
repositories or more, Part II a chapter for each repository with its
contexts, each under its template's headings in the outline's order, then
the narratives whose heading it lacks and those that the outline does not
hold, marked. `boom show <outline>` gives the book, `boom page` with
no name serves it, and `boom page --view <outline>` serves the view of
an outline.
Boom records the acts of the lineage on what it owns. Each entry has an
act hash, the SHA-256 of its signed part, and a link names an entry
that the log holds by its act hash. `boom approve <plan>` records a
person's signed approval of a plan: the plan by the SHA-256 of its
document, which boom keeps nothing of, the accepted claims that it
covers, linked by the entries that proposed them, and each end of an
elaboration that the log holds. An agent records each version of a
change record with `boom record change <repository>:<name>`: boom keeps
the change's files by their fingerprints, the version links its
approval and covers only what that approval covers, and `boom show`
gives it as written, or landed once a `sluice.landed` entry links it.
`boom append <tool>.<type>` takes an entry of a type that another tool
owns, judged by its form, its actor and its links, `boom lineage
<target>` walks the links back and forward, and `boom mcp` serves
`record_change` and `lineage`.
The other views, a rules page and decision records, and `boom check` are
not built yet. Boom itself draws no context map: it writes the map's rows
for a reader that does.

**The drawing.** `structure/boom.c4` draws what runs in boom and what it keeps.
A box or an arrow changes in the commit that changes its code.

## The family

**The family.** This tool works with the others of the Boomdrive
family: sluice (the merge queue), flume (places and their agents),
Boomdrive (the runner), timber, weir and boom. Each tool's claims are
in Boom, `boom query --repository <tool>`, and its statement is in
agentplot/blueprints, `design/<tool>/requirements.md`. Before designing
or fixing a behavior here, look at how the related tools do the same
thing, in their code, their claims and their statements: readiness,
configuration, credentials, retries, what a place is. Where two tools do
one thing, reconcile them into one design with one owner the others call
or cite, and say so in the design. Never fix one tool alone when the
cause is that the tools differ.

**Specs.** A change, new behavior designed as one, alters
`openspec/specs/` through an OpenSpec change: a proposal, a delta spec,
and tasks, validated with `sluice exec main -- openspec validate --strict`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`) and
archived with `openspec archive`, so the spec reconciles. Where the change
alters a requirement, it carries that delta in the same branch. A fix
or a chore that changes what a spec states edits that spec's text in
the same commit as the fix. It writes no OpenSpec change: no proposal,
no design, no tasks and no archive
(`every-change-comes-from-an-approved-plan`). The spec that it edits
still passes `sluice exec main -- openspec validate --strict`
(`the-gate-validates-specs-strictly`,
`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). The person, 2026-12-18, after a
timber fix wrote a whole OpenSpec change for a version-rule fix: "It
just seems ridiculous to write an OpenSpec change for what amounts to
one tiny config version fix".

## Rules and decisions

boom's rules and decisions are claims in Boom, and nowhere else. This
repository keeps no decision records and no rule pages. Before you
change a file, read the claims that bind it:
`boom query --path boom:<file>`. `boom query --repository boom` gives
every claim that stands for boom, and `boom search <words>` finds a
claim by its words. Only an accepted version binds work.

A design or a commit that relies on a claim names it. One that departs
from a claim names it and says why. Propose each new rule or decision
that guides other work in its scope (the whole system, a context or
this repository) to Boom as a claim, with `boom propose`, naming its
provenance; what one change builds stays in its OpenSpec change
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
The skill `boom:proposing-claims` says what Boom holds. A change
to a rule or a decision is a new version of the claim that covers it,
which amends the version that it replaces. The claim stays proposed
until a person accepts it in Boom.

## Builds are the scarce thing

An edit runs only the checks of its own part. That is a goal of this
repository, as much as a passing gate.

- Moon reuses a result when no input of the task changed, and every
  worktree of a clone shares those results. So a task names as inputs
  only the files that it reads, and a slow test or lint that names
  nearly every crate is a fault to mend, not a fact to live with. Here
  each crate has its own project, whose `lint` and `test` check that crate
  alone and name as inputs, of the other crates, only those it builds on.
- Before you add a crate, a dependency between crates, or an input: ask
  which slow checks each later edit will then run. Put logic where few
  others depend on it.
- See what an edit costs: `sluice exec main -- moon run <project>:<task>
  --summary`. A check of more than 30 seconds that ran though your edit
  can't change its answer goes into your report, with its input that is
  too wide.
- Run a build in the background and go on working.

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Before you end, run the quick checks of each project you changed, and
  of no other: its format, its lint and its type check, and the tests of
  what you changed, each as `sluice exec <branch> -- moon run
  <project>:<task>`. A formatter runs by itself. The merge queue runs
  every check that the merge requires, so never run `sluice exec
  <branch>` with no command after it, unless your task is to verify a
  change.
- After a failure, run the failed test alone until it passes.
- Then submit.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

On a branch that lands on a bolt, write the test and run none: the bolt's
whole tests run on another computer before it goes to main.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`, and each build, check or test through
sluice, `sluice exec main -- <command>`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). moon runs the checks, tagged by layer
(`.moon/workspace.yml`). `.config/sluice.toml` requires `#check-static`,
`#check-fast` and `#check-openspec` of every branch, for the projects a candidate affects
(the person, 2026-12-18: "Agents shouldn't be running by hand. They need
to be part of the merge sluice gate and then they could run by hand
using `sluice exec`"). The four
archives that GitHub's machines build, `site:archive` and
`program:dist-<system>` for each system, are off in every gate since 28
December 2026, until a sluice that gives the new address of moon's plugins
runs in GitHub's jobs. No slow tier is in any gate (the user,
2026-12-03: "we do not want the slow tests running anywhere"):

| tag | what | who requires it |
|---|---|---|
| `check-static` | each project's format, lint and typecheck, where a Rust project's Clippy is its type check (`one-task-per-check`): the engine's and the program's rustfmt and clippy, and cargo-deny's read of the license of each crate that its build resolves against `deny.toml`; the judge's rustfmt, clippy for the machine and for `wasm32-unknown-unknown`, its WebAssembly test's Biome format and lint, and its dependencies, which take no SQLite, runtime or network, and whose licenses cargo-deny reads the same way; the plugin's Biome format and lint and its validation by Claude Code; the flake's statix and its evaluation against a dummy store, which builds nothing, with sluice's check of each git crate's hash against its tree at the revision `Cargo.lock` names; the site's Biome format and lint and astro check; the models' allium check; the root's treefmt and `root:schemas`, which fails a schema file of a store in the tree and a JSON file that does not parse | main and `bolt/*` |
| `check-fast` | the engine's and the program's format (rustfmt), lint (clippy -D warnings, which is its type check, its crates' licenses) and tests; the judge's format (rustfmt, Biome), lint (clippy -D warnings for both targets, which is its type check, Biome, its dependencies and their licenses) and tests, its WebAssembly module replaying the example ledgers in bun among them; the plugin's format and lint (Biome), validation (Claude Code), its session and `PreToolUse` hook tests, and its test of a long stop on the pinned Claude Code; the flake's lint (statix), evaluation, git crates' hashes and cases, timber's policy for boom and boom's workflows among them; the site's format and lint (Biome), type check (astro check), diagrams and build; the root's format (treefmt), `root:schemas`, toolchain, terms (the old words of the accepted terms in the files a change touches) and marketplace | main and `bolt/*` |
| `check-openspec` | the root's `openspec`: plugin-openspec's program `check-openspec`, pinned in `devenv.yaml`, over the specs and each open change, validated as it would archive | main and `bolt/*` |

`.config/headwater.toml` alone names where each pin of another repository of
ours comes from: a branch for `boomdrive`, `plugin-openspec`, `weir`,
`schemas` and the fork `livestore-contrib`, a channel of Timber for `flume`,
`headwater` and `sluice`. No build reads it. A new pin of such a repository
gets its entry there in the same commit. `root:pins` runs `headwater check`, which asks GitHub whether
the branch ever held the pinned commit, and the host's Timber whether the
channel ever held the pinned version. A change of any lock or manifest that
holds a pin runs it. It has no layer's tag and is in no gate until an outside
account holds data
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`)
and each of those channels has held a version. Then main alone requires it,
and never a bolt. Until then its line in main's `require` and `network = true`, both in
`.config/sluice.toml`, are commented out, so the gate reaches `localhost`
alone. sluice sets the network for the whole gate, so with both on again
the gate of every branch reaches the network.

Run checks through sluice, so the agents on this host take turns under
its bound, each check as "When to run tests" says. The queue runs the
gate one time for each submission. The projects are those `.moon/workspace.yml` lists:
`boom` (`crates/boom`, the engine), `program` (`crates/boom-program`, the
program `boom` and the end-to-end tests that run it), `judge`
(`crates/judge`, which `boom` depends on), `claude-code` (`plugins/claude-code`), `nix`
(`nix/`, with `flake.nix` at the root), `site` (`site/`, its own
`README.md`) and `root`. A quick, narrow call, `cargo check` or one
unit test, goes through sluice too, as `sluice exec main -- cargo check`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). A
project's `test` always runs its whole suite and takes no argument after
`--`; some of the crate's tests, or some of the plugin's test files, run
by its `test-files`, which is never cached, as
`sluice exec main -- moon run program:test-files -- hooks::`
or `sluice exec main -- moon run claude-code:test-files -- tests/write.sh`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`).
`sluice exec main -- moon run :#check-static` runs the gate's first
layer alone, `sluice exec main -- moon run :#check-fast` its second and
`sluice exec main -- check-openspec` its check of the specs
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`).
`sluice exec main -- prose` runs Vale over the pages and the README
for their writers
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`); no task
or workflow runs it, and none reads a Markdown file for its words
(`no-task-reads-markdown`).

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched.
