# Spec Delta

## MODIFIED Requirements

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

## RENAMED Requirements

- FROM: `### Requirement: A session starts with its repository's claims`
- TO: `### Requirement: A session starts with how to read its repository's rules`
