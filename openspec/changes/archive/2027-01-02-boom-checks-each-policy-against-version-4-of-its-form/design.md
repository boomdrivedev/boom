# Design

## Context

- No code of Boom reads a policy file. `crates/judge/src/layout.rs` is the nearest pattern: it reads a TOML text through `toml`'s spanned tables and names the line of each fault.
- The pinned set holds `formats/policy/v<N>/policy.schema.json` and `formats/policy/marks.json`. Version 4, the newest, is marked `beta`. Each file is JSON Schema of draft 07 with `definitions`, conditions and `description`s. `weir schema gen` writes Rust for closed schemas of draft 2020-12 alone, so it can't write this one.
- `jsonschema` 0.60.2 stands in both crates. A fault of it has `instance_path()`, the place in the policy, and `schema_path()`, the place in the schema with no `$ref` in it.
- The gate of a bolt runs format, lint and the specs, and no test. So each task names the tests of its own work.
- An open branch brings `crates/judge/src/tier.rs`, the tiers that a context gives. This base doesn't hold it, and this change doesn't depend on it.

An example of each answer, whose words the cases keep:

```console
$ boom policy check boom/presets/prototype.toml boom/presets/production.toml
2 policies hold to format 4, and each tier asks at least what the tier below it asks.

$ boom policy check acme.toml --with boomdrive/production@0.1.0=production.toml
boom: refused: 1 of 1 policy does not hold
acme.toml: critical asks less than standard at stable: 1 approval, where standard asks 2

$ boom policy check policy.toml
boom: refused: 1 of 1 policy does not hold
policy.toml, line 9: tier.critical.stable has no key aprovers: did you mean approvers?
```

## Goals / Non-Goals

**Goals:** one judge of a policy, which the next unit calls with the preset that it finds; words that a person can act on.

**Non-Goals:** the repository's own gates, where an installed preset lies, a path's tier, the planning tiers' order (a planning tier has no gates), and whether a gate's `approvers` are fewer or others. Teams have no order, and no rule compares them.

## Decisions

### 1. The judge decides, the engine reads files

`crates/judge/src/policy.rs` holds everything that decides, on texts (`decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`, `booms-judge-crate-takes-no-sqlite-runtime-or-network@1ed809566ca6`):

- `Policy::read(text) -> Result<Policy, Vec<Fault>>`: the TOML, the format, the schema, then the typed gates.
- `Policy::names()`: each reference of `extends` and `adds`.
- `judge(&Policy, &BTreeMap<Reference, Policy>) -> Result<Tiers, Vec<Fault>>`: the merged tiers, or why not. The next unit holds a repository's gates to these `Tiers`.
- `Fault`: `line`, `place`, `words`, and for two tiers `tier`, `below`, `gate` and `missing`. It holds no file, which the caller knows.

`crates/boom/src/policy.rs` reads the files and builds the answer, and `cli.rs` gives it the arguments, before it looks for a store. A relative name is read from `Env::cwd`, and shown as it was typed. A test runs the command through `boom::cli::run` in its own process (`each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`). The module has no export in the WebAssembly module, since no page reads a policy.

Not taken: a crate of its own. The judge holds `toml` and `jsonschema` already, and no measured edit asks for a split.

### 2. The schema is Rust that one command writes from the pinned set

`crates/boom/examples/policy_format.rs`, the example `policy-format` with `test = true`, reads `$BOOM_PUBLISHED_SCHEMAS/formats/policy/marks.json`, takes the highest version and writes `crates/judge/src/policy/format.rs`: a first line that says what wrote it, `pub const FORMAT: u64` and `pub const SCHEMA: &str`, a raw string with enough `#` for the text, byte for byte. Its test compares the committed file with what it would write, writes nothing (`a-check-leaves-each-tracked-file-as-it-found-it@70d70824d076`) and names `moon run boom:policy-format`. This is how `boom:answers` works. The written file is as rustfmt leaves it, so `treefmt` needs no exclude for it.

This keeps `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`: no schema file is in the tree, and a test holds the Rust to the set. That rule says that weir generates a tool's events. A policy's format is no event, and weir's generator refuses its draft, so Boom's own command writes it.

- Not taken: a copy of the JSON file. The rule names a schema file in a tool's repository as a break.
- Not taken: a build that reads the set. A build takes nothing from outside its tree (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@96349d88f992`).
- Not taken: structs by hand that refuse unknown keys. They would be a second copy of the format.

### 3. The format is looked at before the schema

`format` is read from the TOML first. A missing one, one that is no whole number, and one that isn't `FORMAT` each give one fault, and the rest of the file isn't looked at. For 1 to 3 the words say what to write, from the one table of renamed keys: `default_tier` to `testing_tier`, `tier` in `[[paths]]` to `testing_tier`, `ran_for` to `soak_time`. Decision 4 uses the same table. Boom doesn't claim that a later format was never published, since an older Boom can't know.

### 4. The words of a fault come from the schema

The TOML becomes a JSON value, and `iter_errors` gives each fault.

- The line is that of the key at `instance_path()`, or of the nearest table that stands above it. For a key that the format does not define, it is that key's own line.
- `additionalProperties`: each unexpected key, its table, and the key to write. That is the renamed key, else the closest of the `properties` beside the keyword in the schema, by `strsim`'s `normalized_damerau_levenshtein` at 0.7 or above, else none.
- `enum`: the values that it takes. `required`: the keys that lack. An `anyOf` of `required`s, `[[paths]]`: one of the keys.
- Any other: the nearest `description` on the way up from `schema_path()`. The format's own descriptions say `A gate whose policy is auto, by its own key or by default, asks for no approval.` `propertyNames` names the key as well.
- Two faults with one line, place and words are one. Faults come in the order of their lines.

No fault holds a value of the file (`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`): no `Display` of a `ValidationError` is printed, since it quotes the value, and a fault of TOML gives `error.message()` and the line and never the source. An undefined key whose name `secret::first` finds to be a secret's form is named by its line and table. `format` is the one value that is given, and only where it is a whole number. What `extends`, `adds` and `require` give is named only in a file that held to the schema, where each has a closed pattern.

### 5. What a tier asks

The tiers are `low`, `standard`, `critical` and the gates `submit`, `bolt`, `main`, `beta`, `stable`, `deploy`, `flaky`, each in that order, as enums private to the module. Where `tier.rs` of the open branch lands first, the module takes its `TestingTier` in place of its own.

| What | How it is compared | Not given |
|---|---|---|
| `require` | the union of this gate's and each earlier gate's, `flaky` apart | nothing |
| approvals | `manual` is `approvals`, or 1; `auto` is 0 | 0 |
| `soak_time` | the length of time | none |
| `canary` | `true` is more than `false` | `false` |
| `reads` | `quarantine` is more than `pass` | `quarantine` in a given `flaky`, `pass` with no `flaky` |

A missing check is said at the first gate that lacks it, since it lacks there only until the higher tier's own gate, and one line to write mends each. The others are compared gate by gate and never counted on.

`weir_duration::parse_duration` reads each soak, in its workspace dependency at weir's revision (`a-length-of-time-is-a-whole-number-and-one-unit@90e119624628`, `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). A number too large for it is a fault at its place.

A tier that a policy doesn't give asks nothing. So a plugin's policy that requires its check for `standard` alone is refused, as `critical` would lack it in each repository that adds the policy. The example in `a-plugin-gives-policies-that-require-its-own-checks@ddcae54aa733` shows `standard` alone. This design follows the accepted invariant, whose own example of a break is a plugin's check that `critical` gets later. The plugin gives the check to `critical` too.

### 6. A policy is judged as it stands merged

A gate that a policy gives replaces the whole gate of the one it extends (`a-policy-is-a-released-file-that-a-repository-extends@97e67b3afc92`), so a file alone can't show whether its tiers hold. Boom therefore judges the merged tiers: the chain from its base on, then the checks of every `adds` in the chain, joined at the end.

`--with <name>@<version>=<file>` gives a named policy. Nothing in a policy file says its own name or version, so the person says it. A reference that none gives is a fault with the words to add, even where the file has no gate of its own (`a-gate-check-fails-what-it-cannot-read@8591711fbf84`). Where a file given by `--with` has a fault of its own, that fault is given under that file's name, and a policy that needs the file is not judged beyond it. Each `--with` file is read once.

- Not taken: to judge the file alone and say that the rest was not seen. A gate would pass what it did not judge.
- Not taken: to look for the preset where a plugin is installed. The next unit does, and calls `judge` with what it finds.

### 7. The answer

Exit 0 or 2, as `boom terms check` answers; a file that can't be read is a refusal too, so that one run gives every fault. The refusal stays `boom-refused/1`, as the spec `command-line` has each command answer. This departs from `every-tool-prints-an-error-in-one-json-form@964c1dff6018`, whose form `error` no command of Boom prints yet: one command with another form would give Boom two.

`mcp.rs` names `policy check` as absent: a gate runs it, and an agent runs it from the command line (`boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign@78b262fd9e9e`).

### 8. The tests

- One table of cases for the input (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`): each folder of `crates/boom/src/tests/policy_check/` holds its policies, `args.txt`, one argument on each line, and `said.txt`, the exit code and both streams. One test runs each folder with `Env::cwd` set to it, and compares. A failure prints the whole answer. One case for each kind of refusal, and none for each key.
- The order of checks is a rule over every input, so one test goes through each place of a check in two tiers, seven by seven (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`). That is every input there is for one check, so it needs no library that makes inputs.
- All run in the test's own process (`logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`), and read no file of the host's home (`a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`).
- The names in the cases are made up, `acme` among them (`public-design-names-no-client@9af78a449ba8`). A made-up secret is joined from parts in the test's code, so no file holds its form.

## Risks / Trade-offs

- [Format 4 is `beta` and can change in place] → the test of decision 2 fails at the next pin of the set that changes it, and the command writes it again.
- [A release of `jsonschema` changes its faults] → its version is pinned exactly, and the cases keep the words.
- [Until the next unit, a repository's own file needs `--with`] → the refusal gives the words to add, and the two units land in one bolt.
