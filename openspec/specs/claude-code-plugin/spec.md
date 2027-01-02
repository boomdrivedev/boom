# claude-code-plugin Specification

## Purpose
boom's Claude Code plugin: what it holds, where Claude Code finds it,
and the hook that starts every agent session in a registered repository
with how to read its rules, within the harness's limit, calling boom
only by its command line (record 0009, point 2; record 0010).

## Requirements

### Requirement: The plugin and its marketplace

boom SHALL ship a Claude Code plugin named `boom`, whose manifest names no version, listed in a marketplace named `boom` at the tree's root by its folder and with no version. The plugin and the marketplace SHALL each pass the pinned Claude Code's strict validation of a copy whose manifest names a version, as the manifest of a package does.

#### Scenario: The plugin validated

- **WHEN** the pinned Claude Code validates strictly a copy of the plugin's folder whose manifest names a version
- **THEN** it passes

#### Scenario: The marketplace validated

- **WHEN** the pinned Claude Code validates strictly a copy of the marketplace and the plugin's folder whose manifest names a version
- **THEN** it passes, the marketplace listing the plugin `boom`

#### Scenario: The manifest names no version

- **WHEN** the plugin's manifest in the tree is read
- **THEN** it holds no `version`, and the marketplace's entry for `boom` holds none

### Requirement: A session starts with how to read its repository's rules

The `SessionStart` hook of the plugin SHALL have no matcher, and SHALL run `boom hook session-start` by the command line of boom from `PATH`. It SHALL pass the event on standard input, and pass on the output of boom as it is. So a session in a registered repository, with delivery at session start on, starts with the text of `session-context`. The person SHALL see the line `Boom: <count> claims for <repository>, at entry <number>`.

#### Scenario: The hook runs boom

- **WHEN** the hook's command runs as Claude Code runs it, in a repository's folder. A `boom` on `PATH` records how it was called and what it read
- **THEN** boom was called as `boom hook session-start` in that folder, and it read the event on standard input

#### Scenario: A session in a registered repository

- **WHEN** the hook's command runs, with the boom the tree builds, in a worktree whose remote the store registers for `sluice`, where 36 claims stand for `sluice`
- **THEN** its standard output is one JSON object. Its `systemMessage` is `Boom: 36 claims for sluice, at entry <number>`, and its `hookSpecificOutput.additionalContext` opens with `Where your instructions open the rules with`

#### Scenario: Each source of a start

- **WHEN** the plugin's `hooks.json` is read
- **THEN** its one `SessionStart` hook names no matcher, so Claude Code runs it at a startup, a resume, a clear and a compaction

### Requirement: Silent where no repository is declared

The session hook SHALL exit 0 with nothing on standard output or standard error, and SHALL make no store, in two cases. Boom finds no repository of the session, or the delivery of the repository at session start is off.

#### Scenario: A repository that declares nothing

- **WHEN** the hook's command runs, with the boom the tree builds, in a repository whose remotes match no registered remote
- **THEN** it exits 0, both streams are empty, and no store is made

#### Scenario: Outside a repository

- **WHEN** the hook's command runs, with the boom the tree builds, in a folder with no `.git` in it or above it
- **THEN** it exits 0, both streams are empty, and no store is made

#### Scenario: Delivery off

- **WHEN** the hook's command runs in a worktree of a repository whose delivery at session start is off
- **THEN** it exits 0, and both streams are empty

### Requirement: A declaration boom cannot read is shown

The session hook SHALL exit 2, as `boom query` does, where the launcher names a repository that the store does not register. It SHALL also exit 2 where the remotes of the folder match two registered repositories. Its standard error SHALL name the cause, so the person sees what to fix.

#### Scenario: A name not in kebab case

- **WHEN** the hook's command runs, with the boom the tree builds, with `BOOM_REPOSITORY=Shop`
- **THEN** it exits 2, and its standard error names `Shop`

### Requirement: An agent's write is checked against the terms

The plugin SHALL have one `PreToolUse` hook for `Write`, `Edit` and `MultiEdit`. The hook SHALL run `boom hook pre-tool-use` by the command line of boom from `PATH`, and pass the event of Claude Code on standard input. So the hook stops a write that holds an old word, and gives the rules of a context before the first edit in it (`session-context`). Where boom finds no repository of the file, or no store, the hook SHALL exit 0 with both streams empty.

#### Scenario: The hook runs boom

- **WHEN** the hook's command runs as Claude Code runs it, with a `boom` on `PATH` that records how it was called and what it read
- **THEN** boom was called as `boom hook pre-tool-use`, and it read the event on standard input

#### Scenario: An old word stops a write

- **WHEN** the hook's command runs, with the boom the tree builds, on a `Write` event whose `content` holds an old word of the declared repository
- **THEN** its standard output is one JSON object whose `permissionDecision` is `deny`, and whose reason names the old word and its term

#### Scenario: The first edit in a context

- **WHEN** the hook's command runs, with the boom the tree builds, on an `Edit` event of a file in an accepted context with an accepted rule. The session did not get the context
- **THEN** its standard output is one JSON object whose `permissionDecision` is `deny`, whose reason gives the rule, and whose `systemMessage` names the context

#### Scenario: A file in no registered repository

- **WHEN** the hook's command runs, with the boom the tree builds, on a `Write` event. The remotes of the repository of the file match no registered remote
- **THEN** it exits 0, both streams are empty, and no store is made

### Requirement: The plugin teaches an agent to use Boom

The plugin SHALL hold four skills, each a folder of `skills/` with its `SKILL.md`: `using-boom`, `proposing-claims`, `writing-decisions` and `writing-narratives`. `proposing-claims` SHALL also hold `kinds.md`, and SHALL say what Boom holds and what stays in a change's OpenSpec design, for every agent of the family that proposes a claim. The pinned Claude Code's strict validation of the plugin SHALL pass with the skills. No task SHALL read the words of a skill.

#### Scenario: The skills validated

- **WHEN** the pinned Claude Code validates the plugin's folder strictly
- **THEN** it passes, with the folders `skills/using-boom`, `skills/proposing-claims`, `skills/writing-decisions` and `skills/writing-narratives` in the plugin

#### Scenario: Each skill at its path

- **WHEN** the plugin's test lists the files of `skills/`
- **THEN** it finds `using-boom/SKILL.md`, `proposing-claims/SKILL.md`, `proposing-claims/kinds.md`, `writing-decisions/SKILL.md` and `writing-narratives/SKILL.md`, and it reads none of them

### Requirement: The plugin teaches an agent what goes to Boom

The skill `proposing-claims` SHALL give the one question that tests a finding: would an agent that does another change in this scope make a mistake without it? It SHALL send to OpenSpec what one change builds, such as an event's fields, a store's version number or a command's flags. It SHALL let a decision of one repository into Boom only where the person wants it outside OpenSpec (`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).

#### Scenario: A finding of one change

- **WHEN** an agent with the skill finds the flags that its change gives a command
- **THEN** the skill sends the finding to the change's OpenSpec design, and not to `boom propose`

### Requirement: The plugin teaches an agent what a claim never says

The skill `proposing-claims` SHALL say that a claim and a narrative name no step of the work, no order of the work and no status of it, such as "not built yet", and no client, whose role they name in its place. It SHALL say that the provenance carries the session and the person's words (`a-claim-or-narrative-describes-the-system-and-names-no-plan`, `no-tool-of-the-family-holds-a-list-of-private-names`).

#### Scenario: A rule that the code does not keep yet

- **WHEN** an agent with the skill writes a rule that the code does not keep yet
- **THEN** the skill has it say what the system does, and leave the gap to the plan

### Requirement: The plugin teaches an agent to write a rule or a decision

The skill `writing-decisions` SHALL say when something is a rule, a decision or a part of a spec, and how to write each part of a decision that `boom propose` asks for, and what stands in a rule, with one whole example of each that `boom propose` takes. `proposing-claims` SHALL send an agent that proposes a rule or a decision to it.

#### Scenario: The examples of the skill

- **WHEN** an agent proposes the example of a rule and the example of a decision that `writing-decisions` gives
- **THEN** boom takes both

### Requirement: The plugin says what a rule is by one question

The skills `writing-decisions` and `proposing-claims`, with its `kinds.md`, SHALL each say what a rule is by one question, whether it would still have to hold if the thing were built another way, with an example of a rule and one of a decision. They SHALL give no number of sentences as a limit of a rule.

#### Scenario: A choice that could be built another way

- **WHEN** an agent with the skill has a statement that would not have to hold if the thing were built another way
- **THEN** the skill has it write a decision, or leave the statement to a spec, and not a rule

### Requirement: The plugin has a guide to contexts and context maps

The skill `proposing-claims` SHALL hold `context-maps.md`, a guide that says what a context is, what a context map says, and how to draw and change one in a design, with a part of the map of the family's own tools as its example. The skill SHALL say that a context is a part of the system with one responsibility and its own words, and SHALL send an agent that proposes a context or a relationship to the guide first. No task SHALL read the words of the guide.

#### Scenario: The guide at its path

- **WHEN** the plugin's test lists the files of `skills/`
- **THEN** it finds `proposing-claims/context-maps.md`, and it does not read it

#### Scenario: A plugin without the guide

- **WHEN** the plugin's test runs over a copy of the plugin that lacks `skills/proposing-claims/context-maps.md`
- **THEN** it exits 1, and its standard error names `skills/proposing-claims/context-maps.md`

#### Scenario: The plugin with its guide validated

- **WHEN** the pinned Claude Code validates strictly the plugin's folder, with the guide in it
- **THEN** it passes
