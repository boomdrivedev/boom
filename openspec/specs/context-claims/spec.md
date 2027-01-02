# context-claims Specification

## Purpose
What a context is: a claim that owns path globs, each glob in one
repository. A claim binds a context, and the entry of the claim keeps
the version of the context that it meant. `boom query --path` gives the
claims for a file from the globs of the accepted contexts. Each
repository is one context until someone draws contexts
(`names-use-the-domains-terms`, `a-link-remembers-the-version-it-meant`,
`a-term-binds-one-repository`, `views-computed-from-the-ledger`).

## Requirements

### Requirement: A context owns path globs

A claim of the kind `context` SHALL have one glob at least. Each glob SHALL be `<repository>:<pattern>`, with a repository name in kebab case. The pattern SHALL be relative to the root of the repository, with `/` between its parts. Boom SHALL refuse a pattern with a `/` at its start, a `..` part, a `\`, or a form that `globset` does not compile. Boom SHALL keep each glob one time, sorted.

#### Scenario: A context proposed

- **WHEN** `boom propose context sluice-overview "The overview that a reader of the queue sees." --path sluice:crates/sluice/src/overview*.rs --provenance run-1` runs
- **THEN** boom exits 0, and `boom show sluice-overview --json` gives a context with one proposed version and the glob `sluice:crates/sluice/src/overview*.rs`

#### Scenario: A context with no glob

- **WHEN** an agent proposes a context with no `--path`
- **THEN** boom exits 2 and says that a context owns one glob at least, and boom appends nothing

#### Scenario: A glob with no repository

- **WHEN** an agent proposes a context with `--path crates/sluice/src/overview.rs`
- **THEN** boom exits 2 and says that a glob is `<repository>:<pattern>`, and boom appends nothing

#### Scenario: A glob out of the tree

- **WHEN** an agent proposes a context with `--path sluice:../flume/src/status.rs`
- **THEN** boom exits 2 and says that a pattern is relative, with no `..` part, and boom appends nothing

#### Scenario: The same globs in another order

- **WHEN** an agent proposes a context with `--path flume:src/status.rs --path sluice:src/a.rs`, and then with the two globs in the other order
- **THEN** both runs give the same version

### Requirement: A context binds the repositories of its globs

The attachment of a context version SHALL hold the repositories that its globs name, sorted, each one time. Boom SHALL refuse `--repository`, `--system` and `--context` on a context. An amendment of a context SHALL bind the repositories of its own globs.

#### Scenario: A context in two repositories

- **WHEN** an agent proposes a context with `--path sluice:crates/sluice/src/overview.rs --path flume:src/status.rs`
- **THEN** the entry of the proposal holds `attach` with `repositories` `["flume", "sluice"]`

#### Scenario: A context with a repository named

- **WHEN** an agent proposes a context with `--path sluice:src/a.rs --repository sluice`
- **THEN** boom exits 2 and says that a context binds the repositories of its globs, and boom appends nothing

### Requirement: A claim binds a context

`--context <name>` SHALL bind a version to the context of that name. The entry SHALL store `<name>@<version>` in the `contexts` of its attachment: the accepted version of the context, or its newest version when none is accepted. `--context <name>@<version>` SHALL store that version. Boom SHALL refuse a name that is not a context of the store, and a version that the context does not have.

#### Scenario: Bound to a context

- **WHEN** `sluice-overview@<v1>` is accepted, and `boom propose invariant the-overview-names-each-branch "<statement>" --context sluice-overview --provenance run-1` runs
- **THEN** boom exits 0, and the entry holds `attach` with `contexts` `["sluice-overview@<v1>"]` and no `repositories`

#### Scenario: Bound to a context and a repository

- **WHEN** an agent proposes a claim with `--context sluice-overview --repository flume`
- **THEN** the entry holds `attach` with `repositories` `["flume"]` and `contexts` `["sluice-overview@<v1>"]`

#### Scenario: A name that is not a context

- **WHEN** an agent proposes a claim with `--context money-has-currency`, and `money-has-currency` is an invariant
- **THEN** boom exits 2 and says that `money-has-currency` is not a context, and boom appends nothing

#### Scenario: A term bound to a context

- **WHEN** an agent proposes a term with `--context sluice-overview`
- **THEN** boom exits 0, and the entry holds `attach` with `contexts` `["sluice-overview@<v1>"]` and no `repositories`

### Requirement: The same binding by name

Two attachments SHALL be the same when they name the same repositories and the same contexts by name. A proposal of the same content with the same attachment SHALL add nothing, and SHALL answer as the first did. This SHALL hold also after a person accepts another version of a context.

#### Scenario: Proposed again after the context changed

- **WHEN** a version bound to `sluice-overview@<v1>` is proposed, a person accepts `sluice-overview@<v2>`, and the same proposal with `--context sluice-overview` runs again
- **THEN** boom answers as the first proposal did, and the log holds one entry for the version

### Requirement: The claims for a path

`boom query --path <repository>:<path>` SHALL give each claim whose accepted version binds one of these: the whole system, the repository of the path, or a context with a match. A context has a match when a glob of its accepted version matches the path. Boom SHALL match the text of the path and SHALL NOT read a repository. A binding to a context with no accepted version SHALL match no path. Without `--path`, `claims` SHALL NOT hold a claim that binds only contexts.

#### Scenario: A file in a context

- **WHEN** `sluice-overview` is accepted with the glob `sluice:crates/sluice/src/overview*.rs`, the invariant `the-overview-names-each-branch` is accepted bound to `sluice-overview`, and `boom query --path sluice:crates/sluice/src/overview.rs --json` runs
- **THEN** the answer gives `the-overview-names-each-branch`, the claims of `sluice`, the claims of the whole system, and `sluice-overview`

#### Scenario: A file in no context

- **WHEN** `boom query --path sluice:crates/sluice/src/submit.rs --json` runs in that store
- **THEN** the answer gives the claims of `sluice` and of the whole system, and not `the-overview-names-each-branch`

#### Scenario: A glob does not cross a folder

- **WHEN** `boom query --path sluice:crates/sluice/src/overview/watch.rs --json` runs in that store
- **THEN** the answer does not give `the-overview-names-each-branch`

#### Scenario: A file that does not exist

- **WHEN** `boom query --path sluice:crates/sluice/src/overview_new.rs --json` runs, and no such file exists
- **THEN** the answer gives `the-overview-names-each-branch`

#### Scenario: A repository with no context

- **WHEN** no context names `flume`, and `boom query --path flume:src/status.rs --json` runs
- **THEN** the answer gives the same claims as `boom query --repository flume --json`

#### Scenario: Only the repository

- **WHEN** `boom query --repository sluice --json` runs in the first store
- **THEN** the answer gives `sluice-overview`, and does not give `the-overview-names-each-branch`

#### Scenario: A context that waits

- **WHEN** a claim is accepted bound to `sluice-overview@<v1>`, no version of `sluice-overview` is accepted, and `boom query --path sluice:crates/sluice/src/overview.rs --json` runs
- **THEN** the answer does not give the claim

### Requirement: The globs of the accepted context

`boom query --path` SHALL match the globs of the accepted version of each context, and not the globs of the version that a binding meant. A new accepted version of a context SHALL change the paths of each claim that binds it, with no new version of that claim.

#### Scenario: A context with a new glob

- **WHEN** a claim is bound to `sluice-overview@<v1>`, a person accepts `sluice-overview@<v2>` with the new glob `sluice:crates/sluice-core/src/overview.rs`, and `boom query --path sluice:crates/sluice-core/src/overview.rs --json` runs
- **THEN** the answer gives the claim

### Requirement: The paths of one query

`--path` MAY come more than one time. Each path SHALL name the same repository, and boom SHALL answer for that repository. The answer SHALL give each claim one time. Boom SHALL refuse two paths of two repositories. Boom SHALL refuse a path that names no repository, or that has a `/` at its start, a `..` part or a `\`. Boom SHALL refuse `--path` with `--repository` and with `--if-declared`.

#### Scenario: Two paths of one repository

- **WHEN** `boom query --path sluice:crates/sluice/src/overview.rs --path sluice:crates/sluice/src/submit.rs --json` runs
- **THEN** the answer gives each claim one time

#### Scenario: Paths of two repositories

- **WHEN** `boom query --path sluice:src/a.rs --path flume:src/b.rs` runs
- **THEN** boom exits 2 and says that the paths of one query name one repository

#### Scenario: Named by a path

- **WHEN** `boom query --path ledger:src/post.rs --json` runs in a worktree of `sluice`
- **THEN** the answer gives `repository` `ledger`

#### Scenario: A path, when declared

- **WHEN** `boom query --path sluice:src/a.rs --if-declared` runs
- **THEN** boom exits 2 and says that the two flags cannot be given together

#### Scenario: A path and a repository

- **WHEN** `boom query --path sluice:src/a.rs --repository sluice` runs
- **THEN** boom exits 2 and says that a path names its repository

### Requirement: The contexts of each path in the answer

With `--path`, the JSON SHALL give `paths`: each path, in the order given, with the contexts that it falls in, as `<name>@<version>` of their accepted versions, sorted. Each claim in the answer SHALL give `contexts`, the bindings of its accepted version. In words, boom SHALL give one line for each path after the first line: the path and its contexts, or `no context` where it falls in none.

#### Scenario: The contexts of a path

- **WHEN** `boom query --path sluice:crates/sluice/src/overview.rs --json` runs in the first store
- **THEN** `paths` gives that path with the contexts `["sluice-overview@<v1>"]`, and `the-overview-names-each-branch` gives `contexts` `["sluice-overview@<v1>"]`

#### Scenario: The contexts in words

- **WHEN** `boom query --path sluice:crates/sluice/src/submit.rs` runs in the first store
- **THEN** the second line is `path sluice:crates/sluice/src/submit.rs: no context`

#### Scenario: The same answer after the views are built again

- **WHEN** `boom query --path sluice:crates/sluice/src/overview.rs --json` runs two times, and `boom verify` drops and builds the views between the two runs
- **THEN** both runs print the same bytes

### Requirement: A search of a repository finds the claims of its contexts

`boom search --repository <name>` SHALL also search each claim whose accepted version binds a context with a match in that repository. A context has a match there when a glob of its accepted version names that repository.

#### Scenario: A claim bound to a context of the repository

- **WHEN** an invariant about refunds is accepted bound only to the context `shop-billing`, whose glob is `shop:src/billing/**`
- **THEN** `boom search refund --repository shop --json` gives it, and `boom search refund --repository ledger --json` does not

### Requirement: boom show gives a context and a binding

`boom show <name>@<version>` SHALL give the globs of a context version. For a version that binds contexts, it SHALL give each binding with the version that it meant. It SHALL mark a binding out of date where another version of that context is accepted now. `boom show <context>` SHALL give the claims whose accepted version binds the context, under `bound:`. With `--json`, it SHALL give `paths`, `contexts` and `bound`.

#### Scenario: A binding out of date

- **WHEN** a claim binds `sluice-overview@<v1>`, a person accepts `sluice-overview@<v2>`, and `boom show <claim>@<version>` runs
- **THEN** boom gives the binding to `sluice-overview@<v1>`, and marks it out of date, with `<v2>` as the accepted version

#### Scenario: The claims bound to a context

- **WHEN** the accepted version of `the-overview-names-each-branch` binds `sluice-overview`, and `boom show sluice-overview --json` runs
- **THEN** `bound` gives `the-overview-names-each-branch` and its version

### Requirement: boom page gives a context's responsibility and language

On `boom page`, the page of a context SHALL give its statement as what it is responsible for, its body as what it offers its neighbours and leaves to them, and, under "Its language", each accepted term that binds it, by name, with its meaning and a link to its page. It SHALL give no old word there. Where the version has no body, or no accepted term binds the context, the page SHALL say so. Each paragraph SHALL keep its number and its note form.

#### Scenario: A context with a language

- **WHEN** `checkout` is accepted with a body, the terms `cart` and `order-placed` are accepted for it, and its page is asked for
- **THEN** the page gives the statement under "What it is responsible for", the body under "What it offers and leaves", and under "Its language" `cart` and then `order-placed`, each with its meaning and a link

#### Scenario: A term given one time

- **WHEN** an invariant and a term bind `checkout`, and its page is asked for
- **THEN** the term is under "Its language" alone, and the invariant is under the accepted claims that bind the context

#### Scenario: A context with no body and no term

- **WHEN** a context is accepted with no body, no accepted term binds it, and its page is asked for
- **THEN** the page says that the context does not say what it offers and leaves, and that no accepted term binds it

#### Scenario: A term that waits

- **WHEN** the only term that binds `checkout` waits, and the page of `checkout` is asked for
- **THEN** the page says that no accepted term binds it

#### Scenario: A note on a context's paragraph

- **WHEN** the page of a context whose body has two paragraphs is asked for
- **THEN** the statement is paragraph 0, the paragraphs of the body are 1 and 2, and each has its note form

#### Scenario: The terms view by context

- **WHEN** the term `cart` is accepted for `checkout`, and the terms view is asked for
- **THEN** the view gives `cart` with its meaning under `checkout`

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
