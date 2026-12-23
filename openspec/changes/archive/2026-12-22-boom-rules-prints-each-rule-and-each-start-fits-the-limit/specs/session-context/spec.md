# Spec Delta

## ADDED Requirements

### Requirement: Session start tells an agent how to read the rules

The text SHALL say, in this order:

1. how the agent knows whether it holds the rules, how many bind the repository, and at which entry
2. before it plans, designs or judges: save the text of `boom rules` to a file, and read it whole
3. before it builds: read each rule that its plan or brief names, with `boom show`
4. how to search, show and propose
5. the contexts by name, whose rules come at the first edit

It SHALL give no claim's statement, and name no rule, decision or assumption.

#### Scenario: The text at a start

- **WHEN** a session starts in a worktree of `sluice`, where 32 invariants, 2 terms and 7 decisions are accepted for `sluice` or the whole system, with the context `sluice-host`, at entry 221
- **THEN** the text opens with `Where your instructions open the rules with 'These are the accepted rules that bind work in this repository', you hold them. Otherwise you do not hold them yet.` It says that 34 rules bind the repository at entry 221, names `boom rules`, `boom show <name>`, `boom search <words>`, `boom propose` and `sluice-host` in that order, and gives no statement of a claim

#### Scenario: The words by which an agent knows that it holds the rules

- **WHEN** a session starts in a worktree of `sluice`, and `boom rules` runs there
- **THEN** the words that the start's text quotes are the first words of the text of `boom rules`

#### Scenario: A repository with no context

- **WHEN** no context is accepted for `sluice`, and a session starts there
- **THEN** the text gives no line for contexts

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

## MODIFIED Requirements

### Requirement: Session start answers for the repository of the session

`boom hook session-start` SHALL find the repository of the session as `boom query --if-declared` finds it, with the `cwd` of the event as the working folder. It SHALL count the claims that `boom query` gives for that repository, less each narrative and each outline. It SHALL give its text in `hookSpecificOutput.additionalContext`.

#### Scenario: A claim bound to a context only

- **WHEN** an invariant is accepted bound only to the context `sluice-host`, which is accepted with a glob in `sluice`
- **THEN** the count of rules leaves out the invariant, and the text names `sluice-host` among the contexts

### Requirement: Each hook shows the person one line

Session start, and each hook that gives claims, SHALL give `systemMessage` of one line. At session start, the line SHALL be `Boom: <count> claims for <repository>, at entry <number>`. At the edit, the line SHALL be `Boom: <n> rules for <context>`, with the count of decisions and assumptions where the context has them. Where session start cannot read the store, the line SHALL be `Boom: no claims given: <cause>`. Any other hook that gives no claim SHALL give no `systemMessage`.

#### Scenario: The line at session start

- **WHEN** a session starts in a worktree of `sluice`, where 39 claims stand at entry 221
- **THEN** `systemMessage` is `Boom: 39 claims for sluice, at entry 221`

#### Scenario: The line at the edit

- **WHEN** the first edit of a file in the context `sluice-host` gets 4 rules and 1 decision
- **THEN** `systemMessage` is `Boom: 4 rules and 1 decision for sluice-host`

#### Scenario: The line where session start cannot read the store

- **WHEN** a process that answers no read holds the drive's store for longer than the wait, and a session starts
- **THEN** `systemMessage` is one line that starts `Boom: no claims given:` and names the store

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

## REMOVED Requirements

### Requirement: Session start gives the rules in full and the other claims by name

**Reason**: Claude Code shows an agent 10,000 characters of a hook's text at most, and this text has 45,000 to 170,000, so an agent got the first few rules and no menu (`session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit`).

**Migration**: `boom rules` prints each rule with its statement, and the decisions and the assumptions by name. The start's text says how to read it.

## RENAMED Requirements

- FROM: `### Requirement: Session start gives the rules while another process holds the store`
- TO: `### Requirement: Session start answers while another process holds the store`
