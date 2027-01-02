# record-log Specification

## Purpose
The log every change to a store is written to: entries appended and
never edited, numbered in order, proved by a hash tree so that an entry
changed or removed is found, and each held to boom's checks whenever it
is read (record 0005, points 2, 4 and 6; core.1).

## Requirements

### Requirement: Every change is an entry appended

Every change to a store SHALL be one entry, the event of its act, committed to the drive's boom store: a person registered, a version proposed, accepted or rejected, or a note written. An entry SHALL name its format, `boom-entry/1`, its act, its actor and the time it was made. boom SHALL never change or remove an event. No command edits or deletes one.

#### Scenario: A proposal and its accept

- **WHEN** a version is proposed and a person accepts it
- **THEN** `boom log --json` gives the store's entries with a `proposed` entry and, after it, an `accepted` entry, and the `proposed` entry is as it was before the accept

#### Scenario: An entry names its format

- **WHEN** `boom log --json` runs on a store
- **THEN** every entry it gives names the format `boom-entry/1`

#### Scenario: A note is an entry

- **WHEN** a person writes a note on a narrative
- **THEN** `boom log --json` gives a `noted` entry after the `proposed` entry of the version, and the `proposed` entry is as it was before the note

### Requirement: boom numbers the entries in order

An entry's number SHALL be its event's number in the store's log, from 1. Where the store has no backend, the host's copy SHALL order the entries, each after the last that it committed. Where the store syncs with the drive's object, the object SHALL order them. A status SHALL depend on that order and never on an entry's time.

#### Scenario: Numbered from one

- **WHEN** a store is made and two claims are proposed
- **THEN** the log's entries are numbered 1, 2 and 3: the first owner's registration, then each proposal in the order it was committed

#### Scenario: A clock set back

- **WHEN** a version is accepted by an entry whose time is earlier than its proposal's
- **THEN** the version stands, read from the order of the entries

### Requirement: A changed or removed entry is found

Where the tree does not hold, boom SHALL report the store as altered, naming the first entry whose leaf differs, and the command SHALL exit 3 writing nothing and answering nothing else. `boom verify` SHALL find a change to any event of the log that the store's tree holds. It SHALL also check the head that each act signed by a registered person's key names in its `read_up_to`, and report the store as altered where the log does not give that head, naming the act and the entry it read up to.

#### Scenario: The head entry's words changed

- **WHEN** the signed part of the last entry of a three-entry store is changed in the store's log, and `boom verify` runs
- **THEN** it exits 3 naming entry 3 as altered

#### Scenario: An entry's words changed

- **WHEN** the signed part of entry 2 of a three-entry store is changed in the store's log
- **THEN** `boom show <name>` answers from the tables, and `boom verify` exits 3 naming entry 2 as altered

#### Scenario: An entry changed and the tables lost

- **WHEN** ada accepts entry 2 of a three-entry store, then the signed part of entry 2 is changed in the store's log, the store's tables are deleted, and `boom verify` runs
- **THEN** it exits 3, naming entry 4, signed by ada, as having read the log up to entry 3 with a head that the log does not give there, and the log is as it was

#### Scenario: An entry removed

- **WHEN** entry 2 of a three-entry store is deleted from the store's log, and `boom verify` runs
- **THEN** it exits 3 naming the first entry whose leaf no longer matches, and the log is as it was

### Requirement: An entry that fails boom's checks counts for nothing

boom SHALL hold every entry it reads to the checks of the rule set that the entry names, as it holds a write to them: its form, its signature and its actor's right to the act. An entry that fails SHALL count for nothing in any status, and `boom log` SHALL show it as not counted, with why.

#### Scenario: An accept written by hand

- **WHEN** an agent commits to the store, with another program, an `accepted` entry with no signature for a proposed version
- **THEN** `boom show` gives the version as proposed, and `boom log --json` gives that entry as not counted, saying a person's act needs their signature

#### Scenario: An accept signed by a key no one registered

- **WHEN** an `accepted` entry signed by a key the store does not register is committed to the store by another program
- **THEN** it counts for nothing, and `boom log --json` says its key is not registered

### Requirement: Each line of the log names its version

`boom log` SHALL give, on each line that proposes, accepts or rejects, each version that the act names as `<name>@<version>`, after the act. A line that registers a person SHALL name no version. With `--json`, each entry SHALL give `targets`, the list of those versions, and `target`: the one version, or `null`. `boom show <number>` SHALL refuse an entry that accepts several versions, and list them.

#### Scenario: A proposal and its accept

- **WHEN** an agent proposes `money-has-currency`, ada accepts it, and `boom log` runs
- **THEN** line 2 starts with `2 proposed money-has-currency@<version> by an agent`, and line 3 is `3 accepted money-has-currency@<version> by ada`

#### Scenario: A registration

- **WHEN** `boom log --json` runs on that store
- **THEN** entry 1 gives `target` `null`, and entries 2 and 3 give `target` `money-has-currency@<version>`

#### Scenario: One accept of three versions

- **WHEN** one entry accepts `<a>@<version>`, `<b>@<version>` and `<c>@<version>`, and `boom log` runs
- **THEN** its line gives `accepted`, then the three versions, separated by commas, then `by ada`. With `--json`, the entry gives `targets` with the three, and `target` `null`

#### Scenario: Shown by its number

- **WHEN** `boom show <number>` runs for that entry
- **THEN** boom exits 2, says that the entry accepts 3 versions, and lists them

### Requirement: Each entry has an act hash

The act hash of an entry SHALL be the SHA-256 of its signed part, 64 lowercase hexadecimal characters. It SHALL leave out the entry's number, its leaf and its signature. No entry SHALL store its own act hash. `boom log --json` SHALL give each entry's `act_hash`, and `links`, the act hashes that the entry links, or an empty list.

#### Scenario: The act hash of an entry

- **WHEN** `boom log --json` runs on a store of three entries
- **THEN** each entry gives `act_hash`, the SHA-256 of its signed part, and no two entries give the same `act_hash`

#### Scenario: The act hash leaves out the chain

- **WHEN** two stores hold the same signed part at different numbers, after different entries
- **THEN** `boom log --json` gives the same `act_hash` for both, and a different `leaf`

#### Scenario: An entry of rule set 0

- **WHEN** `boom log --json` runs on a store whose entries name no rule set
- **THEN** each entry gives the SHA-256 of its signed part as stored as its `act_hash`

### Requirement: A link names an entry that the log holds

Boom SHALL refuse an entry whose link names an act hash that no counted entry before it in the log has. Each link SHALL be 64 lowercase hexadecimal characters, and an entry SHALL name each link once. On a replay, an entry that breaks this SHALL count for nothing, and `boom log` SHALL show it as not counted, with the link that it names.

#### Scenario: A link to an entry that the log does not hold

- **WHEN** `boom append sluice.landed --link <64 hexadecimal characters that no entry has> --provenance run-1` runs
- **THEN** boom exits 2, names the link, and appends nothing

#### Scenario: A short link

- **WHEN** `boom append sluice.landed --link <12 hexadecimal characters> --provenance run-1` runs
- **THEN** boom exits 2 and says that a link is the 64 characters of an act hash, and boom appends nothing

#### Scenario: A link given two times

- **WHEN** `boom append sluice.landed --link <h> --link <h> --provenance run-1` runs, and `<h>` is the act hash of an entry of the log
- **THEN** boom exits 0, and the entry names `<h>` once

#### Scenario: A link to a later entry, appended by hand

- **WHEN** another program commits to the store an entry whose link names the act hash of an entry after it, and `boom verify` runs
- **THEN** boom counts the entry for nothing, and `boom log --json` gives it as not counted, naming the link

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL commit no entry of a rule set later than the newest that it knows, and SHALL never record one that its store's log holds as not counted: the store's tables stop before it. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 16 for each entry, and each signed part holds `"rules":16` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** the sync brings an entry of rule set 17 to a store of one entry
- **THEN** `boom log --json` gives entry 1 alone, its `stopped` gives `{"number": 2, "event": "v1.Proposed", "rules": 17}`, and its standard error says that a newer boom judges entry 2

### Requirement: An entry is judged by the rules it was written under

Boom SHALL judge an entry by the rules of its rule set, and SHALL NOT hold it to a rule that a later rule set brought. Rule set 1 SHALL bring two rules: "a narrative binds one level", and "a draft that a newer draft superseded is not accepted, rejected or amended". Under rule set 0, such a draft SHALL be judged as a draft that waits. Rule set 2 SHALL bring two rules: "a signed act names how far its signer had read and its signer's last signed act", and "a note is signed".

#### Scenario: An accept signed before a rule

- **WHEN** a log holds an agent's proposal of a narrative that binds `boom` and `sluice`, and a person's signed accept of it, each of rule set 0, and `boom verify` runs
- **THEN** both entries count, and the narrative is `accepted`

#### Scenario: A proposal written under the rule

- **WHEN** an agent's proposal of a narrative that binds `boom` and `sluice`, of rule set 1, is committed to the store
- **THEN** it counts for nothing, and `boom log --json` says that a narrative binds one level

#### Scenario: A draft accepted before a newer draft superseded it

- **WHEN** `<v2>` amends the draft `<v1>`, and the log holds a person's signed accept of `<v1>` of rule set 0
- **THEN** the accept counts, `<v1>` is `accepted`, and `<v2>` is `proposed`

#### Scenario: A draft rejected before a newer draft superseded it

- **WHEN** `<v2>` amends the draft `<v1>`, and the log holds a person's signed reject of `<v1>` of rule set 0
- **THEN** the reject counts, and `<v1>` is `rejected`

#### Scenario: A superseded draft accepted or rejected under the rule

- **WHEN** `<v2>` amends the draft `<v1>`, and the log holds a person's signed accept of `<v1>` and a signed reject of `<v1>`, each of rule set 1
- **THEN** each counts for nothing and names `<v2>`, and `<v1>` stays `superseded`

#### Scenario: A signed accept of rule set 1 names no read

- **WHEN** the log holds a person's signed accept of rule set 1 that names neither `read_up_to` nor `signers_last_act`
- **THEN** the accept counts

#### Scenario: An unsigned note of rule set 1

- **WHEN** the log holds a person's note of rule set 1 with no signature
- **THEN** the note counts

### Requirement: The log is proved by a hash tree

The store's log SHALL be proved by the hash tree of Certificate Transparency: each event before the tables' stop a leaf, in the log's order, and each node the SHA-256 of the byte 1, its left and its right. The host's copy SHALL keep the tree in the transaction that stores each. No entry SHALL carry the hash of the entry before it (ledger-events, "An event names no place in the log"). `boom log --json` SHALL give each entry's `leaf`, with the format `boom-log/2`.

#### Scenario: The tree head given

- **WHEN** `boom verify --json` runs on a store of three entries
- **THEN** it gives the head at entry 3, the root of the tree over the three leaves that `boom log --json` gives

#### Scenario: The same events, the same head

- **WHEN** two stores hold the same events in the same order
- **THEN** `boom verify --json` gives the same head for both

### Requirement: A leaf is the hash of its event's place, name, writer and arguments

A leaf SHALL be the SHA-256 of the byte 0 and the JSON object, in the canonical form of RFC 8785, of `args`, the SHA-256 of the event's arguments in that form, `client` and `session`, the client id and the session id that LiveStore records with the event, `name`, `number` and `parent`, the number before it. Each hash SHALL be 64 lowercase hexadecimal characters.

#### Scenario: A leaf computed

- **WHEN** `boom log --json` gives an entry
- **THEN** its `leaf` is the SHA-256 of the byte 0 and that object, computed by a test from the entry's event, with no boom code

#### Scenario: An argument changed

- **WHEN** the arguments of an event change and nothing else of it
- **THEN** its leaf changes

#### Scenario: The claim's example

- **WHEN** boom computes the leaf of the event `v1.Example` at number 1, parent 0, client `c1` and session `s1`, with the arguments `{"b":2,"a":"x"}`
- **THEN** the leaf is `16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138`

### Requirement: Rule set 3 names images on a narrative alone

Rule set 3 SHALL bring one rule: "only a narrative's version names images". An entry of rule set 3 that proposes a version of another kind with images SHALL count for nothing. An entry of rule set 2 or earlier whose version names images SHALL count for nothing, since no version named images under those rule sets.

#### Scenario: A decision that names images

- **WHEN** another program commits to the store a proposal of a decision of rule set 3 whose version names an image that its event carries
- **THEN** the entry counts for nothing, and `boom log --json` says that only a narrative names images

#### Scenario: A narrative that names images under rule set 2

- **WHEN** another program commits to the store a proposal of a narrative of rule set 2 whose version names an image that its event carries
- **THEN** the entry counts for nothing, and `boom log --json` says that a version names images from rule set 3

#### Scenario: A narrative of rule set 2 with no images

- **WHEN** the log holds a proposal of a narrative of rule set 2 whose version names no image
- **THEN** the entry counts

### Requirement: Rule set 10 brings the entries of an intent

Boom SHALL count an entry of an intent, and a `proposed` entry whose claim names its intents, only from rule set 10. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that it comes with rule set 10.

#### Scenario: An intent's proposal of rule set 9

- **WHEN** another program commits an agent's `v6.IntentProposed` event of rule set 9
- **THEN** the entry counts for nothing, and `boom log --json` says that an entry of an intent comes with rule set 10

#### Scenario: A version that names its intents of rule set 9

- **WHEN** another program commits a `v5.Proposed` event of rule set 9 whose claim names an intent version that the log holds
- **THEN** the entry counts for nothing, and `boom log --json` says that a version names its intents from rule set 10

### Requirement: Each line of an intent's entry names the intent version

`boom log` SHALL give each entry of an intent on a line of its own: its number, its act, the intent version that it names as `<name>@<version>`, for an answer the answer and the versions that a split makes, and its actor, as a proposal's line names it. With `--json`, each such entry SHALL give that intent version as `target`, and in `targets`.

#### Scenario: An intent's proposal and its accept

- **WHEN** an agent proposes `checkout-in-under-a-minute` as entry 2, ada accepts it as entry 3, and `boom log` runs
- **THEN** line 2 starts with `2 intent_proposed checkout-in-under-a-minute@<version> by an agent`, and line 3 is `3 intent_answered checkout-in-under-a-minute@<version> accept by ada`

#### Scenario: A split's line

- **WHEN** ada splits `checkout-in-under-a-minute@<v>` into `card-checkout-in-under-a-minute@<a>` and `wallet-checkout-in-under-a-minute@<b>`, and `boom log` runs
- **THEN** the line of the split gives `intent_answered checkout-in-under-a-minute@<v> split into card-checkout-in-under-a-minute@<a>, wallet-checkout-in-under-a-minute@<b> by ada`

#### Scenario: An intent's entry as JSON

- **WHEN** `boom log --json` runs on that store
- **THEN** the accept gives `target` `checkout-in-under-a-minute@<version>`

### Requirement: A note carries no signature from rule set 11

Rule set 11 SHALL bring one rule: a person's note carries the person's name and no signature. Boom SHALL judge each note of an earlier rule set as before: a note of rule set 2 to 10 counts only with the person's signature.

#### Scenario: A log with notes of both forms

- **WHEN** a log holds ada's signed note of rule set 10 and ada's note of rule set 11 with no signature, and `boom verify` runs
- **THEN** both notes count, before the replay and after it

#### Scenario: A signed note of rule set 12

- **WHEN** a log holds ada's signed note of rule set 12
- **THEN** the entry counts for nothing, and `boom log --json` says that a note carries the person's name and no signature

#### Scenario: A note that boom writes

- **WHEN** ada writes a note with `boom note`
- **THEN** `boom log --json` gives the entry `rules` 15 and `signature` null, and its signed part holds neither `read_up_to` nor `signers_last_act`

### Requirement: Rule set 12 brings the relationship between two contexts

Boom SHALL count a `proposed` entry of the kind `relationship` only from rule set 12. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that a relationship comes with rule set 12. Boom SHALL judge each other entry of rule set 12 by the rules of rule set 11.

#### Scenario: A relationship of rule set 10

- **WHEN** another program commits a `v8.Proposed` event of the kind `relationship` of rule set 10
- **THEN** the entry counts for nothing, and `boom log --json` says that a relationship comes with rule set 12

### Requirement: Rule set 13 brings a term that binds a context

Boom SHALL count a `proposed` entry of a term that binds a context only from rule set 13. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that a term of a context comes with rule set 13. Boom SHALL judge each other entry of rule set 12 by the rules that it was written under.

#### Scenario: A term of a context of rule set 12

- **WHEN** another program commits a `v1.Proposed` event of rule set 12 that holds a term bound to a context
- **THEN** the entry counts for nothing, and `boom log --json` says that a term of a context comes with rule set 13

#### Scenario: A relationship of rule set 12

- **WHEN** a log holds a counted relationship of rule set 12, and this boom builds its tables again
- **THEN** the relationship is as it was

### Requirement: Rule set 14 brings the correlation id of a version

Boom SHALL count a `proposed` entry that names a `correlation` only from rule set 14. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that a correlation id comes with rule set 14. Boom SHALL judge each other entry of an earlier rule set by the rules that it was written under.

#### Scenario: A correlation id of rule set 13

- **WHEN** another program commits a `v8.Proposed` event of an invariant of rule set 13 that names a `correlation`
- **THEN** the entry counts for nothing, and `boom log --json` says that a correlation id comes with rule set 14

#### Scenario: A log written before the rule

- **WHEN** a log holds counted entries of rule sets 1 to 13, and this boom builds its tables again
- **THEN** each entry counts or not as it did, and each version is as it was

### Requirement: Rule set 15 brings the layout of an outline

Boom SHALL hold the body of an outline to the form of a layout only from rule set 15, and SHALL let an outline with a body hold no narrative only from it. Boom SHALL judge an outline of an earlier rule set by the rules that it was written under, whatever its body.

#### Scenario: An outline of rule set 13

- **WHEN** a log holds an outline of rule set 13 whose body is no TOML, and this boom builds its tables again
- **THEN** the outline counts as it did, and its book gives its narratives in its order, with no heading

#### Scenario: An outline of rule set 14 with no narrative

- **WHEN** another program commits an outline of rule set 14 with a body and no narrative
- **THEN** the entry counts for nothing, and `boom log --json` says that an outline holds one narrative at least

### Requirement: Rule set 16 brings a context's tiers

Boom SHALL count a `proposed` entry whose claim gives a testing tier or a planning tier only from rule set 16. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that a context gives its tiers from rule set 16. Boom SHALL judge each other entry of an earlier rule set as before.

#### Scenario: A tier of rule set 15

- **WHEN** another program commits a `v8.Proposed` event of rule set 15 of a context that gives a testing tier
- **THEN** the entry counts for nothing, and `boom log --json` says that a context gives its tiers from rule set 16

#### Scenario: A context of rule set 15

- **WHEN** a log holds a proposal of rule set 15 of a context that gives no tier
- **THEN** the entry counts

### Requirement: Rule set 16 brings the list of superseded claims

Rule set 16 SHALL bring three rules: a version names the claims that it supersedes in a list, each with a reason; an accept takes no version out of force that a narrative of it includes; and no version amends a claim that left force. An entry of rule set 16 with one superseded claim outside a list, and an entry of an earlier rule set with a list, SHALL each count for nothing. Boom SHALL judge each other entry of an earlier rule set as before.

#### Scenario: A list of rule set 15

- **WHEN** another program commits a `v8.Proposed` event of rule set 15 whose claim supersedes two accepted claims in a list
- **THEN** the entry counts for nothing, and `boom log --json` says that a list of superseded claims comes with rule set 16

#### Scenario: One claim outside a list of rule set 16

- **WHEN** another program commits a `v1.Proposed` event of rule set 16 whose `supersedes` is one object
- **THEN** the entry counts for nothing, and `boom log --json` says that rule set 16 names superseded claims in a list

#### Scenario: A narrative accepted under rule set 15

- **WHEN** a log holds a signed accept of rule set 15 that names a narrative and a version that supersedes a claim that the narrative includes
- **THEN** the accept counts, and the claim is `superseded`

#### Scenario: An amendment of rule set 15

- **WHEN** a log holds an agent's proposal of rule set 15 that amends a version of a claim that left force
- **THEN** the entry counts, and the version is `proposed`
