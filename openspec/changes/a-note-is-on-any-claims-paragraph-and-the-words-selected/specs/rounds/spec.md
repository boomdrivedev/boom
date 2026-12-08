## ADDED Requirements

### Requirement: boom wait gives each note's claim and selected words

Each note that `boom wait` gives SHALL name its claim, of any kind, and SHALL give its selected words: with `--json`, `selected`, with `words`, `before` and `after`, or null; in words, a line under the note that gives the selected words between the words before and after them.

#### Scenario: A send back of an invariant with a note on selected words

- **WHEN** chuck wrote a note on paragraph 0 of `status-read-from-events@<v>` with `--selected "status"`, sends the version back, and `boom wait status-read-from-events@<v> --json` runs
- **THEN** boom exits 3, and the act's one note gives `claim` `status-read-from-events`, `paragraph` 0 and `selected` with `words` `status`

#### Scenario: A note with no selected words

- **WHEN** chuck wrote a note on paragraph 3 of a narrative's version with no `--selected`, sends the version back, and `boom wait <name>@<version> --json` runs
- **THEN** the act's one note gives `selected` null
