# Spec Delta

## MODIFIED Requirements

### Requirement: An entry names its rule set

Each entry that boom writes SHALL name its rule set, `rules`, in its signed part, so that a signature covers it. An entry that names no rule set SHALL be of rule set 0. Boom SHALL refuse an entry of a rule set that it does not hold. `boom log --json` SHALL give each entry's `rules`.

#### Scenario: A new entry names its rule set

- **WHEN** a store is made and an agent proposes a claim
- **THEN** `boom log --json` gives `rules` 10 for each entry, and each signed part holds `"rules":10` before `actor`

#### Scenario: A rule set that this boom does not hold

- **WHEN** an entry of rule set 11 is committed to the store
- **THEN** it counts for nothing, and `boom log --json` says that a newer boom judges it

## ADDED Requirements

### Requirement: Rule set 10 brings the entries of an intent

Boom SHALL count an entry of an intent, and a `proposed` entry whose claim names its intents, only from rule set 10. Such an entry of an earlier rule set SHALL count for nothing, and boom SHALL say that it comes with rule set 10.

#### Scenario: An intent's proposal of rule set 9

- **WHEN** another program commits an agent's `v6.IntentProposed` event of rule set 9
- **THEN** the entry counts for nothing, and `boom log --json` says that an entry of an intent comes with rule set 10

#### Scenario: A version that names its intents of rule set 9

- **WHEN** another program commits a `v5.Proposed` event of rule set 9 whose claim names an intent version that the log holds
- **THEN** the entry counts for nothing, and `boom log --json` says that a version names its intents from rule set 10

### Requirement: Each line of an intent's entry names the intent version

`boom log` SHALL give each entry of an intent on a line of its own: its number, its act, the intent version that it names as `<name>@<version>`, for an answer the answer and the versions that a split makes, and its actor, as a proposal's line names it. With `--json`, each such entry SHALL give that intent version as `target`, and in `targets`.

#### Scenario: An intent's proposal and its yes

- **WHEN** an agent proposes `checkout-in-under-a-minute` as entry 2, ada says yes to it as entry 3, and `boom log` runs
- **THEN** line 2 starts with `2 intent_proposed checkout-in-under-a-minute@<version> by an agent`, and line 3 is `3 intent_answered checkout-in-under-a-minute@<version> yes by ada`

#### Scenario: A split's line

- **WHEN** ada splits `checkout-in-under-a-minute@<v>` into `card-checkout-in-under-a-minute@<a>` and `wallet-checkout-in-under-a-minute@<b>`, and `boom log` runs
- **THEN** the line of the split gives `intent_answered checkout-in-under-a-minute@<v> split into card-checkout-in-under-a-minute@<a>, wallet-checkout-in-under-a-minute@<b> by ada`

#### Scenario: An intent's entry as JSON

- **WHEN** `boom log --json` runs on that store
- **THEN** the yes gives `target` `checkout-in-under-a-minute@<version>`
