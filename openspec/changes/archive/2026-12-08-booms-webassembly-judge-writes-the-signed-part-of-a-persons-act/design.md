# Design

## Context

See proposal.md, Why.

Boom writes a person's act on a batch in its own crate today, out of
the judge crate. `boom page`'s `act` (`crates/boom/src/page.rs`) finds
the batch that waits by its anchor, then:

- an accept goes through `cli::accept_takes`, which computes the
  versions that the accept of the batch's head takes, and
  `cli::accept_versions`, which judges each, writes one
  `Act::Accepted`, tells the person what it takes and signs it;
- a send back or a drop goes through `cli::reject_versions`, which
  writes one `Act::Rejected` of `batch.proposed()`, with
  `Round::SendBack` naming `state.left_open(..)`, or `Round::Drop`, and
  signs it through `cli::write_told`.

Both name `read_up_to` and `signers_last_act` from `Store::reading`:
the number of the newest event that the store's orderer had fixed
(`boom host`'s, or the log's last where no host answers), the tree's
head there (`tables::head_at`), and the person's last signed act
(`tables::last_signed`); `store::held_to` gives the judge's `State` what
the act is held to. `write_told` reads again and signs again where the
append is refused for `signers_last_act`.

The judge crate already computes each batch that waits, with what its
accept takes (`batch::Takes`), why Boom refuses its accept
(`Batch::refusal`) and the notes that its send back names
(`Batch::notes`), and the WebAssembly module gives them as JSON
(`booms-judge-crate-computes-the-batches-that-wait-on-a-person`). It
gives no signed part: `Entry::signed_part` is in the judge crate, but
nothing there makes the `Entry` of a person's act.

`sign::verify_passkey` computes the bytes that SSH's signature format
signs, `SshSig::signed_data(NAMESPACE, HashAlg::Sha512, signed)`, and
holds the passkey's client data to their base64url.

Claims that bind this design:

- `booms-judge-is-one-crate-that-the-page-runs-as-webassembly`: the
  page runs the judge as WebAssembly, and no other language holds a
  copy of it.
- `booms-webassembly-judge-speaks-json-text-to-a-javascript-host`: the
  export takes and gives JSON text, and reads through the host's
  `read`.
- `booms-judge-crate-holds-the-stores-tables-and-reads-them-through-its-host`
  and `booms-judge-crate-takes-no-sqlite-runtime-or-network`: the new
  module reads the tables through `Db`, and takes no new dependency.
- `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key`: the
  person signs the signed part, at the machine or with a passkey in a
  browser, and no host holds the key.
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed`: the act
  names `read_up_to` and `signers_last_act`, and never its own place.
- `a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop` and
  `proposals-reach-the-person-in-batches-a-narrative-a-ruling-or-a-revision`:
  the three acts, each on a batch.
- `the-accept-of-a-narrative-accepts-the-claims-it-includes`: the
  accept of a narrative's batch names its included proposed versions.
- `boom-gives-only-an-accept-command-that-the-judge-takes`: the judge
  gives no signed part of an accept that it refuses.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: the entries
  are of forms that rule set 7 judges, so no rule set is added.
- `a-stores-schema-gives-only-limits-both-ends-check`: a whole number
  that the host gives is at most 2^53 − 1.
- `wrong-input-is-one-table-of-cases-for-each-input`: the refusals of
  `act` are one table of cases.
- `boom-publishes-example-ledgers-that-its-tests-replay` and
  `booms-webassembly-judge-is-held-to-the-examples-by-bun`: both builds
  are held to the examples' `acts`.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: the judge's
  act is proved by tests in the crate, with no process started.

`boom page`'s acts follow two decisions that are proposed and not yet
accepted: `boom-page-signs-the-acts-that-end-a-round-with-the-key-of-booms-settings`
and `a-send-back-names-each-note-that-its-reject-leaves-open`. This
design keeps what each says.

## Goals / Non-Goals

**Goals:**

- One function of the judge crate writes the signed part of a person's
  accept, send back or drop of a batch, for the machine and as
  WebAssembly, and `boom page` writes its acts through it.
- The module gives the signed part and the bytes that a passkey signs,
  from the act, the person, the time, the reason and the event that the
  host had fixed.

**Non-Goals:**

- The drive's page: asking the module, having the passkey sign,
  writing the armored SSH signature from the passkey's assertion, and
  appending the event. It is the drive's.
- `boom accept <versions>` and `boom reject <versions>`, which take
  versions and not a batch, keep their own path. `boom page`'s acts are
  the acts on a batch that boom signs.
- The accept of several batches in one entry, which `boom accept
  --waiting` and the page's picked command write. The module writes the
  act on one batch.
- A new rule set or a change to the store's schema: the entries are
  the forms that the judge judges today.

## Decisions

### 1. One function of the judge writes a person's act on a batch

A new module, `crates/judge/src/act.rs`, holds:

```rust
pub enum Ending { Accept, SendBack, Drop }

pub struct Asked {
    pub ending: Ending,
    pub claim: String,    // the batch's head, as `waiting` gives it
    pub version: String,
    pub person: String,
    pub at: u64,          // seconds since the Unix epoch
    pub fixed: u64,       // the newest event that the host's store had fixed
    pub reason: String,   // empty where none
}

pub struct Written {
    pub entry: Entry,
    pub signed: String,          // entry.signed_part(), as written
    pub signed_data: Vec<u8>,    // what a signature signs over it
    pub takes: Vec<batch::Named>,
    pub notes: Vec<judge::Note>, // a send back's, in the order written
}

pub fn written(db: &dyn Db, asked: &Asked) -> Result<Written, Failure>
```

`written`, in order:

1. refuses a `person` that the store does not register;
2. reads the batches that wait, judged as the accept of `person`
   (`batch::waiting(db, Some(person))`), and takes the one whose head
   is `claim@version`;
3. refuses an accept of a batch whose `refusal` is some;
4. names the read: `read_up_to` of `fixed` and `tables::head_at(db,
   fixed)`, refused where the tree holds no head there, and
   `signers_last_act` of `tables::last_signed(db, person)`;
5. writes the act: an accept names `batch.proposed()` in
   `Act::Accepted`; a send back and a drop are `Act::Rejected` of
   `batch.proposed()` with `asked.reason`, and `Round::SendBack` naming
   `state.left_open(&batch.proposed())` by name, or `Round::Drop`;
6. loads the judge's `State` for the claims of the batch
   (`tables::load_state_for`), gives it the read with `held_to`, and
   judges the entry as the act of the first key that `person` holds,
   `Proof::ToBeSigned`, as `boom accept` judges an act before
   the key signs; a `Refused` refuses it with the judge's words. The
   signed part names no key, so each key that the person holds gives
   it one verdict, and a person holds one key at least
   (`a-persons-act-counts-only-by-a-key-they-held-at-its-place`).

The entry's `at` is `asked.at`, its `rules` `judge::RULES`, its actor
`Actor::Person(person)`.

The accept takes `batch.takes.versions`, which is what
`cli::accept_takes` followed by `cli::accept_versions` signs for the
batch's head today: a narrative, then each version it includes that is
proposed; a cause, then each proposed version that names it, in the
order proposed; or the one version of a ruling. A version that the
batch takes accepted already is no part of `versions`, as
`accept_versions` leaves out each version whose accept repeats.

`store::held_to` moves to `crates/judge/src/tables.rs`, and
`crates/boom/src/store.rs` re-exports it with the judge's other reads.

The refusals of `written`, each a `Failure::Refused`, in that order:

| case | words |
|---|---|
| the store registers no `person` | `no person <person> is registered` |
| no batch that waits is headed by `claim@version` | `the batch of <claim>@<version> waits no more` |
| the accept of a batch whose accept Boom refuses | `Boom refuses this accept: <the batch's refusal>` |
| the tree holds no head at `fixed` | `the store's tree holds no head at entry <fixed>` |
| the judge refuses the entry | the judge's words |

The first is the judge's words, the next two the words that `boom page`
gives today, and the fourth `Store::reading`'s.

Alternatives considered:

- The page writes the signed part in TypeScript from the batch's JSON.
  It is a second copy of the field order of each `*Part` of
  `entry.rs`, and a byte's difference voids the person's signature
  where boom checks it. `booms-judge-is-one-crate-that-the-page-runs-as-webassembly`
  holds no copy of the judge in another language.
- An act that names its versions, as `boom accept <versions>` does. The
  page would compute what each batch takes and which notes a send back
  names, which the judge computes already, and a person ends a round on
  a batch, not on a version.

### 2. The host gives the event that its store had fixed

`fixed` is the caller's: only the host knows which event its store's
orderer has fixed. On the machine, `boom host` knows it, and
`Store::reading` reads it today. On the page, LiveStore's upstream head
is that event. The tables may hold events after it that wait to push;
such an event may take another number when the orderer takes it, and
the head at that number would not be the tree's. `signers_last_act`
reads the tables whole, the events that wait among them: the judge
holds an act to the newest act of its signer before it in the log.

Alternative considered: `read_up_to` of the tables' last entry
(`tables::head_entry`). It names an event that waits to push where the
page holds one, which the tree may never give at that number.

### 3. The bytes that a signature signs

`crates/judge/src/sign.rs` gains `pub fn signed_data(signed: &[u8]) ->
Vec<u8>`: `SshSig::signed_data(NAMESPACE, HashAlg::Sha512, signed)`,
the bytes of `SSHSIG`, the namespace `boom`, the reserved field,
`sha512` and the signed part's SHA-512 (PROTOCOL.sshsig).
`verify_passkey` reads its challenge from it, so the bytes that the
judge gives and the bytes that it checks are one function's.
`act::written` gives `signed_data(signed.as_bytes())`.

### 4. The module's `act`

`crates/judge/src/host.rs` gains `pub fn act(text: &str, db: &dyn Db)
-> Result<String, Failure>`, and `crates/judge/src/wasm.rs` exports
`act(asked: &str, read: &Function) -> Result<String, JsError>`, as
`waiting` and `sends` are exported.

It reads `text` as one JSON object:

```json
{
  "act": "send_back",
  "claim": "boom-end-to-end",
  "version": "a198e95ddc0c",
  "person": "ada",
  "at": 1763424000,
  "fixed": 15,
  "reason": ""
}
```

`act` is `accept`, `send_back` or `drop`, the words of a reject's
`round`; `claim` and `version` are the batch's, as `waiting` gives
them; `reason` may be left out. It gives:

```json
{ "signed": "{\"format\":\"boom-entry/1\",...}", "signed_data": "U1NIU0lH..." }
```

`signed_data` is the base64url of the bytes with no padding: the text
that a passkey's client data holds as its challenge, which a host
decodes to the bytes that it gives the browser as the challenge.

Its refusals, in the order that it checks, each a thrown `Error`:

| case | words |
|---|---|
| not JSON | `the act is not JSON: <why>` |
| not an object | `the act is not a JSON object: <text>` |
| lacks `act`, `claim`, `version`, `person`, `at` or `fixed`, in that order | `the act has no <field>` |
| another act | `an act is accept, send_back or drop: <word> is not` |
| `at` not a whole number from 0 to 2^53 − 1 | `at is a time in seconds, a whole number of 0 or more: <value> is not` |
| `fixed` not such a number | `fixed is the number of an entry, a whole number of 0 or more: <value> is not` |
| a field of another form, or a field it does not read | `the act is not as boom reads it: <why>` |
| a `reason` that is not empty with `accept` | `an accept gives no reason` |
| a refusal of `act::written` | its words |

Alternatives considered for `signed_data`:

- Hexadecimal: the host converts it to bytes, then the browser to
  base64url, and the text that a test compares with the client data is
  not the challenge's.
- Standard base64: it differs from the client data's challenge by its
  padding and two letters.
- A JSON array of bytes: four times the text, read as numbers.

### 5. `boom page` writes its acts through the judge

`page.rs`'s `act` finds the batch by its anchor, as today, then asks
`act::written` with the batch's head, the person of the settings' key,
the clock's time, the reason, and `fixed` from the store (a public
`Store::fixed`). A new `cli::write_act(store, signer, asked)` asks
`act::written` through the store's reads, tells the person what the
act takes, in the words that `boom accept` and `boom reject
--send-back` tell today, signs `written.signed` as written, and
appends it. Where the append is refused for
`signers_last_act`, it asks `act::written` again with the store's
`fixed` now and signs again, as `write_told` does. `accept_versions`
and `reject_versions` keep serving `boom accept` and `boom reject`.

Alternative considered: keeping the page's acts on `accept_versions`
and `reject_versions`, and a test that holds them to the judge's. Two
writers of one act, held equal only where a test looks.

### 6. The examples' `acts`

`crates/boom/src/tests/examples.rs`'s `made_of` gains `acts`, made
through `boom_judge::host::act`, as it makes `waiting` through
`host::waiting`, so both builds hold one function to the examples:
for each batch of `waiting`, in order, the accept by `accepter` where
its `refused` is null, then the send back, with the reason `Not now.`
where the batch gives no note, since the judge refuses a send back that
names no note and gives no reason, then the drop with the reason
`Not now.`, each with `at` the `at` of the example's last entry and
`fixed` the number of its last event. Each is
`{ "asked": {...}, "signed": "...", "signed_data": "..." }`, and the
writer writes it after `book`. A refusal of one of them fails the
writer, naming the example and the act.

The bun test gives each `asked` to the module's `act` after the replay,
compares `signed` and `signed_data`, and names the example, `acts` and
the act where they differ. Its table of refusals runs after the example
`narratives`, whose `pricing` batch Boom refuses to accept.

### 7. The decision as a claim

This design's decision is proposed to Boom as
`booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch`,
with its origin this file.

## Risks / Trade-offs

- [The page's `fixed` is an event that the tables do not hold yet] →
  the judge refuses it with `the store's tree holds no head at entry
  <fixed>`, and the page asks again once it holds it.
- [The person signs another act between the ask and the append] → the
  judge counts the entry for nothing, saying that its
  `signers_last_act` is not the person's last signed act; `boom page`
  asks again and signs again, and the drive's page does the same.
- [A batch that waits changes between the ask and the person's touch]
  → the signed part names the versions that it took; where one of them
  is accepted or rejected meanwhile, the judge counts the entry for
  nothing, as it counts a stale accept of `boom accept`.
- [Every example's file changes] → only `acts` is added; the events and
  each other part stay as written.
