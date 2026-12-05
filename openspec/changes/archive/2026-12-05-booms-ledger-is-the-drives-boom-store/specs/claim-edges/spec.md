## MODIFIED Requirements

### Requirement: An origin names the elaboration that a version came from

`--origin elaboration:<repository>/<name>` SHALL name the elaboration that a version came from, as sounding names it. The repository SHALL be in kebab case. The name SHALL be lowercase letters, digits and hyphens, beginning and ending with a letter or a digit. A version SHALL name one elaboration at most. Boom SHALL NOT read the elaboration. `boom show` SHALL give its repository, its name and its reference.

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
