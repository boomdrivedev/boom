# kept-answers Specification

## Purpose
The answers of Boom that another tool or the cloud's page reads, kept as bare files in `answers/`, so that a change of an answer shows in a test of Boom's and in the tests of the tools that read it.

## Requirements

### Requirement: Boom keeps each answer that another tool reads

Boom SHALL keep in `answers/` of its repository one file for each answer of a command that another tool reads, refusals among them, and nothing but the bytes that the command printed on standard output in it. A file SHALL be `<command>/<state>.json` where the command exited 0 and `<command>/<state>.exit-<n>.json` where it exited `<n>`, the words of a command joined with a hyphen, and SHALL end in `.txt` in place of `.json` where the command ran with no `--json`.

#### Scenario: A round that a person sent back

- **WHEN** a tool's test reads `answers/wait/sent-back-with-notes.exit-3.json`
- **THEN** it holds the `boom-wait/1` answer of a round that a person sent back with notes, and its name says that boom exited 3

#### Scenario: A refusal

- **WHEN** a tool's test reads `answers/show/refused.exit-2.json`
- **THEN** it holds the `boom-refused/1` answer for a claim that the store does not hold

### Requirement: An answer names the version of its form

Each kept answer to `--json` of a command SHALL hold the `format` that the command prints, `boom-<command>/<major>`. A kept answer of the judge's module SHALL hold no version, since the module gives none.

#### Scenario: The forms of the kept answers

- **WHEN** boom's test reads each kept answer to `--json` of a command
- **THEN** its `format` ends in a slash and a whole number

### Requirement: Boom keeps the answers of the judge's module

Boom SHALL keep in `answers/module/<function>/` the text that each function of the judge's WebAssembly module that the cloud's page calls gives, `<state>.json`, and the words of an error that it throws, `<state>.thrown.txt`. Where the error has a `secret`, its JSON text SHALL stand beside the words in `<state>.thrown.json`. `crates/judge/answers.json` SHALL list each call: its file, its example, its function and its arguments.

#### Scenario: The module gives the kept answers

- **WHEN** the judge's test calls the module in bun with each call that `crates/judge/answers.json` lists, its tables made from the example's events
- **THEN** the module gives, or throws, the bytes of the call's file

#### Scenario: A new intent that holds a secret

- **WHEN** a page's test reads `answers/module/act/a-secret.thrown.txt` and `answers/module/act/a-secret.thrown.json`
- **THEN** the first holds the words of the refusal, and the second the field, the line, the letters and the form of the secret

### Requirement: No kept answer repeats a secret

No file of `answers/` SHALL hold a part of the words that a refusal found to be a secret, or the form of a private key or a token. The command that makes the files SHALL stop before it writes any where an answer would, and name the file and no part of the words. `crates/judge/answers.json` SHALL give the made-up secret of a call in parts, so that it holds no secret's form.

#### Scenario: The answers of refusals for a secret

- **WHEN** boom's test reads the kept answers, and the module's act and note are refused for a secret in two of their calls
- **THEN** no eight letters of either secret stand in any file

#### Scenario: An answer that would repeat one

- **WHEN** an answer holds the words that a refusal found to be a secret, or eight letters of them
- **THEN** the check names that answer's file alone

### Requirement: The answers come from the published examples

Boom's own code SHALL make each kept answer from the events of an example of `examples/`, in a store that holds each event with its own number, client and session, and SHALL name no computer, no person outside the examples and no folder of the host. One command, `moon run boom:answers`, SHALL make every file again and remove each file that no call makes.

#### Scenario: The answers made twice

- **WHEN** `moon run boom:answers` runs twice on one tree
- **THEN** the second run changes no file

### Requirement: A test holds each kept answer to what Boom gives

A test of Boom's SHALL fail where a file of `answers/` differs from what Boom answers, where an answer has no file and where a file has no answer. It SHALL name each such file, what the file holds and what Boom gives, and the command that makes the files again, and SHALL write none.

#### Scenario: A command that prints one field more

- **WHEN** `boom sends --json` prints a field that `answers/sends/two-notes.json` lacks
- **THEN** the test fails, and names the file with both texts

#### Scenario: A file that no call makes

- **WHEN** `answers/` holds a file that no call makes
- **THEN** the test fails, naming it
