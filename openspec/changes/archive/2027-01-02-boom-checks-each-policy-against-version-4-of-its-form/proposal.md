# Proposal

## Why

A policy file says what each testing tier asks at each gate. Nothing reads one today, so a misspelled key, an old format or a tier that protects less than the tier below it stays unseen. The next unit of this bolt, `policy-check-holds-each-repository-to-its-preset`, proves that a repository asks what its preset asks, and it needs a policy that is read and judged first.

## What Changes

- `boom policy check <file>...` reads each policy file and holds it to the format that it names, by the format's schema in the published set that Boom pins.
- Boom reads the newest format alone, format 4. It refuses any other by its number, and says what to write for formats 1 to 3.
- A refusal names the file, the line and the key, and for a key that the format does not define the key that was probably meant.
- It refuses a policy in which a higher testing tier asks less than the tier below it at a gate. It names both tiers, the gate and what is missing: a check, an approval, a soak, a canary or how a flaky test reads.
- A policy that extends another, or adds a plugin's, is judged with them: `--with <name>@<version>=<file>` gives each file. Boom refuses a policy whose named policies it was not given, and names them.
- The schema of format 4 stands in Boom's judge as Rust that one command writes from the pinned set, and a test holds it to the set.

## Capabilities

### New Capabilities

- `policy-files`: how Boom reads a policy file, holds it to its format and judges the order of its tiers.

### Modified Capabilities

- `schema-pin`: the policy format that Boom reads is the newest of the pinned set.
- `command-line`: Boom offers `policy check`, with `--json`.
- `agent-tools`: `boom mcp` names `policy check` as absent.

## Left out, and where it is planned

`boom-checks-each-policy-and-the-format-is-a-schema-of-the-clouds-set` is built here but for these parts, which the unit `policy-check-holds-each-repository-to-its-preset` of this bolt holds (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`):

- `boom policy check` with no file, which reads the repository's `.config/policy.toml`
- the preset found in the plugin that the computer installed, in place of `--with`
- the gates of `.config/sluice.toml` and the tasks of the repository, held to the policy

This change alters no gate, no tag and no policy file of a repository, this one's among them.

## Rules that the work keeps

| Rule | What the work does |
|---|---|
| `each-tier-asks-at-least-what-the-tier-below-it-asks@4591ff3a6c07`, the accepted version after the brief's `aabd203c8c4a` | Compares each tier with the one below it at each gate, the checks of earlier gates counted, and refuses less |
| `boom-checks-each-policy-and-the-format-is-a-schema-of-the-clouds-set@08f55a3585a6` | Gives the command, and takes the format from the cloud's set |
| `a-policy-names-its-format-and-every-released-format-stays-readable@b92c8a76020e` | Refuses a file with no format, and names a format that it does not read with the one that it reads |
| `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@bae00c4d4aa8` | Keeps no reader of formats 1 to 3, and says what to write in their place. The set marks format 4 `beta`, which this rule allows |
| `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be` | Writes the schema's Rust from the pinned set, keeps no schema file, and fails a test where the two differ |
| `a-gate-check-fails-what-it-cannot-read@8591711fbf84` | Refuses a file that it cannot read and a policy that it cannot judge, each by name |
| `a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused@9a5dab7e209a` | Names the file, the table and the key, and the closest key |
| `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b` | Repeats no value of a file that the format refuses |
| `a-length-of-time-is-a-whole-number-and-one-unit@90e119624628` | Reads each soak through weir's `weir-duration` |

The design names the rules of the code and the tests.

## Impact

- `crates/judge`: a module that reads and judges policies; the dependencies `weir-duration`, at weir's revision, and `strsim`, both in `Cargo.lock` today.
- `crates/boom`: the command, its cases and the program that writes the schema's Rust, with the task `boom:policy-format`.
- `README.md`, `CLAUDE.md`, the site's page of commands, `structure/boom.c4` and `treefmt.nix`.
- No store, event, network call or setting.
