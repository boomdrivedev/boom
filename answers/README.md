# Boom's answers, for the tools that read them

Other tools run `boom` and read the JSON that it prints, and the cloud's
page calls the judge's WebAssembly module. This folder holds each answer
that one of them reads, refusals too: one file, the bytes that Boom gave and
nothing else. A tool takes the folder from the Boom that it pins and gives
each file to its own reader in a test, so a change of an answer fails a test
before a person meets it.

## Names

```text
answers/
  sends/two-notes.json                the command exited 0
  sends/refused.exit-2.json           it exited 2: Boom refused
  wait/dropped.exit-4.json
  rules/a-repository.txt              a command run with no --json
  module/waiting/none.json            the module's function `waiting`
  module/act/refused.thrown.txt       the words of the error that it threw
  module/act/a-secret.thrown.json     the `secret` of that error, where it has one
```

The folder is the command, its words joined with a hyphen: `intent-show` is
`boom intent show`. Each answer to `--json` holds its form and the form's
version in `format`, such as `boom-sends/1`. The module gives no version.

## Make them again

```sh
sluice exec <branch> -- moon run boom:answers
```

writes each file that differs and removes each that no call makes. Nobody
edits a file by hand. `boom:test` fails where a file is not what Boom
answers, and names the file with both texts. `judge:test` holds the module
itself to `module/`.

- A new answer of a command is a line of `COMMANDS` in
  `crates/boom/examples/answers/main.rs`.
- A new answer of the module is an entry of `crates/judge/answers.json`.
- A call that holds a made-up secret gives its field there in parts, as
  `joined`, so no file of the tree holds a secret's form. No answer repeats a
  part of the secret: Boom stops before it writes a file, and names the file
  that would.

**A commit that changes a file here says who reads it**, from the tables
below. Where a reader stops reading, change that reader too.

## `answers/` and `examples/`

| Folder | What it is for |
|---|---|
| `examples/` | whole ledgers, for a reader of Boom's **store**: each file holds a log's events and all that the judge makes of them, so a program that builds the tables or runs the judge holds itself to them |
| `answers/` | single answers, for a reader of Boom's **output**: each file is what one call gives back, exit and refusal too, and needs no store to read |

Each answer comes from the events of an example, so the persons, the
repositories and the claims in it are made up. `sends/` adds two notes and
their send to the example `claims`, and `withdraw/` and `intent-propose/`
write to a copy of it.

## Who reads which file

Read from each tool's code on 2026-12-30: Flume `e09af80ebbfa`, Millpond
`8ec798d97c56`, Rollway `8e0ac593a4ed`.

| Files | Flume | Millpond | Rollway |
|---|---|---|---|
| `query/` | yes | | yes |
| `wait/` | yes | | |
| `sends/` | yes | yes | |
| `intents/` | yes | yes | |
| `intent-show/` | yes | | yes |
| `intent-propose/` | | its exit and its refusal | |
| `show/` | yes | | yes |
| `withdraw/` | yes | | |
| `log/` | | | yes |
| `repo-show/` | | | yes |
| `rules/` | its text, into an agent's context, and no field | | |

Each reads them in these files of its own repository:

- **Flume**: `crates/flume/src/profiles/claims/boom/mod.rs`.
- **Millpond**: `crates/millpond/src/intents.rs` for `intents/` and
  `intent-propose/`, `crates/millpond/src/notes.rs` for `sends/`.
- **Rollway**: `crates/rollway-command/src/boom.rs`, and
  `crates/rollway-command/src/commands/ask.rs` for `show/`, `repo-show/`
  and `query/`.

The cloud's page reads `module/` and no command's answer:

| Files | What the page does with them |
|---|---|
| `module/tables/`, `module/materialize/`, `module/rows/` | makes Boom's tables in the browser and reads them |
| `module/stopped/` | says that the tables are stale |
| `module/waiting/`, `module/closed/` | lists the batches that wait and those that an act closed |
| `module/narrative/` | draws the page of a claim's version |
| `module/book/`, `module/levels/` | draws the design book and the claims of each level |
| `module/act/` | has a person sign an accept, a send back, a drop or a new intent of their own, opens the intent that stands with the same words, and marks the letters of a secret |
| `module/note/` | writes a person's note, and marks the letters of a secret |

Flume also reads the one line of `boom --version`. It names the files and
the build that the program was made from, so it changes at each build, and
no file here holds it.
