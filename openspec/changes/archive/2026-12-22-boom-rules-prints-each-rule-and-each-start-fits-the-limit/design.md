# Design

## Context

See `proposal.md` for the reason, and the delta specs for the behavior. What shapes the approach:

- `crates/boom/src/hook.rs` builds the start's text from three functions, `session_layer`, `by_name` and `menu`. `edit_layer` builds the text at the first edit and shares `rules`, `rule_line` and `by_name` with it.
- `boom query` and the hook both take the claims from `State::standing_for`, which leaves out a term of the whole system where the repository has its own term for the word.
- A command answers from the store's tables and reads no event of the log. The table `versions` keeps each version with its status, what it binds and the entry that decided it. The table `edges` keeps what an accepted version supersedes.
- `boom mcp` must serve each command or name it absent, and reads the arguments from the command line.

## Goals / Non-Goals

**Goals:**

- One module makes the text of `boom rules`, and both the command and the hook take the opening words from it.
- No start's text can pass the limit, by how it is made and not by the size of today's store.

**Non-Goals:**

- The key `[rules]` of `.config/flume.toml`, here or in another repository. flume reads it in a change of its own.
- The text at the first edit in a context, and what `boom query` gives. Both stay as they are.
- A limit on `boom rules`. It cuts nothing.

## Decisions

### 1. A module `rules.rs` holds what the text gives, and writes it two ways

`crates/boom/src/rules.rs` reads the tables once into one value: the repository, the entry, the rules of the whole system, those of the repository, each context with its invariants, and the names of the decisions and the assumptions. The words and the JSON are both written from it, so they cannot differ. The three fixed lines are constants there, and the first sentence, `These are the accepted rules that bind work in this repository`, is one of its own that the hook quotes (`boom-rules-prints-each-rule-of-a-repository-for-an-agent-to-start-with@cdf6df5e70a5`).

The text, for a repository with each part:

```text
These are the accepted rules that bind work in this repository. You hold them all from here on.
A line is a rule's name and what it says. Before you rely on a rule or cite it, read it whole with `boom show <name>`: it gives the version, what breaks the rule and what does not.
A rule that you break or leave out is named, with why.

The rules of the whole system:
a-capability-is-built-once-in-the-context-responsible-for-it: Each capability is built once, …

The rules of sluice, 2, as of entry 8184 of the log:
the-queue-lands-one-at-a-time: The queue lands one branch at a time.
run-log: The log of a run.

The rules of the context sluice-host:
one-forge-read-per-repository-per-interval: A resident reads the forge one time at most …

The decisions, by name:
one-worker-limit-per-tool

The assumptions, by name:
one-host-runs-one-queue
```

- The number in the repository's line counts the lines under it. Where a level has no rule, its line says so: `The rules of the whole system: none.`, `The rules of sluice, 0, as of entry 8184 of the log.` and `The context sluice-site has no rule of its own.` So each context of the repository is in the text, and the start's text can send an agent there for their names.
- A rule bound to two contexts comes under each. One that binds the repository too comes once, under the repository.
- The decisions and the assumptions are those of the whole system, the repository and its contexts, each once.
- A repository named with `--repository` that the store does not register gets the rules of the whole system, as `boom query --repository` gives its claims. Two readings of one flag would surprise more than they help.
- Not taken: the kind on each line. The claim gives the line its form, name and statement.

### 2. The entry that the text names comes from the versions that were in force

The last entry of the log would change the bytes at every note and proposal. The newest accept among the claims that the text gives would miss a claim that left. So the entry is the newest of these, over every claim whose kind the text gives, with `scope` the whole system, the repository and its contexts of now:

- the accept of a version that stood and that binds `scope`
- the accept of the version that stood next in the same claim, where the one before it binds `scope`
- the accept of a version of another claim that supersedes the last one that stood, where that one binds `scope`

`Version::stood` says which versions count: a draft, a rejected version and one from history never do. A term of the whole system that the repository's own term replaces is left out, as it is from the text. A context binds the repositories of its globs, so a context that comes or goes counts by the same rule, and with it each of its invariants. Where nothing was ever in force, the entry is 0.

`store.rs` gets one function for this, over `versions` and `edges`. No table and no column is new, so no store builds its tables again.

The accept of a new version of a decision moves the entry though its line, a name, stays. The claim allows it: the text changes when a claim that it holds changes.

- Not taken: a table that keeps the entry for each repository. Every store would build its tables again for a value that one query gives.

### 3. The start's text is fixed words, two numbers and the contexts' names

```text
Where your instructions open the rules with 'These are the accepted rules that bind work in this repository', you hold them. Otherwise you do not hold them yet. 192 rules bind this repository, at entry 8191 of Boom's log.
Before you plan, design or judge work: run `boom rules`, save the text to a file, and read the file whole, in parts where your reader has a limit.
Before you build: read each rule that your plan or your brief names, with `boom show <name>`.
More:
- boom search <words>: the claims whose words hold <words>.
- boom show <name>: a claim in full, with its version. A rule gives what breaks it and what does not.
- boom propose <kind> <name> "<statement>": propose a claim for a person to accept. Load the skill boom:proposing-claims first.
Contexts, 2, whose rules come at your first edit of a file in each: sluice-host, sluice-site.
```

- The text names no repository, whose name has no limit of length. The person's line names it. So only the contexts' names can grow (`session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit@b150b7c57861`).
- The hook builds the text with the names, and the compaction's line where there is one, and counts its characters. At 5,000 or more it builds it again with ``This repository has 200 contexts, whose rules come at your first edit of a file in each. `boom rules` lists them.``
- The rules counted are the invariants and the terms that `boom query` gives the repository, the number that the start gives today. A context's invariants are not among them, since the text says how those come.
- A session of flume's and a person's own get the same text. The hook cannot know which it answers, and the first line tells the agent.
- `systemMessage` keeps its words and its count of claims (`each-hook-shows-the-person-one-line@a5c74bee4d1e`).
- Where no claim stands for the repository, or its delivery is off, the hook stays silent, after a compaction too.

### 4. The compaction's line goes last, on both answers

The line comes from `source` alone, so the hook adds it where the store cannot be read too: the agent has lost what it read of its rules either way, and its plan still names them (`a-session-that-compacts-gets-the-repositorys-rules-again@4953cc196a27`). The clearing of the session's record on `clear` and `compact` stays, so the first edit in a context gives its rules again (`the-first-edit-in-a-context-gives-its-rules@d1835f6f5902`).

### 5. A cause has a bound

Where the store cannot be read, the cause is the words of an error, with paths. The agent's text gives its first 1,000 characters, so this answer fits the limit as well. The person's line keeps the whole cause (`boom-hook-session-start-never-fails-because-of-the-store@8b00c843b804`).

### 6. `boom mcp` serves `rules`

An agent may run the command and no person signs it, so it is served and read-only (`boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign@78b262fd9e9e`). It takes `repository`. The tool gives the JSON of the command, as each tool does.

## Risks / Trade-offs

- [An agent of a session that no flume starts reads none of the rules] → Accepted by the claim. The text says first that the agent does not hold them.
- [A stage starts before flume runs `boom rules`, so for a time no session starts with the rules] → Today's text is cut for almost every session, so little is lost. The text tells each agent that plans to read them.
- [An agent reads only the first part of the saved file] → The text says to read it whole, in parts where its reader has a limit, and the repository's line gives a number to check against.
- [The words that the hook quotes and those that `boom rules` prints part ways] → One constant, and a test over both outputs.
