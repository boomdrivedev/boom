# intents Specification

## Purpose
An intent of a drive in boom's store: a record apart from the claims,
with its words in versions, the acts of a person and of an agent on it,
the rules of its state, and the commands that write it, list it with its
claims and give its acts after a reader's position.

## Requirements

### Requirement: An intent is a record of its own with versions

An intent SHALL be a record of boom's store apart from the claims, named for life by a kebab-case name of its own name space, so an intent and a claim MAY share a name. Each version SHALL hold its subject, one line, and MAY hold a body, a Markdown file that boom keeps by its fingerprint. Boom SHALL name a version by the first 12 hexadecimal characters of the SHA-256 of its name, base, subject, body's fingerprint and the version it was split from.

#### Scenario: A first version

- **WHEN** an agent runs `boom intent propose checkout-in-under-a-minute "Users complete checkout in under a minute." --body intent.md --provenance run-1`
- **THEN** boom exits 0, the store holds one `v6.IntentProposed` event, and its version is the fingerprint of its content, with its body kept by its fingerprint

#### Scenario: The same version twice

- **WHEN** the agent runs the same `boom intent propose` again
- **THEN** boom exits 0, gives the same version, and appends nothing

#### Scenario: A version that the log holds with other words

- **WHEN** the log holds a version of an intent, and an agent proposes other words of it whose fingerprint gives the same version
- **THEN** boom exits 2, says that the log holds that version with other words, naming its entry, and appends nothing

#### Scenario: A subject of two lines

- **WHEN** an agent proposes an intent whose subject holds a line break
- **THEN** boom exits 2, says that a subject is one line, and appends nothing

#### Scenario: A name that is not kebab case

- **WHEN** an agent proposes an intent named `Checkout_Fast`
- **THEN** boom exits 2, says that an intent's name is kebab case, and appends nothing

#### Scenario: An intent and a claim of one name

- **WHEN** the store holds the invariant `checkout-is-fast`, and an agent proposes the intent `checkout-is-fast`
- **THEN** boom exits 0, and `boom show checkout-is-fast` still gives the invariant

### Requirement: An agent's version waits for a person's answer

`boom intent propose` with `--provenance` SHALL write an agent's version with no signature. An agent's first version SHALL make an intent `proposed`, and each version of an agent SHALL wait for a person's answer, with the status `proposed`. Boom SHALL refuse `boom intent propose` with neither `--provenance` nor `--key`, saying that an agent's proposal names its provenance.

#### Scenario: An agent's first version

- **WHEN** an agent proposes the first version of `checkout-in-under-a-minute` with `--provenance run-1`
- **THEN** the intent is `proposed`, the version is `proposed`, and the entry names an agent with the provenance `run-1` and carries no signature

#### Scenario: No provenance

- **WHEN** `boom intent propose` runs with neither `--provenance` nor `--key`
- **THEN** boom exits 2, says that an agent's proposal names its provenance, and appends nothing

### Requirement: A person's own version is their accept

A person SHALL propose a version of an intent with `--key`, signed by their key. Their version SHALL take the status `accepted` at once and be the intent's words. Their first version SHALL make the intent `in_progress` at once, and their version of a `proposed` intent SHALL make it `in_progress`.

#### Scenario: A person opens an intent

- **WHEN** ada runs `boom intent propose orders-ship-in-a-day "Each order ships within a day." --key <ada's key>`
- **THEN** boom exits 0, the intent is `in_progress`, its words are that version, and the version is `accepted`

#### Scenario: A person sharpens an intent's words

- **WHEN** `orders-ship-in-a-day` is `in_progress`, and ada proposes a version that amends its words, signed with her key
- **THEN** the new version is `accepted` and is the intent's words, and the intent stays `in_progress`

### Requirement: A new version amends the intent's newest version

A version SHALL name with `--amends` the intent's newest version that is `accepted` or `proposed`. A version that waits SHALL take the status `superseded` once a new version amends it. Boom SHALL refuse, naming the newest version, a version that amends another one. It SHALL refuse a first version of a name that an intent holds, and a version of an intent that is `rejected` or `split`.

#### Scenario: A draft replaced by a newer draft

- **WHEN** an agent's version `<v1>` of a proposed intent waits, and an agent proposes `<v2>` that amends `<v1>`
- **THEN** `<v1>` is `superseded`, `<v2>` is `proposed`, and the intent stays `proposed`

#### Scenario: An amendment of an older version

- **WHEN** an intent's versions are `<v1>`, then `<v2>`, both `accepted`, and an agent proposes a version that amends `<v1>`
- **THEN** boom exits 2, names `<v2>` as the intent's newest version, and appends nothing

#### Scenario: A first version of a name that an intent holds

- **WHEN** the store holds the intent `checkout-in-under-a-minute`, and an agent proposes a first version of `checkout-in-under-a-minute`
- **THEN** boom exits 2, says that an intent holds the name, and appends nothing

#### Scenario: A new version of a rejected intent

- **WHEN** a person rejected `checkout-in-under-a-minute`, and an agent proposes a version that amends its version
- **THEN** boom exits 2, says that the intent is `rejected`, and appends nothing

### Requirement: A person answers a version that waits

A person SHALL answer a version of an intent that is `proposed` with an accept, a reject or a split. `boom intent accept` and `boom intent reject` SHALL each write a person's signed answer. An accept SHALL make the version `accepted` and the intent's words, and a `proposed` intent `in_progress`. A reject SHALL make the version `rejected`, and an intent with no `accepted` version `rejected`. Boom SHALL refuse an answer to a version that is not `proposed`, naming its status.

#### Scenario: An accept

- **WHEN** an agent's version of `checkout-in-under-a-minute` waits, and ada runs `boom intent accept checkout-in-under-a-minute@<version> --key <ada's key>`
- **THEN** boom exits 0, the version is `accepted` and the intent's words, the intent is `in_progress`, and the version's answer is `accept`

#### Scenario: A reject of a proposed intent

- **WHEN** an agent's first version of an intent waits, and ada runs `boom intent reject` on it with her key
- **THEN** the version and the intent are `rejected`, and the version's answer is `reject`

#### Scenario: A reject of new words

- **WHEN** `orders-ship-in-a-day` is `in_progress` with its words `<v1>`, an agent's version `<v2>` waits, and ada rejects `<v2>`
- **THEN** `<v2>` is `rejected`, the intent stays `in_progress`, and its words stay `<v1>`

#### Scenario: An answer to a version that does not wait

- **WHEN** ada runs `boom intent accept` on a version that is `accepted`, and she did not make that accept
- **THEN** boom exits 2, says that the version is `accepted` and waits on no answer, and appends nothing

### Requirement: A split replaces a proposed intent with two

`boom intent split <name>@<version> --into <name>=<subject> --into <name>=<subject>` SHALL write one signed answer of a person to the version that waits of a `proposed` intent. The version SHALL be `rejected` and the intent `split`. The answer SHALL make two `proposed` intents, each a first version with no body that names the answered version as the version it was split from. Any person SHALL answer each of the two.

#### Scenario: A split

- **WHEN** an agent's first version `<v>` of `checkout-in-under-a-minute` waits, and ada splits it into `card-checkout-in-under-a-minute` and `wallet-checkout-in-under-a-minute`
- **THEN** the store holds one `v7.IntentAnswered` event, `checkout-in-under-a-minute` is `split`, and the two new intents are `proposed`, each with a version that names `checkout-in-under-a-minute@<v>` as the version it was split from

#### Scenario: An accept by the person who split

- **WHEN** ada split an intent into two, and ada accepts the version of one of them
- **THEN** that intent is `in_progress`

### Requirement: Boom refuses a split it cannot make

Boom SHALL refuse a split of an intent that is not `proposed`, a split with `--into` given other than two times, two `--into` of one name, and an `--into` whose name an intent holds or whose subject is not one line. Each refusal SHALL say why and append nothing.

#### Scenario: A split of an intent in progress

- **WHEN** `orders-ship-in-a-day` is `in_progress`, an agent's version of it waits, and ada splits that version
- **THEN** boom exits 2, says that only a `proposed` intent is split, and appends nothing

#### Scenario: A split into one intent

- **WHEN** ada runs `boom intent split` with one `--into`
- **THEN** boom exits 2, says that a split makes two intents, and appends nothing

#### Scenario: A split into a name that an intent holds

- **WHEN** the store holds the intent `orders-ship-in-a-day`, and ada splits a proposed intent with `--into orders-ship-in-a-day=<subject>`
- **THEN** boom exits 2, says that an intent holds `orders-ship-in-a-day`, and appends nothing

### Requirement: A person marks an intent done, reopens it or cancels it

`boom intent done`, `boom intent reopen` and `boom intent cancel` SHALL each write a person's signed act on the intent's words. Mark done SHALL take an intent `in_progress` to `done`, reopen a `done` intent to `in_progress`, and cancel an intent `in_progress` to `canceled`. Boom SHALL refuse an act on an intent in another state, naming its state, and an act on a version that is not the intent's words, naming its words.

#### Scenario: Marked done, then reopened

- **WHEN** `orders-ship-in-a-day` is `in_progress` with its words `<v1>`, ada runs `boom intent done orders-ship-in-a-day@<v1>`, and then `boom intent reopen orders-ship-in-a-day@<v1>`
- **THEN** each exits 0, the intent is `done` after the first, and `in_progress` after the second

#### Scenario: Canceled

- **WHEN** `orders-ship-in-a-day` is `in_progress`, and ada runs `boom intent cancel orders-ship-in-a-day@<words>`
- **THEN** boom exits 0, and the intent is `canceled`

#### Scenario: A proposed intent marked done

- **WHEN** `checkout-in-under-a-minute` is `proposed`, and ada runs `boom intent done` on its version
- **THEN** boom exits 2, says that the intent is `proposed` and that only an intent in progress is marked done, and appends nothing

#### Scenario: A canceled intent reopened

- **WHEN** an intent is `canceled`, and ada runs `boom intent reopen` on its words
- **THEN** boom exits 2, says that the intent is `canceled` and that only a done intent is reopened, and appends nothing

#### Scenario: An act on words that are no longer the intent's

- **WHEN** the words of `orders-ship-in-a-day` are `<v2>`, and ada runs `boom intent done orders-ship-in-a-day@<v1>`
- **THEN** boom exits 2, names `<v2>` as the intent's words, and appends nothing

### Requirement: Only a person's act moves an intent

An intent's state SHALL change only by a counted act of a person: their own version, an accept, a reject, a split, mark done, reopen or cancel. An answer, a mark done, a reopen or a cancel with no signature, or by an agent, SHALL count for nothing. An agent's version SHALL leave the intent's state as it was.

#### Scenario: An agent's version of a done intent

- **WHEN** `orders-ship-in-a-day` is `done`, and an agent proposes a version that amends its words
- **THEN** the intent stays `done`, its words stay, and the new version is `proposed`

#### Scenario: An answer with no signature

- **WHEN** another program commits a `v7.IntentAnswered` event that says `accept`, whose actor is an agent and whose signature is null
- **THEN** the entry counts for nothing, `boom log --json` says that only a person answers an intent, and the intent stays `proposed`

### Requirement: An intent's state changes no claim

No act on an intent SHALL change the status of a claim's version. A claim of an intent that is `done` or `canceled` SHALL bind as it did, and each read SHALL give it as before (`an-intent-is-proposed-in-progress-done-or-canceled`).

#### Scenario: A rule of a done intent

- **WHEN** `each-order-ships-in-a-day` is accepted and names the intent `orders-ship-in-a-day`, and a person marks that intent done
- **THEN** the claim stays `accepted`, and `boom query` and `boom rules` give it as before

### Requirement: A person reads the words that they sign

Before a person's key signs an act on an intent, boom SHALL tell the person the act, the intent's name and version, the version's subject and its body, and, for a split, the name, the version and the subject of each intent that it makes. Boom SHALL give each control character, and each character that hides words or turns their order, as its escape, such as `\u{1b}`.

#### Scenario: The words of an accept

- **WHEN** an agent's version of an intent waits whose subject holds an escape character, with a body, and ada runs `boom intent accept` on it
- **THEN** before her key signs, boom gives the subject with `\u{1b}` in the place of the character, and each line of the body

#### Scenario: The words of a split

- **WHEN** ada splits an intent's version into two
- **THEN** before her key signs, boom gives the version's subject and the name, the version and the subject of each of the two

### Requirement: A move of an intent is of the life that its person had read

Boom SHALL refuse to write a mark done, a reopen or a cancel of an intent that another person moved after the entry that the act names as `read_up_to`, as where the other person moves it while the key waits. The refusal SHALL name the other person and their entry.

#### Scenario: A reopen of an intent that another person moved

- **WHEN** ada's reopen names entry 4 as the last that she had read, and bo reopened the intent in entry 5 and marked it done in entry 6
- **THEN** boom refuses it, naming bo and entry 6, and appends nothing

### Requirement: An act on an intent repeated adds nothing

Where a person runs again an act on an intent that the log holds from them, with the same intent version and the same answer, and, for a split, the same two intents with the same subjects, boom SHALL add nothing to the log, exit 0, and give the same answer as the first time.

#### Scenario: A mark done repeated

- **WHEN** ada marks `orders-ship-in-a-day` done, and then runs the same `boom intent done` again
- **THEN** the second run exits 0, gives the intent as `done`, and the log holds one `intent_marked_done` entry for it

### Requirement: An act on an intent is answered with its state

Each command that writes an intent's version or an act on one SHALL answer, with `--json`, one JSON object whose format is `boom-intent-act/1`: `act`, `entry`, `intent`, `version`, `status`, the version's status, `state`, the intent's state after the act, and `accept`, the command with which a person accepts a version that waits, or null.

#### Scenario: An agent's version answered as JSON

- **WHEN** an agent runs `boom intent propose checkout-in-under-a-minute "<subject>" --provenance run-1 --json`
- **THEN** the answer's format is `boom-intent-act/1`, `status` is `proposed`, `state` is `proposed`, and `accept` is `boom intent accept checkout-in-under-a-minute@<version> --key <key>`

#### Scenario: An accept answered as JSON

- **WHEN** ada accepts that version with `--json`
- **THEN** the answer's `act` is `intent_answered`, `status` is `accepted`, `state` is `in_progress`, and `accept` is null

### Requirement: boom intents lists the intents with their state and claims

`boom intents` SHALL list each intent apart from the claims, in the order of its first version, each with its state, its words, the version that waits and its claims: each claim version that names a version of it, with its kind, its status and the intent version it names. `--state` SHALL keep only the intents in the states it names. With `--json`, the format SHALL be `boom-intents/1`, with `stopped`. It SHALL append nothing.

#### Scenario: Two intents and a claim

- **WHEN** `orders-ship-in-a-day` is `in_progress`, an agent proposed `checkout-in-under-a-minute`, an invariant names `orders-ship-in-a-day@<v1>`, and `boom intents --json` runs
- **THEN** boom exits 0, and `intents` gives `orders-ship-in-a-day` with `state` `in_progress`, its words and the invariant's version under `claims`, then `checkout-in-under-a-minute` with `state` `proposed`, no words and its version under `waiting`

#### Scenario: The intents of one state

- **WHEN** `boom intents --state in_progress --json` runs on that store
- **THEN** `intents` gives `orders-ship-in-a-day` alone

#### Scenario: A store with no intent

- **WHEN** `boom intents --json` runs on a store that holds no intent
- **THEN** boom exits 0, and `intents` is empty

### Requirement: boom intent show gives one intent

`boom intent show <name>` SHALL give the intent's state, each of its versions with its base, subject, body, the version it was split from, proposer, entry, status and answer, each act on it with its entry, act, person, version and answer, and its claims as `boom intents` gives them. With `--json`, the format SHALL be `boom-intent/1`, with `stopped`. Boom SHALL refuse a name that no intent holds.

#### Scenario: An intent shown

- **WHEN** an agent proposed `checkout-in-under-a-minute` with a body, ada accepted it, and `boom intent show checkout-in-under-a-minute --json` runs
- **THEN** boom exits 0, the format is `boom-intent/1`, `state` is `in_progress`, `versions` gives the version with its body's text, `accepted` and the answer `accept`, and `acts` gives the proposal, then ada's accept

#### Scenario: A name that no intent holds

- **WHEN** `boom intent show no-such-intent` runs
- **THEN** boom exits 2, says that no intent holds the name, and appends nothing

### Requirement: boom intent acts gives the acts after a reader's position

`boom intent acts --after <entry>` SHALL give each counted entry of an intent after that entry, the oldest first, each with its number, its act, its person or its agent's provenance, its time, the intent version that it names, and its answer and the versions a split makes, and `head`, the number of the last settled entry that the tables hold, which the reader saves as its position. `--after` SHALL default to 0. With `--json`, the format SHALL be `boom-intent-acts/1`. It SHALL append nothing.

#### Scenario: The acts after a position

- **WHEN** an agent's proposal is entry 4, ada's accept is entry 6, ada's mark done is entry 9, the log ends at entry 10, and `boom intent acts --after 6 --json` runs
- **THEN** boom exits 0, `acts` gives the mark done of entry 9 alone, `head` is 10, and the log is as it was

#### Scenario: A reader at the head

- **WHEN** `boom intent acts --after 10 --json` runs, and the log ends at entry 10
- **THEN** boom exits 0, `acts` is empty, and `head` is 10

#### Scenario: An act that counts for nothing

- **WHEN** an intent's entry after the position counts for nothing, and `boom intent acts --after <position> --json` runs
- **THEN** `acts` does not give it

### Requirement: boom intent acts refuses a position it cannot read

Boom SHALL refuse `boom intent acts`, and append nothing, where `--after` is not a whole number, or is after the last entry that the tables hold.

#### Scenario: A position that is not a number

- **WHEN** `boom intent acts --after six` runs
- **THEN** boom exits 2, and says that `--after` is the number of an entry

#### Scenario: A position after the log

- **WHEN** `boom intent acts --after 40 --json` runs, and the log ends at entry 10
- **THEN** boom exits 2, and says that the log ends at entry 10

#### Scenario: A position after the tables of a stopped store

- **WHEN** a log of four events stopped at entry 3, and `boom intent acts --after 3` runs
- **THEN** boom exits 2, and says that the tables end at entry 2, and not that the log ends there
