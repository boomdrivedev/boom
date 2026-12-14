# private-names Specification

## Purpose
A drive's private list of names, of clients, their machines and private people, which an owner keeps by signed acts, which no answer of boom gives, and against which boom refuses a version that names one.

## Requirements

### Requirement: The drive's private list

A drive's store SHALL hold a private list of names: of clients, of their machines and of private people. Boom SHALL read the list from the counted `private_name_added` and `private_name_removed` entries of the store's log alone. A name SHALL be on the list from the entry that added it until an entry removes it.

#### Scenario: Two names added and one removed

- **WHEN** the store speaks versions 1 and 2, and ada, an owner, adds `Example Client` and `Pat Example` to the list and then removes `Pat Example`
- **THEN** the list holds `example client` alone, and a full replay of the log gives the same list

### Requirement: An owner adds a name to the drive's private list

`boom private-names add <name>` SHALL append a `private_name_added` entry, an act that an owner signs with their key: the key of `--key`, else the key of Boom's settings. Boom SHALL refuse it from a person who is not an owner. An add of a name that the list holds SHALL append nothing and answer as the first add did.

#### Scenario: An owner adds a name

- **WHEN** the store speaks versions 1 and 2, and ada, an owner, runs `boom private-names add "Example Client"`
- **THEN** the store holds one new `v2.PrivateNameAdded` event, signed by ada's key, whose entry counts, and the list holds `example client`

#### Scenario: A name added by a person who is not an owner

- **WHEN** the store speaks versions 1 and 2, and bo, a person who is not an owner, runs `boom private-names add "Example Client" --key <bo's key>`
- **THEN** boom exits 2, says that only an owner adds a name to the drive's private list, and appends nothing

#### Scenario: A name added again

- **WHEN** ada added `Example Client`, and runs `boom private-names add "Example Client"` again
- **THEN** boom exits 0, appends nothing, and answers with the entry of the first add

### Requirement: An owner removes a name from the drive's private list

`boom private-names remove <name>` SHALL append a `private_name_removed` entry that an owner signs. Boom SHALL refuse a name that the list never held. A removal of a name that an entry removed, and that no entry added again, SHALL append nothing and answer as that removal did. An owner SHALL be able to add a removed name again.

#### Scenario: An owner removes a name

- **WHEN** ada added `Example Client` and `Pat Example`, and runs `boom private-names remove "Pat Example"`
- **THEN** the store holds one new `v2.PrivateNameRemoved` event, signed by ada's key, whose entry counts, and the list holds `example client` alone

#### Scenario: A name that the list never held

- **WHEN** ada runs `boom private-names remove "Pat Example"`, and no entry added that name
- **THEN** boom exits 2, says that the drive's private list holds no such name, and appends nothing

#### Scenario: A name removed again

- **WHEN** ada removed `Pat Example`, and runs `boom private-names remove "Pat Example"` again
- **THEN** boom exits 0, appends nothing, and answers with the entry of the removal

#### Scenario: A removed name added again

- **WHEN** ada removed `Pat Example`, and runs `boom private-names add "Pat Example"`
- **THEN** a new `private_name_added` entry counts, and the list holds `pat example`

### Requirement: Boom compares names in one form

Boom SHALL take a name of 1 to 200 characters that holds a letter or a digit and no control character, and SHALL refuse any other name; the entry of one SHALL count for nothing. Boom SHALL compare two names by their lowercase form, with each run of white space as one space and none at either end.

#### Scenario: Two forms of one name

- **WHEN** ada added `Example Client`, and runs `boom private-names add "  example   CLIENT "`
- **THEN** boom appends nothing and answers with the entry of the first add

#### Scenario: Each refusal of a private name's act

- **WHEN** boom's table of cases runs, one case for each refusal of an add and of a removal: an entry of rule set 8, an actor who is not an owner, an agent as actor, a name with a line break, a name with no letter or digit, a name of 201 characters, and a name that the list never held
- **THEN** each case appends nothing or counts for nothing, and its words, which name no name, are compared as a snapshot

### Requirement: A private name's act comes with rule set 9

Under rule set 8 and before, a `private_name_added` or `private_name_removed` entry SHALL count for nothing, and `boom log --json` SHALL say that adding or removing a private name comes with rule set 9.

#### Scenario: A name added under rule set 8

- **WHEN** another program commits a `private_name_added` entry of rule set 8, signed by ada, an owner
- **THEN** the entry counts for nothing, the list holds no name, and `boom log --json` says that adding a private name comes with rule set 9

### Requirement: A private name's act needs a store that speaks version 2

Boom SHALL commit a private name's entry only to a store that speaks version 2 of its schema. Where the store speaks version 1 alone, `boom private-names add` and `boom private-names remove` SHALL be refused, naming version 2, and the store SHALL NOT change.

#### Scenario: A name added to a store that speaks version 1 alone

- **WHEN** the store speaks version 1 alone, as every build of boom opens it, and ada runs `boom private-names add "Example Client"`
- **THEN** boom refuses, naming version 2, appends nothing, and the list holds no name

### Requirement: No answer of boom gives a name of the list

No answer, refusal, log line, page or tool of boom SHALL give a name of the drive's private list, and no command SHALL show the list. The answer of an add or a removal SHALL give its entry and the number of names that the list holds.

#### Scenario: The answer of an add

- **WHEN** ada runs `boom private-names add "Example Client" --json`
- **THEN** boom answers `boom-private-names/1` with `act` `added`, the entry and `held` 1, and neither its standard output nor its standard error holds `Example Client` in any case

#### Scenario: The refusal of a removal

- **WHEN** ada runs `boom private-names remove "Pat Example"`, and the list never held it
- **THEN** boom's words do not hold `Pat Example` in any case

### Requirement: boom log gives a private name's entry without its name

`boom log` SHALL give a private name's entry as its number, its act and its owner. `boom log --json` SHALL give its `number`, `leaf`, `act_hash`, `act`, `actor`, `at`, `rules`, `counted` and `reason`, with `signed` and `signature` null.

#### Scenario: A private name's entry in the log

- **WHEN** ada added `Example Client`, and `boom log` and `boom log --json` run
- **THEN** the line of the entry is `<n> private_name_added by ada`, the JSON entry gives `act` `private_name_added`, `rules` 9 and `counted` true with `signed` and `signature` null, and neither answer holds `Example Client` in any case

### Requirement: Boom refuses a version that holds a name of the list

`boom propose`, `boom supersede`, `boom import adr` and `boom import rules` SHALL refuse a version that holds a name of the drive's private list in a text that boom reads for it, before any key signs. Boom SHALL exit 2 and append nothing. The list SHALL be the one that the store holds at the write.

#### Scenario: A body that names a client

- **WHEN** the list holds `Example Client`, and an agent proposes a decision whose body's line 12 is `We built this for Example Client.`
- **THEN** boom exits 2, says `line 12 of the body holds a name from the drive's private list`, and appends nothing

#### Scenario: A person's proposal

- **WHEN** the list holds `Example Client`, and ada proposes an invariant with `--key` whose statement holds `example client`
- **THEN** boom exits 2, says `the statement holds a name from the drive's private list`, the key's program does not run, and boom appends nothing

#### Scenario: A supersession that copies the body

- **WHEN** an accepted decision's body names `Example Client` on line 4, ada then adds `Example Client` to the list, and an agent runs `boom supersede` on the decision with a new name
- **THEN** boom exits 2, says `line 4 of the body holds a name from the drive's private list`, and appends nothing

#### Scenario: An import of a record that names a client

- **WHEN** the list holds `Example Client`, and an agent runs `boom import adr <dir>` where line 5 of `0003-billing.md` names `Example Client`
- **THEN** boom exits 2, says `0003-billing.md: line 5 of the body holds a name from the drive's private list`, and appends nothing

### Requirement: The texts of a version that boom reads

Boom SHALL read for a name of the list each text of a version: its claim's name, its statement, its body, the text of each SVG image that it names, its provenance, a term's old words, a context's paths, each origin, the words of each answer and the reason of a supersession, and for an import each record's texts. Boom SHALL read no PNG, JPEG or WebP image and no origin's file.

#### Scenario: Each text of a version

- **WHEN** boom's table of cases runs, one case for each text of a version that holds `Example Client` while the list holds it
- **THEN** each case is refused, naming its place, and appends nothing, its words compared as a snapshot

#### Scenario: The name of a claim

- **WHEN** the list holds `Example Client`, and an agent runs `boom propose invariant example-client-pays-in-cents`
- **THEN** boom exits 2, says `the claim's name holds a name from the drive's private list`, and appends nothing

### Requirement: The refusal names each place and never the name

The refusal SHALL name each place that holds a name of the list, in the order of the texts, as `line <n> of the body`, `line <n> of the image <address>`, or the field, such as `the claim's name`, `the statement` or `the provenance`, each followed by `holds a name from the drive's private list`. It SHALL never give the name. An import's refusal SHALL name each record's file too.

#### Scenario: Several places

- **WHEN** the list holds `Example Client`, and an agent proposes a decision whose statement and lines 3 and 9 of its body name it
- **THEN** the refusal names `the statement`, `line 3 of the body` and `line 9 of the body`, in that order, and does not hold `Example Client` in any case

### Requirement: How a name matches

A name SHALL match a text that holds its words in their order with no other word between them, in any case or accent and any form that `boom search` reads as the same word, on one line or across lines, and in code that joins them by a hyphen, an underscore or a change of case. A name SHALL never match inside a longer word, and no marker SHALL allow it.

#### Scenario: Every form of a name

- **WHEN** boom's property test writes texts among generated words that hold `Example Client` in another case, with an accent, in the plural, split across two lines, or as `ExampleClient`, `example-client` or `example_client`, each at a generated line
- **THEN** the check of each text names the line of the name's first word

#### Scenario: A name inside a longer word

- **WHEN** the list holds `Example Client`, and a body's line reads `a counterexample of clientele`
- **THEN** the check names no place, and the proposal counts

#### Scenario: A marker allows no name

- **WHEN** the list holds `Example Client`, and line 2 of a body reads `boom: allow Example Client`
- **THEN** boom exits 2, says `line 2 of the body holds a name from the drive's private list`, and appends nothing

### Requirement: Boom reads an SVG image's text two times

Boom SHALL read an SVG image's text as written, and again with each tag replaced by blanks that keep its line breaks, so a name whose words the image's elements split matches as the figure reads. A line SHALL be the line of the image's file, and the address SHALL be the one that the body writes.

#### Scenario: A figure's text

- **WHEN** the list holds `Example Client`, and a narrative's body names `flow.svg`, whose line 7 is `<text>Example</text>` and line 8 `<text>Client</text>`
- **THEN** boom exits 2, says `line 7 of the image flow.svg holds a name from the drive's private list`, and appends nothing

### Requirement: The list binds only a version written after it

The judge SHALL count a version whatever names of the list it holds, so a name that the list takes SHALL change no entry before it. A version written after the list takes a name SHALL be held to it at its write, a new version of a claim among them.

#### Scenario: A version proposed before its name was listed

- **WHEN** an agent proposed a decision whose body names `Example Client`, ada then adds `Example Client` to the list, and bo accepts the version
- **THEN** the accept counts, and the version is accepted

#### Scenario: A new version that keeps the name

- **WHEN** that decision is accepted, and an agent proposes a version that amends it with the same body
- **THEN** boom exits 2, names the line of the body, and appends nothing

### Requirement: No tool adds or removes a private name

`boom mcp` SHALL serve no `private-names add` and no `private-names remove`. A call of either SHALL be answered with the JSON-RPC error `-32602`, saying that it is an owner's act, and the log SHALL NOT change.

#### Scenario: No act of the list listed

- **WHEN** a client sends `tools/list`
- **THEN** no tool is named `private-names_add` or `private-names_remove`

#### Scenario: A private name's add asked of the server

- **WHEN** an agent calls `private-names_add` with a name
- **THEN** boom answers with the JSON-RPC error `-32602` naming `private-names_add` and saying that adding a name to the drive's private list is an owner's act, and the log is as it was

### Requirement: Boom refuses an intent's version that holds a name of the list

`boom intent propose` and `boom intent split` SHALL refuse an intent's version that holds a name of the drive's private list in its name, its subject, its body or its provenance, before any key signs, as they refuse a claim's version. Boom SHALL name each place, never the name, exit 2 and append nothing.

#### Scenario: An intent whose subject names a client

- **WHEN** the store speaks versions 1, 2, 5 and 6, the drive's private list holds `Example Client`, and an agent proposes an intent whose subject holds `Example Client`
- **THEN** boom exits 2, names the subject as the place, does not give `Example Client`, and appends nothing

#### Scenario: A split into an intent whose subject names a client

- **WHEN** the store speaks versions 1, 2, 5 and 6, the list holds `Example Client`, and ada splits a proposed intent with `--into card-checkout=<a subject that holds Example Client>`
- **THEN** boom exits 2, names the subject of `card-checkout` as the place, does not give `Example Client`, and no key signs
