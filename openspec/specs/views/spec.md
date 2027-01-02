# views Specification

## Purpose
What boom computes as a view of its narratives: the outline of a view,
a claim that a person accepts and that holds narratives in order, and
the design book, whose parts come from the level that each narrative
binds and whose order comes from the outline. A narrative names no
view, so many views can hold it
(`views-computed-from-the-ledger`, `a-link-remembers-the-version-it-meant`,
`claims-cite-claims-by-name`).

## Requirements

### Requirement: An outline holds the narratives of a view

`boom propose outline <name> "<title>" --view <view> --narrative <name>` SHALL propose a version of an outline. The statement SHALL be the title. `--view` SHALL be required, and Boom SHALL refuse each view but `book`. Boom SHALL refuse an outline with neither `--narrative` nor `--body`, whose text is its layout.

#### Scenario: An outline proposed

- **WHEN** the store holds the narratives `boom-end-to-end` and `the-merge-queues-flow`, and `boom propose outline boomdrive-design-book "The design book of Boomdrive" --view book --narrative boom-end-to-end --narrative the-merge-queues-flow --provenance run-1` runs
- **THEN** boom exits 0, and `boom show boomdrive-design-book --json` gives an outline with one proposed version, the view `book`, and the narratives `boom-end-to-end` and `the-merge-queues-flow` in that order

#### Scenario: No view

- **WHEN** an agent proposes an outline with no `--view`
- **THEN** boom exits 2 and says that an outline names its view, and boom appends nothing

#### Scenario: A view that boom does not compute

- **WHEN** an agent proposes an outline with `--view context-map`
- **THEN** boom exits 2 and says that the view is `book`, and boom appends nothing

#### Scenario: No narrative

- **WHEN** an agent proposes an outline with `--view book`, no `--narrative` and no `--body`
- **THEN** boom exits 2 and says that an outline holds one narrative at least, and boom appends nothing

### Requirement: An outline's body is its layout

From rule set 15 the body of an outline SHALL be one TOML text with the keys `template`, `instructions`, `repositories`, `templates` and `pages`, each of which it may leave out. A template SHALL hold one heading at least, and each heading a `title`, a `description` and, where it has them, its `sections`. The body SHALL be kept as written, and an outline with no body SHALL give no heading.

#### Scenario: The outline of the tools' chapters

- **WHEN** seven repositories are registered, and an agent proposes an outline whose text names the template `tool` for each, defines it with seven headings and names no page
- **THEN** boom exits 0, and `boom outline --repository boom` gives the template `tool` and its seven headings in order

#### Scenario: An outline with no body

- **WHEN** an agent proposes an outline with two `--narrative` and no `--body`
- **THEN** `book` gives the two in the outline's order, each with no heading

### Requirement: The text of an outline gives its pages

`[pages]` SHALL list narratives by name under the title of a heading. `boom propose outline` SHALL add them to the version's `narratives` after those given with `--narrative`, in the order of the text, title by title, each resolved as `--narrative` resolves it. Boom SHALL refuse a narrative given in both. A narrative that `[pages]` does not name stands under no heading.

#### Scenario: Pages after a page given by name

- **WHEN** `[pages]` gives `"Physical design" = ["the-shops-machines"]`, then `Overview = ["what-the-shop-sells"]`, and the proposal gives `--narrative how-to-read-this-book`
- **THEN** the outline's narratives are `how-to-read-this-book`, `the-shops-machines` and `what-the-shop-sells`, in that order

#### Scenario: A page given two times

- **WHEN** `[pages]` names `selling-a-thing`, and the proposal gives `--narrative selling-a-thing`
- **THEN** boom exits 2 and says that the outline holds `selling-a-thing` two times, and boom appends nothing

### Requirement: Boom refuses a fault in an outline's text

Boom SHALL refuse, naming the line and what is at fault: a text that is no TOML, a key that it does not know, a template that nobody defined or that is named `boom`, a template with no heading, a heading with no title or no description, two headings of one title in a template, a title that no template has, and a narrative given two times or under two headings.

#### Scenario: A template that nobody defined

- **WHEN** the first line of the text is `template = "home"`, and it defines no template `home`
- **THEN** boom exits 2 and says that line 1 of the outline's text names a template that nobody defined, `home`, and boom appends nothing

### Requirement: Boom holds an outline's text to the store and the entry

Boom SHALL refuse an outline whose text names a repository that is not registered at the proposal, or a page that the version's `narratives` lack. A later change of the repositories SHALL make no counted outline wrong. Where the judge is not given the body, it SHALL judge what the entry alone holds.

#### Scenario: A repository that nobody registered

- **WHEN** `[repositories]` names `shelf`, and no owner registered `shelf`
- **THEN** boom exits 2 and says that the repository `shelf` is not registered, and boom appends nothing

#### Scenario: A page that the narratives lack

- **WHEN** another program commits an outline whose text names `what-the-shop-sells`, and whose `narratives` do not hold it
- **THEN** the entry counts for nothing, and the reason names `what-the-shop-sells`

### Requirement: The nearest template holds

A repository's chapter, with its sections, SHALL take the template that the outline names for the repository, else the one that it names for the drive, else Boom's own, each whole. Part I SHALL take the drive's, else Boom's own. Boom's own template, `boom`, SHALL have the headings Overview, Conceptual design, Logical design and Physical design.

#### Scenario: A repository with no template of its own

- **WHEN** the outline names the template `house` for the drive and `command-line` for `till`
- **THEN** `boom outline --repository till` gives `command-line`, and `boom outline --repository stock` gives `house`

### Requirement: The outline alone gives the layout of the book

Boom SHALL read the layout of the book from the body of the outline, and from no file of a repository. A narrative SHALL give no heading and no template. Boom SHALL judge the text of an outline where it is proposed and where its entry is read, and SHALL have no command that only checks it (`a-views-outline-is-a-claim-and-its-levels-come-from-the-view`).

#### Scenario: A fault found at the proposal

- **WHEN** an agent runs `boom propose outline` with a `--body` that names a template that nobody defined
- **THEN** boom refuses the proposal itself, and the book keeps the layout that it had

### Requirement: Boom's own template keeps its four headings

Boom's own template, `boom`, SHALL give each of its four headings the description that `a-views-outline-is-a-claim-and-its-levels-come-from-the-view` gives it, word for word, and SHALL have no sections and no instructions. No release of Boom SHALL rename or remove one of the four.

#### Scenario: The four headings and their descriptions

- **WHEN** a store holds no outline, and an agent asks for the headings of the whole system
- **THEN** boom gives Overview, "What the system is, or how one thing goes through it from end to end"; Conceptual design, "Which things and ideas there are, in a reader's own words. It names no file and no command"; Logical design, "Who does what, and what a person writes, types or sees: settings, commands, screens"; and Physical design, "Where it runs, and what it writes there: computers, processes, stores, keys"

### Requirement: An outline names each narrative at the version it meant

Boom SHALL resolve each `--narrative <name>` and `--narrative <name>@<version>` as it resolves `--source`, and SHALL keep the narratives in the order given. Boom SHALL refuse a name that no claim has, a version that its claim does not have, a claim that is not a narrative, and a narrative given two times. Boom SHALL refuse `--narrative` on a claim that is not an outline.

#### Scenario: A name stores its accepted version

- **WHEN** `boom-end-to-end@<v1>` is accepted, and an agent proposes an outline with `--narrative boom-end-to-end`
- **THEN** the entry of the proposal stores the edge `narratives` to `boom-end-to-end@<v1>`

#### Scenario: A name that does not resolve

- **WHEN** an agent proposes an outline with `--narrative what-boomdrive-delivers`, and no claim has that name
- **THEN** boom exits 2 and names `what-boomdrive-delivers`, and boom appends nothing

#### Scenario: A claim that is not a narrative

- **WHEN** an agent proposes an outline with `--narrative status-read-from-events`, and `status-read-from-events` is an invariant
- **THEN** boom exits 2 and says that an outline holds narratives, and boom appends nothing

#### Scenario: A narrative given two times

- **WHEN** an agent proposes an outline with `--narrative boom-end-to-end --narrative boom-end-to-end@<v1>`
- **THEN** boom exits 2 and says that the outline holds `boom-end-to-end` two times, and boom appends nothing

#### Scenario: Narratives on a decision

- **WHEN** an agent proposes a decision with `--narrative boom-end-to-end`
- **THEN** boom exits 2 and says that only an outline holds narratives, and boom appends nothing

#### Scenario: Another order is another version

- **WHEN** an agent proposes an outline with two narratives, and then the same outline with the two narratives in the other order
- **THEN** the two proposals give two versions

### Requirement: An outline binds the whole system

Boom SHALL attach each version of an outline to the whole system. Boom SHALL refuse `--repository` and `--context` on an outline.

#### Scenario: Proposed in a worktree of a repository

- **WHEN** an agent proposes an outline in a worktree of `boom`, with no `--system`
- **THEN** the entry of the proposal holds no `attach`

#### Scenario: An outline with a repository

- **WHEN** an agent proposes an outline with `--repository boom`
- **THEN** boom exits 2 and says that an outline binds the whole system, and boom appends nothing

### Requirement: A store has one design book

Boom SHALL refuse the first version of an outline of the view `book` while another outline of the view `book` has a version that is not rejected, and SHALL name that outline.

#### Scenario: A second book

- **WHEN** a version of the outline `boomdrive-design-book` is proposed, and an agent proposes a first version of the outline `another-book` with `--view book`
- **THEN** boom exits 2 and names `boomdrive-design-book`, and boom appends nothing

#### Scenario: A book after a rejected book

- **WHEN** a person rejected each version of the outline `boomdrive-design-book`, and an agent proposes the outline `another-book` with `--view book`
- **THEN** boom exits 0

### Requirement: An outline is judged by a person and never checked

A person SHALL accept or reject a version of an outline with `boom accept` or `boom reject` and a key, as each claim. No hook SHALL give an outline. Session start SHALL give no line for an outline.

#### Scenario: An outline accepted with its narratives

- **WHEN** an agent proposes a narrative and an outline that holds it, and ada runs `boom accept` with the two versions and ada's key
- **THEN** boom exits 0, the key signs one time, and the two versions are accepted

#### Scenario: Session start gives no outline

- **WHEN** an outline and an invariant of the whole system are accepted, and a session starts in a worktree of `shop`
- **THEN** the text says that 1 rule binds the repository, and no line names the outline

### Requirement: The parts of the design book

Boom SHALL compute the design book from the accepted version of the outline of the view `book`, or its newest version. Part I SHALL give the narratives that bind the whole system, then a section for each context of two repositories or more. Part II SHALL give a chapter for each repository that a narrative binds, directly or through a context: the narratives that bind the repository, then a section for each context of that repository alone.

#### Scenario: Three levels

- **WHEN** the narrative `the-drives-log` binds the whole system, `boom-end-to-end` binds `boom`, `the-merge-queue` binds the context `sluice-host-process`, whose globs name `sluice`, the outline holds the three, and `boom show boomdrive-design-book --json` runs
- **THEN** `book` gives `the-drives-log` in Part I, a chapter `boom` with `boom-end-to-end` in Part II, and a chapter `sluice` with a section `sluice-host-process` that gives `the-merge-queue`

#### Scenario: A context of two repositories

- **WHEN** a narrative binds a context whose globs name `flume` and `sluice`, and the outline holds it
- **THEN** `book` gives the context as a section of Part I, after the narratives that bind the whole system, and no chapter of Part II gives it

#### Scenario: A repository with no narrative

- **WHEN** `flume` is registered, and no narrative binds `flume` or a context of `flume`
- **THEN** `book` gives no chapter `flume`

### Requirement: A narrative's level in the book

A narrative's level SHALL be what its accepted version binds, or its newest version when none is accepted. A context's repositories SHALL be those that its accepted version binds, or its newest version when none is accepted. The book SHALL give each narrative at that version, and not at the version that the outline meant.

#### Scenario: A narrative that changes its level

- **WHEN** the outline holds `drive-architecture-model@<v1>`, which binds `boom`, and a person accepts `drive-architecture-model@<v2>`, which binds the whole system
- **THEN** `book` gives `drive-architecture-model@<v2>` in Part I, and the chapter `boom` does not give it

### Requirement: The order of the design book

Inside a level, the book SHALL give the narratives that the outline holds under no heading, then each heading of the level's template that has one, in the template's order, with its narratives, then those whose heading the template lacks, marked, then those that the outline does not hold, by name. The outline's order SHALL hold in each. The chapters of Part II, and the sections of a part or a chapter, SHALL come in the order of the outline's first narrative in each, then by name.

#### Scenario: The outline's order

- **WHEN** `boom-end-to-end` and `change-records` bind `boom`, and the outline holds `change-records`, then `boom-end-to-end`
- **THEN** the chapter `boom` gives `change-records` first, then `boom-end-to-end`

#### Scenario: The headings of a chapter

- **WHEN** the template of `till` has the headings Commands, Overview and Terminal, and the outline holds `what-the-till-is` under Overview, `selling-a-thing` under Commands and `zero-things-to-know` under none
- **THEN** the chapter `till` gives `zero-things-to-know`, then Commands with `selling-a-thing`, then Overview with `what-the-till-is`, and does not show Terminal

#### Scenario: A heading that the level lacks

- **WHEN** the outline holds `counting-the-stock`, which binds `stock`, under Commands, and the template of `stock` has no heading Commands
- **THEN** the chapter `stock` gives `counting-the-stock` after its headings, marked as listed under Commands

#### Scenario: The order of the chapters

- **WHEN** the outline holds `the-merge-queues-flow`, which binds `sluice`, before `boom-end-to-end`, which binds `boom`
- **THEN** Part II gives the chapter `sluice` first, then the chapter `boom`

#### Scenario: The same book from two runs

- **WHEN** `boom show boomdrive-design-book --json` runs two times, and `boom verify` drops and builds the views between the two runs
- **THEN** both runs print the same bytes

### Requirement: A narrative that the outline does not hold

The book SHALL give a narrative that the outline does not hold at the end of its level, marked as not in the outline. The book SHALL NOT give a narrative whose every version is rejected and that the outline does not hold. `boom show <outline>` SHALL name each narrative of the book that the outline does not hold, and `--json` SHALL give them as `unheld`.

#### Scenario: A narrative not in the outline

- **WHEN** `the-design-book` binds the whole system, the outline does not hold it, and `boom show boomdrive-design-book --json` runs
- **THEN** `book` gives `the-design-book` last in Part I, marked as not in the outline, and `unheld` gives `the-design-book`

#### Scenario: A rejected narrative

- **WHEN** a person rejected each version of `the-design-book`, and the outline does not hold it
- **THEN** `book` does not give `the-design-book`, and `unheld` does not name it

### Requirement: boom show gives an outline

`boom show <name>` and `boom show <name>@<version>` SHALL give an outline's title, view, body and each narrative that it holds as `<name>@<version>`, in order. Boom SHALL mark a narrative out of date when another version of it is accepted. `boom show <name>` SHALL also give the book as Boom computes it, and the narratives that the outline does not hold. With `--json`, it SHALL give `view`, `narratives`, `book` and `unheld`.

#### Scenario: A narrative out of date

- **WHEN** the outline holds `boom-end-to-end@<v1>`, and a person then accepts `boom-end-to-end@<v2>`
- **THEN** `boom show boomdrive-design-book` marks the narrative out of date, and names `<v2>`

#### Scenario: The book in words

- **WHEN** `boom show boomdrive-design-book` runs on the store of "Three levels"
- **THEN** boom gives `Part I. The system` with `the-drives-log`, and `Part II. The repositories` with `boom` and `sluice`, each narrative as `<name>@<version>` with its status

### Requirement: boom outline gives what a writer reads first

`boom outline [--repository <name>]` SHALL print the headings of the template of that repository, or of the whole system, each with its description, the accepted narratives that bind that level under it, and each section, marked where none of them has a Markdown heading of the same words. It SHALL give the instructions of Boom, the outline, the template and the repository, in that order. It SHALL write nothing.

#### Scenario: A repository's outline

- **WHEN** `selling-a-thing` binds `till`, is accepted, stands under Commands and has the Markdown heading `Every command`, and the sections of Commands are `Every command` and `When it says no`
- **THEN** `boom outline --repository till` gives `selling-a-thing` under Commands, `Every command` as covered and `When it says no` as not covered, and says of each other heading that it has no accepted page

#### Scenario: A store with no outline

- **WHEN** the store holds no outline, and `boom outline` runs
- **THEN** boom exits 0 and gives Boom's own template with its four headings, and Boom's own instructions alone

### Requirement: Boom's own instructions for a page

Boom's own instructions SHALL tell the writer of a page to write for a reader who opens the book at that page, to say first what the thing is and does, to amend the page that has the subject already, to choose the heading by its description, to cover a section with a heading of the same words, to show a design with a diagram and a setting or a command with a real example, and to read the skill `writing-narratives` for the rest.

#### Scenario: The words of Boom's own instructions

- **WHEN** a store holds no outline, and `boom outline --json` runs
- **THEN** `instructions` holds one text: "Write for a reader who opens the book at your page. In the first two sentences, say what the thing is and what it does for them. Before you write a new page, look for the page that has the subject already, and amend that one. Put the page under the heading whose description fits it. Cover a section with a Markdown heading of the same words. Show a design with a diagram, and a setting or a command with a real example. The skill writing-narratives says the rest."

### Requirement: The JSON of boom outline

With `--json`, `boom outline` SHALL give `format`, `boom-outline/1`; `outline`, `<name>@<version>` or null; `level`, `{"repository": "<name>"}` or `{"system": true}`; `template`; `instructions`, a list of texts; and `headings`, each with `title`, `description`, `sections`, each with `title` and `covered`, and `pages`, each `<name>@<version>`. It SHALL give `stopped` as each read does.

#### Scenario: A heading with no page

- **WHEN** no accepted narrative of the level stands under a heading, and `boom outline --json` runs
- **THEN** the heading gives `pages` as an empty list
