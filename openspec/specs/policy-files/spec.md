# policy-files Specification

## Purpose
How Boom reads a policy file, which says what each testing tier asks at each gate: it holds the file to the format that the file names, and refuses a policy in which a higher tier asks less than the tier below it.

## Requirements

### Requirement: boom policy check reads policy files

`boom policy check <file>...` SHALL read each file as a policy, a relative name from the folder that it runs in. It SHALL need no store and no drive, read no settings and no network, and write nothing. It SHALL exit 0 where every policy holds, and 2 where one does not. It SHALL then give every fault of every file, each with its file, and SHALL count a file that it cannot read as a fault.

#### Scenario: A policy that holds

- **WHEN** `boom policy check preset.toml` runs on a policy of format 4 with the three testing tiers, each asking at least what the tier below it asks, in a folder with no store
- **THEN** boom exits 0, says that one policy holds to format 4, and makes no file or folder

#### Scenario: Faults in two files

- **WHEN** `boom policy check one.toml two.toml three.toml` runs, `one.toml` and `three.toml` have a fault each and `two.toml` holds
- **THEN** boom exits 2, and standard error names `one.toml` and `three.toml`, each with its fault, and not `two.toml`

#### Scenario: A file that is not there

- **WHEN** `boom policy check absent.toml` runs and no such file exists
- **THEN** boom exits 2 and says that `absent.toml` cannot be read

#### Scenario: A file that is not TOML

- **WHEN** the file holds a line that TOML does not allow
- **THEN** boom exits 2, and names the file and the line

### Requirement: Boom reads the newest policy format alone

Boom SHALL read a policy of format 4 alone. It SHALL refuse a policy that names no format, and say to write `format = 4`. It SHALL refuse every other format by its number, and name format 4 as the one that it reads. For formats 1 to 3 it SHALL also say what to write: `testing_tier` in place of `default_tier` and of `tier` in `[[paths]]`, and `soak_time` in place of `ran_for`. It SHALL give no other fault of such a file.

#### Scenario: No format

- **WHEN** a policy has no key `format`
- **THEN** boom refuses it and says to write `format = 4`

#### Scenario: An older format

- **WHEN** a policy names `format = 3` and holds `default_tier`
- **THEN** boom refuses it in one fault that names format 3, format 4 and each key to write in place of an older one

#### Scenario: A later format

- **WHEN** a policy names `format = 5`
- **THEN** boom refuses it, and says that it names format 5 and that this Boom reads format 4

#### Scenario: A format that is no number

- **WHEN** a policy names `format = "4"`
- **THEN** boom refuses it and says to write `format = 4`

### Requirement: A policy holds to the schema of its format

Boom SHALL hold each policy of format 4 to the published schema of that format, and refuse each place that does not hold. Each fault SHALL name the file, the line, the place as its keys joined by a full stop, such as `tier.critical.stable.policy`, and what the format takes there.

#### Scenario: A value that the format does not take

- **WHEN** line 9 of a policy gives `policy = "sometimes"` in `[tier.critical.stable]`
- **THEN** boom names line 9 and `tier.critical.stable.policy`, and says that it takes `auto` or `manual`

#### Scenario: A key that the format requires

- **WHEN** an entry of `[[paths]]` has no `match`
- **THEN** boom names the entry and the key `match` that it lacks

#### Scenario: Approvals on an auto gate

- **WHEN** `[tier.standard.beta]` has `policy = "auto"` and `approvals = 2`
- **THEN** boom names `tier.standard.beta` and `approvals`, and says that a gate whose policy is `auto` asks for no approval

#### Scenario: A plugin's policy that extends another

- **WHEN** a policy has `plugin = "acme-accessibility"` and `extends`
- **THEN** boom names `extends`, and says that a plugin's policy holds its format, its plugin and its tiers' gates alone

### Requirement: A key that the format does not define is named

Boom SHALL refuse a key that the format does not define, with the table that holds it. It SHALL give the key that stands in place of it where format 4 renamed it, else the closest key that the format takes in that table, where one is close.

#### Scenario: A misspelled key

- **WHEN** `[tier.critical.stable]` has `aprovers = ["@release"]`
- **THEN** boom names the key `aprovers` in `tier.critical.stable`, and gives `approvers`

#### Scenario: A renamed key

- **WHEN** a policy of format 4 has `default_tier = "standard"`
- **THEN** boom names `default_tier`, and gives `testing_tier`

### Requirement: A refusal repeats no value of the file

A fault SHALL give no value that the format refused, and no line of the file, since either can hold a secret. Where the name of a key that the format does not define has the form of a secret, the fault SHALL give its line and its table, and not the name.

#### Scenario: A secret as a value

- **WHEN** a policy gives words in the form of a token as the value of `policy` in `[tier.low.main]`
- **THEN** boom names `tier.low.main.policy` and the line, and no eight letters of the token stand in its answer, with `--json` and without

#### Scenario: A secret as a key

- **WHEN** a policy has a key in the form of a token
- **THEN** boom names the line and the table, and no eight letters of the token stand in its answer

### Requirement: Each tier requires the checks of the tier below it

For `low` and `standard`, and for `standard` and `critical`, Boom SHALL refuse a policy where the higher tier lacks, at a gate, a check that the lower tier requires there. The gates SHALL stand in the order `submit`, `bolt`, `main`, `beta`, `stable`, `deploy`, and a check SHALL count at its gate and at each gate after it. A gate or a tier that the policy does not give SHALL require nothing. Boom SHALL give a missing check one time for a pair of tiers, at the first gate that lacks it.

#### Scenario: A check that comes later in the higher tier

- **WHEN** a plugin's policy requires `#check-accessibility` at `main` for `standard` and at `stable` alone for `critical`
- **THEN** boom refuses it in one fault: `critical` asks less than `standard` at `main`, where `#check-accessibility` is missing

#### Scenario: A check that comes earlier in the higher tier

- **WHEN** `critical` requires `#check-contract` at `bolt`, and `standard` requires it at `stable`
- **THEN** boom finds no fault

#### Scenario: A tier that the policy does not give

- **WHEN** a policy that extends none requires a check at `main` for `standard`, and gives no `critical`
- **THEN** boom refuses it, and names `critical`, `main` and the check

#### Scenario: Each place of a check

- **WHEN** a check stands at each gate, or at none, in the lower tier, and at each gate, or at none, in the higher
- **THEN** boom finds a fault in exactly the policies where the higher tier requires it at a later gate than the lower or never, at the lower tier's gate

### Requirement: Each tier waits for as much as the tier below it

At each gate, Boom SHALL refuse a policy where the higher tier asks fewer approvals, a shorter `soak_time` or no `canary` where the lower has one, or reads a flaky test as a `pass` where the lower quarantines it. An `auto` gate SHALL count as no approval, and a `manual` gate with no number as one. A gate `flaky` that is given with no `reads` SHALL count as `quarantine`. A gate that the policy does not give SHALL count as asking for none of them.

#### Scenario: Fewer approvals

- **WHEN** `standard` is `manual` at `stable` with `approvals = 2`, and `critical` is `manual` there with no number
- **THEN** boom refuses it: `critical` asks less than `standard` at `stable`, 1 approval where `standard` asks 2

#### Scenario: A shorter soak

- **WHEN** `standard` has `soak_time = "2d"` at `stable`, and `critical` has `soak_time = "36h"`
- **THEN** boom refuses it, and names `stable`, `36h` and `2d`

#### Scenario: The same soak in another unit

- **WHEN** `standard` has `soak_time = "2d"` at `stable`, and `critical` has `soak_time = "48h"`
- **THEN** boom finds no fault

#### Scenario: No canary

- **WHEN** `standard` has `canary = true` at `deploy`, and `critical` has none
- **THEN** boom refuses it, and names `deploy` and `canary`

#### Scenario: A flaky test that passes

- **WHEN** `standard` reads a flaky test as `quarantine`, and `critical` as `pass`
- **THEN** boom refuses it, and names `flaky` and `quarantine`

### Requirement: A policy is judged with the policies that it names

`--with <name>@<version>=<file>`, which can stand many times, SHALL give the file of a policy that `extends` or `adds` names. Boom SHALL judge the tiers as they stand together: first the policy that extends none, then each that extends it, each gate that one gives replacing that gate of that tier whole, and last each added policy, whose checks join their gate. Boom SHALL hold each file given to its format too.

#### Scenario: A team's policy that raises one tier alone

- **WHEN** `acme.toml` extends `boomdrive/production@0.1.0` and gives `standard` 2 approvals at `stable`, the file given for it asks 1 of `critical` there, and `boom policy check acme.toml --with boomdrive/production@0.1.0=production.toml` runs
- **THEN** boom refuses `acme.toml`: `critical` asks less than `standard` at `stable`

#### Scenario: A team's policy that holds

- **WHEN** `acme.toml` gives `critical` 2 approvals at `stable` too
- **THEN** boom exits 0

#### Scenario: A gate replaced whole

- **WHEN** a policy gives `[tier.critical.main]` with `policy = "manual"` and no `require`, and the policy that it extends requires a check at `main` for `standard` and for `critical`, and at no gate before
- **THEN** boom refuses it, and names `critical`, `main` and the check

#### Scenario: A plugin's check added

- **WHEN** a repository's file adds a plugin's policy, whose check is required at `main` for `standard` and `critical`, and the file replaces `main` of `critical`
- **THEN** the check counts at `main` of both tiers, and boom finds no fault for it

### Requirement: A policy that cannot be judged is refused

Boom SHALL refuse a policy that names, itself or through one that it extends, a policy that no `--with` gives, and name each one. It SHALL refuse policies that extend each other in a circle, a policy under `extends` that is a plugin's, and a policy under `adds` that is not that plugin's. It SHALL refuse a `--with` that it cannot read as `<name>@<version>=<file>`, and two for one name and version.

#### Scenario: A preset that was not given

- **WHEN** `boom policy check policy.toml` runs on a file that holds `format = 4` and `extends = "boomdrive/prototype@0.1.0"`
- **THEN** boom exits 2, names `policy.toml` and `boomdrive/prototype@0.1.0`, and says how to give it with `--with`

#### Scenario: Another version given

- **WHEN** the same file is checked with `--with boomdrive/prototype@0.2.0=prototype.toml`
- **THEN** boom refuses it, and names `boomdrive/prototype@0.1.0`

#### Scenario: A circle

- **WHEN** `acme/one@1.0.0` extends `acme/two@1.0.0`, which extends `acme/one@1.0.0`, and a file that extends the first is checked with both given
- **THEN** boom refuses the file and names the circle

#### Scenario: A policy added that is no plugin's

- **WHEN** a file adds `acme/strict@1.0.0`, and the file given for it has no key `plugin`
- **THEN** boom refuses it, and names `acme/strict@1.0.0`
