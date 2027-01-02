# claim-edges Specification

## Purpose
The first edges of the graph of Boom. A version amends its base, rests
on its sources, changes claims, and comes from its origin. The
entry of the version stores each edge with the version that it meant.
Boom builds the graph from the edges when asked, and keeps no graph as
the truth (`a-link-remembers-the-version-it-meant`,
`a-claim-links-to-its-origin`, `claims-cite-claims-by-name`,
`names-use-the-domains-terms`).

## Requirements

### Requirement: A version stores its edges

A version's entry SHALL store its edges: `amends`, its base; `source`, the claims it rests on; `changes`, the claims a decision changes; `origin`, the files and commits it came from; `includes`, the claims a narrative includes; `narratives`, the narratives an outline holds. No other record SHALL store an edge of a version. Boom SHALL refuse `changes` but on a decision, `includes` but on a narrative, and `narratives` but on an outline. Boom SHALL keep each edge one time, in the order given.

#### Scenario: A decision with its edges

- **WHEN** the store holds `flume-has-a-resident` and `one-github-client-per-host`, and `boom propose decision the-runner-serves-a-socket "<statement>" --body <file> --source flume-has-a-resident --changes one-github-client-per-host --origin mockup.svg --provenance run-1` runs
- **THEN** boom exits 0, and the entry of the proposal holds the edge `source`, the edge `changes` and the edge `origin`

#### Scenario: Changes on an invariant

- **WHEN** an agent proposes an invariant with `--changes one-github-client-per-host`
- **THEN** boom exits 2 and says that only a decision changes claims, and boom appends nothing

#### Scenario: One source given two times

- **WHEN** an agent proposes a claim with `--source flume-has-a-resident` two times
- **THEN** the entry of the proposal holds one edge `source` to `flume-has-a-resident`

#### Scenario: A narrative with its includes

- **WHEN** the store holds `status-read-from-events`, and `boom propose narrative boom-end-to-end "Boom, end to end" --body narrative.md --includes status-read-from-events --provenance run-1` runs
- **THEN** boom exits 0, and the entry of the proposal holds the edge `includes`

#### Scenario: An outline with its narratives

- **WHEN** the store holds the narratives `boom-end-to-end` and `change-records`, and `boom propose outline boomdrive-design-book "The design book of Boomdrive" --view book --narrative change-records --narrative boom-end-to-end --provenance run-1` runs
- **THEN** boom exits 0, and the entry of the proposal holds the edge `narratives` to `change-records`, then `boom-end-to-end`

### Requirement: An edge to a claim names the version that it meant

A `source` edge and a `changes` edge SHALL be `<name>` or `<name>@<version>` of a claim of the store. For `<name>`, boom SHALL store the accepted version of that claim, or its newest version when none is accepted. Boom SHALL refuse a name that no claim has, a version that its claim does not have, and an edge of any other form. A URL, a path of a file and the number of an old record are such forms.

#### Scenario: A name stores its accepted version

- **WHEN** an agent proposes a claim with `--source status-read-from-events`, and `status-read-from-events@<v1>` is accepted
- **THEN** the entry stores the edge `status-read-from-events@<v1>`

#### Scenario: A name with no accepted version

- **WHEN** an agent proposes a claim with `--source money-has-currency`, and no version of `money-has-currency` is accepted
- **THEN** the entry stores the edge to the newest version of `money-has-currency`

#### Scenario: A claim that the store does not hold

- **WHEN** an agent proposes a claim with `--source record-0001`, and no claim has that name
- **THEN** boom exits 2 and names `record-0001`, and boom appends nothing

#### Scenario: A version that its claim does not have

- **WHEN** an agent proposes a claim with `--source status-read-from-events@000000000000`, and that claim has no such version
- **THEN** boom exits 2 and names `status-read-from-events@000000000000`, and boom appends nothing

#### Scenario: A URL

- **WHEN** an agent proposes a claim with `--source https://example.com/model`
- **THEN** boom exits 2 and names the edge. It says that an edge names a claim of the store. Boom appends nothing

### Requirement: The origin of a claim

An `origin` edge SHALL name a file that boom keeps, a file in a commit, or an elaboration. For `--origin <file>`, boom SHALL keep the bytes of the file under their SHA-256 fingerprint, with the name of the file. Boom SHALL store that fingerprint. For `--origin git:<repository>@<commit>:<path>`, boom SHALL store that reference. The commit SHALL be 40 hexadecimal characters. The path SHALL be relative, with no `..`. Boom SHALL NOT read a repository.

#### Scenario: A mockup kept by its fingerprint

- **WHEN** an agent proposes a claim with `--origin mockup.svg`
- **THEN** boom exits 0, and the entry stores the name `mockup.svg` and the fingerprint of its bytes

#### Scenario: A file in a commit

- **WHEN** an agent proposes a claim with `--origin git:sluice@<40 hexadecimal characters>:design/overview.svg`
- **THEN** boom exits 0, and the entry stores that reference. `boom show` gives the repository, the commit and the path

#### Scenario: A short commit

- **WHEN** an agent proposes a claim with `--origin git:sluice@1a2b3c:design/overview.svg`
- **THEN** boom exits 2 and says that a commit has 40 hexadecimal characters, and boom appends nothing

#### Scenario: A commit with no path

- **WHEN** an agent proposes a claim with `--origin git:sluice@<40 hexadecimal characters>`
- **THEN** boom exits 2 and says that a reference to a commit names the path of a file in it, and boom appends nothing

#### Scenario: A path out of the tree

- **WHEN** an agent proposes a claim with `--origin git:sluice@<40 hexadecimal characters>:../secret.txt`
- **THEN** boom exits 2 and says that the path is relative, with no `..`, and boom appends nothing

### Requirement: boom show writes an artifact

`boom show --artifact <fingerprint>` SHALL write the bytes of the artifact that boom keeps under that fingerprint to standard output. `boom show` SHALL take a target or an artifact. Boom SHALL refuse both, and SHALL refuse neither. Boom SHALL refuse a fingerprint of no artifact that it keeps.

#### Scenario: A mockup read back

- **WHEN** an agent proposes a claim with `--origin mockup.svg`, and then `boom show --artifact <fingerprint>` runs
- **THEN** the second command writes the bytes of `mockup.svg` to standard output, and exits 0

#### Scenario: A fingerprint of no artifact

- **WHEN** `boom show --artifact <fingerprint>` runs, and boom keeps no artifact with that fingerprint
- **THEN** boom exits 2 and says that no artifact has that fingerprint

#### Scenario: A target and an artifact

- **WHEN** `boom show money-has-currency --artifact <fingerprint>` runs
- **THEN** boom exits 2 and says that `boom show` takes a target or an artifact, and not both

### Requirement: boom show gives the edges of a version

`boom show <name>@<version>` SHALL give each edge of the version, in its order. For an edge to a claim, it SHALL give the version that the edge meant and its statement. It SHALL mark the edge out of date where another version of that claim is accepted now. For each `changes` edge, it SHALL give `Before:` with that statement, and `Now:` with the statement of the decision. For an `origin` edge, it SHALL give the name and the fingerprint, or the repository, the commit and the path.

#### Scenario: An edge out of date

- **WHEN** a decision names `flume-has-a-resident@<v1>` as a source, a person then accepts `flume-has-a-resident@<v2>`, and `boom show <decision>@<version>` runs
- **THEN** boom gives the edge to `flume-has-a-resident@<v1>` with its statement. Boom marks it out of date, with `<v2>` as the accepted version

#### Scenario: A change, before and now

- **WHEN** a decision with the statement "The runner serves a socket for status and tokens" changes `one-github-client-per-host`, and `boom show <decision>@<version>` runs
- **THEN** boom gives `Before:` with the statement of `one-github-client-per-host`. Boom gives `Now:` with "The runner serves a socket for status and tokens"

#### Scenario: The edges answered as JSON

- **WHEN** `boom show <decision>@<version> --json` runs for the decision with its edges
- **THEN** the answer gives `source`, `changes` and `origin`, each a list in the order given

### Requirement: boom show gives the claims that rest on a claim

`boom show <name>` SHALL give each claim whose version names the claim as a source, under `source of:`. It SHALL give each decision whose version changes the claim, under `changed by:`. A version counts when it is the accepted version of its claim, or the newest version when none is accepted. Boom SHALL build this answer from the edges in the views when asked, and SHALL keep no graph. With `--json`, the answer SHALL give `source_of` and `changed_by`.

#### Scenario: A claim named as a source

- **WHEN** the accepted version of `the-runner-serves-a-socket` names `flume-has-a-resident` as a source, and `boom show flume-has-a-resident --json` runs
- **THEN** `source_of` gives `the-runner-serves-a-socket` and its version

#### Scenario: A claim changed

- **WHEN** the accepted version of the decision `the-runner-serves-a-socket` changes `one-github-client-per-host`, and `boom show one-github-client-per-host --json` runs
- **THEN** `changed_by` gives `the-runner-serves-a-socket` and its version

#### Scenario: A name in a body

- **WHEN** a body names `flume-has-a-resident` in its text, and no edge names it
- **THEN** `source_of` of `flume-has-a-resident` is empty

#### Scenario: The same answer after the views are built again

- **WHEN** `boom show flume-has-a-resident --json` runs two times, and `boom verify` drops and builds the views between the two runs
- **THEN** both runs print the same bytes

### Requirement: A version names its cause

`boom propose --cause <claim>` SHALL store the edge `cause`: the version of another claim of the store that forced the new version, resolved as `--source` is. A version SHALL have one cause at most, and the cause SHALL be part of its content. Boom SHALL refuse a cause that the store does not hold, or that names the version's own claim. `boom show <name>@<version>` SHALL give the cause with its statement.

#### Scenario: A revision with its cause

- **WHEN** the store holds `names-no-plan`, and `boom propose invariant money-has-currency "<statement>" --amends <v1> --cause names-no-plan --provenance run-1` runs
- **THEN** boom exits 0, the entry of the proposal holds the edge `cause` to `names-no-plan@<version>`, and `boom show money-has-currency@<version>` gives `cause: names-no-plan@<version>` with its statement

#### Scenario: A cause that the store does not hold

- **WHEN** an agent proposes a claim with `--cause no-such-claim`
- **THEN** boom exits 2 and names `no-such-claim`, and boom appends nothing

#### Scenario: The cause is part of the content

- **WHEN** two versions differ only by their cause
- **THEN** their versions differ

### Requirement: An origin names the elaboration that a version came from

`--origin elaboration:<repository>/<name>` SHALL name the elaboration that a version came from. The repository SHALL be in kebab case. The name SHALL be lowercase letters, digits and hyphens, beginning and ending with a letter or a digit. A version SHALL name one elaboration at most. Boom SHALL NOT read the elaboration. `boom show` SHALL give its repository, its name and its reference.

#### Scenario: A narrative from an elaboration

- **WHEN** an agent proposes a narrative with `--origin elaboration:boom/the-design-book`
- **THEN** boom exits 0, and the entry stores the elaboration with the repository `boom` and the name `the-design-book`. `boom show <name>@<version> --json` gives the origin with `repository` `boom`, `elaboration` `the-design-book` and `reference` `elaboration:boom/the-design-book`

#### Scenario: An elaboration with no name

- **WHEN** an agent proposes a claim with `--origin elaboration:boom`
- **THEN** boom exits 2 and says that an elaboration is `elaboration:<repository>/<name>`, and boom appends nothing

#### Scenario: A name out of its form

- **WHEN** an agent proposes a claim with `--origin elaboration:boom/The_Book`
- **THEN** boom exits 2 and says what an elaboration's name holds, and boom appends nothing

#### Scenario: Two elaborations

- **WHEN** an agent proposes a claim with `--origin elaboration:boom/one` and `--origin elaboration:boom/two`
- **THEN** boom exits 2 and says that a version came from one elaboration at most, and boom appends nothing

#### Scenario: Two elaborations appended by hand

- **WHEN** another program commits to the store a proposal whose origin names two elaborations
- **THEN** `boom log --json` gives the entry as not counted, saying why, and `boom show` has no such version

### Requirement: A version names the intent versions it came from

`boom propose` and `boom supersede` SHALL take `--intent`, `<name>` or `<name>@<version>` of an intent of the store, any number of times. A name SHALL store the intent's words, or its newest version where no version of it is `accepted`. The version's entry SHALL hold them as `intents`, each intent one time, in the order given. Boom SHALL refuse an intent version that the log does not hold, and append nothing.

#### Scenario: A claim from an intent

- **WHEN** the store holds the intent `orders-ship-in-a-day` with its words `<v1>`, and an agent runs `boom propose invariant each-order-ships-in-a-day "<statement>" --intent orders-ship-in-a-day --provenance run-1`
- **THEN** boom exits 0, and the entry of the proposal holds `intents` `["orders-ship-in-a-day@<v1>"]`

#### Scenario: One intent given two times

- **WHEN** an agent proposes a claim with `--intent orders-ship-in-a-day@<v1>` two times
- **THEN** the entry of the proposal holds `orders-ship-in-a-day@<v1>` one time

#### Scenario: Two versions of one intent

- **WHEN** an agent proposes a claim with `--intent orders-ship-in-a-day@<v1> --intent orders-ship-in-a-day@<v2>`
- **THEN** boom exits 2, says that a version names each intent one time, and appends nothing

#### Scenario: An intent that the log does not hold

- **WHEN** an agent proposes a claim with `--intent no-such-intent`
- **THEN** boom exits 2, says that no intent holds the name, and appends nothing

#### Scenario: A supersession from an intent

- **WHEN** an agent runs `boom supersede` of an accepted decision with `--reason` and `--intent orders-ship-in-a-day`
- **THEN** boom exits 0, and the entry of the new version holds `intents` with the intent's words

### Requirement: A next version serves the intents of the version before it

Where the proposal names no intent, a version that amends another SHALL serve each intent that the other serves, in its order. Boom SHALL store each at its words, or its newest version where none is `accepted`, as if the proposal had named it. An intent that is `done`, `canceled`, `rejected` or `split` SHALL NOT be carried over. A proposal that names intents SHALL serve those alone. `--no-intent` SHALL give a version that serves none, and boom SHALL refuse it beside `--intent`.

#### Scenario: An intent carried over at its newest version

- **WHEN** the accepted version of `each-order-ships-in-a-day` serves `orders-ship-in-a-day@<v1>`, a person then gives the intent the words `<v2>`, and an agent proposes the claim's next version with `--amends` and no `--intent`
- **THEN** the entry holds `intents` `["orders-ship-in-a-day@<v2>"]`, `intents_from` is `base`, and `serves` names the version that the intent was carried over from

#### Scenario: A next version that names other intents

- **WHEN** the version before serves `orders-ship-in-a-day`, and an agent proposes the next one with `--intent orders-are-tracked`
- **THEN** the entry holds the version of `orders-are-tracked` alone, and `intents_from` is `proposal`

#### Scenario: A next version that serves none

- **WHEN** the version before serves `orders-ship-in-a-day`, and an agent proposes the next one with `--no-intent`
- **THEN** the entry names no intent, and the answer says `it serves no intent: the proposal says so`

#### Scenario: Both flags

- **WHEN** an agent proposes a claim with `--intent orders-ship-in-a-day --no-intent`
- **THEN** boom exits 2 and appends nothing

#### Scenario: An intent that ended

- **WHEN** the version before serves one intent that is `done`, one that is `canceled` and one in progress, and an agent proposes the next one with no `--intent`
- **THEN** the entry holds the intent in progress alone, and the answer names each of the two others with its state

#### Scenario: A supersession that keeps a claim

- **WHEN** an agent runs `boom supersede <claim to retire> <claim to keep>` with no `--intent`, and the accepted version of the claim to keep serves an intent in progress
- **THEN** the new version serves that intent

### Requirement: The answer to a proposal says which intents the version serves

The answer of `boom propose`, of `boom supersede` and of the tool `propose` SHALL say which intents the version serves and where they came from, and, where it serves none, that it does and why. The JSON SHALL give the lines as `serves`, the intent versions as `intents`, and each one not carried over, with its state, as `intents_left`. `intents_from` SHALL be `proposal`, `base` for the version that it amends, or null for a first version that names none.

#### Scenario: Every intent ended

- **WHEN** the one intent of the version before is `done`, and an agent proposes the next one with no `--intent`
- **THEN** the entry names no intent, and the answer names the done intent and says that the version serves none

#### Scenario: No intent before it

- **WHEN** an agent proposes a first version with no `--intent`, and then its next version with none
- **THEN** each answer says that the version serves no intent

### Requirement: A version's intents are part of its content

The intents that a version names SHALL be part of its content, so that its fingerprint covers them. A version that names no intent SHALL keep the fingerprint of its content as boom gave it before intents came.

#### Scenario: One more intent

- **WHEN** an agent proposes a claim again with the same words and one more `--intent`
- **THEN** boom gives a second version, with a different fingerprint

#### Scenario: A version from before intents

- **WHEN** a store holds versions that boom proposed before intents came, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

### Requirement: boom show gives the intents of a version

`boom show <name>@<version>` SHALL give each intent version that the version names, in its order, with the intent's subject and its state now. With `--json`, the answer SHALL give `intents`, a list of those intent versions, each with its subject and its state.

#### Scenario: A version's intents shown

- **WHEN** an invariant names `orders-ship-in-a-day@<v1>`, ada then marks the intent done, and `boom show <invariant>@<version> --json` runs
- **THEN** `intents` gives `orders-ship-in-a-day@<v1>` with its subject and the state `done`

### Requirement: A link to a claim that left force is out of date

Boom SHALL mark a link to a claim out of date where the claim has no accepted version and a version of it stood, and SHALL name the version that superseded the claim, or say that the claim is deprecated. This SHALL hold wherever boom marks a link to a claim: each edge and each included claim of `boom show`, a covered claim of a change record, and a claim of `boom lineage`. With `--json`, the link SHALL give `out_of_date` true, `accepted` null and `superseded_by`.

#### Scenario: A source that left force

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, a person accepts `refund-within-payment@<r1>`, which supersedes it, and `boom show <decision>@<version>` runs, and then with `--json`
- **THEN** boom marks the edge out of date and says that `refund-within-payment@<r1>` superseded the claim, and the edge of the JSON gives `out_of_date` true, `accepted` null and `superseded_by` `refund-within-payment@<r1>`

#### Scenario: An include and a cause that left force

- **WHEN** an accepted narrative includes `no-refund-over-the-total@<n1>`, a version of another claim names it as its cause, and it then leaves force
- **THEN** `boom show` marks the include of the narrative and the cause of the version out of date, each naming `refund-within-payment@<r1>`

#### Scenario: A covered claim that left force

- **WHEN** an approval and a change record cover `no-refund-over-the-total@<n1>`, and it then leaves force
- **THEN** `boom lineage <the approval>` and `boom show <repository>:<change>` each mark the claim out of date, naming `refund-within-payment@<r1>`

#### Scenario: A link behind a claim that moved on and then left force

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, a person accepts `<n2>` that amends `<n1>`, and `refund-within-payment@<r1>` then supersedes `<n2>`
- **THEN** `boom show` marks the source out of date, naming `refund-within-payment@<r1>`

#### Scenario: A link to a claim that a person deprecated

- **WHEN** an accepted narrative includes `no-refund-over-the-total@<n1>`, a person deprecates it, and `boom show` gives the narrative, and then with `--json`
- **THEN** boom marks the include out of date and says that `no-refund-over-the-total` is deprecated, and the edge of the JSON gives `out_of_date` true, `accepted` null and `superseded_by` null

#### Scenario: A link to a claim that came back

- **WHEN** a decision names `no-refund-over-the-total@<n1>` as a source, the claim leaves force, and a person accepts a first version `<m1>` of it
- **THEN** `boom show` marks the source out of date, with `<m1>` as the accepted version

#### Scenario: A link to a draft

- **WHEN** a decision names `<d1>`, a draft of a claim with no accepted version, as a source, and `<d2>` amends `<d1>`
- **THEN** `boom show` does not mark the source out of date
