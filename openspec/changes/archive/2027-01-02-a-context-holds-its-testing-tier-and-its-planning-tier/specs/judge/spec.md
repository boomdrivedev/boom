# Spec Delta

## ADDED Requirements

### Requirement: The page of a context's version gives its tiers

The judge's page of a version of a context SHALL give `testing_tier` and `planning_tier`, null where the version gives none, and `lighter`, a list. The page of a claim of another kind SHALL give none of the three. The WebAssembly module SHALL give them with the page.

#### Scenario: A context's page as JSON

- **WHEN** boom's test reads the judge's page of an accepted version of a context that gives the testing tier `critical` alone
- **THEN** the page gives `testing_tier` `critical`, `planning_tier` null and `lighter` empty

#### Scenario: An invariant's page

- **WHEN** boom's test reads the judge's page of an invariant's version
- **THEN** it holds no `testing_tier`, no `planning_tier` and no `lighter`

#### Scenario: A context's page by the WebAssembly judge

- **WHEN** the WebAssembly test replays the example `tiers` and asks the module for the page of its context that waits
- **THEN** the page is the one of the example's `pages`, with its tiers and its `lighter`

### Requirement: The judge finds the globs whose paths can get a lighter tier

For a version of a context that waits, `lighter` SHALL compare it with the context's accepted version, each tier by itself. Each item SHALL give `tier`, `glob`, `from` and `to`, null for the policy file's. An item SHALL stand for each glob whose `from` can be stricter than its `to`. A context that gives no tier, or does not own the glob, SHALL count as the policy file's, which can be any tier. The items SHALL be in the order of the tiers, testing first, then of the globs.

#### Scenario: Each move of a tier

- **WHEN** the judge's table of cases runs, one case for each pair of what the accepted and the waiting version give for one glob, for each of the two tiers
- **THEN** an item stands for a tier to a lighter one, for a tier other than the lightest to the policy file's, and for the policy file's to a tier other than the strictest, and none stands for any other pair

#### Scenario: The first version of a context

- **WHEN** a context has no accepted version, and its first version gives the testing tier `low` and the planning tier `manual`
- **THEN** `lighter` gives each glob with `tier` `testing_tier`, `from` null and `to` `low`, and no item of the planning tier

#### Scenario: A glob that the version drops

- **WHEN** the accepted version gives `critical` for two globs, and a version that gives `critical` for one of them waits
- **THEN** `lighter` gives the other glob alone, with `from` `critical` and `to` null

#### Scenario: One tier lighter and the other stricter

- **WHEN** a version that moves the testing tier from `critical` to `low` and the planning tier from `none` to `manual` waits
- **THEN** `lighter` gives an item of the testing tier for each glob, and none of the planning tier
