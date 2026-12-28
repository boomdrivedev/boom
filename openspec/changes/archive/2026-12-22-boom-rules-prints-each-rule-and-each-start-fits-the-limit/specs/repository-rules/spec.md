# Spec Delta

## ADDED Requirements

### Requirement: boom rules prints the rules of a repository

`boom rules` SHALL print each accepted invariant and each accepted term that binds the whole system or the repository, and each accepted invariant that binds a context of the repository. It SHALL find the repository as `boom query` finds it. A rule SHALL be one line, `<name>: <statement>`, whole. The text SHALL hold no body, no version of a rule, no narrative and no outline. The delivery at session start SHALL NOT change it. `boom rules` SHALL append nothing.

#### Scenario: The rules of a repository

- **WHEN** an invariant with a body is accepted for the whole system, the invariant `the-queue-lands-one-at-a-time` and the term `run-log` are accepted for `sluice`, an invariant is accepted for `flume`, and `boom rules` runs in a worktree of `sluice`
- **THEN** boom exits 0 with nothing on standard error. The text gives the first three, each as `<name>: <statement>` on one line, with no version and no line of the body, and does not give the invariant of `flume`

#### Scenario: Another repository named

- **WHEN** `boom rules --repository flume` runs in that worktree
- **THEN** the text gives the invariant of `flume`, and not the two rules of `sluice`

#### Scenario: A version that waits

- **WHEN** an agent proposes an amendment of `the-queue-lands-one-at-a-time` and a new invariant for `sluice`, and `boom rules` runs
- **THEN** the text gives the accepted words of the first, and does not give the second

#### Scenario: A narrative and an outline

- **WHEN** a narrative of `sluice` and an outline that holds it are accepted, and `boom rules` runs
- **THEN** no line of the text names either

#### Scenario: Delivery off

- **WHEN** the delivery of `sluice` at session start is off, and `boom rules` runs in a worktree of `sluice`
- **THEN** it prints the same bytes as with the delivery on

#### Scenario: More rules than a harness shows

- **WHEN** 200 invariants of 150 characters are accepted for `sluice`, and `boom rules` runs
- **THEN** the text gives each of the 200, whole

### Requirement: boom rules opens with three fixed lines

The text of `boom rules` SHALL open with three lines that are alike in every repository. They SHALL say what the text is, that the reader holds the rules from now on, and how to read one rule whole.

#### Scenario: The first lines

- **WHEN** `boom rules` runs for `sluice`, and then for `flume`
- **THEN** each text opens with these lines, and an empty line follows them:
  - ``These are the accepted rules that bind work in this repository. You hold them all from here on.``
  - ``A line is a rule's name and what it says. Before you rely on a rule or cite it, read it whole with `boom show <name>`: it gives the version, what breaks the rule and what does not.``
  - ``A rule that you break or leave out is named, with why.``

### Requirement: The order of the text of boom rules

After its first lines, `boom rules` SHALL print, in this order:

1. the rules of the whole system
2. a line with the repository, its number of rules and the newest entry that changed what the text holds, then those rules
3. each context of the repository, with the invariants that bind it
4. each decision, then each assumption, by its name alone

Rules SHALL come as invariants, then terms, each kind by name. A rule of the repository SHALL NOT come again under a context.

#### Scenario: The whole order

- **WHEN** `boom rules` runs for `sluice`, which has rules of the whole system and its own, the context `sluice-host` with one invariant, a decision of the repository, a decision that binds only `sluice-host`, and an assumption
- **THEN** the text gives `The rules of the whole system:` and its rules, `The rules of sluice, 2, as of entry <number> of the log:` and its 2 rules, `The rules of the context sluice-host:` and its invariant, `The decisions, by name:` and both names with no statement, and `The assumptions, by name:` and its name

#### Scenario: Nothing of the repository before the rules of the whole system

- **WHEN** `boom rules` runs for `sluice` and for `flume`, and neither has a term of its own for a word of the whole system
- **THEN** the two texts are the same bytes up to the line that names the repository

#### Scenario: A term of the repository in place of the whole system's

- **WHEN** the term `link` is accepted for the whole system and, with another meaning, for `sluice`, and `boom rules` runs for `sluice`
- **THEN** the text gives `link` one time, with the meaning of `sluice`, among the rules of `sluice`

#### Scenario: An invariant of the repository and a context

- **WHEN** an invariant is accepted that binds `sluice` and `sluice-host`
- **THEN** the text gives it one time, among the rules of `sluice`

#### Scenario: A context with no invariant

- **WHEN** the context `sluice-site` is accepted, and no invariant binds it
- **THEN** the text gives `The context sluice-site has no rule of its own.`

#### Scenario: No decision and no assumption

- **WHEN** no decision and no assumption is accepted for the whole system, `sluice` or a context of it
- **THEN** the text gives no line for either kind

### Requirement: The text of boom rules changes only with its claims

`boom rules` SHALL print the same bytes until a claim that it gives changes, or a claim comes into the text or leaves it. The entry that the text names SHALL be the newest one that put a version of such a claim in force or took one out of force, and never the last entry of the log as such.

#### Scenario: Entries that change nothing of the text

- **WHEN** `boom rules` runs for `sluice`, then an agent proposes a version for `sluice`, a person writes a note, and a person accepts an invariant of `flume`, and `boom rules` runs again
- **THEN** both runs print the same bytes

#### Scenario: A rule amended

- **WHEN** a person accepts an amendment of an invariant of `sluice`
- **THEN** the text gives the new words, and names the entry of that accept

#### Scenario: A rule taken out of force

- **WHEN** a person accepts a version of `flume` that supersedes an invariant of `sluice`
- **THEN** the text for `sluice` does not give the invariant, counts one rule fewer, and names the entry of that accept

#### Scenario: A rule that moves to another repository

- **WHEN** a person accepts an amendment that binds an invariant of `sluice` to `flume` alone
- **THEN** the text for `sluice` does not give the invariant, and names the entry of that accept

#### Scenario: The tables built again

- **WHEN** `boom rules` runs two times, and the views are dropped between the two runs
- **THEN** both runs print the same bytes, and the log does not change

### Requirement: boom rules gives the whole text or none

`boom rules` SHALL exit 0 only with the whole text. Where it finds no repository, or the launcher names one that the store does not register, it SHALL exit 2. Where it cannot read the store, it SHALL exit 3. In each case, it SHALL print nothing on standard output, and say why on standard error.

#### Scenario: No repository

- **WHEN** `boom rules` runs with no `--repository` and no `BOOM_REPOSITORY`, in a repository whose remotes match no registered remote
- **THEN** it exits 2, standard output is empty, and standard error says to name the repository with `--repository` or to register its remote with `boom repo add`

#### Scenario: A store that cannot be read

- **WHEN** the tables of the drive's store are not a database, and `boom rules` runs
- **THEN** it exits 3, standard output is empty, and standard error names the store

### Requirement: The rules answered as JSON

With `--json`, `boom rules` SHALL answer `boom-rules/1` with what the text holds: `repository`, `entry`, `system`, `rules`, `contexts`, `decisions` and `assumptions`, in the order of the text. A rule SHALL have its `name`, its `kind` and its `statement`. A context SHALL have its `name` and its `rules`. `decisions` and `assumptions` SHALL hold names.

#### Scenario: Answered as JSON

- **WHEN** `boom rules --repository sluice --json` runs where the invariant `the-queue-lands-one-at-a-time` is accepted for `sluice`, and an invariant is accepted for its context `sluice-host`
- **THEN** boom prints one object with `format` `boom-rules/1` and `repository` `sluice`. `rules` holds the first with its statement, `contexts` holds `sluice-host` with the second, and `entry` is the number that the text names
