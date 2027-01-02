# session-context Specification

## Purpose
What boom gives the session of an agent, and when. At session start,
and again after a compaction, the agent gets how to read the rules of
its repository, in a text within the limit of its harness. Before its
first edit of a file in a context, it gets the rules of
that context with their details. Each hook shows the person one line.
Boom keeps the record of a session outside each repository and outside
the store
(`session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit`,
`a-session-that-compacts-gets-the-repositorys-rules-again`,
`the-first-edit-in-a-context-gives-its-rules`,
`a-rules-details-come-on-demand-and-at-the-edit`,
`each-hook-shows-the-person-one-line`).

## Requirements

### Requirement: boom hook answers an event of Claude Code

`boom hook session-start` and `boom hook pre-tool-use` SHALL each read one event of Claude Code as JSON on standard input. Each SHALL write one JSON object of the hook output of Claude Code on standard output, or nothing. Each SHALL take `--store`. Each SHALL refuse `--json`. Each SHALL read the store as `boom terms check` reads it, and SHALL commit nothing to the store.

#### Scenario: The store does not change

- **WHEN** `boom hook session-start` and `boom hook pre-tool-use` run on a store whose tables are of an older shape
- **THEN** each answers from the store's tables, built again from the log, and the store's log holds the same events after each run

#### Scenario: JSON refused

- **WHEN** `boom hook session-start --json` runs
- **THEN** boom exits 2, and says that a hook always answers in the JSON of Claude Code

### Requirement: Session start answers for the repository of the session

`boom hook session-start` SHALL find the repository of the session as `boom query --if-declared` finds it, with the `cwd` of the event as the working folder. It SHALL count the claims that `boom query` gives for that repository, less each narrative and each outline. It SHALL count the rules that `boom rules` lists for that repository, each one time, with those of its contexts. It SHALL give its text in `hookSpecificOutput.additionalContext`.

#### Scenario: A claim bound to a context only

- **WHEN** an invariant is accepted bound only to the context `sluice-host`, which is accepted with a glob in `sluice`
- **THEN** the text counts the invariant among the rules of the contexts of `sluice`, and names `sluice-host` among the contexts

### Requirement: Each hook shows the person one line

Session start, and each hook that gives claims, SHALL give `systemMessage` of one line. At session start, it SHALL be `Boom: <count> claims for <repository>, at entry <number>`. At the edit, it SHALL be `Boom: <n> rules for <context>`, with the count of its decisions and assumptions, if any. Where the tables stopped, either line SHALL end by saying so. Where session start cannot read the store, it SHALL be `Boom: no claims given: <cause>`. Any other hook that gives no claim SHALL give none.

#### Scenario: The line at session start

- **WHEN** a session starts in a worktree of `sluice`, where 39 claims stand at entry 221
- **THEN** `systemMessage` is `Boom: 39 claims for sluice, at entry 221`

#### Scenario: The line at the edit

- **WHEN** the first edit of a file in the context `sluice-host` gets 4 rules and 1 decision
- **THEN** `systemMessage` is `Boom: 4 rules and 1 decision for sluice-host`

#### Scenario: The line where session start cannot read the store

- **WHEN** a process that answers no read holds the drive's store for longer than the wait, and a session starts
- **THEN** `systemMessage` is one line that starts `Boom: no claims given:` and names the store

### Requirement: The edit finds the contexts of its file

For a `Write`, an `Edit` or a `MultiEdit`, `boom hook pre-tool-use` SHALL find the repository of `tool_input.file_path` as `boom terms check` finds the repository of a file. It SHALL find the path of the file from the root of its worktree. It SHALL find the contexts of that path with the function that `boom query --path` uses. For any other tool, it SHALL exit 0 with both streams empty.

#### Scenario: Another tool

- **WHEN** the event is a `Bash` call
- **THEN** the hook exits 0, and both streams are empty

### Requirement: The rules of a context come before the first edit in it

A context of the file is new when the session's record does not hold it and an accepted claim binds it or an accepted relationship names it. For each, the hook SHALL stop the edit with `permissionDecision` `deny`. The reason SHALL give the context, the line of each accepted relationship of it, each of its rules with its body as `boom show` gives it, and its decisions and assumptions by name. It SHALL tell the agent to make the edit again. The hook SHALL put each such context into the record.

#### Scenario: The first edit in a context

- **WHEN** a session edits `crates/sluice/src/host_process/forge.rs` of `sluice` for the first time, and the accepted context `sluice-host` has the glob `sluice:crates/sluice/src/host_process/**` and 4 rules
- **THEN** the hook stops the edit. The reason gives the 4 rules, each with its statement and its body, and tells the agent to make the edit again

#### Scenario: The edit made again

- **WHEN** the agent then makes the same edit again
- **THEN** the hook exits 0 with nothing on standard output

#### Scenario: Another file of the same context

- **WHEN** the session then edits `crates/sluice/src/host_process/runs.rs`
- **THEN** the hook exits 0 with nothing on standard output

#### Scenario: A file in no context

- **WHEN** a session edits `README.md` of `sluice`, and no accepted context has a glob that matches it
- **THEN** the hook exits 0 with nothing on standard output

#### Scenario: A context with no claim

- **WHEN** a session edits a file in the accepted context `sluice-site`, no accepted claim binds `sluice-site`, and no accepted relationship names it
- **THEN** the hook exits 0 with nothing on standard output, and the record of the session does not hold `sluice-site`

#### Scenario: A file in two contexts

- **WHEN** a file falls in `sluice-host` and `sluice-reader`, and the record of the session holds `sluice-host`
- **THEN** the reason gives the rules of `sluice-reader` only

#### Scenario: A context with a relationship and a rule

- **WHEN** a session edits a file of `checkout` for the first time, one rule binds `checkout`, and an accepted relationship puts `catalog` upstream of it
- **THEN** the reason gives the relationship's name, version and line, and then the rule with its body

#### Scenario: A context with a relationship alone

- **WHEN** a session edits a file of `checkout` for the first time, no accepted claim binds `checkout`, and an accepted relationship names it
- **THEN** the hook stops the edit, the reason gives the relationship's line, and the record of the session holds `checkout`

#### Scenario: Two relationships of the same two contexts

- **WHEN** a session edits a file of `checkout` for the first time, and two accepted relationships join `catalog` and `checkout`, each with a term
- **THEN** the reason gives one line for each, by name

#### Scenario: A relationship that waits

- **WHEN** a session edits a file of `checkout`, no accepted claim binds it, and the only relationship that names it waits
- **THEN** the hook exits 0 with nothing on standard output

### Requirement: The record of a session

Boom SHALL keep the record of a session in `$XDG_STATE_HOME/boom/sessions/<session_id>/`, or in `~/.local/state/boom/sessions/<session_id>/` where `XDG_STATE_HOME` is not set. The record SHALL hold one file for each context that the session got. Boom SHALL write no file into a repository.

#### Scenario: No file in the repository

- **WHEN** a session gets the rules of a context
- **THEN** `git status` of the worktree shows no new file, and the record of the session holds a file for the context

### Requirement: One hook gives the rules of a context

Boom SHALL make the file of a context in the record only where it does not exist. Only the hook that makes the file SHALL give the rules of the context. Boom SHALL refuse a `session_id` with a character that is not a letter, a digit, `-` or `_`. For that session, it SHALL give no rules and SHALL still check the terms.

#### Scenario: Two edits in parallel

- **WHEN** two `pre-tool-use` hooks of one session run at one time, each for a file in the new context `sluice-host`
- **THEN** one hook gives the rules of `sluice-host`, and the other exits 0 with nothing on standard output

#### Scenario: A session_id that is not a name

- **WHEN** the event gives the `session_id` `../x`
- **THEN** boom writes no record, and gives no rules

### Requirement: A cleared or compacted session gets the rules again

`boom hook session-start` SHALL delete the record of the session where `source` is `clear` or `compact`. It SHALL keep the record where `source` is `resume`. It SHALL delete each record that no hook changed in 30 days.

#### Scenario: Compacted

- **WHEN** a session got the rules of `sluice-host`, then Claude Code compacts the session, and the agent edits a file in `sluice-host`
- **THEN** the hook stops the edit, and gives the rules of `sluice-host` again

#### Scenario: Resumed

- **WHEN** a session got the rules of `sluice-host`, then the session is resumed, and the agent edits a file in `sluice-host`
- **THEN** the hook exits 0 with nothing on standard output

### Requirement: Old words and rules in one answer

`boom hook pre-tool-use` SHALL check the text that the tool writes as `boom terms check --hook` checks it. Where the text holds an old word, the hook SHALL stop the edit, and the reason SHALL name each old word and its term. Where the text holds an old word and the edit is also the first in a context, the hook SHALL stop the edit one time. The reason SHALL give the old words first, then the rules.

#### Scenario: An old word only

- **WHEN** the event is a `Write` of a file of `boom` whose `content` holds `keeper`, and the file falls in no context <!-- boom: allow keeper -->
- **THEN** the hook stops the edit, and the reason names `keeper` and `owner` <!-- boom: allow keeper -->

#### Scenario: An old word in a new context

- **WHEN** the event is an `Edit` whose `new_string` holds `keeper`, of a file in a context that the session did not get <!-- boom: allow keeper -->
- **THEN** the hook stops the edit one time, the reason names `keeper` and then gives the rules of the context, and the record holds the context <!-- boom: allow keeper -->

### Requirement: Silent where nothing applies

Where boom finds no store, or no repository of the session or of the file, each hook SHALL exit 0 with both streams empty. It SHALL make no store. Where delivery at session start of the repository is off, `boom hook session-start` SHALL give nothing. Then `boom hook pre-tool-use` SHALL give no rules, and SHALL still check the terms.

#### Scenario: No registered repository

- **WHEN** a session starts in a repository whose remotes match no registered remote
- **THEN** the hook exits 0, both streams are empty, and no store is made

#### Scenario: Delivery off

- **WHEN** delivery at session start of `sluice` is off, and a session edits a file in the context `sluice-host` with a `content` that holds no old word
- **THEN** `boom hook pre-tool-use` exits 0 with nothing on standard output

### Requirement: A hook waits for no Boom to arrive

Where the Boom of a drive that an account's `host.toml` names is not whole on the computer yet, each hook SHALL exit 0 with both streams empty. It SHALL wait for nothing, make no store and start no `boom host`.

#### Scenario: A session in the middle of the first pull

- **WHEN** a part of the log of the drive came to the computer, and a session starts and edits a file
- **THEN** each hook exits 0 with both streams empty

### Requirement: A hook names what it cannot read

Where `BOOM_REPOSITORY` names a repository that the store does not register, `boom hook session-start` SHALL exit 2 and name it on standard error. Where boom cannot read the store, `boom hook pre-tool-use` SHALL exit 3 and name the cause on standard error. `boom hook session-start` SHALL then exit 0, and give the cause and `boom rules` in `additionalContext`.

#### Scenario: A name not registered

- **WHEN** a session starts with `BOOM_REPOSITORY=nowhere`, and the store registers no `nowhere`
- **THEN** `boom hook session-start` exits 2, and its standard error names `nowhere`

#### Scenario: A store that cannot be read

- **WHEN** the drive's store does not open, as where its tables are not a database, and an edit runs
- **THEN** `boom hook pre-tool-use` exits 3 and names the store, so Claude Code shows the error and lets the edit run

#### Scenario: A session starts on a store that cannot be read

- **WHEN** the drive's store does not open, as where its tables are not a database, and a session starts
- **THEN** `boom hook session-start` exits 0, its `systemMessage` names the store, and its `additionalContext` gives the cause and says that `boom rules` gives the rules of the repository

### Requirement: Session start answers while another process holds the store

Where another boom command of its version holds the drive's store alone, `boom hook session-start` SHALL read the store through that command, and give what it gives where no process holds the store. Where a process that answers no read holds the store for longer than the wait, it SHALL exit 0 as where it cannot read the store.

#### Scenario: A session starts while a command holds the store

- **WHEN** another boom command holds the drive's store alone, and a session starts in a worktree of `sluice`
- **THEN** the hook exits 0, its `systemMessage` is `Boom: <count> claims for sluice, at entry <number>`, and its text says how many rules bind the repository

#### Scenario: A session starts while the store is held past the wait

- **WHEN** a process that answers no read holds the drive's store for longer than the wait, and a session starts in a worktree of `sluice`
- **THEN** the hook exits 0, and its `additionalContext` gives the cause and names `boom rules`

### Requirement: Session start tells an agent how to read the rules

The text SHALL say, in this order:

1. how the agent knows whether it holds the rules, how many bind the repository, and at which entry
2. before it plans, designs or judges: save the text of `boom rules` to a file, and read it whole
3. before it builds: read each rule that its plan or brief names, with `boom show`
4. how to search, show and propose
5. the contexts by name, whose rules come at the first edit

It SHALL give no claim's statement, and name no rule, decision or assumption.

#### Scenario: The text at a start

- **WHEN** a session starts in a worktree of `sluice`, where 1 term is accepted for the whole system, 32 invariants, 1 term and 7 decisions for `sluice`, and 1 invariant for the context `sluice-host` alone, at entry 221
- **THEN** the text opens with `Where your instructions open the rules with 'These are the accepted rules that bind work in this repository', you hold them. Otherwise you do not hold them yet.` It goes on with `35 rules bind sluice at entry 221: 1 of the whole system, 33 of sluice, 1 of its contexts.` It names `boom rules`, `boom show <name>`, `boom search <words>`, `boom propose` and `sluice-host` in that order, and gives no statement of a claim

#### Scenario: The words by which an agent knows that it holds the rules

- **WHEN** a session starts in a worktree of `sluice`, and `boom rules` runs there
- **THEN** the words that the start's text quotes are the first words of the text of `boom rules`

#### Scenario: A repository with no context

- **WHEN** no context is accepted for `sluice`, and a session starts there
- **THEN** the text gives no line for contexts

### Requirement: Session start says where a drive's claims are proposed

Where the file `signed-elsewhere/<drive>` stands, the text SHALL say in one line, in place of how to propose, that the drive's rules are signed on the place that the file names, and to propose a claim there. Where the file does not read, that line SHALL say that boom takes no claim here, and why. It SHALL give the first 1,000 characters of the name or the cause at most. Each other line SHALL stay as it is.

#### Scenario: A drive whose rules are signed elsewhere

- **WHEN** the file of the drive names `the shop's own drive`, and a session starts in a worktree of `sluice`
- **THEN** the text has the line `This drive's rules are signed on the shop's own drive. Propose a claim there: boom refuses it here.`, and does not name `boom propose`

#### Scenario: A file that names no place

- **WHEN** the file of the drive is empty, and a session starts there
- **THEN** the text says that boom takes no claim here, since the file names no place, and does not name `boom propose`

### Requirement: Session start gives the numbers of boom rules

The text SHALL give how many rules bind the repository, then how many of them are of the whole system, of the repository and of its contexts: the numbers that `boom rules` gives in its line of the repository. A rule is an invariant or a term, and each SHALL count one time. Where no rule binds only contexts of the repository, the text SHALL leave the third number out.

#### Scenario: The same numbers as boom rules

- **WHEN** `sluice` has two contexts, one invariant binds both and no repository, and a session starts in a worktree of `sluice`
- **THEN** the three numbers of the text are the numbers of distinct names that `boom rules` lists for the whole system, for `sluice` and for its contexts, and the numbers in its line of `sluice`. The invariant counts one time

#### Scenario: No rule of a context

- **WHEN** one invariant is accepted for `sluice`, no context is accepted for it, and a session starts there at entry 5
- **THEN** the text gives `1 rule binds sluice at entry 5: 0 of the whole system, 1 of sluice.`

### Requirement: The text of session start fits the harness

The text that `boom hook session-start` gives the agent SHALL have fewer than 5,000 characters in every repository, whatever `source` is. Where the names of the contexts would pass that, the text SHALL give their number and `boom rules`, which lists them, in place of the names. Where boom cannot read the store, the text SHALL give the first 1,000 characters of the cause at most.

#### Scenario: Many rules

- **WHEN** 300 invariants of 150 characters are accepted for `sluice`, and a session starts there
- **THEN** the text has fewer than 5,000 characters, and says that 300 rules bind the repository

#### Scenario: Many contexts

- **WHEN** 200 contexts with names of 30 characters are accepted for `sluice`, and a session starts there with `source` `compact`
- **THEN** the text has fewer than 5,000 characters, says that `sluice` has 200 contexts and that `boom rules` lists them, and names none of them

### Requirement: A compacted session is told to read its rules again

Where `source` is `compact`, the text of session start SHALL have one line more: ``Your conversation was compacted. Read again, with `boom show`, each rule that your plan, your brief or your draft names.`` It SHALL have the line where boom cannot read the store too. For any other `source`, the text SHALL NOT have the line.

#### Scenario: After a compaction

- **WHEN** Claude Code compacts a session in a worktree of `sluice`, and `boom hook session-start` runs with `source` `compact`
- **THEN** the text is the text of a start with that line after it

#### Scenario: Any other start

- **WHEN** `boom hook session-start` runs with `source` `startup`, `resume` and `clear`
- **THEN** each text is the same, and none says that the conversation was compacted

#### Scenario: After a compaction, on a store that cannot be read

- **WHEN** the tables of the drive's store are not a database, and `boom hook session-start` runs with `source` `compact`
- **THEN** the hook exits 0, and its text gives the cause, names `boom rules` and has that line

### Requirement: Each hook says that the tables are stale

Where the store's tables stopped before an event that boom does not read, `boom hook session-start` and `boom hook pre-tool-use` SHALL exit and answer as they do on any store, from the tables as they stand, and each answer SHALL say in its `systemMessage` and its `additionalContext` or reason that they are stale, naming the entry and its event.

#### Scenario: A session starts on a stopped store

- **WHEN** the store stopped at entry 3, and a session starts in a worktree of `sluice`
- **THEN** `boom hook session-start` exits 0, its `systemMessage` and its `additionalContext` name entry 3 and its event, and the text says how to read the rules as at any start

#### Scenario: The first edit in a context on a stopped store

- **WHEN** the store stopped at entry 3, and a session first edits a file of a context
- **THEN** `boom hook pre-tool-use` stops the edit with the rules of the context, and its reason names entry 3 and its event

### Requirement: The first edit in a context gives its terms

Among the rules of a context, the reason of the first edit in it SHALL give each accepted term that binds the context, with its meaning and its body, after the invariants. It SHALL give no old word that a term replaces, other than one that the edit writes.

#### Scenario: A context with an invariant and a term

- **WHEN** a session edits a file of `checkout` for the first time, and one invariant and the term `cart` are accepted for `checkout`
- **THEN** the reason gives the invariant and then `cart` with its meaning, and tells the agent to make the edit again

#### Scenario: A context with a term alone

- **WHEN** a session edits a file of `checkout` for the first time, and the term `cart`, which replaces `basket`, is the only accepted claim that binds it
- **THEN** the hook stops the edit, the reason gives `cart` with its meaning and not `basket`, and the record of the session holds `checkout`

#### Scenario: An old word of the context's term

- **WHEN** the edit is a `Write` of a file of `checkout` whose `content` holds `basket`
- **THEN** the hook stops the edit one time, and the reason names `basket` and `cart` and then gives the rules of `checkout`
