# Verify

The work holds to the change, and the change is archived. No test, Clippy or build ran here: the merge queue runs them, as the list below says.

## The checks

- **The repository's checks: not run.** The stage asks for `sluice exec bolt/boom-checks-our-presets`, which compiles and lints. The brief bars every build, lint and test on this computer, and says that it stands over the stage's words. The bolt's gate compiles and lints the merge, and the tests run once before main.
- **`openspec validate boom-checks-each-policy-against-version-4-of-its-form --strict`, through sluice: passed.**
- **`openspec archive` applied the four specs, and `openspec validate --specs --strict` ran once after it: 44 passed, 0 failed.**
- **Tasks: 15 of 15 done**, by `openspec instructions apply`. The commits say which of their checks ran, and that the Rust tests and Clippy did not. So a tick on tasks 2.1 to 2.3, 3.1 to 3.8 and 5.1 says that the work is written, not that its test passed.
- **Formatter: no file changed**, by the devenv shell's treefmt over the tree.
- **Each requirement holds 500 characters or less.** The longest has 488.
- **The base moved** to 9b51fec7, which names the layers anew. `git merge-tree` finds no conflict. Its tags on `boom:test` and `judge:test`, `check-unit` and `check-subcutaneous`, are the layers of the new tests, so no label is missing.

Tests that wait for the queue: `policy::tests` of `judge:test`; `policy_check::`, both `each_command_served_or_absent`, `the_commands`, `policy_check_takes_a_file` and the example `policy-format` of `boom:test`.

## The requirements, by reading the code and the cases

A case is a folder of `crates/boom/src/tests/policy_check/`. Each `said.txt` was held by hand to what the code gives.

| Requirement | Met by |
|---|---|
| boom policy check reads policy files | `crates/boom/src/policy.rs`, run before a store is looked for; `a-policy-that-holds`, `faults-in-two-files`, `a-file-that-is-not-there`, `a-file-that-is-not-toml`, and the test `it_makes_nothing` |
| Boom reads the newest policy format alone | `Source::format`; `no-format`, `an-older-format`, `a-later-format`, `a-format-that-is-no-number` |
| A policy holds to the schema of its format | `Source::faults_of`; `a-value-that-the-format-does-not-take`, `a-key-that-the-format-requires`, `approvals-on-an-auto-gate`, `a-plugins-policy-that-extends-another` |
| A key that the format does not define is named | `instead`; `a-misspelled-key`, `a-renamed-key`, `a-key-near-no-other` |
| A refusal repeats no value of the file | `names_key`, `hidden`; the test `no_answer_repeats_a_secret`. The messages of the `toml` parser that a fault repeats name a type and never a value |
| Each tier requires the checks of the tier below it | `Tiers::compare`; `a-check-that-comes-later-as-json`, `a-check-that-comes-earlier`, `a-tier-that-the-policy-does-not-give`, and the test `each_place_of_a_check` over 49 places |
| Each tier waits for as much as the tier below it | `Tiers::compare`; `fewer-approvals`, `a-shorter-soak`, `the-same-soak-in-another-unit`, `no-canary`, `a-flaky-test-that-passes` |
| A policy is judged with the policies that it names | `judge`; `a-teams-policy-that-raises-one-tier-alone`, `a-teams-policy-that-holds`, `a-gate-replaced-whole`, `a-plugins-check-added` |
| A policy that cannot be judged is refused | `judge`, `Given::read`; `a-preset-that-was-not-given`, `another-version-given`, `a-circle`, `a-policy-added-that-is-no-plugins`, `a-plugins-policy-extended`, `a-with-that-names-no-policy`, `two-files-for-one-name` |
| Boom reads the policy format of the pinned set | `crates/boom/examples/policy_format.rs` and its three tests. A script found `format.rs` byte for byte the schema of version 4, the newest of the pinned set |
| The command of a policy file | `Found::json`; `a-policy-that-holds-as-json`, `a-check-that-comes-later-as-json`, and the test `policy_check_takes_a_file` |
| Each tool is one of boom's commands | `ABSENT` in `crates/boom/src/mcp.rs`, and both tests `each_command_served_or_absent` |

## The rules

No demand of the brief or of a claim that it names is without a task.

- `each-tier-asks-at-least-what-the-tier-below-it-asks@4591ff3a6c07`, the accepted version after the brief's `aabd203c8c4a`: met. Both of its examples of a break are cases.
- `boom-checks-each-policy-and-the-format-is-a-schema-of-the-clouds-set@08f55a3585a6`: met but for the parts that the proposal names as left out. The unit `policy-check-holds-each-repository-to-its-preset` is queued in this bolt and holds them (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`).
- `a-policy-names-its-format-and-every-released-format-stays-readable@b92c8a76020e` and `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@bae00c4d4aa8`: met. An older format is refused with what to write.
- `a-gate-check-fails-what-it-cannot-read@8591711fbf84`: met. No path through the command passes a policy that was not judged whole.
- `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`: met. The tree holds no schema file, and a test holds the Rust to the set.

Two departures, each named in the design with its reason:

- A refusal keeps the form `boom-refused/1`, and not the form of `every-tool-prints-an-error-in-one-json-form@964c1dff6018`, which no command of Boom prints yet.
- The example in `a-plugin-gives-policies-that-require-its-own-checks@ddcae54aa733` requires a check for `standard` alone. `boom policy check` refuses it, as the invariant on tiers asks.

## The artifacts that the brief names

- `prototype.toml`, the preset Prototype, opened. Read by hand against the schema and the order of the tiers, it holds: each key is of format 4, and no tier asks less than the one below it. The command itself was not run on it, since nothing was built.
- The draft guide to writing tests opened. The cases run the command in process with no program started, so they are subcutaneous, and the judge's two tests are unit tests. Nothing differs from it.

## Found, and no demand of a rule or of the specs

- No case proves three smaller statements that the code keeps: a `flaky` gate with no `reads` counts as `quarantine`, a policy missing through another that is extended, and a secret's form split by a full stop in a key.
- A `--with` that Boom cannot read is given back as it was typed.
- The table of commands in the plugin's skill `using-boom` has no row for `boom policy check`.
