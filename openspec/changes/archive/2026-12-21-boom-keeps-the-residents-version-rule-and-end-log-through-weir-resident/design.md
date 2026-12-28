## Context

See proposal.md for why. The rule that this change brings to boom is
three accepted claims: `an-older-client-never-ends-a-newer-resident@354bd512a4c9`,
`a-resident-writes-why-it-ends@7a87b4533fd9` and
`a-tool-reads-its-version-from-the-package-that-installed-it@cce86692bd49`,
held in one place by `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership@2fc68fc854a9`.

weir main at d9d6029e holds that rule in weir-resident:

- `version`: `Version`, a SemVer version with no build metadata, parsed
  by `Version::parse` and ordered by SemVer precedence, a prerelease
  below its release, no version below every version; `Newest`, the
  record `resident/newest` of a state folder, raised and never lowered;
  and `reach(state, own, answered)`, which gives a client `Use`,
  `TakeOver`, `Start` or `StartNone(refused)`.
- `run`: `Run::start`, which refuses a start older than the record,
  writes the line for a last run that ended with no line, raises the
  record and marks the run in `resident/run`; `Run::answer`, which
  passes or refuses an `Ask::End { version, pid }` or an
  `Ask::TakeOver { version }`; and `Run::end(why)`, which writes the one
  line `<UTC> <name>: ends: <why>`.
- The socket, its `hello` and a restart in place stay each tool's.

boom today, at weir 966eb7f1, keeps its own copy: `crates/boom/src/version.rs`
parses three release numbers and orders them; `Client::greet` and
`Client::connect` in `crates/boom/src/host.rs` ask any older `boom host`
to end with a bare `{"ask":"end"}`; `boom host` ends at every `end`,
keeps no record, and says its end in `serve_while`'s own words;
`nix/packages/boom.nix:73-75` refuses any version that is not three
release numbers. The only command that needs the store alone while a
`boom host` runs is `boom verify` (`Store::alone`), with the tests'
`commit_inputs`.

weir-resident's opening changed between the two revisions: it takes
`Folders { data, state }`, the schema as a `SchemaBuilder`, and the
tool's `Build`; a drive's id form moved to the crate weir-drive-id. Its
LiveStore revision, fc59ceea, did not move.

The open change `boom-host-says-its-work-in-its-log`, built and not yet
archived, adds requirements of boom host's log to `boom-host`. Each
change archives alone against the tree's specs, so this delta modifies
only requirements that `openspec/specs/boom-host/spec.md` holds, and
its end line is the line that that change's "its end with why" names.

## Goals / Non-Goals

**Goals:**

- boom's resident and its clients keep the version rule and the end line
  through weir-resident's `version` and `run`, with no copy of their
  logic in boom.
- boom takes weir at d9d6029e, every weir crate at that one revision.
- A version that boom's flake writes is one that weir-resident's parse
  reads, prereleases among them, held so by a check.

**Non-Goals:**

- A restart of `boom host` in place: boom's take-over is an end, after
  which the command goes on as where none answers
  (`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).
- A cloud copy in a state folder of its own: each store stays where boom
  keeps it (Decision 2).
- The `withVersion` of sluice, flume and timber, each of which refuses a
  prerelease with the same pattern boom had. flume's rides in its own
  change, `flume-keeps-the-residents-version-rule-and-end-log-through-weir-resident`;
  sluice's and timber's are theirs to change.
- A read of the log's events through `boom host`, which would let an
  older `boom verify` run beside a newer host.

## Decisions

### 1. Every weir crate at d9d6029e

`Cargo.toml` and `crates/boom/Cargo.toml` take weir-instance, weir-sign,
weir-resident (with its `kit`), weir-attach, weir-bounded and
weir-schema at d9d6029e, and weir-drive-id, where boom names a drive's
id, at the same revision; `nix/packages/git-crates.nix` moves each
entry's revision and hash with them, and adds weir-drive-id's, in one
commit (`a-tools-flake-takes-each-git-dependency-from-its-lock`).
LiveStore's crates stay at fc59ceea, the revision that weir's workspace
names there (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).
d9d6029e is the revision that the brief names; the apply stage takes a
later revision of weir main only where boom cannot build against
d9d6029e, and names it.

Not taken: weir-resident alone at the newer revision, which would build
two copies of weir-attach, weir-bounded and weir-instance.

### 2. Each store where it lies

boom gives weir-resident the folder that `--store` names as both its
data folder and its state folder, so each store, made new or made
before, lies in `stores/boom_<drive>/` of that folder, where boom keeps
its `files.sqlite` and `reads.sock` beside it
(`a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder`).
The build that boom gives the opening is `Build::new(REVISION, BUILD)`
of `version.rs`, so each new build of boom fills its tables from the
log at its first opening (`every-copy-of-a-stores-tables-names-the-build-that-filled-them`).

This departs from `a-tool-opens-its-store-for-a-drive-through-weir-resident`
and `a-history-that-only-its-host-holds-lives-in-the-data-folder`, which
make a new cloud copy in the state folder. The departure is kept here
because `files.sqlite`, `reads.sock` and the `Location` of each store
are boom's paths under `--store`, so a copy made elsewhere would lose
its files; moving them is a change of its own, which this one leaves
as it found.

### 3. boom's version is weir-resident's `Version`

`version.rs` keeps `FILE`, `beside`, `own` and `word`, and drops its own
`Version` and its order: `beside` reads one line, a newline after it
allowed, and gives `weir_resident::version::Version::parse` of it.
`Identity::version` is an `Option` of weir-resident's `Version`, and
each comparison of two versions is weir-resident's. A prerelease such
as `0.45.3-pre.2` is then boom's version, as a bolt's install gives it
(`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count`).

Not taken: boom's struct grown to read a prerelease. It would keep the
second copy of the order that the claims put in weir.

### 4. The record and the run's mark lie in the folder that `--store` names

One `boom host` runs for each folder, holding its `host.lock`, so that
folder is the resident's state folder for weir-resident: the record is
`resident/newest` and the mark `resident/run` there, beside `host.lock`,
`host.sock` and `host.log`, and outside `stores/`.

Not taken: `$XDG_STATE_HOME/boom/`, which would give one record to
every folder that `--store` names, though their hosts are apart.

### 5. boom host's run

`run_with_waits` takes the folder's lock, then calls `Run::start` with
the folder, the name `boom host`, `version::word()`, `Clock::system()`
and its standard error as the log. A refused start exits 3 with
weir-resident's words, a not-run failure, having written its line;
otherwise boom host writes its first line as today and serves. The
serve loop ends the run with the `Why` of its end: `Idle(IDLE)`;
`Signal(2)` or `Signal(15)`, as `stopped` now says which came;
`Asked { version, pid }` or `TakeOver(version)` from a passed ask; or
`Error(words)` where serving fails. `Run::end` writes the line in place
of the words `serve_while` says today, and with the name `boom host` its
line has the form of `host_log`'s lines. A seam lets a test give the
host its version text and its log, as `Identity` is the command's seam.

### 6. One ask `end`, with the version and a take-over

A command's ask to end is `{"ask":"end","version":<its version>}`, and
its ask to take over the same with `"take_over":true`. boom host reads
the client's process id from the socket's peer credentials (tokio's
`UnixStream::peer_cred`), takes the version from the ask, else from the
`hello` of the same connection, and gives `Run::answer` an
`Ask::TakeOver` or an `Ask::End`. A pass answers `{"answer":"ending"}`
and ends the run with its `Why`; a refusal answers
`{"answer":"refused","reason":<weir-resident's words>}`, and boom host
runs on.

Not taken: a new ask `take-over`. A `boom host` before this change
refuses an ask it does not know, so a newer command would need a
second ask, and a way to tell that refusal from a refusal by version.
With the field, such a host ends at the one ask, as it ends today.

### 7. The command's reach

`Client::connect` on `host.sock` greets, then asks `reach(folder,
own word, Some(hello's version))`: `Use` gives the connection;
`TakeOver` asks `end` with `take_over` one time, waits for the host to
go (`gone`), and gives none, so the command goes on as where none
answers. A holder on `reads.sock` is no resident and answers as today,
only to its own version and revision.

Where a write to a drive whose store syncs finds no host, `held` asks
`reach(folder, own word, None)`: `Start` starts `boom host` as today;
`StartNone(refused)` writes `boom starts no boom host: <words>` on the
standard error and opens the store alone, as a write to a drive that
no account holds does. The events wait on the machine, and the next
`boom host` of the newest version or newer sends them and their files
(`boom-host-sends-an-entrys-files-before-it-commits-and-again-while-its-event-waits`).

Not taken: a command that exits 3 there. A person's act reopens the
store as a write after the key has signed
(`a-command-holds-no-connection-to-boom-host-while-a-persons-key-signs`),
so a refusal would lose the touch; the store alone keeps the act.

`Store::alone` asks `end` with the command's version, and where boom
host refuses, exits 3 with its words. So an older `boom verify`, or one
of no version, does not run beside a newer host, which is the cost that
`a-tool-reads-its-version-from-the-package-that-installed-it` names.

### 8. withVersion's pattern, held to weir-resident's parse

`withVersion` matches SemVer's grammar with no build metadata in the
POSIX pattern that `builtins.match` takes: each release number `0` or
one of at most 19 digits that starts with no `0`, so that it fits the
`u64` that semver reads, and a prerelease of dot-separated identifiers,
each a number with no leading `0` or a word of letters, digits and `-`.
It names the text it refuses, as today.

`nix/tests/versions.toml` holds the cases, each a `text` and whether it
is a `version`: releases, prereleases such as `0.45.3-pre.2` and a
bolt's, and texts that are no version, such as `0.88`, `v0.45.3`,
`0.45.3+build.1`, `01.2.3`, `1.2.3-01`, `1.2.3-`, a release number past
`u64`, and the empty text. `nix/tests/packages.nix` holds `withVersion`
to the table, and a test of `version.rs` holds weir-resident's parse to
the same table, so the pattern takes exactly what boom reads. TOML is a
type that treefmt's taplo already claims (`each-tracked-file-has-a-formatter`),
and boom's moon tasks name the table among their inputs.

The check that builds the package at a prerelease is nix:test's case
"withVersion writes a prerelease beside the binary", which evaluates
`withVersion "0.45.3-pre.2"` against no store, as every case of the
flake does, and reads that its build writes the prerelease to
`bin/boom.version`; boom's end-to-end test runs a copy of the built
binary with that file beside it and reads the version back. No gate
realises the package; timber's publish does.

Not taken: a JSON table, which needs a formatter claim and a Biome
include of its own; and two lists of cases, one in Nix and one in Rust,
which nothing holds to each other.

## Risks / Trade-offs

- [The weir bump carries more than the version rule: the opening's
  folders and build, weir-attach's bodies of versions 2 and 3, weir-sign's
  passkey code] → the first task builds boom and its judge against
  d9d6029e alone, before any of the rule's code, so a break shows apart
  from the rule's.
- [A new build fills its tables from the log at its first opening, and
  two builds that alternate on one store fill them at each switch] →
  accepted, as weir's build table means; a store of a few thousand
  entries fills in seconds.
- [An older boom, or a build of no version in a place, cannot verify
  while a newer `boom host` runs, nor end a host to test its own] → the
  refusal names the newer version and says what to do; a person ends
  the host on purpose, as the claim's consequence says.
- [A `boom host` before this change ignores the record, and starts where
  a newer one has run] → it cannot be changed; the next command of the
  newest version has it take over.
- [The tests' in-process hosts end through a command of no version,
  which is now refused] → the tests give their hosts and their commands
  a version through the seams of Decisions 5 and 7, or end the host
  through its stop.

## Migration Plan

Nothing on disk moves: each store stays in `stores/boom_<drive>/`, and
the record starts absent, so the first `boom host` of this change runs
and raises it. To run an older `boom host` on purpose, a person removes
`resident/newest` in the folder, as the refusal says. Rolling back to a
boom before this change needs nothing removed: it reads no record.
