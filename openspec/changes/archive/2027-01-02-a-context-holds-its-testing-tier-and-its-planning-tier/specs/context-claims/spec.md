# Spec Delta

## ADDED Requirements

### Requirement: A context gives its testing tier and its planning tier

A version of a context SHALL give a testing tier, a planning tier, both or neither. `boom propose context` SHALL take `--testing-tier` with `low`, `standard` or `critical`, and `--planning-tier` with `none`, `auto` or `manual`, each from the lightest to the strictest. Boom SHALL store each tier that a flag names, and SHALL set neither from the other.

#### Scenario: Both tiers

- **WHEN** an agent proposes the context `payments` with `--path shop:src/payments/** --testing-tier critical --planning-tier manual`
- **THEN** boom exits 0, and the entry's claim holds `testing_tier` `critical` and `planning_tier` `manual`

#### Scenario: A testing tier alone

- **WHEN** an agent proposes a context with `--testing-tier critical` and no `--planning-tier`
- **THEN** the entry's claim holds `testing_tier` `critical` and no `planning_tier`

#### Scenario: A planning tier alone

- **WHEN** an agent proposes a context with `--planning-tier none` and no `--testing-tier`
- **THEN** the entry's claim holds `planning_tier` `none` and no `testing_tier`

#### Scenario: A tier that is not one

- **WHEN** an agent proposes a context with `--testing-tier manual`
- **THEN** boom exits 2 and names `low`, `standard` and `critical`, and boom appends nothing

#### Scenario: A tier with an elaboration as the origin

- **WHEN** an agent proposes a context with `--testing-tier low --origin elaboration:shop/payments`
- **THEN** boom exits 2 and says that a version that gives a tier names no elaboration as its origin, and boom appends nothing

### Requirement: Only a context gives a tier

Boom SHALL refuse a testing tier and a planning tier on a claim of any other kind, at the proposal and where it reads an entry, and SHALL name the claim and its kind.

#### Scenario: A tier on each other kind

- **WHEN** an agent proposes an invariant, a decision, an assumption, a term, a narrative, an outline and a relationship, each one time with `--testing-tier low` and one time with `--planning-tier auto`
- **THEN** each run exits 2 and says that only a context gives that tier, and boom appends nothing

#### Scenario: A tier on an invariant by another program

- **WHEN** another program commits a `v8.Proposed` event of rule set 16 of an invariant whose claim holds `testing_tier`
- **THEN** the entry counts for nothing, and `boom log --json` says that only a context gives a testing tier

### Requirement: A context's tiers are part of its version's content

The content of a version of a context SHALL hold each tier that it gives, so another tier, or none, SHALL give another version. A version that gives neither SHALL keep the fingerprint that it had before contexts gave tiers.

#### Scenario: The version of the published example

- **WHEN** boom computes the version of the context `payments` of the published examples of `v8.Proposed`, with both tiers
- **THEN** it is `009eda12381d`

#### Scenario: Another tier

- **WHEN** an agent proposes one context four times in the same words and globs: with no tier, with `--planning-tier none`, with `--testing-tier low`, and with both
- **THEN** boom gives four versions

#### Scenario: A context from before tiers

- **WHEN** a store holds versions of contexts that boom proposed before contexts gave tiers, and this boom builds its views again
- **THEN** each version has the fingerprint that its entry names

### Requirement: Only a person's accept changes a context's tiers

The tiers of a context SHALL be the ones that its accepted version gives. A proposed version SHALL change neither. An amendment SHALL give only the tiers that its own flags name: once a person accepts it, the context SHALL give no tier that the amendment leaves out.

#### Scenario: A tier that waits

- **WHEN** the accepted version of `payments` gives the testing tier `critical`, an agent proposes an amendment that gives `low`, and `boom query --repository shop --json` runs
- **THEN** `payments` has the `testing_tier` `critical`

#### Scenario: A tier accepted

- **WHEN** a person accepts that amendment, and `boom query --repository shop --json` runs
- **THEN** `payments` has the `testing_tier` `low`

#### Scenario: An amendment that leaves a tier out

- **WHEN** the accepted version of `payments` gives both tiers, and a person accepts an amendment that gives the planning tier `auto` alone
- **THEN** `payments` has the `planning_tier` `auto` and the `testing_tier` null

### Requirement: boom show gives a context's tiers

`boom show` SHALL give the two tiers of each version of a context that it shows: in words `testing tier:` and `planning tier:`, each with its tier, or `the policy file's` where the version gives none. With `--json`, each version of a context SHALL give `testing_tier` and `planning_tier`, null where it gives none, and no version of another kind SHALL give either.

#### Scenario: Both tiers shown

- **WHEN** `boom show payments` and `boom show payments@<version>` run for a version that gives `critical` and `manual`
- **THEN** each gives the lines `testing tier: critical` and `planning tier: manual`

#### Scenario: The planning tier none and no planning tier

- **WHEN** `boom show <name>@<version>` runs for a context that gives the planning tier `none`, and for a context that gives none
- **THEN** the first gives `planning tier: none` and, with `--json`, `planning_tier` `"none"`, and the second gives `planning tier: the policy file's` and, with `--json`, `planning_tier` null

#### Scenario: An invariant shown

- **WHEN** `boom show <name> --json` runs for an invariant
- **THEN** no version of the answer holds `testing_tier` or `planning_tier`

### Requirement: boom query gives a context's tiers

`boom query` SHALL give, with each context among its claims, the two tiers of its accepted version: with `--json` as `testing_tier` and `planning_tier`, null where it gives none, and in words on one line under the context's line. No claim of another kind SHALL give either.

#### Scenario: The tiers of a repository's contexts

- **WHEN** the accepted version of `payments` gives the testing tier `critical` and no planning tier, and `boom query --repository shop` runs in words and with `--json`
- **THEN** the words give `testing tier critical, planning tier the policy file's` under the line of `payments`, and the JSON gives its `testing_tier` `critical` and its `planning_tier` null

#### Scenario: The tiers of a path's context

- **WHEN** `boom query --path shop:src/payments/refund.rs --json` runs in that store
- **THEN** `paths` gives the context `payments@<version>`, and the claim `payments` gives its two tiers

### Requirement: The page of a context gives its tiers

The page that `boom page` gives of a version of a context SHALL give its testing tier and its planning tier, each with its tier, or `the policy file's` where the version gives none. The page SHALL say what each tier that it names does, in one short phrase, for a person who has seen no tier before.

#### Scenario: A context's page with one tier

- **WHEN** `boom page` serves the page of a version of `payments` that gives the testing tier `critical` and no planning tier
- **THEN** the page gives the testing tier as `critical` and the planning tier as `the policy file's`

#### Scenario: A context's page of an older version

- **WHEN** `payments` has an older version at `critical` and an accepted version at `standard`, and the page of the older version is asked for
- **THEN** the page gives the testing tier as `critical`

### Requirement: The page says which paths get a lighter tier before the accept

The page of a waiting version of a context SHALL give, before the commands that end its round, each glob whose paths can get a lighter tier by the accept, with the tier, what gives it now and what gives it after. It SHALL say that a path keeps a stricter tier that another context or a pattern of the policy file gives it. Where there is no such glob, it SHALL say so. A version that does not wait SHALL give neither.

#### Scenario: A lighter testing tier

- **WHEN** the accepted version of `payments` gives `critical`, a version with the same glob that gives `standard` waits, and its page is asked for
- **THEN** the page names `shop:src/payments/**` with the testing tier from `critical` to `standard`, before `boom accept`

#### Scenario: A tier left out

- **WHEN** the accepted version of `payments` gives the planning tier `manual`, a version that gives no planning tier waits, and its page is asked for
- **THEN** the page names the glob with the planning tier from `manual` to the policy file's

#### Scenario: A stricter tier

- **WHEN** a version of `payments` that moves the testing tier from `standard` to `critical` waits, and its page is asked for
- **THEN** the page says that no path gets a lighter tier by it

#### Scenario: A version that was accepted

- **WHEN** a person has accepted the version that gives `standard`, and its page is asked for
- **THEN** the page names no path that gets a lighter tier

### Requirement: The view "Waiting on you" says which paths get a lighter tier

For each batch whose accept takes a version of a context, the view "Waiting on you" SHALL give what the version's page says of its lighter tiers, before the batch's acts. The page of a waiting narrative whose accept takes such a version SHALL give the same, before its acts.

#### Scenario: A context that waits

- **WHEN** a version of `payments` that moves the testing tier from `critical` to `low` waits, and `<base>/waiting` is asked for
- **THEN** its batch names `shop:src/payments/**` with the testing tier from `critical` to `low`, before its Accept

#### Scenario: A narrative that includes the context

- **WHEN** a narrative that includes that version of `payments` waits, and the narrative's own page is asked for
- **THEN** the page names `shop:src/payments/**` with the testing tier from `critical` to `low`, before its Accept
