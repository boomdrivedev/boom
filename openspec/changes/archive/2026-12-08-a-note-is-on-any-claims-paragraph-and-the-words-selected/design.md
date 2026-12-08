# Design

## Context

See proposal.md for why. The design rests on these accepted claims:

- `a-note-is-on-a-paragraph-of-any-claims-version`: a note names a
  claim's version and one paragraph, the statement as paragraph 0 and
  the body's paragraphs as `boom show` numbers them. It may hold the
  words that the person selected, with a few words before and after
  them. A new version of the claim answers each open note with
  `--answers`.
- `a-note-on-a-narrative-reopens-the-elaboration-that-made-it`: a note
  on another claim's version reopens the elaboration that is that
  claim's origin, in the same way.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: a new field
  of a signed part, and an entry that an older rule refuses, come with a
  new rule set.
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed` and
  `a-link-remembers-the-version-it-meant`: a note names its version and
  its paragraph's fingerprint, never a place in the log.
- `booms-ledger-is-the-drives-boom-store`: the materializers make every
  table, and a change of a table's shape builds the tables again from
  the log.
- `booms-judge-crate-gives-a-narratives-page` and
  `booms-webassembly-judge-speaks-json-text-to-a-javascript-host`: the
  judge gives a narrative's page as JSON text to `boom page` and to the
  cloud's page.
- `the-page-selects-words-with-recogitos-text-annotator`: the cloud's
  page selects the words and draws their highlights. Boom keeps each
  note and its anchor, and the library keeps no note.
- `boom-pages-own-script-runs-on-a-narratives-page-alone`: a claim's
  page on `boom page` runs no script.
- `boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign`:
  no tool of `boom mcp` writes a note.
- `names-use-the-domains-terms`: a note on an invariant is not a
  narrative's, so each answer names the note's claim as `claim`.
- `wrong-input-is-one-table-of-cases-for-each-input` and
  `a-rule-over-every-input-is-one-property-test`.

Today a `noted` entry holds `name`, `version`, `paragraph` from 1,
`fingerprint` and `words` (`NotedPart` in `crates/judge/src/entry.rs`,
`deny_unknown_fields`). `check_note` in `crates/judge/src/judge.rs`
refuses a version that is not a narrative's, and finds the paragraph's
fingerprint in `State::paragraphs`, which `read_body_of` and
`read_all_paragraphs` in `crates/judge/src/tables.rs` fill from the
bodies of narratives alone. `Proposal::check` in
`crates/judge/src/claim.rs` refuses `answers` on any kind but a
narrative, and the judge's `check_answers` runs for a narrative alone.
`Note` names its claim as `narrative`, as does the table `notes`
(`crates/judge/src/ledger.rs`) and the answers of `boom show`,
`boom note` and `boom query --elaboration`. `note_json`, which
`boom wait` and `boom reject` give, names it `claim` already.
`crates/judge/src/page.rs` gives the page of a narrative's version
alone, its paragraphs from 1. `boom page` draws a narrative's page from
it, with a note form at each paragraph, and draws a claim's page,
`<base>/claims/<name>@<version>` of `crates/boom/src/page/claims.rs`,
with its body as one block and no form.

## Goals / Non-Goals

**Goals:**

- One kind of note with one anchor, a version and a paragraph, on every
  kind of claim, judged alike by the native and the WebAssembly judge.
- One rule, in the judge crate, for a paragraph's words and for finding
  selected words in them, which `boom note`, `boom page` and the
  judge's page all use.
- The judge's page of any claim's version, so the cloud's book anchors a
  note by Boom's paragraphs and words, not by rules of its own.

**Non-Goals:**

- `boom send`, the act that sends the notes written outside a round
  (`the-person-sends-the-notes-written-outside-a-round-in-one-act`).
- The cloud's book and drawer, and Recogito's Text Annotator in them
  (`the-book-and-the-drawer-take-notes-and-send-them`).
- Selecting words with the mouse on `boom page`. The form takes the
  words in a field. The page's script runs on a narrative's page alone,
  and a claim's page has none.
- A note on a range of words with no paragraph, or across paragraphs.
- A supersession that answers the notes of the claim that it retires.
- A WebAssembly export of the function that finds selected words. The
  page gives each paragraph's words, and the cloud's page finds the
  words in them.

## Decisions

### 1. Rule set 5

`judge::RULES` becomes 5, with `pub const ANY_CLAIM: u32 = 5` and its
comment naming `a-note-is-on-a-paragraph-of-any-claims-version`. Under
rule set 5 or later:

- A note is on a version of any claim.
- A note may name paragraph 0, the statement.
- A note may hold `selected` (decision 3).
- A version of any kind may give `answers`, and `check_answers` runs for
  a version of any kind.

Under rule set 4 and before, each of these counts for nothing, with the
words of today: a note on a claim that is not a narrative says that a
note of that rule set is on a paragraph of a narrative's body, and a
version of another kind with `answers` says that only a narrative
answers notes under that rule set. So `Proposal::check` stops refusing
`answers` by kind, and the judge refuses it by the entry's rule set,
with the check of each answer's form kept in `Proposal::check`.

- Not taken: rule set 4 with the new forms. An older boom would count a
  note on an invariant for nothing where a newer one counts it, and two
  machines would build other tables from one log.

### 2. The statement is paragraph 0

Paragraph 0 of a version is its statement. Its fingerprint is the first
12 hexadecimal characters of the SHA-256 of the statement's UTF-8
bytes, its kind `statement`, and its words the statement with each run
of white space one space. Its HTML is the statement as text in one
`<p>`. The paragraphs of a body keep their numbers from 1, so no note
of rule set 4 changes its paragraph.

A paragraph's words are what `Paragraph::words` gives today: its text
and its code as a person reads them, each run of white space one space.
`crates/judge/src/narrative.rs` gives one function that numbers a
version's paragraphs from its statement and its body, each with its
number, kind, fingerprint and words, and `boom show`, the judge's page,
`boom note` and `check_note` all read it.

`State::paragraphs` holds, for each body by its fingerprint, the
fingerprint and the words of each paragraph, read from the bodies of
every kind of claim, not of narratives alone. The statement's paragraph
comes from the version itself.

### 3. Selected words

`Act::Noted` gains `selected: Option<Selected>`, with
`pub struct Selected { words: String, before: String, after: String }`.
`NotedPart` takes `selected` as an optional field, written only where it
is given, so `deny_unknown_fields` still refuses any other field.

`narrative::select(paragraph_words, given) -> Result<Selected, String>`
collapses each run of white space in `given` to one space and finds it
in the paragraph's words. It refuses words that the paragraph does not
hold, or holds more than one time, saying how many times and to select
more words. Otherwise `before` is the whole words of the paragraph's
words before the selection that fit in 32 characters, with the space
after them, and `after` the whole words after it that fit in 32
characters, with the space before them. A word is a run of characters
with no white space.

`narrative::holds(paragraph_words, &Selected) -> bool` collapses the
white space of each of the three, joins `before`, `words` and `after`,
and finds the join in the paragraph's words. The judge counts a note
that holds `selected` only where `words` is not empty, `before` and
`after` hold 32 characters or fewer each, and `holds` is true. It does
not hold `before` and `after` to whole words, so a page that cuts them
another way, as Recogito does, writes a note that counts.

The cloud's page reads the paragraph's `words` from the judge's page
(decision 6) and writes `selected` from Recogito's quote, so one rule,
the judge's, decides what a note's words anchor to.

This decision is proposed to Boom as
`a-notes-selected-words-are-found-in-its-paragraphs-words`.

- Not taken: offsets into the paragraph's bytes. A reader that draws the
  paragraph as HTML has no bytes of its Markdown, and the words
  themselves show the author which words the note is about.
- Not taken: selected words with no words before and after. A short
  word that the paragraph holds twice loses its place.

### 4. A note's name

`narrative::note_name` takes `selected: Option<&Selected>`. Where it is
none, the SHA-256 is of the JSON array that it is of today, `[name,
version, paragraph, words, person]`, so each note of rule set 4 keeps
its name. Where it is given, the array gains `selected.words`,
`selected.before` and `selected.after`, in that order.

### 5. The note's claim, in the state and the tables

`Note.narrative` becomes `Note.claim`, and `Note` gains `selected`. The
judge finds a note's claim by the version that it is on
(`State::holding(name, version)`), and `answer_besides` reads the
versions of that claim, so a note on a term stays with the term of its
repository.

The table `notes` names `claim` in place of `narrative`, gains
`selected`, `before` and `after`, each nullable text, and its index
`notes_narrative` becomes `notes_claim`. `Scope` loads the notes of
each claim that it names, of any kind. The table's shape changes
`state_hash`, so each store builds its tables again from its log the
first time that the new boom opens it, as
`booms-ledger-is-the-drives-boom-store` sets.

### 6. The judge's page of any claim's version

`page::page(db, name, version)` gives the page of a version of any
claim. `Page` gains `kind`, and `Paragraph` gains `words`. `paragraphs`
starts with paragraph 0 of decision 2, which names no included claim.
After each paragraph of the body, a narrative's page gives the claims
that the paragraph is the first to name, as today, and the claims that
no paragraph of the body names follow as `unnamed`. A page of another
kind names no included claim. The WebAssembly module's `page` gives it
as JSON text, `null` where the tables hold no such version.

The examples' `pages` keep the page of each version of a narrative, now
with paragraph 0, `kind` and `words`.

This decision is proposed to Boom as
`booms-judge-crate-gives-the-page-of-a-version-of-any-claim`, which
changes `booms-judge-crate-gives-a-narratives-page`. Before: the judge
gives a narrative's page. Now: the judge gives a page of a version of
any claim, its statement as paragraph 0, with each paragraph's words.

- Not taken: the statement beside `paragraphs`, not in it. A reader
  finds paragraph `n` of a note in one list, the same list that
  `boom show` gives.

### 7. The commands

- `boom note` takes `--selected <words>`. It reads the version's
  paragraph from the store, finds the words with `narrative::select`,
  and writes the note through `page::write_note`, which takes
  `selected`. A refusal names the paragraph and the version. The
  refusals of `--paragraph` say that the version has its statement,
  paragraph 0, and `<n>` paragraphs, or its statement alone. The answer
  is `boom-note/2`: `claim` in place of `narrative`, and `selected`.
- `boom show <name>@<version> --json` gives `paragraphs` for a version
  of any claim, from paragraph 0, each with `number`, `fingerprint`,
  `kind` and `words`, and `notes` for every claim. `boom show <name>`
  gives the notes of every version of any claim. Each note gives
  `claim` and `selected`. The answer is `boom-show/3`.
  `--paragraphs` gives, in words, one line for each paragraph,
  `¶<n> <kind>: <words>`, and needs `<name>@<version>`.
- `boom query --elaboration` gives each note with `claim` and
  `selected`, as `boom-query/3`. Every answer of `boom query` takes the
  new major, since the major is the command's.
- `note_json`, which `boom wait` and `boom reject` give, gains
  `selected`. Their majors stay, since they gain a field and lose none.
- The words of each note give a line `selected: <before>[<words>]<after>`
  under it where it holds selected words.
- `boom propose --answers` takes notes of any claim. `boom supersede`
  takes `--answers`, and writes them in the version that it proposes.
- The description of `propose`'s `answers` in `boom mcp` says that a
  version of any claim answers the open notes of its claim.

### 8. The forms of boom page

Each note form of `boom page` gains a text field `selected`, "The words
you mean, as the paragraph writes them". Where it is not empty, the
`POST` writes the note with `--selected`'s rule, and a refusal answers
400 with Boom's words.

A narrative's page gives the title the anchor `p0`, the notes on
paragraph 0 after it, and a form. A claim's page draws the claim's
version from the judge's page: the statement with `p0`, then each
paragraph of the body with `p<n>`, each with its notes and a form. Its
form sends `POST` to `<base>/claims/<name>@<version>/note`, which
`Page::answer` routes to `Page::note` with the same check of `Origin`.
`Page::note` sends the browser back to the page that the form is on, at
`#p<n>`.

A note's box gives its selected words as
`<p class="quote">…<before><mark><words></mark><after>…</p>`, each part
escaped.

### 9. The examples

The scenario `narratives` gains a note of chuck on paragraph 0 of an
invariant's version with selected words, and the invariant's next
version, which answers it and which a person accepts.
`what_the_examples_hold` and `not_held` add a note on a claim that is
not a narrative, a note that holds selected words, and a version of a
claim that is not a narrative that answers a note. `write_examples`
writes each example again under rule set 5, and `older_forms` gains an
entry made by hand under rule set 4. bun's test of the WebAssembly
module replays the new files.

### 10. The pages

`README.md`, `CLAUDE.md` and `site/src/content/docs/commands.md` say
that a note is on the statement or a paragraph of any claim, with
`--selected`, and that a new version of any claim answers its open
notes. The skills `using-boom`, `proposing-claims` and
`writing-narratives` say that a new version of any claim answers each
open note on it with `--answers`.

## Risks / Trade-offs

- [Every example changes] → Each entry names rule set 5, and its
  signature, its act hash and the tree change. Each page gains
  paragraph 0, `kind` and `words`. The batches and the closed batches
  stay as they are.
- [Each store builds its tables again] → One replay of the log, the
  first time the new boom opens the store, as at each change of a
  table's shape before.
- [An older boom judges no entry of rule set 5] → It says that a newer
  boom judges the entry. Each machine takes the new boom before a person
  writes a note on a claim that is not a narrative.
- [flume reads `narrative` from `boom query --elaboration`] → The major
  becomes 3, and flume reads `claim`. That change is flume's.
- [An older boom proposes an amendment of an invariant with a note of
  rule set 5 open] → It writes the entry under rule set 4, which counts
  and leaves the note open. The next version under rule set 5 answers
  it.
- [A note on a claim that a supersession retires stays open] → No
  version of that claim follows, so `boom query --elaboration` gives
  the note until a later change lets a supersession answer it.
- [Selected words found by their text] → A phrase that a paragraph
  holds twice needs more words, and Boom says so.

## Migration Plan

boom with rule set 5 writes each new entry under it. The table `notes`
changes shape, so each store builds its tables again from its log at
its first open. No event changes, and each note keeps its name.
